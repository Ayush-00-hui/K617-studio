//! Procedural 61-key animation library (Phase 4):
//! Space & Cosmic, Natural, Fire & Energy, Cyberpunk, Motion, and Particle & Abstract effects.
//! Uses physical key coordinates (`k.cx`, `k.cy`, `layout.aspect`) with zero per-frame heap allocations.

use super::effects::{h3, hsv, noise, palette, scale, Rgb, State, SwEffect};
use crate::layout::Layout;
use std::f32::consts::TAU;

pub const LIBRARY_KINDS: &[&str] = &[
    // Space & Cosmic (8)
    "galaxy",
    "nebula",
    "black_hole",
    "meteor_shower",
    "shooting_stars",
    "comet_trails",
    "supernova",
    "cosmic_dust",
    // Natural (8)
    "aurora",
    "ocean_waves",
    "water_ripples",
    "rainfall",
    "snowfall",
    "sunset",
    "forest_glow",
    "thunderstorm",
    // Fire & Energy (8)
    "fire",
    "lava_flow",
    "heat_diffusion",
    "plasma",
    "electric_arc",
    "lightning_storm",
    "energy_pulse",
    "fusion_reactor",
    // Cyberpunk (8)
    "matrix",
    "digital_rain",
    "neon_grid",
    "cyberpunk_flow",
    "digital_glitch",
    "circuit_flow",
    "data_stream",
    "holographic_wave",
    // Motion (8)
    "wave",
    "spiral",
    "vortex",
    "radar_sweep",
    "scanner",
    "rgb_snake",
    "colour_chase",
    "dna_helix",
    // Particle & Abstract (10)
    "particle_explosion",
    "confetti",
    "pixel_rain",
    "colour_diffusion",
    "gradient_flow",
    "liquid_rgb",
    "heartbeat",
    "kaleidoscope",
    "breathe",
    "stars",
];

#[inline]
fn dir_sign(dir: &str) -> f32 {
    if dir == "left" || dir == "up" || dir == "in" {
        -1.0
    } else {
        1.0
    }
}

