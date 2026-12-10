//! Software effect engine: renders effects on the host and streams per-key frames.
//!
//! The firmware switches to effect 21 (host mode) on the first per-key frame and freezes on the
//! last one; stopping the engine therefore re-applies a firmware effect (done by the caller).

pub mod audio;
pub mod effects;
pub mod input;
pub mod layers;
pub mod library;
pub mod music_ext;
pub mod reactive;
pub mod screen;
pub mod timeline;

use crate::layout::Layout;
use audio::AudioConfig;
use effects::{AudioLevels, Inputs, ScreenGrid};
use layers::{Scene, SceneState};
use parking_lot::Mutex;
use serde::Serialize;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Off,
    Preview,
    Live,
}

pub struct Shared {
    pub scene: Option<Scene>,
    pub mode: Mode,
    pub layout: Arc<Layout>,
    pub lock: bool,
    pub visible: bool,
    /// keys pressed since the last frame
    pub presses: Vec<usize>,
}

/// What the patched firmware writes to the Fn LED while Fn lock (profile 1) is on.
const FN_LOCK_WHITE: [u8; 3] = [255, 255, 255];

pub type SendFrame = Box<dyn Fn(&[u8; 382]) -> anyhow::Result<()> + Send>;
pub type EmitFrame = Box<dyn Fn(Vec<[u8; 3]>) + Send>;
pub type EmitAudio = Box<dyn Fn(AudioLevels) + Send>;
pub type EmitError = Box<dyn Fn(String) + Send>;

#[derive(Clone, Copy, Default, Serialize, Debug)]
pub struct EngineStats {
    pub fps: f32,
    pub frame_ms: f32,
    pub hid_ms: f32,
    pub frames_sent: u64,
    pub frames_skipped: u64,
}

pub struct Engine {
    pub shared: Arc<Mutex<Shared>>,
    pub audio_cfg: Arc<Mutex<AudioConfig>>,
    pub screen_cfg: Arc<Mutex<screen::ScreenConfig>>,
    pub stats: Arc<Mutex<EngineStats>>,
    pub timeline_scrub: Arc<Mutex<Option<f32>>>,
    audio_restart: Arc<AtomicBool>,
    audio_on: Arc<AtomicBool>,
    pub audio_monitor: Arc<AtomicBool>,
    screen_on: Arc<AtomicBool>,
    hook_started: AtomicBool,
    audio: Arc<Mutex<AudioLevels>>,
    screen: Arc<Mutex<ScreenGrid>>,
    pub system: Arc<Mutex<crate::automation::SystemTelemetry>>,
}

impl Engine {
    pub fn new(layout: Layout) -> Arc<Self> {
        let e = Arc::new(Self {
            shared: Arc::new(Mutex::new(Shared {
                scene: None,
                mode: Mode::Off,
                layout: Arc::new(layout),
                lock: false,
                visible: true,
                presses: Vec::new(),
            })),
            audio_cfg: Arc::new(Mutex::new(AudioConfig::default())),
            screen_cfg: Arc::new(Mutex::new(screen::ScreenConfig::default())),
            stats: Arc::new(Mutex::new(EngineStats::default())),
            timeline_scrub: Arc::new(Mutex::new(None)),
            audio_restart: Arc::new(AtomicBool::new(false)),
            audio_on: Arc::new(AtomicBool::new(false)),
            audio_monitor: Arc::new(AtomicBool::new(false)),
            screen_on: Arc::new(AtomicBool::new(false)),
            hook_started: AtomicBool::new(false),
            audio: Arc::new(Mutex::new(AudioLevels::default())),
            screen: Arc::new(Mutex::new(ScreenGrid::default())),
            system: Arc::new(Mutex::new(crate::automation::SystemTelemetry::default())),
        });
        audio::spawn(
            e.audio.clone(),
            e.audio_on.clone(),
            e.audio_cfg.clone(),
            e.audio_restart.clone(),
        );
        screen::spawn(e.screen.clone(), e.screen_on.clone(), e.screen_cfg.clone());
        let sys_clone = e.system.clone();
        thread::spawn(move || {
            let mut sampler = crate::automation::TelemetrySampler::default();
            loop {
                *sys_clone.lock() = sampler.sample();
                thread::sleep(Duration::from_secs(1));
            }
        });
        e
    }

