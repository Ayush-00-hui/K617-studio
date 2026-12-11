//! Physical key layouts (key rectangles + LED indices) used by the software effect engine.

use serde::Deserialize;

#[derive(Deserialize)]
struct RawKey {
    name: String,
    ansi: String,
    leds: Vec<usize>,
    rects: Vec<[f32; 4]>,
}

#[derive(Deserialize)]
struct RawLayout {
    id: String,
    keys: Vec<RawKey>,
}

#[derive(Deserialize)]
struct RawFile {
    layouts: Vec<RawLayout>,
}

#[derive(Clone, Debug)]
pub struct Key {
    pub name: String,
    pub ansi: String,
    pub leds: Vec<usize>,
    /// normalised 0..1 rectangles (x0, y0, x1, y1)
    pub rects: Vec<[f32; 4]>,
    pub cx: f32,
    pub cy: f32,
    pub seed: f32,
}

#[derive(Clone, Debug)]
pub struct Layout {
    pub id: String,
    pub keys: Vec<Key>,
    /// height / width of the key area, for round effects
    pub aspect: f32,
}

fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9e37_79b9) ^ 0x85eb_ca6b;
    x ^= x >> 13;
    x = x.wrapping_mul(0xc2b2_ae35);
    x ^= x >> 16;
    x as f32 / u32::MAX as f32
}

pub fn load(json: &str, id: &str) -> Option<Layout> {
    let f: RawFile = serde_json::from_str(json).ok()?;
    let raw = f.layouts.into_iter().find(|l| l.id == id)?;
    let all: Vec<[f32; 4]> = raw.keys.iter().flat_map(|k| k.rects.clone()).collect();
    let x0 = all.iter().map(|r| r[0]).fold(f32::MAX, f32::min);
    let y0 = all.iter().map(|r| r[1]).fold(f32::MAX, f32::min);
    let x1 = all.iter().map(|r| r[2]).fold(f32::MIN, f32::max);
    let y1 = all.iter().map(|r| r[3]).fold(f32::MIN, f32::max);
    let (w, h) = (x1 - x0, y1 - y0);
    let keys = raw
        .keys
        .into_iter()
        .enumerate()
        .map(|(i, k)| {
            let rects: Vec<[f32; 4]> = k
                .rects
                .iter()
                .map(|r| {
                    [
                        (r[0] - x0) / w,
                        (r[1] - y0) / h,
                        (r[2] - x0) / w,
                        (r[3] - y0) / h,
                    ]
                })
                .collect();
            let rx0 = rects.iter().map(|r| r[0]).fold(f32::MAX, f32::min);
            let rx1 = rects.iter().map(|r| r[2]).fold(f32::MIN, f32::max);
            let ry0 = rects.iter().map(|r| r[1]).fold(f32::MAX, f32::min);
            let ry1 = rects.iter().map(|r| r[3]).fold(f32::MIN, f32::max);
            Key {
                name: k.name,
                ansi: k.ansi,
                leds: k.leds,
                rects,
                cx: (rx0 + rx1) / 2.0,
                cy: (ry0 + ry1) / 2.0,
                seed: hash(i as u32 * 7919 + 17),
            }
        })
        .collect();
    Some(Layout {
        id: raw.id,
        keys,
        aspect: h / w,
    })
}

