//! Music Synchronization Engine 2.0:
//! - Windows WASAPI loopback capture on any active output device (with auto-reconnection)
//! - Sliding-window FFT (1024 / 2048 / 4096) with Hann windowing
//! - 7 frequency bands (Sub-bass 20-60 Hz .. Highs 6-20 kHz) + 16 log-spaced spectrum bands
//! - Spectral flux onset, kick/snare transient detection, adaptive BPM estimation
//! - Noise gate, silence detection, adaptive gain control, attack/release/smoothing

use super::effects::AudioLevels;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::{
    eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDevice, IMMDeviceEnumerator,
    MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
    AUDCLNT_STREAMFLAGS_LOOPBACK, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED, STGM_READ,
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AudioConfig {
    pub device_id: Option<String>,
    pub fft_size: usize, // 1024, 2048, or 4096
    pub bass_sensitivity: f32,
    pub beat_sensitivity: f32,
    pub noise_gate: f32,
    pub attack: f32,
    pub release: f32,
    pub smoothing: f32,
    pub latency_ms: f32,
    pub min_level: f32,
    pub max_level: f32,
    pub reduced_flashing: bool,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            device_id: None,
            fft_size: 2048,
            bass_sensitivity: 1.0,
            beat_sensitivity: 1.0,
            noise_gate: 0.012,
            attack: 0.78,
            release: 0.22,
            smoothing: 0.30,
            latency_ms: 0.0,
            min_level: 0.0,
            max_level: 1.0,
            reduced_flashing: false,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct AudioDeviceInfo {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

pub const BAND7_RANGES: [(f32, f32); 7] = [
    (20.0, 60.0),      // 0: Sub-bass
    (60.0, 250.0),     // 1: Bass
    (250.0, 500.0),    // 2: Low mids
    (500.0, 2000.0),   // 3: Mids
    (2000.0, 4000.0),  // 4: High mids
    (4000.0, 6000.0),  // 5: Presence
    (6000.0, 20000.0), // 6: Highs
];

struct MixFormatGuard(*mut windows::Win32::Media::Audio::WAVEFORMATEX);
impl Drop for MixFormatGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { CoTaskMemFree(Some(self.0 as *const _)) };
        }
    }
}

struct PwstrGuard(PWSTR);
impl Drop for PwstrGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { CoTaskMemFree(Some(self.0 .0 as *const _)) };
        }
    }
}

/// Enumerate active Windows WASAPI output (render) devices.
pub fn list_output_devices() -> Vec<AudioDeviceInfo> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let Ok(en) =
            CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return Vec::new();
        };
        let default_id = en
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .ok()
            .and_then(|d| device_id_string(&d));
        let Ok(col) = en.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else {
            return Vec::new();
        };
        let count = col.GetCount().unwrap_or(0);
        let mut out = Vec::with_capacity(count as usize);
        for i in 0..count {
            let Ok(dev) = col.Item(i) else { continue };
            let Some(id) = device_id_string(&dev) else {
                continue;
            };
            let name =
                device_friendly_name(&dev).unwrap_or_else(|| format!("Audio Device {}", i + 1));
            let is_default = default_id.as_deref() == Some(id.as_str());
            out.push(AudioDeviceInfo {
                id,
                name,
                is_default,
            });
        }
        out.sort_by(|a, b| {
            b.is_default
                .cmp(&a.is_default)
                .then_with(|| a.name.cmp(&b.name))
        });
        out
    }
}

unsafe fn device_id_string(dev: &IMMDevice) -> Option<String> {
    let raw = dev.GetId().ok()?;
    let _g = PwstrGuard(raw);
    raw.to_string().ok()
}

unsafe fn device_friendly_name(dev: &IMMDevice) -> Option<String> {
    let store = dev.OpenPropertyStore(STGM_READ).ok()?;
    let mut prop = store.GetValue(&PKEY_Device_FriendlyName).ok()?;
    let s = PropVariantToStringAlloc(&prop).ok()?;
    let _g = PwstrGuard(s);
    let _ = windows::Win32::System::Com::StructuredStorage::PropVariantClear(&mut prop);
    s.to_string().ok()
}

