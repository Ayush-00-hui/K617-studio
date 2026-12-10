//! Phase 5: Multi-track keyframe timeline renderer with easing curves,
//! per-key/zone targeting, no-code wave/particle generators, and music-reactive modulation.

use super::effects::{AudioLevels, Rgb};
use super::layers::Blend;
use crate::layout::Layout;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Easing {
    #[default]
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    Step,
}

impl Easing {
    pub fn apply(self, u: f32) -> f32 {
        let x = u.clamp(0.0, 1.0);
        match self {
            Easing::Linear => x,
            Easing::EaseIn => x * x,
            Easing::EaseOut => 1.0 - (1.0 - x) * (1.0 - x),
            Easing::EaseInOut => {
                if x < 0.5 {
                    2.0 * x * x
                } else {
                    1.0 - (-2.0 * x + 2.0).powi(2) / 2.0
                }
            }
            Easing::Step => {
                if x >= 1.0 {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Keyframe {
    pub id: String,
    pub time: f32,
    pub color: [u8; 3],
    pub brightness: f32,
    #[serde(default)]
    pub easing: Easing,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct TimelineTrack {
    pub id: String,
    pub name: String,
    /// Empty = whole keyboard; otherwise list of `Key::ansi` identifiers
    #[serde(default)]
    pub keys: Vec<String>,
    #[serde(default)]
    pub blend: Blend,
    #[serde(default = "yes")]
    pub visible: bool,
    /// Optional no-code generator: None (keyframes only), "wave", or "particle"
    #[serde(default)]
    pub generator: Option<String>,
    /// Optional WASAPI modulation: None, "bass", "sub_bass", "kick", "snare", "level"
    #[serde(default)]
    pub music_reactive: Option<String>,
    #[serde(default)]
    pub keyframes: Vec<Keyframe>,
}

fn yes() -> bool {
    true
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct TimelineClip {
    pub duration: f32,
    #[serde(default = "yes")]
    pub looping: bool,
    #[serde(default = "one")]
    pub speed: f32,
    #[serde(default)]
    pub tracks: Vec<TimelineTrack>,
}

fn one() -> f32 {
    1.0
}

impl Default for TimelineClip {
    fn default() -> Self {
        Self {
            duration: 4.0,
            looping: true,
            speed: 1.0,
            tracks: Vec::new(),
        }
    }
}

impl TimelineClip {
    pub fn has_music_track(&self) -> bool {
        self.tracks
            .iter()
            .any(|t| t.visible && t.music_reactive.is_some())
    }
}

fn sample_track(track: &TimelineTrack, local_t: f32) -> Rgb {
    if track.keyframes.is_empty() {
        return [0.0, 0.0, 0.0];
    }
    let mut kfs: Vec<&Keyframe> = track.keyframes.iter().collect();
    kfs.sort_by(|a, b| a.time.total_cmp(&b.time));

    if local_t <= kfs[0].time {
        let b = kfs[0].brightness.clamp(0.0, 1.0);
        return [
            kfs[0].color[0] as f32 * b,
            kfs[0].color[1] as f32 * b,
            kfs[0].color[2] as f32 * b,
        ];
    }
    let last = kfs[kfs.len() - 1];
    if local_t >= last.time {
        let b = last.brightness.clamp(0.0, 1.0);
        return [
            last.color[0] as f32 * b,
            last.color[1] as f32 * b,
            last.color[2] as f32 * b,
        ];
    }

    for w in kfs.windows(2) {
        let (a, b) = (w[0], w[1]);
        if local_t >= a.time && local_t <= b.time {
            let span = (b.time - a.time).max(1e-4);
            let u = a.easing.apply((local_t - a.time) / span);
            let ba = a.brightness.clamp(0.0, 1.0);
            let bb = b.brightness.clamp(0.0, 1.0);
            let bri = ba + (bb - ba) * u;
            return [
                (a.color[0] as f32 + (b.color[0] as f32 - a.color[0] as f32) * u) * bri,
                (a.color[1] as f32 + (b.color[1] as f32 - a.color[1] as f32) * u) * bri,
                (a.color[2] as f32 + (b.color[2] as f32 - a.color[2] as f32) * u) * bri,
            ];
        }
    }
    [0.0, 0.0, 0.0]
}

fn audio_mod(kind: Option<&str>, audio: &AudioLevels) -> f32 {
    match kind {
        Some("bass") => (0.12 + audio.bass * 1.1).clamp(0.0, 1.0),
        Some("sub_bass") => (0.12 + audio.sub_bass * 1.1).clamp(0.0, 1.0),
        Some("kick") => (0.12 + audio.kick * 1.1).clamp(0.0, 1.0),
        Some("snare") => (0.12 + audio.snare * 1.1).clamp(0.0, 1.0),
        Some("level") => (0.12 + audio.level * 1.1).clamp(0.0, 1.0),
        _ => 1.0,
    }
}

pub fn render(clip: &TimelineClip, layout: &Layout, t: f32, audio: &AudioLevels, out: &mut [Rgb]) {
    for o in out.iter_mut() {
        *o = [0.0, 0.0, 0.0];
    }
    let dur = clip.duration.max(0.2);
    let raw_t = t * clip.speed.clamp(0.1, 4.0);
    let local_t = if clip.looping {
        raw_t.rem_euclid(dur)
    } else {
        raw_t.min(dur)
    };
    let norm_t = local_t / dur;

    for track in &clip.tracks {
        if !track.visible {
            continue;
        }
        let base_rgb = sample_track(track, local_t);
        let amod = audio_mod(track.music_reactive.as_deref(), audio);

        for (i, k) in layout.keys.iter().enumerate() {
            if !track.keys.is_empty() && !track.keys.iter().any(|id| id == &k.ansi) {
                continue;
            }
            let gen_mul = match track.generator.as_deref() {
                Some("wave") => {
                    0.2 + 0.8
                        * (0.5 + 0.5 * ((k.cx * 2.0 - norm_t * 2.0) * std::f32::consts::TAU).sin())
                }
                Some("particle") => {
                    let ph = (norm_t * 1.5 + k.seed * 3.0).fract();
                    if ph < 0.25 {
                        1.0 - ph / 0.25
                    } else {
                        0.05
                    }
                }
                _ => 1.0,
            };
            let top = [
                (base_rgb[0] * gen_mul * amod).clamp(0.0, 255.0),
                (base_rgb[1] * gen_mul * amod).clamp(0.0, 255.0),
                (base_rgb[2] * gen_mul * amod).clamp(0.0, 255.0),
            ];
            let below = out[i];
            out[i] = match track.blend {
                Blend::Normal => top,
                Blend::Add => [0, 1, 2].map(|c| (below[c] + top[c]).min(255.0)),
                Blend::Max => [0, 1, 2].map(|c| below[c].max(top[c])),
                Blend::Multiply => [0, 1, 2].map(|c| (below[c] * top[c]) / 255.0),
                Blend::Screen => {
                    [0, 1, 2].map(|c| 255.0 - ((255.0 - below[c]) * (255.0 - top[c])) / 255.0)
                }
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_curves_hit_endpoints() {
        for e in [
            Easing::Linear,
            Easing::EaseIn,
            Easing::EaseOut,
            Easing::EaseInOut,
            Easing::Step,
        ] {
            assert_eq!(e.apply(0.0), 0.0);
            assert_eq!(e.apply(1.0), 1.0);
        }
        assert!(Easing::EaseIn.apply(0.5) < 0.5);
        assert!(Easing::EaseOut.apply(0.5) > 0.5);
        assert_eq!(Easing::Step.apply(0.9), 0.0);
    }

    #[test]
    fn multi_track_per_key_and_interpolation_work() {
        let layout = crate::layout::load(crate::k617::LAYOUTS_JSON, "ansi").unwrap();
        let clip = TimelineClip {
            duration: 2.0,
            looping: true,
            speed: 1.0,
            tracks: vec![
                TimelineTrack {
                    id: "t1".into(),
                    name: "Base".into(),
                    keys: vec![],
                    blend: Blend::Normal,
                    visible: true,
                    generator: None,
                    music_reactive: None,
                    keyframes: vec![
                        Keyframe {
                            id: "k1".into(),
                            time: 0.0,
                            color: [0, 0, 200],
                            brightness: 1.0,
                            easing: Easing::Linear,
                        },
                        Keyframe {
                            id: "k2".into(),
                            time: 2.0,
                            color: [200, 0, 0],
                            brightness: 1.0,
                            easing: Easing::Linear,
                        },
                    ],
                },
                TimelineTrack {
                    id: "t2".into(),
                    name: "W key".into(),
                    keys: vec!["W".into()],
                    blend: Blend::Normal,
                    visible: true,
                    generator: None,
                    music_reactive: None,
                    keyframes: vec![Keyframe {
                        id: "k3".into(),
                        time: 0.0,
                        color: [0, 255, 0],
                        brightness: 0.5,
                        easing: Easing::Linear,
                    }],
                },
            ],
        };
        let mut out = vec![[0.0; 3]; layout.keys.len()];
        render(&clip, &layout, 1.0, &AudioLevels::default(), &mut out);
        let w = layout.keys.iter().position(|k| k.ansi == "W").unwrap();
        let q = layout.keys.iter().position(|k| k.ansi == "Q").unwrap();
        assert!((out[w][1] - 127.5).abs() < 0.5);
        assert!((out[q][0] - 100.0).abs() < 1.0);
        assert!((out[q][2] - 100.0).abs() < 1.0);
    }
}