    pub fn set_audio_config(&self, cfg: AudioConfig) {
        let mut cur = self.audio_cfg.lock();
        let need_restart = cur.device_id != cfg.device_id;
        *cur = cfg;
        if need_restart {
            self.audio_restart.store(true, Ordering::Relaxed);
        }
    }

    pub fn press(&self, key_index: usize) {
        let mut s = self.shared.lock();
        if s.mode != Mode::Off && s.presses.len() < 64 {
            s.presses.push(key_index);
        }
    }

    pub fn press_scancode(&self, sc: u16) {
        let idx = {
            let s = self.shared.lock();
            s.layout
                .keys
                .iter()
                .position(|k| crate::layout::scancodes(&k.ansi).contains(&sc))
        };
        if let Some(i) = idx {
            self.press(i);
        }
    }

    pub fn press_fn(&self) {
        let idx = self
            .shared
            .lock()
            .layout
            .keys
            .iter()
            .position(|k| k.ansi == "Fn");
        if let Some(i) = idx {
            self.press(i);
        }
    }

    /// Run only the inputs the visible layers need (audio capture and screen capture cost CPU).
    fn ensure_inputs(self: &Arc<Self>, scene: &Scene) {
        let any = |list: &[&str]| scene.kinds().any(|k| list.contains(&k));
        let timeline_audio = scene.layers.iter().any(|l| {
            l.visible
                && l.effect.kind == "timeline"
                && l.effect
                    .timeline
                    .as_ref()
                    .is_some_and(|c| c.has_music_track())
        });
        let want_audio =
            any(effects::AUDIO) || timeline_audio || self.audio_monitor.load(Ordering::Relaxed);
        self.audio_on.store(want_audio, Ordering::Relaxed);
        self.screen_on
            .store(any(effects::SCREEN), Ordering::Relaxed);
        if any(effects::REACTIVE) && !self.hook_started.swap(true, Ordering::Relaxed) {
            let me = self.clone();
            input::start(move |sc| me.press_scancode(sc));
        }
    }