/// Pure DSP processor operating on a sliding ring buffer of mono + stereo samples.
pub struct DspProcessor {
    fft_size: usize,
    sample_rate: f32,
    window: Vec<f32>,
    ring: Vec<f32>,
    pos: usize,
    re: Vec<f32>,
    im: Vec<f32>,
    prev_mags: Vec<f32>,
    flux_hist: VecDeque<f32>,
    smooth16: [f32; 16],
    smooth7: [f32; 7],
    agc_peak: f32,
    last_beat_t: f32,
    beat_times: VecDeque<f32>,
    bpm: f32,
    beat_hold: f32,
    kick_hold: f32,
    snare_hold: f32,
    stereo_l: f32,
    stereo_r: f32,
}

impl DspProcessor {
    pub fn new(fft_size: usize, sample_rate: f32) -> Self {
        let n = normalize_fft_size(fft_size);
        let window = (0..n)
            .map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / n as f32).cos())
            .collect();
        Self {
            fft_size: n,
            sample_rate: sample_rate.max(8000.0),
            window,
            ring: vec![0.0; n],
            pos: 0,
            re: vec![0.0; n],
            im: vec![0.0; n],
            prev_mags: vec![0.0; n / 2],
            flux_hist: VecDeque::with_capacity(48),
            smooth16: [0.0; 16],
            smooth7: [0.0; 7],
            agc_peak: 1e-3,
            last_beat_t: -10.0,
            beat_times: VecDeque::with_capacity(12),
            bpm: 0.0,
            beat_hold: 0.0,
            kick_hold: 0.0,
            snare_hold: 0.0,
            stereo_l: 0.0,
            stereo_r: 0.0,
        }
    }

    pub fn push_samples(&mut self, mono: &[f32], left_rms: f32, right_rms: f32) {
        let n = self.fft_size;
        for &v in mono {
            self.ring[self.pos] = v;
            self.pos = (self.pos + 1) % n;
        }
        self.stereo_l = self.stereo_l * 0.65 + left_rms * 0.35;
        self.stereo_r = self.stereo_r * 0.65 + right_rms * 0.35;
    }

    pub fn process(&mut self, now_s: f32, cfg: &AudioConfig) -> AudioLevels {
        let n = self.fft_size;
        // 1. Compute RMS over recent window for noise gate & silence detection
        let mut sum_sq = 0.0f32;
        for i in 0..n {
            let s = self.ring[(self.pos + i) % n];
            sum_sq += s * s;
            self.re[i] = s * self.window[i];
            self.im[i] = 0.0;
        }
        let rms = (sum_sq / n as f32).sqrt();
        let silent = rms < cfg.noise_gate.max(1e-5);

        // Downsampled 48-point waveform for UI
        let mut waveform = Vec::with_capacity(48);
        let step = (n / 48).max(1);
        for i in 0..48 {
            let idx = (self.pos + i * step) % n;
            waveform.push(self.ring[idx].clamp(-1.0, 1.0));
        }

        if silent {
            let rel = cfg.release.clamp(0.05, 0.95);
            for v in self.smooth16.iter_mut() {
                *v = (*v * (1.0 - rel)).max(cfg.min_level);
            }
            for v in self.smooth7.iter_mut() {
                *v = (*v * (1.0 - rel)).max(cfg.min_level);
            }
            self.beat_hold *= 0.8;
            self.kick_hold *= 0.8;
            self.snare_hold *= 0.8;
            return AudioLevels {
                bands: self.smooth16,
                bands7: self.smooth7,
                sub_bass: self.smooth7[0],
                bass: self.smooth7[1],
                level: cfg.min_level,
                kick: self.kick_hold,
                snare: self.snare_hold,
                beat: false,
                beat_strength: self.beat_hold,
                bpm: self.bpm,
                silent: true,
                stereo_left: 0.0,
                stereo_right: 0.0,
                waveform,
            };
        }

        // 2. FFT
        fft(&mut self.re, &mut self.im);
        let half = n / 2;
        let bin_hz = self.sample_rate / n as f32;

        // Compute magnitudes & spectral flux
        let mut flux_total = 0.0f32;
        let mut flux_kick = 0.0f32;
        let mut flux_snare = 0.0f32;
        for i in 1..half {
            let mag = (self.re[i] * self.re[i] + self.im[i] * self.im[i]).sqrt();
            let diff = (mag - self.prev_mags[i]).max(0.0);
            self.prev_mags[i] = mag;
            let hz = i as f32 * bin_hz;
            flux_total += diff;
            if (20.0..=160.0).contains(&hz) {
                flux_kick += diff;
            } else if (160.0..=2500.0).contains(&hz) {
                flux_snare += diff;
            }
        }

        // 3. Adaptive spectral flux beat detection
        if self.flux_hist.len() >= 43 {
            self.flux_hist.pop_front();
        }
        self.flux_hist.push_back(flux_total);
        let mean = self.flux_hist.iter().sum::<f32>() / self.flux_hist.len().max(1) as f32;
        let var = self
            .flux_hist
            .iter()
            .map(|x| (x - mean) * (x - mean))
            .sum::<f32>()
            / self.flux_hist.len().max(1) as f32;
        let std_dev = var.sqrt();
        let sens = cfg.beat_sensitivity.clamp(0.2, 3.0);
        let thresh = mean + std_dev * (1.6 / sens);

        let mut beat = false;
        if self.flux_hist.len() >= 8 && flux_total > thresh && (now_s - self.last_beat_t) > 0.18 {
            beat = true;
            let ibi = now_s - self.last_beat_t;
            self.last_beat_t = now_s;
            if (0.30..=1.80).contains(&ibi) {
                if self.beat_times.len() >= 10 {
                    self.beat_times.pop_front();
                }
                self.beat_times.push_back(ibi);
                if self.beat_times.len() >= 3 {
                    let mut sorted: Vec<f32> = self.beat_times.iter().copied().collect();
                    sorted.sort_by(|a, b| a.total_cmp(b));
                    let med = sorted[sorted.len() / 2];
                    let est = (60.0 / med).clamp(40.0, 220.0);
                    self.bpm = if self.bpm == 0.0 {
                        est
                    } else {
                        self.bpm * 0.7 + est * 0.3
                    };
                }
            }
            let cap = if cfg.reduced_flashing { 0.65 } else { 1.0 };
            self.beat_hold = ((flux_total / thresh.max(1e-4) - 0.8).clamp(0.3, 1.0)).min(cap);
        } else {
            self.beat_hold *= 1.0 - cfg.release.clamp(0.05, 0.95) * 0.6;
        }

        // Kick & Snare transient envelopes
        let norm_flux = (mean * 2.5).max(1e-3);
        let k_raw = (flux_kick / norm_flux * sens).clamp(0.0, 1.0);
        let s_raw = (flux_snare / norm_flux * sens).clamp(0.0, 1.0);
        self.kick_hold = if k_raw > self.kick_hold {
            k_raw
        } else {
            self.kick_hold * 0.80
        };
        self.snare_hold = if s_raw > self.snare_hold {
            s_raw
        } else {
            self.snare_hold * 0.80
        };

        // 4. 16 log-spaced spectrum bands (40 Hz .. 16 kHz)
        let mut raw16 = [0.0f32; 16];
        for (b, slot) in raw16.iter_mut().enumerate() {
            let lo = 40.0 * (16000.0f32 / 40.0).powf(b as f32 / 16.0);
            let hi = 40.0 * (16000.0f32 / 40.0).powf((b + 1) as f32 / 16.0);
            *slot = band_energy(&self.prev_mags, bin_hz, lo, hi);
        }

        // 5. 7 standard bands
        let mut raw7 = [0.0f32; 7];
        for (b, &(lo, hi)) in BAND7_RANGES.iter().enumerate() {
            let clamped_hi = hi.min(self.sample_rate * 0.48);
            raw7[b] = if lo < clamped_hi {
                band_energy(&self.prev_mags, bin_hz, lo, clamped_hi)
            } else {
                0.0
            };
        }

        // 6. Adaptive Gain Control
        let max_frame = raw16
            .iter()
            .copied()
            .chain(raw7.iter().copied())
            .fold(0.0f32, f32::max);
        self.agc_peak = (self.agc_peak * 0.996).max(max_frame).max(1e-3);

        let att = cfg.attack.clamp(0.1, 1.0);
        let rel = cfg.release.clamp(0.05, 0.95);
        let sm = cfg.smoothing.clamp(0.0, 0.92);
        let min_l = cfg.min_level.clamp(0.0, 0.5);
        let max_l = cfg.max_level.clamp(0.2, 1.0).max(min_l);
        let bass_sens = cfg.bass_sensitivity.clamp(0.2, 3.0);

        for b in 0..16 {
            let gain = if b < 4 { bass_sens } else { 1.0 };
            let target = ((raw16[b] * gain / self.agc_peak).sqrt()).clamp(0.0, 1.0);
            let coef = if target > self.smooth16[b] { att } else { rel };
            let next = self.smooth16[b] + (target - self.smooth16[b]) * coef * (1.0 - sm * 0.6);
            self.smooth16[b] = (min_l + next * (max_l - min_l)).clamp(min_l, max_l);
        }

        for b in 0..7 {
            let gain = if b <= 1 { bass_sens } else { 1.0 };
            let target = ((raw7[b] * gain / self.agc_peak).sqrt()).clamp(0.0, 1.0);
            let coef = if target > self.smooth7[b] { att } else { rel };
            let next = self.smooth7[b] + (target - self.smooth7[b]) * coef * (1.0 - sm * 0.6);
            self.smooth7[b] = (min_l + next * (max_l - min_l)).clamp(min_l, max_l);
        }

        let level = (self.smooth7.iter().sum::<f32>() / 7.0 * 1.4).clamp(min_l, max_l);
        let s_norm = (self.agc_peak.sqrt() * 0.05).max(0.02);

        AudioLevels {
            bands: self.smooth16,
            bands7: self.smooth7,
            sub_bass: self.smooth7[0],
            bass: self.smooth7[1],
            level,
            kick: self.kick_hold,
            snare: self.snare_hold,
            beat,
            beat_strength: self.beat_hold,
            bpm: self.bpm,
            silent: false,
            stereo_left: (self.stereo_l / s_norm).clamp(0.0, 1.0),
            stereo_right: (self.stereo_r / s_norm).clamp(0.0, 1.0),
            waveform,
        }
    }
}

