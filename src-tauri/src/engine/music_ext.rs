//! Phase 10.2 (12 additional music-reactive effects -> 30 total) & Phase 9.2 (5 system-reactive effects).

use super::effects::{h3, hsv, lerp, palette, scale, AudioLevels, Rgb, State, SwEffect};
use crate::automation::SystemTelemetry;
use crate::layout::Layout;

pub fn render_music_ext(
    e: &SwEffect,
    layout: &Layout,
    t: f32,
    dt: f32,
    a: &AudioLevels,
    st: &mut State,
    out: &mut Vec<Rgb>,
) -> bool {
    let n = layout.keys.len();
    let pal = &e.colours;
    let sp = e.speed.max(0.1);
    let intensity = e.intensity.clamp(0.2, 2.0);

    match e.kind.as_str() {
        "bass_shockwave" => {
            if st.aux.len() != 1 {
                st.aux = vec![0.0];
            }
            if a.beat || a.kick > 0.72 {
                st.aux[0] = 0.01;
            } else if st.aux[0] > 0.0 {
                st.aux[0] += dt * 1.45 * sp;
                if st.aux[0] > 1.2 {
                    st.aux[0] = 0.0;
                }
            }
            let r_wave = st.aux[0];
            for (i, k) in layout.keys.iter().enumerate() {
                let d = ((k.cx - 0.5).powi(2) + ((k.cy - 0.5) * 0.5).powi(2)).sqrt() * 2.0;
                let ring = if r_wave > 0.0 {
                    (-(d - r_wave).powi(2) / 0.018).exp()
                } else {
                    0.0
                };
                let base = a.sub_bass * 0.28;
                let amp = (base + ring * (0.6 + a.bass * 0.5)).min(1.0);
                out[i] = scale(palette(pal, d * 0.6 + t * 0.15), (amp * intensity).min(1.0));
            }
            true
        }
        "subwoofer_pulse" => {
            let sub = (a.sub_bass * 1.25).clamp(0.0, 1.0);
            for (i, k) in layout.keys.iter().enumerate() {
                let row_w = 1.0 - (k.cy - 0.5).abs() * 1.4;
                let v = (sub * row_w.max(0.15)).clamp(0.0, 1.0);
                let col = if pal.is_empty() {
                    lerp([20.0, 10.0, 60.0], [255.0, 45.0, 95.0], v)
                } else {
                    palette(pal, v * 0.7)
                };
                out[i] = scale(col, v * intensity);
            }
            true
        }
        "beat_tunnel" => {
            let phase = t * (0.8 + a.bpm.max(60.0) / 120.0) * sp;
            for (i, k) in layout.keys.iter().enumerate() {
                let d = ((k.cx - 0.5).powi(2) + ((k.cy - 0.5) * 0.55).powi(2)).sqrt() * 2.0;
                let ring = (0.5 + 0.5 * ((d * 8.0 - phase * 4.0).sin())).powi(2);
                let v = ring * (0.25 + 0.75 * a.level.max(a.kick));
                out[i] = scale(palette(pal, d + phase * 0.15), v * intensity);
            }
            true
        }
        "stereo_split" => {
            for (i, k) in layout.keys.iter().enumerate() {
                let is_right = k.cx >= 0.5;
                let ch = if is_right {
                    a.stereo_right
                } else {
                    a.stereo_left
                };
                let dist = (k.cx - 0.5).abs() * 2.0;
                let on = if dist <= ch { 1.0 } else { 0.08 };
                let col = if pal.is_empty() {
                    if is_right {
                        [56.0, 189.0, 248.0]
                    } else {
                        [244.0, 114.0, 182.0]
                    }
                } else {
                    palette(pal, if is_right { 0.65 } else { 0.15 })
                };
                out[i] = scale(col, on * intensity);
            }
            true
        }
        "frequency_matrix" => {
            for (i, k) in layout.keys.iter().enumerate() {
                let col_idx = ((k.cx * 15.99) as usize).min(15);
                let band_v = a.bands[col_idx];
                let rain = ((t * (1.8 + band_v * 3.0) * sp + col_idx as f32 * 0.37 + k.cy).fract()
                    - 0.55)
                    .max(0.0)
                    / 0.45;
                let v = (band_v * 0.65 + rain * band_v * 0.65).clamp(0.0, 1.0);
                let col = if pal.is_empty() {
                    [34.0, 211.0, 130.0]
                } else {
                    palette(pal, col_idx as f32 / 16.0)
                };
                out[i] = scale(col, v * intensity);
            }
            true
        }
        "audio_lightning" => {
            if st.per_key.len() != n {
                st.per_key = vec![0.0; n];
            }
            if a.snare > 0.55 || a.beat {
                let row = ((t * 17.0) as usize) % 5;
                for (i, k) in layout.keys.iter().enumerate() {
                    let kr = (k.cy * 4.99) as usize;
                    if kr == row && h3(i as i32, (t * 30.0) as i32, 7) > 0.35 {
                        st.per_key[i] = 1.0;
                    }
                }
            }
            let decay = (-dt * 8.0 * sp).exp();
            for (i, k) in layout.keys.iter().enumerate() {
                st.per_key[i] *= decay;
                let col = if pal.is_empty() {
                    [200.0, 235.0, 255.0]
                } else {
                    palette(pal, k.cx)
                };
                out[i] = scale(col, st.per_key[i] * intensity);
            }
            true
        }
        "rhythm_comet" => {
            let head = (t * 0.55 * sp + a.beat_strength * 0.2).fract();
            for (i, k) in layout.keys.iter().enumerate() {
                let dx = (k.cx - head).rem_euclid(1.0);
                let tail = if dx > 0.62 {
                    ((dx - 0.62) / 0.38).powi(2)
                } else {
                    0.05
                };
                let v = (tail * (0.4 + 0.8 * a.bass)).clamp(0.0, 1.0);
                out[i] = scale(palette(pal, head + k.cy * 0.25), v * intensity);
            }
            true
        }
        "bass_avalanche" => {
            for (i, k) in layout.keys.iter().enumerate() {
                let threshold = 1.0 - k.cy;
                let drive = (a.sub_bass * 0.6 + a.bass * 0.6).clamp(0.0, 1.0);
                let v = if drive >= threshold * 0.85 {
                    0.95
                } else {
                    0.06
                };
                out[i] = scale(palette(pal, k.cy * 0.8 + t * 0.1), v * intensity);
            }
            true
        }
        "harmonic_waves" => {
            for (i, k) in layout.keys.iter().enumerate() {
                let b_low = a.bands7[1];
                let b_mid = a.bands7[3];
                let b_hi = a.bands7[5];
                let w1 = 0.5 + 0.5 * (k.cx * 6.0 - t * 2.5 * sp).sin();
                let w2 = 0.5 + 0.5 * (k.cx * 12.0 + t * 4.0 * sp).cos();
                let v = (w1 * b_low * 0.55 + w2 * b_mid * 0.45 + b_hi * 0.25).clamp(0.0, 1.0);
                out[i] = scale(palette(pal, k.cx * 0.5 + b_mid * 0.3), v * intensity);
            }
            true
        }
        "audio_particles" => {
            if st.per_key.len() != n {
                st.per_key = vec![0.0; n];
            }
            let spawn_p = (a.level * 0.5 + a.kick * 0.5).clamp(0.0, 1.0);
            for i in 0..n {
                if h3(i as i32, (t * 20.0) as i32, 19) < spawn_p * 0.45 {
                    st.per_key[i] = 1.0;
                }
                st.per_key[i] *= (-dt * 3.5 * sp).exp();
                out[i] = scale(
                    palette(pal, i as f32 / n as f32 + t * 0.2),
                    st.per_key[i] * intensity,
                );
            }
            true
        }
        "beat_reactor" => {
            if st.aux.len() != 1 {
                st.aux = vec![0.0];
            }
            if a.beat {
                st.aux[0] = 1.0;
            }
            st.aux[0] *= (-dt * 4.5 * sp).exp();
            let core = st.aux[0];
            for (i, k) in layout.keys.iter().enumerate() {
                let d = ((k.cx - 0.5).powi(2) + ((k.cy - 0.5) * 0.5).powi(2)).sqrt() * 2.0;
                let v = ((1.0 - d).max(0.0) * core + a.level * 0.35).clamp(0.0, 1.0);
                out[i] = scale(palette(pal, core * 0.5 + d * 0.4), v * intensity);
            }
            true
        }
        "frequency_cascade" => {
            for (i, k) in layout.keys.iter().enumerate() {
                let row = ((k.cy * 4.99) as usize).min(4);
                let band = a.bands7[row.min(6)];
                let sweep =
                    ((k.cx - t * 0.4 * sp).rem_euclid(1.0) * 0.4 + band * 0.85).clamp(0.0, 1.0);
                out[i] = scale(
                    palette(pal, row as f32 * 0.18 + sweep * 0.3),
                    sweep * intensity,
                );
            }
            true
        }
        _ => false,
    }
}

