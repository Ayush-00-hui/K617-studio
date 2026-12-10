//! Phase 8: Advanced Typing-Reactive RGB Effects (16+ distinct effects).
//! Processes transient key-press indices only; never stores typed text or keystroke histories.

use super::effects::{h3, hsv, lerp, palette, scale, Rgb, Ripple, State, SwEffect};
use crate::layout::Layout;

pub fn render(
    e: &SwEffect,
    layout: &Layout,
    t: f32,
    dt: f32,
    presses: &[(usize, f32)],
    st: &mut State,
    out: &mut Vec<Rgb>,
) -> bool {
    let n = layout.keys.len();
    let pal = &e.colours;
    let sp = e.speed.max(0.1);
    let fade = e.fade.max(0.15);
    let radius_scale = e.scale.max(0.25);
    let intensity = e.intensity.clamp(0.1, 2.0);
    let density = e.density.clamp(0.2, 2.0);

    match e.kind.as_str() {
        "keypress_glow" => {
            if st.per_key.len() != n {
                st.per_key = vec![0.0; n];
            }
            for &(k, _) in presses {
                if k < n {
                    st.per_key[k] = 1.0;
                }
            }
            let decay = (-dt * 2.2 * sp / fade).exp();
            for (i, k) in layout.keys.iter().enumerate() {
                st.per_key[i] *= decay;
                let v = st.per_key[i].clamp(0.0, 1.0);
                out[i] = scale(palette(pal, k.cx * 0.6 + t * 0.1), v * intensity);
            }
            true
        }
        "shockwave_circle" | "water_ripple" => {
            let max_age = 1.8 * fade / sp;
            st.ripples.retain(|r| t - r.t0 < max_age);
            for &(k, pt) in presses {
                if k < n {
                    let key = &layout.keys[k];
                    st.ripples.push(Ripple {
                        x: key.cx,
                        y: key.cy,
                        t0: pt,
                        hue: (pt * 0.31) % 1.0,
                    });
                }
            }
            let is_water = e.kind == "water_ripple";
            for (i, k) in layout.keys.iter().enumerate() {
                let mut acc = [0.0f32; 3];
                for r in &st.ripples {
                    let age = (t - r.t0).max(0.0);
                    let dx = k.cx - r.x;
                    let dy = (k.cy - r.y) * 0.45;
                    let dist = (dx * dx + dy * dy).sqrt();
                    let wave_r = age * 0.9 * sp * radius_scale;
                    let ring = (-(dist - wave_r).powi(2) / 0.012).exp();
                    let env = (1.0 - age / max_age).max(0.0);
                    let ripple2 = if is_water {
                        (0.6 + 0.4 * ((dist - wave_r) * 28.0).cos()).max(0.0f32)
                    } else {
                        1.0
                    };
                    let col = if is_water && pal.is_empty() {
                        hsv(0.54 + r.hue * 0.12, 0.78, 1.0)
                    } else {
                        palette(pal, r.hue + dist * 0.5)
                    };
                    let c = scale(col, ring * env * ripple2 * intensity);
                    acc[0] += c[0];
                    acc[1] += c[1];
                    acc[2] += c[2];
                }
                out[i] = [acc[0].min(255.0), acc[1].min(255.0), acc[2].min(255.0)];
            }
            true
        }
        "shockwave_h" | "shockwave_v" => {
            let max_age = 1.4 * fade / sp;
            st.ripples.retain(|r| t - r.t0 < max_age);
            for &(k, pt) in presses {
                if k < n {
                    let key = &layout.keys[k];
                    st.ripples.push(Ripple {
                        x: key.cx,
                        y: key.cy,
                        t0: pt,
                        hue: (pt * 0.27) % 1.0,
                    });
                }
            }
            let horiz = e.kind == "shockwave_h";
            for (i, k) in layout.keys.iter().enumerate() {
                let mut acc = [0.0f32; 3];
                for r in &st.ripples {
                    let age = (t - r.t0).max(0.0);
                    let d = if horiz {
                        (k.cx - r.x).abs()
                    } else {
                        (k.cy - r.y).abs()
                    };
                    let front = age * 1.15 * sp * radius_scale;
                    let band = (-(d - front).powi(2) / 0.008).exp();
                    let env = (1.0 - age / max_age).max(0.0);
                    let col = palette(pal, r.hue + d * 0.4);
                    let c = scale(col, band * env * intensity);
                    acc[0] += c[0];
                    acc[1] += c[1];
                    acc[2] += c[2];
                }
                out[i] = [acc[0].min(255.0), acc[1].min(255.0), acc[2].min(255.0)];
            }
            true
        }
        "reactive_fire" => {
            if st.per_key.len() != n {
                st.per_key = vec![0.0; n];
            }
            for &(k, _) in presses {
                if k < n {
                    let cx = layout.keys[k].cx;
                    for (j, kj) in layout.keys.iter().enumerate() {
                        let dx = (kj.cx - cx).abs();
                        if dx < 0.14 * radius_scale {
                            st.per_key[j] =
                                (st.per_key[j] + (1.0 - dx / (0.14 * radius_scale))).min(1.0);
                        }
                    }
                }
            }
            let decay = (-dt * 1.6 * sp / fade).exp();
            for (i, _k) in layout.keys.iter().enumerate() {
                st.per_key[i] *= decay;
                let nval = h3(i as i32, (t * 8.0) as i32, e.seed as i32);
                let h = (st.per_key[i] * (0.75 + 0.35 * nval)).clamp(0.0, 1.0);
                let col = if pal.is_empty() {
                    lerp([200.0, 20.0, 0.0], [255.0, 210.0, 60.0], h)
                } else {
                    palette(pal, h)
                };
                out[i] = scale(col, h * intensity);
            }
            true
        }
        "reactive_lightning" => {
            let max_age = 0.55 * fade / sp;
            st.ripples.retain(|r| t - r.t0 < max_age);
            for &(k, pt) in presses {
                if k < n {
                    let key = &layout.keys[k];
                    st.ripples.push(Ripple {
                        x: key.cx,
                        y: key.cy,
                        t0: pt,
                        hue: (pt * 0.53) % 1.0,
                    });
                }
            }
            for (i, k) in layout.keys.iter().enumerate() {
                let mut best = 0.0f32;
                for r in &st.ripples {
                    let age = (t - r.t0).max(0.0);
                    let env = (1.0 - age / max_age).max(0.0);
                    let arc = ((k.cy - r.y).abs() < 0.14) || ((k.cx - r.x).abs() < 0.07);
                    let jitter = h3(i as i32, (t * 24.0) as i32, (r.t0 * 100.0) as i32);
                    if arc && jitter > 0.32 {
                        best = best.max(env * (0.7 + 0.3 * jitter));
                    }
                }
                let col = if pal.is_empty() {
                    [190.0, 235.0, 255.0]
                } else {
                    palette(pal, k.cx)
                };
                out[i] = scale(col, best * intensity);
            }
            true
        }
        "reactive_particles" | "keypress_explosion" => {
            let max_age = 1.1 * fade / sp;
            st.ripples.retain(|r| t - r.t0 < max_age);
            for &(k, pt) in presses {
                if k < n {
                    let key = &layout.keys[k];
                    st.ripples.push(Ripple {
                        x: key.cx,
                        y: key.cy,
                        t0: pt,
                        hue: (pt * 0.41) % 1.0,
                    });
                }
            }
            let is_exp = e.kind == "keypress_explosion";
            for (i, k) in layout.keys.iter().enumerate() {
                let mut acc = [0.0f32; 3];
                for r in &st.ripples {
                    let age = (t - r.t0).max(0.0);
                    let dx = k.cx - r.x;
                    let dy = (k.cy - r.y) * 0.5;
                    let dist = (dx * dx + dy * dy).sqrt();
                    let speed = if is_exp { 1.35 } else { 0.75 };
                    let target_d = age * speed * sp;
                    let spark = h3(i as i32, (r.t0 * 60.0) as i32, e.seed as i32);
                    let hit = (-(dist - target_d).powi(2) / 0.015).exp();
                    let mask = if is_exp || spark > (0.65 - 0.25 * density).max(0.1) {
                        1.0
                    } else {
                        0.0
                    };
                    let env = (1.0 - age / max_age).max(0.0);
                    let c = scale(
                        palette(pal, r.hue + spark * 0.3),
                        hit * env * mask * intensity,
                    );
                    acc[0] += c[0];
                    acc[1] += c[1];
                    acc[2] += c[2];
                }
                out[i] = [acc[0].min(255.0), acc[1].min(255.0), acc[2].min(255.0)];
            }
            true
        }
        "rainbow_typing" => {
            if st.per_key.len() != n {
                st.per_key = vec![0.0; n];
            }
            if st.aux.len() != n {
                st.aux = vec![0.0; n];
            }
            for &(k, pt) in presses {
                if k < n {
                    st.per_key[k] = 1.0;
                    st.aux[k] = (pt * 0.37 + k as f32 * 0.07) % 1.0;
                }
            }
            let decay = (-dt * 1.4 * sp / fade).exp();
            for i in 0..n {
                st.per_key[i] *= decay;
                out[i] = scale(hsv(st.aux[i], 0.92, 1.0), st.per_key[i] * intensity);
            }
            true
        }
        "neighbour_glow" => {
            if st.per_key.len() != n {
                st.per_key = vec![0.0; n];
            }
            for &(k, _) in presses {
                if k < n {
                    let kr = &layout.keys[k];
                    for (j, kj) in layout.keys.iter().enumerate() {
                        let d = ((kj.cx - kr.cx).powi(2) + ((kj.cy - kr.cy) * 0.45).powi(2)).sqrt();
                        if d < 0.16 * radius_scale {
                            let w = 1.0 - d / (0.16 * radius_scale);
                            st.per_key[j] = st.per_key[j].max(w);
                        }
                    }
                }
            }
            let decay = (-dt * 2.0 * sp / fade).exp();
            for (i, k) in layout.keys.iter().enumerate() {
                st.per_key[i] *= decay;
                out[i] = scale(
                    palette(pal, k.cx * 0.5 + k.cy * 0.3),
                    st.per_key[i] * intensity,
                );
            }
            true
        }
        "reactive_heat" => {
            if st.per_key.len() != n {
                st.per_key = vec![0.0; n];
            }
            for &(k, _) in presses {
                if k < n {
                    st.per_key[k] = (st.per_key[k] + 0.55).min(1.0);
                }
            }
            // Diffuse heat to neighbours
            let prev = st.per_key.clone();
            let cool = (-dt * 0.85 * sp / fade).exp();
            for i in 0..n {
                let mut sum = prev[i] * 0.7;
                let mut wsum = 0.7;
                let ki = &layout.keys[i];
                for j in 0..n {
                    if i == j {
                        continue;
                    }
                    let d2 = (ki.cx - layout.keys[j].cx).powi(2)
                        + ((ki.cy - layout.keys[j].cy) * 0.5).powi(2);
                    if d2 < 0.025 {
                        sum += prev[j] * 0.15;
                        wsum += 0.15;
                    }
                }
                st.per_key[i] = (sum / wsum) * cool;
                let h = st.per_key[i].clamp(0.0, 1.0);
                let col = if pal.is_empty() {
                    lerp([20.0, 40.0, 160.0], [255.0, 80.0, 20.0], h)
                } else {
                    palette(pal, h)
                };
                out[i] = scale(col, h * intensity);
            }
            true
        }
        "typing_comet" | "energy_burst" => {
            let max_age = 1.0 * fade / sp;
            st.ripples.retain(|r| t - r.t0 < max_age);
            for &(k, pt) in presses {
                if k < n {
                    let key = &layout.keys[k];
                    st.ripples.push(Ripple {
                        x: key.cx,
                        y: key.cy,
                        t0: pt,
                        hue: (pt * 0.29) % 1.0,
                    });
                }
            }
            let is_comet = e.kind == "typing_comet";
            for (i, k) in layout.keys.iter().enumerate() {
                let mut acc = [0.0f32; 3];
                for r in &st.ripples {
                    let age = (t - r.t0).max(0.0);
                    let env = (1.0 - age / max_age).max(0.0);
                    let v = if is_comet {
                        let head_x = (r.x + age * 1.1 * sp).rem_euclid(1.0);
                        let dx = (k.cx - head_x).rem_euclid(1.0);
                        let dy = (k.cy - r.y).abs();
                        if dy < 0.16 && dx > 0.72 {
                            ((dx - 0.72) / 0.28).powi(2) * env
                        } else {
                            0.0
                        }
                    } else {
                        let d = ((k.cx - r.x).powi(2) + ((k.cy - r.y) * 0.5).powi(2)).sqrt();
                        let core = (-d * d / (0.01 + age * 0.09 * sp)).exp();
                        core * env
                    };
                    let c = scale(palette(pal, r.hue + age * 0.3), v * intensity);
                    acc[0] += c[0];
                    acc[1] += c[1];
                    acc[2] += c[2];
                }
                out[i] = [acc[0].min(255.0), acc[1].min(255.0), acc[2].min(255.0)];
            }
            true
        }
        _ => false,
    }
}