/// Windows set-1 scan code (with the extended flag in bit 8) for a vendor ANSI key name, plus
/// the alternates the Fn layer sends from the same physical key.
pub fn scancodes(ansi: &str) -> &'static [u16] {
    const E: u16 = 0x100;
    match ansi {
        "Esc" => &[0x01],
        "1" => &[0x02, 0x3B],
        "2" => &[0x03, 0x3C],
        "3" => &[0x04, 0x3D],
        "4" => &[0x05, 0x3E],
        "5" => &[0x06, 0x3F],
        "6" => &[0x07, 0x40],
        "7" => &[0x08, 0x41],
        "8" => &[0x09, 0x42],
        "9" => &[0x0A, 0x43],
        "0" => &[0x0B, 0x44],
        "-" => &[0x0C, 0x57],
        "=" => &[0x0D, 0x58],
        "Backspace" => &[0x0E],
        "Tab" => &[0x0F],
        "Q" => &[0x10],
        "W" => &[0x11, E | 0x48],
        "E" => &[0x12],
        "R" => &[0x13],
        "T" => &[0x14],
        "Y" => &[0x15],
        "U" => &[0x16],
        "I" => &[0x17],
        "O" => &[0x18],
        "P" => &[0x19],
        "[" => &[0x1A, E | 0x52],
        "]" => &[0x1B, E | 0x53],
        "Enter" => &[0x1C],
        "LCtrl" => &[0x1D],
        "A" => &[0x1E, E | 0x4B],
        "S" => &[0x1F, E | 0x50],
        "D" => &[0x20, E | 0x4D],
        "F" => &[0x21],
        "G" => &[0x22],
        "H" => &[0x23],
        "J" => &[0x24],
        "K" => &[0x25],
        "L" => &[0x26],
        ";" => &[0x27, E | 0x47],
        "'" => &[0x28, E | 0x4F],
        "`" => &[0x29],
        "LShift" => &[0x2A],
        "ISO#" | "\\" => &[0x2B],
        "Z" => &[0x2C],
        "X" => &[0x2D],
        "C" => &[0x2E],
        "V" => &[0x2F],
        "B" => &[0x30],
        "N" => &[0x31],
        "M" => &[0x32],
        "," => &[0x33],
        "." => &[0x34, E | 0x49],
        "/" => &[0x35, E | 0x51],
        "RShift" => &[0x36],
        "LAlt" => &[0x38],
        "Space" => &[0x39],
        "CapsLock" => &[0x3A],
        "ISO\\" => &[0x56],
        "RCtrl" => &[E | 0x1D],
        "RAlt" => &[E | 0x38],
        "LWin" => &[E | 0x5B],
        "App" => &[E | 0x5D],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn ansi_width(id: &str) -> f32 {
        match id {
            "Backspace" => 2.0,
            "Tab" | "\\" => 1.5,
            "CapsLock" => 1.75,
            "Enter" | "LShift" => 2.25,
            "RShift" => 2.75,
            "Space" => 6.25,
            "LCtrl" | "LWin" | "LAlt" | "RAlt" | "Fn" | "App" | "RCtrl" => 1.25,
            _ => 1.0,
        }
    }

    #[test]
    fn official_k617_ansi_layout_is_valid() {
        let json = include_str!("../layouts/k617.json");
        let lay = load(json, "ansi").expect("ansi layout must load");

        assert_eq!(lay.keys.len(), 61, "K617 US-ANSI must have exactly 61 keys");

        let mut ids = HashSet::new();
        let mut leds = HashSet::new();
        let mut row_counts = [0usize; 5];
        let mut row_widths = [0.0f32; 5];

        for k in &lay.keys {
            assert!(!k.name.is_empty(), "key name must not be empty");
            assert!(!k.ansi.is_empty(), "ansi id must not be empty");
            assert!(ids.insert(k.ansi.clone()), "duplicate key id {}", k.ansi);
            assert_eq!(k.leds.len(), 1, "key {} must map to 1 LED", k.ansi);
            assert!(leds.insert(k.leds[0]), "duplicate LED index {}", k.leds[0]);
            assert!(!k.rects.is_empty(), "key {} must have rects", k.ansi);

            let row = ((k.cy * 5.0).floor() as usize).min(4);
            row_counts[row] += 1;
            row_widths[row] += ansi_width(&k.ansi);
        }

        assert_eq!(
            row_counts,
            [14, 14, 13, 12, 8],
            "row counts must be 14,14,13,12,8"
        );
        for (r, w) in row_widths.iter().enumerate() {
            assert!((w - 15.0).abs() < 0.001, "row {} width {} != 15.0u", r, w);
        }

        // Check no overlapping normalized keycap footprints
        for i in 0..lay.keys.len() {
            let a = lay.keys[i].rects[0];
            for j in (i + 1)..lay.keys.len() {
                let b = lay.keys[j].rects[0];
                let overlap_x = (a[2].min(b[2]) - a[0].max(b[0])).max(0.0);
                let overlap_y = (a[3].min(b[3]) - a[1].max(b[1])).max(0.0);
                assert!(
                    overlap_x * overlap_y <= 0.0001,
                    "keys {} and {} overlap",
                    lay.keys[i].ansi,
                    lay.keys[j].ansi
                );
            }
        }
    }
}