/// Renders any Phase 4 library effect into `out` (already sized to `layout.keys.len()`).
/// Returns `true` if `e.kind` was handled, `false` otherwise.
pub fn render(
    e: &SwEffect,
    layout: &Layout,
    t_in: f32,
    dt: f32,
    st: &mut State,
    out: &mut [Rgb],
) -> bool {
    let sp = e.speed.clamp(0.1, 4.0);
    let t = if e.loop_secs > 0.1 {
        t_in % e.loop_secs
    } else {
        t_in
    };
    let tt = t * sp + (e.seed as f32) * 1.37;
    let sc = e.scale.clamp(0.25, 4.0);
    let inten = e.intensity.clamp(0.1, 2.5);
    let dens = e.density.clamp(0.2, 3.0);
    let trail = e.trail.clamp(0.2, 3.0);
    let freq = e.frequency.clamp(0.2, 4.0);
    let rand_amt = e.randomness.clamp(0.0, 1.0);
    let flash_cap = if e.reduced_flashing { 0.55 } else { 1.0 };
    let dsign = dir_sign(&e.direction);

    match e.kind.as_str() {
        // --- SPACE & COSMIC ---
        "galaxy" => {
            let pal = default_pal(
                &e.colours,
                &[[139, 92, 246], [34, 211, 238], [236, 72, 153]],
            );
            for (i, k) in layout.keys.iter().enumerate() {
                let (dx, dy) = (k.cx - 0.5, (k.cy - 0.5) * layout.aspect);
                let a = dy.atan2(dx) / TAU;
                let d = (dx * dx + dy * dy).sqrt();
                let arm = (a * 2.0 * dsign + d * 2.8 / sc - tt * 0.25).fract();
                let glow = (0.12
                    + (1.0 - (arm - 0.5).abs() * 2.0) * 0.65 * inten
                    + (1.0 - d * 2.2).max(0.0) * 0.45)
                    .clamp(0.0, 1.0);
                out[i] = scale(palette(pal, a + d * 0.5), glow);
            }
        }
        "nebula" => {
            let pal = default_pal(&e.colours, &[[88, 28, 135], [219, 39, 119], [6, 182, 212]]);
            for (i, k) in layout.keys.iter().enumerate() {
                let n1 = noise(k.cx * 2.5 / sc + tt * 0.08, k.cy * 1.8 / sc, tt * 0.12);
                let n2 = noise(
                    k.cx * 5.0 / sc - tt * 0.05,
                    k.cy * 3.2 / sc + 4.0,
                    tt * 0.18,
                );
                let v = (n1 * 0.65 + n2 * 0.35) * inten;
                out[i] = scale(palette(pal, n1 * 1.4 + tt * 0.02), v.clamp(0.05, 1.0));
            }
        }
        "black_hole" => {
            let pal = default_pal(
                &e.colours,
                &[[255, 140, 20], [168, 85, 247], [255, 255, 255]],
            );
            for (i, k) in layout.keys.iter().enumerate() {
                let (dx, dy) = (k.cx - 0.5, (k.cy - 0.5) * layout.aspect);
                let d = (dx * dx + dy * dy).sqrt();
                let a = dy.atan2(dx) / TAU;
                let ring = (1.0 - (d - 0.19 * sc).abs() / 0.08).max(0.0);
                let void = if d < 0.11 * sc { 0.0 } else { 1.0 };
                let swirl = 0.5 + 0.5 * ((a * 3.0 + d * 4.0 - tt * 0.6 * dsign) * TAU).sin();
                let v = (ring * (0.5 + 0.5 * swirl) * inten * void).clamp(0.0, 1.0);
                out[i] = scale(palette(pal, a + d), v);
            }
        }
        "meteor_shower" => {
            let pal = default_pal(
                &e.colours,
                &[[255, 255, 255], [56, 189, 248], [168, 85, 247]],
            );
            for (i, k) in layout.keys.iter().enumerate() {
                let mut best = 0.0f32;
                let count = (4.0 * dens).round().max(2.0) as i32;
                for m in 0..count {
                    let cyc = (tt * (0.55 + h3(m, 1, 2) * 0.4) + h3(m, 3, 4) * 5.0).fract();
                    let sx = h3(m, 5, 6) * 0.9 + 0.05;
                    let mx = sx + cyc * 0.5 * dsign;
                    let my = cyc * 1.2 - 0.1;
                    let dx = k.cx - mx;
                    let dy = k.cy - my;
                    let along = -(dx * 0.4 * dsign + dy * 0.9);
                    let perp = (dx * 0.9 - dy * 0.4 * dsign).abs();
                    if perp < 0.07 && along >= 0.0 && along < 0.25 * trail {
                        best = best.max((1.0 - along / (0.25 * trail)) * (1.0 - perp / 0.07));
                    }
                }
                out[i] = scale(palette(pal, k.cx + tt * 0.05), best.clamp(0.02, 1.0));
            }
        }
        "shooting_stars" => {
            let pal = default_pal(&e.colours, &[[255, 255, 255], [125, 211, 252]]);
            for (i, k) in layout.keys.iter().enumerate() {
                let mut v = 0.02f32;
                for s in 0..3 {
                    let cyc = (tt * 0.7 + s as f32 * 0.37).fract();
                    let row = 0.15 + h3(s, (tt * 0.7).floor() as i32, 9) * 0.7;
                    let head = if dsign > 0.0 {
                        cyc * 1.4 - 0.2
                    } else {
                        1.2 - cyc * 1.4
                    };
                    let d = (head - k.cx) * dsign;
                    if (k.cy - row).abs() < 0.12 && d >= 0.0 && d < 0.28 * trail {
                        v = v.max(1.0 - d / (0.28 * trail));
                    }
                }
                out[i] = scale(palette(pal, k.cx), v.clamp(0.0, 1.0));
            }
        }
        "comet_trails" => {
            let pal = default_pal(&e.colours, &[[34, 211, 238], [139, 92, 246]]);
            for (i, k) in layout.keys.iter().enumerate() {
                let mut v = 0.03f32;
                let n = (2.0 * dens).round().max(1.0) as usize;
                for c in 0..n {
                    let ang = tt * 0.9 * dsign + c as f32 * TAU / n as f32;
                    let cx = 0.5 + 0.36 * ang.cos();
                    let cy = 0.5 + 0.34 * ang.sin();
                    let d = ((k.cx - cx).powi(2) + ((k.cy - cy) * layout.aspect).powi(2)).sqrt();
                    v = v.max((1.0 - d / (0.22 * trail)).max(0.0));
                }
                out[i] = scale(palette(pal, k.cx * 0.5 + tt * 0.1), v.clamp(0.0, 1.0));
            }
        }
        "supernova" => {
            let pal = default_pal(
                &e.colours,
                &[[255, 255, 255], [251, 146, 60], [168, 85, 247]],
            );
            let ph = (tt * 0.32).fract();
            for (i, k) in layout.keys.iter().enumerate() {
                let d =
                    ((k.cx - 0.5).powi(2) + ((k.cy - 0.5) * layout.aspect).powi(2)).sqrt() / 0.55;
                let v = if ph < 0.25 {
                    let core = 0.25 - ph;
                    (1.0 - (d - core * 2.0).abs() * 4.0).max(0.0)
                } else {
                    let rad = (ph - 0.25) / 0.75 * 1.1;
                    (1.0 - (d - rad).abs() / 0.15).max(0.0) * (1.0 - (ph - 0.25)) * flash_cap
                };
                out[i] = scale(palette(pal, d + ph), v.clamp(0.02, 1.0));
            }
        }
        "cosmic_dust" => {
            let pal = default_pal(
                &e.colours,
                &[[192, 132, 252], [56, 189, 248], [244, 114, 182]],
            );
            for (i, k) in layout.keys.iter().enumerate() {
                let n = noise(
                    k.cx * 4.0 / sc - tt * 0.12 * dsign,
                    k.cy * 4.0 / sc + tt * 0.05,
                    k.seed * 5.0,
                );
                let twinkle = (n * n * 1.6 * inten).clamp(0.02, 1.0);
                out[i] = scale(palette(pal, k.seed + tt * 0.03), twinkle);
            }
        }

        // --- NATURAL ---
        "ocean_waves" => {
            let pal = default_pal(
                &e.colours,
                &[[14, 116, 144], [6, 182, 212], [224, 242, 254]],
            );
            for (i, k) in layout.keys.iter().enumerate() {
                let w1 = ((k.cx * 4.0 * freq - tt * 0.8 * dsign) * TAU * 0.5).sin();
                let w2 = ((k.cy * 2.5 * freq + tt * 0.5) * TAU * 0.5).cos();
                let crest = ((w1 * 0.6 + w2 * 0.4) * 0.5 + 0.5).clamp(0.0, 1.0);
                out[i] = scale(
                    palette(pal, crest * 0.9),
                    (0.18 + crest * 0.82 * inten).clamp(0.0, 1.0),
                );
            }
        }
        "water_ripples" => {
            let pal = default_pal(
                &e.colours,
                &[[6, 182, 212], [59, 130, 246], [224, 242, 254]],
            );
            for (i, k) in layout.keys.iter().enumerate() {
                let mut h = 0.0f32;
                for d_idx in 0..3 {
                    let cyc = (tt * 0.45 + d_idx as f32 * 0.33).fract();
                    let sx = 0.2 + h3(d_idx, (tt * 0.45).floor() as i32, 2) * 0.6;
                    let sy = 0.2 + h3(d_idx, (tt * 0.45).floor() as i32, 7) * 0.6;
                    let dist = ((k.cx - sx).powi(2) + ((k.cy - sy) * layout.aspect).powi(2)).sqrt();
                    let ring = (1.0 - (dist - cyc * 0.55).abs() / 0.07).max(0.0) * (1.0 - cyc);
                    h = h.max(ring);
                }
                out[i] = scale(palette(pal, h), (0.08 + h * 0.92).clamp(0.0, 1.0));
            }
        }
        "rainfall" => {
            let pal = default_pal(&e.colours, &[[56, 189, 248], [14, 165, 233]]);
            for c in 0..16 {
                st.aux[c] += dt * sp * (0.8 + h3(c as i32, 1, 5) * 0.7 * rand_amt);
                if st.aux[c] > 1.3 {
                    st.aux[c] = -h3(c as i32, (t * 5.0) as i32, 3) * 0.4;
                }
            }
            for (i, k) in layout.keys.iter().enumerate() {
                let col = ((k.cx * 15.99) as usize).min(15);
                let d = st.aux[col] - k.cy;
                let v = if d >= 0.0 && d < 0.35 * trail {
                    1.0 - d / (0.35 * trail)
                } else {
                    0.04
                };
                out[i] = scale(palette(pal, col as f32 / 16.0), v.clamp(0.0, 1.0));
            }
        }
        "snowfall" => {
            let pal = default_pal(
                &e.colours,
                &[[224, 242, 254], [186, 230, 253], [255, 255, 255]],
            );
            for c in 0..16 {
                st.aux[c] += dt * sp * (0.22 + h3(c as i32, 2, 9) * 0.25);
                if st.aux[c] > 1.25 {
                    st.aux[c] = -0.15;
                }
            }
            for (i, k) in layout.keys.iter().enumerate() {
                let col = ((k.cx * 15.99) as usize).min(15);
                let sway = (tt * 0.8 + col as f32).sin() * 0.05;
                let d = (st.aux[col] + sway - k.cy).abs();
                let v = if d < 0.16 { 1.0 - d / 0.16 } else { 0.06 };
                out[i] = scale(palette(pal, k.seed), v.clamp(0.0, 1.0));
            }
        }
        "sunset" => {
            let pal = default_pal(&e.colours, &[[251, 146, 60], [244, 63, 94], [126, 34, 206]]);
            for (i, k) in layout.keys.iter().enumerate() {
                let drift = (tt * 0.08).sin() * 0.12;
                let u = (k.cy * 0.85 + k.cx * 0.15 + drift).clamp(0.0, 1.0);
                out[i] = scale(
                    palette(pal, u),
                    (0.75 + 0.25 * (1.0 - k.cy)).clamp(0.0, 1.0),
                );
            }
        }
        "forest_glow" => {
            let pal = default_pal(&e.colours, &[[22, 163, 74], [132, 204, 22], [250, 204, 21]]);
            for (i, k) in layout.keys.iter().enumerate() {
                let canopy = noise(k.cx * 3.0 / sc, k.cy * 2.0 / sc, tt * 0.15);
                let firefly = ((tt * 0.7 + k.seed * 9.0).sin() * 0.5 + 0.5).powi(6);
                let v = (0.2 + canopy * 0.5 + firefly * 0.6 * dens).clamp(0.0, 1.0);
                out[i] = scale(palette(pal, canopy * 0.7 + firefly * 0.3), v);
            }
        }
        "thunderstorm" => {
            let pal = default_pal(
                &e.colours,
                &[[30, 58, 138], [56, 189, 248], [255, 255, 255]],
            );
            let bolt_t = (tt * 0.55).fract();
            let strike = if bolt_t < 0.08 {
                (1.0 - bolt_t / 0.08) * flash_cap
            } else {
                0.0
            };
            let bolt_x = h3((tt * 0.55).floor() as i32, 7, 1);
            for (i, k) in layout.keys.iter().enumerate() {
                let cloud = noise(k.cx * 3.0 / sc + tt * 0.1, k.cy * 2.0, tt * 0.2) * 0.35;
                let bolt = if (k.cx - bolt_x).abs() < 0.14 {
                    strike
                } else {
                    strike * 0.25
                };
                out[i] = scale(
                    palette(pal, cloud + bolt * 0.8),
                    (cloud + bolt).clamp(0.05, 1.0),
                );
            }
        }

        // --- FIRE & ENERGY ---
        "lava_flow" => {
            let pal = default_pal(
                &e.colours,
                &[[69, 10, 10], [220, 38, 38], [251, 146, 60], [254, 240, 138]],
            );
            for (i, k) in layout.keys.iter().enumerate() {
                let n = noise(
                    k.cx * 2.5 / sc - tt * 0.08 * dsign,
                    k.cy * 2.5 / sc,
                    tt * 0.1,
                );
                let crack = (1.0 - (n - 0.5).abs() * 3.5).max(0.0);
                out[i] = scale(
                    palette(pal, crack),
                    (0.15 + crack * 0.85 * inten).clamp(0.0, 1.0),
                );
            }
        }
        "heat_diffusion" => {
            let n = layout.keys.len();
            if st.per_key.len() != n {
                st.per_key.resize(n, 0.0);
            }
            let src = (tt * 0.35).sin() * 0.5 + 0.5;
            for (i, k) in layout.keys.iter().enumerate() {
                let target = if (k.cx - src).abs() < 0.12 { 1.0 } else { 0.0 };
                let avg = if i > 0 && i + 1 < n {
                    (st.per_key[i - 1] + st.per_key[i + 1]) * 0.5
                } else {
                    st.per_key[i]
                };
                st.per_key[i] = (st.per_key[i] * 0.88 + avg * 0.10 + target * 0.25).clamp(0.0, 1.0);
                let h = st.per_key[i];
                out[i] = if e.colours.is_empty() {
                    hsv(0.66 - h * 0.66, 1.0, 0.1 + h * 0.9)
                } else {
                    scale(palette(&e.colours, h), 0.1 + h * 0.9)
                };
            }
        }
        "electric_arc" => {
            let pal = default_pal(
                &e.colours,
                &[[56, 189, 248], [168, 85, 247], [255, 255, 255]],
            );
            for (i, k) in layout.keys.iter().enumerate() {
                let arc_y = 0.5 + (noise(k.cx * 8.0 * freq, tt * 3.5, 1.0) - 0.5) * 0.7;
                let d = (k.cy - arc_y).abs();
                let v = (1.0 - d / 0.16).max(0.0) * flash_cap;
                out[i] = scale(palette(pal, v), v.clamp(0.03, 1.0));
            }
        }
        "lightning_storm" => {
            let pal = default_pal(
                &e.colours,
                &[[147, 51, 234], [34, 211, 238], [255, 255, 255]],
            );
            for (i, k) in layout.keys.iter().enumerate() {
                let cell = h3((k.cx * 6.0) as i32, (k.cy * 3.0) as i32, (tt * 4.0) as i32);
                let v = if cell > 0.88 { flash_cap } else { 0.06 };
                out[i] = scale(palette(pal, cell), v);
            }
        }
        "energy_pulse" => {
            let pal = default_pal(&e.colours, &[[16, 185, 129], [34, 211, 238]]);
            let cyc = (tt * 0.65).fract();
            for (i, k) in layout.keys.iter().enumerate() {
                let d =
                    ((k.cx - 0.5).powi(2) + ((k.cy - 0.5) * layout.aspect).powi(2)).sqrt() / 0.53;
                let ring = (1.0 - (d - cyc * 1.2).abs() / 0.18).max(0.0);
                out[i] = scale(
                    palette(pal, d + cyc),
                    (0.08 + ring * 0.92 * inten).clamp(0.0, 1.0),
                );
            }
        }
        "fusion_reactor" => {
            let pal = default_pal(
                &e.colours,
                &[[34, 211, 238], [59, 130, 246], [255, 255, 255]],
            );
            for (i, k) in layout.keys.iter().enumerate() {
                let (dx, dy) = (k.cx - 0.5, (k.cy - 0.5) * layout.aspect);
                let d = (dx * dx + dy * dy).sqrt();
                let a = dy.atan2(dx) / TAU;
                let torus = (1.0 - (d - 0.22 * sc).abs() / 0.1).max(0.0);
                let spin = 0.5 + 0.5 * ((a * 4.0 - tt * 1.8 * dsign) * TAU).sin();
                out[i] = scale(
                    palette(pal, a + spin * 0.3),
                    (torus * (0.4 + 0.6 * spin) + (1.0 - d * 4.0).max(0.0)).clamp(0.03, 1.0),
                );
            }
        }

        // --- CYBERPUNK ---
        "digital_rain" => {
            let pal = default_pal(&e.colours, &[[6, 182, 212], [217, 70, 239]]);
            for c in 0..16 {
                st.aux[c] += dt * sp * (0.7 + h3(c as i32, 9, 4) * 1.1);
                if st.aux[c] > 1.5 {
                    st.aux[c] = -h3(c as i32, 3, 8) * 0.6;
                }
            }
            for (i, k) in layout.keys.iter().enumerate() {
                let col = ((k.cx * 15.99) as usize).min(15);
                let d = st.aux[col] - k.cy;
                let v = if d >= 0.0 && d < 0.45 * trail {
                    1.0 - d / (0.45 * trail)
                } else {
                    0.03
                };
                out[i] = scale(palette(pal, col as f32 / 15.0), v.clamp(0.0, 1.0));
            }
        }
        "neon_grid" => {
            let pal = default_pal(&e.colours, &[[217, 70, 239], [34, 211, 238]]);
            for (i, k) in layout.keys.iter().enumerate() {
                let gx = ((k.cx * 6.0 * freq - tt * 0.4 * dsign).fract() - 0.5).abs();
                let gy = ((k.cy * 3.0 * freq + tt * 0.3).fract() - 0.5).abs();
                let line = ((0.14 - gx.min(gy)).max(0.0) / 0.14).clamp(0.0, 1.0);
                out[i] = scale(
                    palette(pal, k.cx * 0.5 + k.cy * 0.5),
                    (0.08 + line * 0.92).clamp(0.0, 1.0),
                );
            }
        }
        "cyberpunk_flow" => {
            let pal = default_pal(
                &e.colours,
                &[[236, 72, 153], [34, 211, 238], [139, 92, 246]],
            );
            for (i, k) in layout.keys.iter().enumerate() {
                let flow = if k.cy < 0.5 {
                    k.cx - tt * 0.45 * dsign
                } else {
                    1.0 - k.cx - tt * 0.45 * dsign
                };
                out[i] = palette(pal, flow / sc);
            }
        }
        "digital_glitch" => {
            let pal = default_pal(&e.colours, &[[34, 211, 238], [244, 63, 94], [168, 85, 247]]);
            let tick = (tt * 6.0).floor() as i32;
            for (i, k) in layout.keys.iter().enumerate() {
                let row = (k.cy * 5.0) as i32;
                let r = h3(row, tick, i as i32 % 5);
                let v = if r > 0.78 {
                    flash_cap
                } else if r > 0.4 {
                    0.35
                } else {
                    0.08
                };
                out[i] = scale(palette(pal, r), v);
            }
        }
        "circuit_flow" => {
            let pal = default_pal(&e.colours, &[[16, 185, 129], [34, 211, 238]]);
            for (i, k) in layout.keys.iter().enumerate() {
                let pulse_x = ((k.cx * 2.0 - tt * 0.6 * dsign + k.cy * 0.2).fract() - 0.5).abs();
                let v = (1.0 - pulse_x * 4.5).max(0.08);
                out[i] = scale(palette(pal, k.cy), v.clamp(0.0, 1.0));
            }
        }
        "data_stream" => {
            let pal = default_pal(
                &e.colours,
                &[[34, 211, 238], [59, 130, 246], [255, 255, 255]],
            );
            for (i, k) in layout.keys.iter().enumerate() {
                let row = (k.cy * 4.9) as i32;
                let r_spd = 0.4 + h3(row, 3, 1) * 0.8;
                let pos = (tt * r_spd * dsign + h3(row, 8, 2)).fract();
                let d = (k.cx - pos).rem_euclid(1.0);
                let v = if d < 0.22 * trail {
                    1.0 - d / (0.22 * trail)
                } else {
                    0.05
                };
                out[i] = scale(palette(pal, row as f32 * 0.2), v.clamp(0.0, 1.0));
            }
        }
        "holographic_wave" => {
            for (i, k) in layout.keys.iter().enumerate() {
                let u = k.cx * 0.7 + k.cy * 0.4 + (tt * 0.35 + k.cx * 3.0).sin() * 0.15;
                out[i] = hsv(u - tt * 0.12 * dsign, 0.72, 1.0);
            }
        }

        // --- MOTION ---
        "vortex" => {
            for (i, k) in layout.keys.iter().enumerate() {
                let (dx, dy) = (k.cx - 0.5, (k.cy - 0.5) * layout.aspect);
                let a = dy.atan2(dx) / TAU;
                let d = (dx * dx + dy * dy).sqrt();
                let u = a * 2.0 * dsign - d * 3.0 / sc + tt * 0.35;
                out[i] = palette(&e.colours, u);
            }
        }
        "radar_sweep" => {
            let pal = default_pal(&e.colours, &[[16, 185, 129], [52, 211, 153]]);
            let beam = (tt * 0.55 * dsign).rem_euclid(1.0);
            for (i, k) in layout.keys.iter().enumerate() {
                let (dx, dy) = (k.cx - 0.5, (k.cy - 0.5) * layout.aspect);
                let a = (dy.atan2(dx) / TAU).rem_euclid(1.0);
                let diff = (beam - a).rem_euclid(1.0);
                let v = if diff < 0.35 * trail {
                    1.0 - diff / (0.35 * trail)
                } else {
                    0.05
                };
                out[i] = scale(palette(pal, diff), v.clamp(0.0, 1.0));
            }
        }
        "scanner" => {
            let pal = default_pal(&e.colours, &[[239, 68, 68], [248, 113, 113]]);
            let pos = 0.5 + 0.48 * (tt * 1.4).sin();
            for (i, k) in layout.keys.iter().enumerate() {
                let v = (1.0 - (k.cx - pos).abs() / (0.14 * trail)).clamp(0.04, 1.0);
                out[i] = scale(palette(pal, k.cx), v);
            }
        }
        "rgb_snake" => {
            let head = (tt * 0.55 * dsign).rem_euclid(1.0);
            for (i, k) in layout.keys.iter().enumerate() {
                let row = (k.cy * 4.99) as usize;
                let rx = if row % 2 == 1 { 1.0 - k.cx } else { k.cx };
                let pos = (row as f32 + rx) / 5.0;
                let dist = (head - pos).rem_euclid(1.0);
                let v = if dist < 0.16 * trail {
                    1.0 - dist / (0.16 * trail)
                } else {
                    0.03
                };
                out[i] = scale(palette(&e.colours, pos + tt * 0.1), v.clamp(0.0, 1.0));
            }
        }
        "colour_chase" => {
            for (i, k) in layout.keys.iter().enumerate() {
                let seg =
                    ((k.cx * 4.0 * freq - tt * 0.9 * dsign).rem_euclid(1.0) * 3.0).floor() / 3.0;
                out[i] = palette(&e.colours, seg + tt * 0.08);
            }
        }
        "dna_helix" => {
            let pal = default_pal(&e.colours, &[[34, 211, 238], [236, 72, 153]]);
            for (i, k) in layout.keys.iter().enumerate() {
                let y1 = 0.5 + 0.38 * ((k.cx * 2.0 * freq - tt * 0.7 * dsign) * TAU).sin();
                let y2 = 0.5 - 0.38 * ((k.cx * 2.0 * freq - tt * 0.7 * dsign) * TAU).sin();
                let d1 = (1.0 - (k.cy - y1).abs() / 0.18).max(0.0);
                let d2 = (1.0 - (k.cy - y2).abs() / 0.18).max(0.0);
                let c1 = scale(palette(pal, 0.0), d1);
                let c2 = scale(palette(pal, 0.5), d2);
                out[i] = [c1[0].max(c2[0]), c1[1].max(c2[1]), c1[2].max(c2[2])];
            }
        }

        // --- PARTICLE & ABSTRACT ---
        "particle_explosion" => {
            let cyc = (tt * 0.55).fract();
            for (i, k) in layout.keys.iter().enumerate() {
                let d = ((k.cx - 0.5).powi(2) + ((k.cy - 0.5) * layout.aspect).powi(2)).sqrt();
                let burst = (1.0 - (d - cyc * 0.65).abs() / 0.12).max(0.0)
                    * (0.4 + k.seed * 0.6)
                    * (1.0 - cyc);
                out[i] = scale(
                    palette(&e.colours, k.seed + cyc * 0.4),
                    burst.clamp(0.02, 1.0),
                );
            }
        }
        "confetti" => {
            for (i, k) in layout.keys.iter().enumerate() {
                let drop = (tt * (0.35 + k.seed * 0.4) + k.seed * 7.0).fract();
                let v = if (drop - k.cy).abs() < 0.15 * dens {
                    1.0
                } else {
                    0.05
                };
                out[i] = scale(hsv(k.seed * 3.7 + (tt * 0.2).floor() * 0.23, 0.95, 1.0), v);
            }
        }
        "pixel_rain" => {
            for (i, k) in layout.keys.iter().enumerate() {
                let gx = (k.cx * 14.0).floor() as i32;
                let gy = (k.cy * 5.0 - tt * 3.0 * sp).floor() as i32;
                let r = h3(gx, gy, 4);
                let v = if r > 1.0 - 0.35 * dens { 1.0 } else { 0.04 };
                out[i] = scale(palette(&e.colours, r), v);
            }
        }
        "colour_diffusion" => {
            for (i, k) in layout.keys.iter().enumerate() {
                let n = noise(k.cx * 2.0 / sc, k.cy * 2.0 / sc, tt * 0.22);
                out[i] = palette(&e.colours, n * 1.8 + tt * 0.06);
            }
        }
        "gradient_flow" => {
            let pal = default_pal(
                &e.colours,
                &[[139, 92, 246], [34, 211, 238], [236, 72, 153]],
            );
            for (i, k) in layout.keys.iter().enumerate() {
                out[i] = palette(pal, (k.cx * 0.7 + k.cy * 0.3) / sc - tt * 0.2 * dsign);
            }
        }
        "liquid_rgb" => {
            for (i, k) in layout.keys.iter().enumerate() {
                let wx = k.cx + noise(k.cx * 3.0, k.cy * 3.0, tt * 0.3) * 0.35;
                let wy = k.cy + noise(k.cx * 3.0 + 5.0, k.cy * 3.0, tt * 0.3) * 0.35;
                out[i] = hsv(wx * 0.6 + wy * 0.4 + tt * 0.08, 0.95, 1.0);
            }
        }
        "heartbeat" => {
            let pal = default_pal(&e.colours, &[[244, 63, 94], [225, 29, 72]]);
            let ph = (tt * 0.85).fract();
            let p1 = (-((ph - 0.15) * 14.0).powi(2)).exp();
            let p2 = (-((ph - 0.34) * 16.0).powi(2)).exp() * 0.7;
            let beat = (0.08 + (p1 + p2).min(1.0) * 0.92).clamp(0.0, 1.0);
            for (i, k) in layout.keys.iter().enumerate() {
                let d = ((k.cx - 0.5).powi(2) + ((k.cy - 0.5) * layout.aspect).powi(2)).sqrt();
                out[i] = scale(palette(pal, d), (beat * (1.1 - d * 0.5)).clamp(0.04, 1.0));
            }
        }
        "kaleidoscope" => {
            for (i, k) in layout.keys.iter().enumerate() {
                let sx = (k.cx - 0.5).abs();
                let sy = (k.cy - 0.5).abs() * layout.aspect;
                let a = sy.atan2(sx) / TAU;
                let d = (sx * sx + sy * sy).sqrt();
                out[i] = palette(&e.colours, a * 4.0 + d * 2.0 / sc - tt * 0.25);
            }
        }
        _ => return false,
    }
    true
}

#[inline]
fn default_pal<'a>(cols: &'a [[u8; 3]], fallback: &'a [[u8; 3]]) -> &'a [[u8; 3]] {
    if cols.is_empty() {
        fallback
    } else {
        cols
    }
}