    pub fn spawn(
        self: &Arc<Self>,
        send: SendFrame,
        emit: EmitFrame,
        emit_audio: EmitAudio,
        on_error: EmitError,
    ) {
        let me = self.clone();
        thread::spawn(move || {
            let t0 = Instant::now();
            let mut st = SceneState::default();
            let mut out: Vec<effects::Rgb> = Vec::new();
            let mut frame = [0u8; 382];
            frame[..4].copy_from_slice(&[0x08, 0x0A, 0x7A, 0x01]);
            let mut last_sent_frame = [0u8; 382];
            let mut has_sent_frame = false;
            let mut last_send_at = Instant::now();
            let mut n: u64 = 0;
            let mut timer_period = false;
            let mut audio_hist: VecDeque<(Instant, AudioLevels)> = VecDeque::with_capacity(24);
            let mut fps_t = Instant::now();
            let mut fps_n = 0u32;
            loop {
                let (scene, mode, layout, lock, visible, presses) = {
                    let mut s = me.shared.lock();
                    (
                        s.scene.clone(),
                        s.mode,
                        s.layout.clone(),
                        s.lock,
                        s.visible,
                        std::mem::take(&mut s.presses),
                    )
                };
                let live = mode == Mode::Live;
                if live != timer_period {
                    timer::set(live);
                    timer_period = live;
                }
                let mon = me.audio_monitor.load(Ordering::Relaxed);
                let idle = mode == Mode::Off || (mode == Mode::Preview && !visible);
                let Some(scene) = scene.filter(|_| !idle) else {
                    // nothing to draw: stop capturing sound and screen too (unless Music Studio monitor is open & visible)
                    me.audio_on.store(mon && visible, Ordering::Relaxed);
                    me.screen_on.store(false, Ordering::Relaxed);
                    if mon && visible && n % 2 == 0 {
                        emit_audio(me.audio.lock().clone());
                    }
                    n += 1;
                    thread::sleep(Duration::from_millis(if mon && visible { 33 } else { 120 }));
                    continue;
                };
                me.ensure_inputs(&scene);
                let start = Instant::now();
                let t = me
                    .timeline_scrub
                    .lock()
                    .unwrap_or_else(|| t0.elapsed().as_secs_f32());
                let pressed: Vec<(usize, f32)> = presses.into_iter().map(|i| (i, t)).collect();
                let cur_audio = me.audio.lock().clone();
                let lat_ms = me.audio_cfg.lock().latency_ms.clamp(0.0, 200.0);
                let audio = if lat_ms >= 5.0 {
                    audio_hist.push_back((start, cur_audio.clone()));
                    if audio_hist.len() > 20 {
                        audio_hist.pop_front();
                    }
                    let target = start - Duration::from_millis(lat_ms as u64);
                    audio_hist
                        .iter()
                        .rev()
                        .find(|(ts, _)| *ts <= target)
                        .map(|(_, a)| a.clone())
                        .unwrap_or(cur_audio.clone())
                } else {
                    audio_hist.clear();
                    cur_audio.clone()
                };
                let screen = me.screen.lock().clone();
                let system = me.system.lock().clone();
                layers::render(
                    &scene,
                    &layout,
                    t,
                    &Inputs {
                        presses: &pressed,
                        audio: &audio,
                        screen: &screen,
                        system: &system,
                    },
                    &mut st,
                    &mut out,
                );
                let mut keys: Vec<[u8; 3]> = out
                    .iter()
                    .map(|c| {
                        [
                            c[0].clamp(0.0, 255.0) as u8,
                            c[1].clamp(0.0, 255.0) as u8,
                            c[2].clamp(0.0, 255.0) as u8,
                        ]
                    })
                    .collect();
                let fn_key = layout.keys.iter().position(|k| k.ansi == "Fn");
                if lock {
                    if let Some(i) = fn_key {
                        keys[i] = [255, 255, 255];
                    }
                }
                if live {
                    frame[4..].fill(0);
                    for (i, (k, rgb)) in layout.keys.iter().zip(&keys).enumerate() {
                        // the stage shows sRGB; the LEDs need it corrected. Exception: the Fn-lock
                        // white. The patched firmware paints the Fn LED FF FF FF itself every ~30 ms
                        // while profile 1 is active, into the same buffer these frames fill; sending
                        // a different (corrected) white made the key flicker between the two.
                        let led_rgb = if lock && Some(i) == fn_key {
                            FN_LOCK_WHITE
                        } else {
                            crate::colour::to_led_u8(*rgb)
                        };
                        for &led in &k.leds {
                            let o = 4 + led * 3;
                            if o + 3 <= frame.len() {
                                frame[o..o + 3].copy_from_slice(&led_rgb);
                            }
                        }
                    }
                    let need_send = !has_sent_frame
                        || frame != last_sent_frame
                        || last_send_at.elapsed() >= Duration::from_millis(500);
                    if need_send {
                        let hs = Instant::now();
                        if let Err(e) = send(&frame) {
                            has_sent_frame = false;
                            me.shared.lock().mode = Mode::Preview;
                            on_error(format!("could not send a frame to the keyboard: {e}"));
                        } else {
                            last_sent_frame = frame;
                            has_sent_frame = true;
                            last_send_at = Instant::now();
                            let mut st_ref = me.stats.lock();
                            st_ref.hid_ms = hs.elapsed().as_secs_f32() * 1000.0;
                            st_ref.frames_sent += 1;
                        }
                    } else {
                        me.stats.lock().frames_skipped += 1;
                    }
                } else {
                    has_sent_frame = false;
                }
                fps_n += 1;
                if fps_t.elapsed() >= Duration::from_secs(1) {
                    let secs = fps_t.elapsed().as_secs_f32();
                    let mut st_ref = me.stats.lock();
                    st_ref.fps = fps_n as f32 / secs;
                    st_ref.frame_ms = start.elapsed().as_secs_f32() * 1000.0;
                    fps_n = 0;
                    fps_t = Instant::now();
                }
                if visible && (!live || n % 2 == 0) {
                    emit(keys);
                    if mon || me.audio_on.load(Ordering::Relaxed) {
                        emit_audio(cur_audio);
                    }
                }
                n += 1;
                let budget = if live {
                    Duration::from_micros(16_667)
                } else {
                    Duration::from_micros(33_333)
                };
                if let Some(rest) = budget.checked_sub(start.elapsed()) {
                    thread::sleep(rest);
                }
            }
        });
    }
}

/// 1 ms timer resolution while streaming so 60 fps pacing is smooth.
mod timer {
    pub fn set(on: bool) {
        unsafe {
            if on {
                windows::Win32::Media::timeBeginPeriod(1);
            } else {
                windows::Win32::Media::timeEndPeriod(1);
            }
        }
    }
}