fn band_energy(mags: &[f32], bin_hz: f32, lo_hz: f32, hi_hz: f32) -> f32 {
    let i0 = ((lo_hz / bin_hz).floor() as usize).max(1);
    let i1 = ((hi_hz / bin_hz).ceil() as usize)
        .min(mags.len().saturating_sub(1))
        .max(i0);
    let mut sum = 0.0f32;
    for m in &mags[i0..=i1] {
        sum += *m;
    }
    sum / ((i1 - i0 + 1) as f32).sqrt()
}

pub fn normalize_fft_size(n: usize) -> usize {
    match n {
        1024 | 2048 | 4096 => n,
        _ => 2048,
    }
}

pub fn spawn(
    levels: Arc<Mutex<AudioLevels>>,
    on: Arc<AtomicBool>,
    config: Arc<Mutex<AudioConfig>>,
    restart: Arc<AtomicBool>,
) {
    thread::spawn(move || loop {
        if !on.load(Ordering::Relaxed) {
            *levels.lock() = AudioLevels::default();
            restart.store(false, Ordering::Relaxed);
            thread::sleep(Duration::from_millis(120));
            continue;
        }
        restart.store(false, Ordering::Relaxed);
        if let Err(e) = unsafe { capture(&levels, &on, &config, &restart) } {
            log::warn!("audio capture: {e}");
            thread::sleep(Duration::from_millis(600));
        }
    });
}