pub fn render_system_fx(
    e: &SwEffect,
    layout: &Layout,
    sys: &SystemTelemetry,
    out: &mut Vec<Rgb>,
) -> bool {
    let pal = &e.colours;
    match e.kind.as_str() {
        "sys_cpu" => {
            let pct = (sys.cpu_pct / 100.0).clamp(0.0, 1.0);
            for (i, k) in layout.keys.iter().enumerate() {
                let active = k.cx <= pct;
                let col = if pal.is_empty() {
                    lerp([40.0, 210.0, 120.0], [235.0, 65.0, 65.0], k.cx)
                } else {
                    palette(pal, k.cx)
                };
                out[i] = scale(col, if active { 1.0 } else { 0.08 });
            }
            true
        }
        "sys_gpu" => {
            let pct = (sys.gpu_pct.unwrap_or(0.0) / 100.0).clamp(0.0, 1.0);
            let temp_norm = sys
                .gpu_temp_c
                .map(|c| ((c - 35.0) / 55.0).clamp(0.0, 1.0))
                .unwrap_or(pct);
            for (i, k) in layout.keys.iter().enumerate() {
                let active = k.cx <= pct;
                let col = if pal.is_empty() {
                    lerp([56.0, 189.0, 248.0], [239.0, 68.0, 68.0], temp_norm)
                } else {
                    palette(pal, temp_norm)
                };
                out[i] = scale(col, if active { 1.0 } else { 0.08 });
            }
            true
        }
        "sys_ram" => {
            let pct = (sys.ram_pct / 100.0).clamp(0.0, 1.0);
            for (i, k) in layout.keys.iter().enumerate() {
                let active = k.cx <= pct;
                let col = if pal.is_empty() {
                    [96.0, 165.0, 250.0]
                } else {
                    palette(pal, k.cx)
                };
                out[i] = scale(col, if active { 1.0 } else { 0.08 });
            }
            true
        }
        "sys_battery" => {
            let pct = sys.battery_pct.map(|b| b as f32 / 100.0).unwrap_or(1.0);
            let charging = sys.ac_online.unwrap_or(false);
            for (i, k) in layout.keys.iter().enumerate() {
                let active = k.cx <= pct;
                let col = if charging {
                    [56.0, 189.0, 120.0]
                } else if pct < 0.2 {
                    [235.0, 65.0, 65.0]
                } else {
                    hsv(pct * 0.34, 0.85, 1.0)
                };
                out[i] = scale(col, if active { 1.0 } else { 0.06 });
            }
            true
        }
        "sys_caps" => {
            for (i, k) in layout.keys.iter().enumerate() {
                let is_caps = k.ansi == "CapsLock";
                if is_caps && sys.caps_lock {
                    out[i] = [255.0, 255.0, 255.0];
                } else {
                    let col = if pal.is_empty() {
                        [140.0, 145.0, 155.0]
                    } else {
                        palette(pal, k.cx)
                    };
                    out[i] = scale(col, 0.25);
                }
            }
            true
        }
        _ => false,
    }
}