unsafe fn capture(
    levels: &Arc<Mutex<AudioLevels>>,
    on: &AtomicBool,
    config: &Arc<Mutex<AudioConfig>>,
    restart: &AtomicBool,
) -> windows::core::Result<()> {
    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    let cfg_snap = config.lock().clone();
    let dev: IMMDevice = match &cfg_snap.device_id {
        Some(id) => {
            let wide: Vec<u16> = id.encode_utf16().chain(std::iter::once(0)).collect();
            en.GetDevice(PCWSTR(wide.as_ptr()))
                .or_else(|_| en.GetDefaultAudioEndpoint(eRender, eConsole))?
        }
        None => en.GetDefaultAudioEndpoint(eRender, eConsole)?,
    };

    let client: IAudioClient = dev.Activate(CLSCTX_ALL, None)?;
    let fmt = client.GetMixFormat()?;
    let _fmt_guard = MixFormatGuard(fmt);
    let channels = (*fmt).nChannels.max(1) as usize;
    let rate = (*fmt).nSamplesPerSec as f32;
    let bits = (*fmt).wBitsPerSample;

    client.Initialize(
        AUDCLNT_SHAREMODE_SHARED,
        AUDCLNT_STREAMFLAGS_LOOPBACK,
        400_000,
        0,
        fmt,
        None,
    )?;
    let cap: IAudioCaptureClient = client.GetService()?;
    client.Start()?;

    let mut dsp = DspProcessor::new(cfg_snap.fft_size, rate);
    let t0 = Instant::now();
    let mut mono_buf = Vec::with_capacity(2048);

    while on.load(Ordering::Relaxed) && !restart.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_millis(10));
        let cur_cfg = config.lock().clone();
        if normalize_fft_size(cur_cfg.fft_size) != dsp.fft_size {
            dsp = DspProcessor::new(cur_cfg.fft_size, rate);
        }

        let mut l_sq = 0.0f32;
        let mut r_sq = 0.0f32;
        let mut total_frames = 0usize;
        mono_buf.clear();

        loop {
            let packet = cap.GetNextPacketSize()?;
            if packet == 0 {
                break;
            }
            let mut data: *mut u8 = std::ptr::null_mut();
            let mut frames = 0u32;
            let mut flags = 0u32;
            cap.GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
            let silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0;
            let n_frames = frames as usize;
            if silent || bits != 32 || data.is_null() {
                mono_buf.resize(mono_buf.len() + n_frames, 0.0);
            } else {
                let s = std::slice::from_raw_parts(data as *const f32, n_frames * channels);
                for f in 0..n_frames {
                    let base = f * channels;
                    let l = s[base];
                    let r = if channels > 1 { s[base + 1] } else { l };
                    l_sq += l * l;
                    r_sq += r * r;
                    let avg = s[base..base + channels].iter().sum::<f32>() / channels as f32;
                    mono_buf.push(avg);
                }
            }
            total_frames += n_frames;
            cap.ReleaseBuffer(frames)?;
        }

        if !mono_buf.is_empty() {
            let denom = total_frames.max(1) as f32;
            dsp.push_samples(&mono_buf, (l_sq / denom).sqrt(), (r_sq / denom).sqrt());
        }
        let out = dsp.process(t0.elapsed().as_secs_f32(), &cur_cfg);
        *levels.lock() = out;
    }

    let _ = client.Stop();
    Ok(())
}

/// In-place iterative radix-2 FFT (length must be a power of two).
pub fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -std::f32::consts::TAU / len as f32;
        for start in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (wr, wi) = ((ang * k as f32).cos(), (ang * k as f32).sin());
                let (a, b) = (start + k, start + k + len / 2);
                let (xr, xi) = (re[b] * wr - im[b] * wi, re[b] * wi + im[b] * wr);
                re[b] = re[a] - xr;
                im[b] = im[a] - xi;
                re[a] += xr;
                im[a] += xi;
            }
        }
        len <<= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine_buf(freq: f32, rate: f32, len: usize, amp: f32) -> Vec<f32> {
        (0..len)
            .map(|i| amp * (std::f32::consts::TAU * freq * i as f32 / rate).sin())
            .collect()
    }

    #[test]
    fn fft_finds_a_sine() {
        let n = 1024;
        let mut re: Vec<f32> = (0..n)
            .map(|i| (std::f32::consts::TAU * 64.0 * i as f32 / n as f32).sin())
            .collect();
        let mut im = vec![0f32; n];
        fft(&mut re, &mut im);
        let mags: Vec<f32> = (0..n / 2)
            .map(|i| (re[i] * re[i] + im[i] * im[i]).sqrt())
            .collect();
        let peak = mags
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .unwrap()
            .0;
        assert_eq!(peak, 64);
    }

    #[test]
    fn seven_bands_separate_frequencies() {
        let cfg = AudioConfig {
            fft_size: 4096,
            attack: 1.0,
            smoothing: 0.0,
            ..Default::default()
        };
        // Sub-bass 40 Hz -> band 0
        let mut dsp = DspProcessor::new(4096, 48000.0);
        dsp.push_samples(&sine_buf(40.0, 48000.0, 4096, 0.5), 0.3, 0.3);
        let out_sub = dsp.process(0.1, &cfg);
        assert!(
            out_sub.bands7[0] > out_sub.bands7[3] * 3.0,
            "sub-bass should dominate mid: {:?}",
            out_sub.bands7
        );

        // Mids 1000 Hz -> band 3
        let mut dsp_mid = DspProcessor::new(4096, 48000.0);
        dsp_mid.push_samples(&sine_buf(1000.0, 48000.0, 4096, 0.5), 0.3, 0.3);
        let out_mid = dsp_mid.process(0.1, &cfg);
        assert!(
            out_mid.bands7[3] > out_mid.bands7[0] * 3.0,
            "mid should dominate sub-bass: {:?}",
            out_mid.bands7
        );

        // Highs 10000 Hz -> band 6
        let mut dsp_hi = DspProcessor::new(4096, 48000.0);
        dsp_hi.push_samples(&sine_buf(10000.0, 48000.0, 4096, 0.5), 0.3, 0.3);
        let out_hi = dsp_hi.process(0.1, &cfg);
        assert!(
            out_hi.bands7[6] > out_hi.bands7[1] * 3.0,
            "highs should dominate bass: {:?}",
            out_hi.bands7
        );
    }

    #[test]
    fn silence_and_noise_gate_suppress_noise() {
        let cfg = AudioConfig {
            noise_gate: 0.05,
            min_level: 0.0,
            ..Default::default()
        };
        let mut dsp = DspProcessor::new(1024, 48000.0);
        dsp.push_samples(&sine_buf(100.0, 48000.0, 1024, 0.01), 0.01, 0.01);
        let out = dsp.process(0.1, &cfg);
        assert!(out.silent);
        assert!(!out.beat);
        assert_eq!(out.level, 0.0);
    }

    #[test]
    fn spectral_flux_detects_beats_and_estimates_bpm() {
        let cfg = AudioConfig {
            fft_size: 1024,
            beat_sensitivity: 1.5,
            noise_gate: 0.005,
            ..Default::default()
        };
        let mut dsp = DspProcessor::new(1024, 48000.0);
        let mut beats = 0;
        // Simulate 120 BPM (beat every 0.50s) over 4 seconds at ~100 Hz hop (10 ms)
        for step in 0..400 {
            let t = step as f32 * 0.01;
            let phase_in_beat = t % 0.50;
            let amp = if phase_in_beat < 0.05 { 0.8 } else { 0.04 };
            dsp.push_samples(&sine_buf(70.0, 48000.0, 480, amp), amp, amp);
            let out = dsp.process(t, &cfg);
            if out.beat {
                beats += 1;
            }
        }
        let final_out = dsp.process(4.01, &cfg);
        assert!(beats >= 5, "expected >= 5 detected beats, got {beats}");
        assert!(
            (final_out.bpm - 120.0).abs() < 15.0,
            "expected ~120 BPM, got {}",
            final_out.bpm
        );
    }
}
