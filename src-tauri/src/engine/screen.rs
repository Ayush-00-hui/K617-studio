//! Phase 10.3: Multi-monitor opt-in Screen Sync (GDI, never saved or uploaded).

use super::effects::ScreenGrid;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use windows::core::BOOL;
use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, EnumDisplayMonitors, GetDC,
    GetDIBits, GetMonitorInfoW, ReleaseDC, SelectObject, SetStretchBltMode, StretchBlt, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, COLORONCOLOR, DIB_RGB_COLORS, HDC, HMONITOR, MONITORINFOEXW, SRCCOPY,
};
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

const GW: usize = 16;
const GH: usize = 6;
const SUB: usize = 6;

#[derive(Clone, Debug, Serialize)]
pub struct MonitorInfo {
    pub index: usize,
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub left: i32,
    pub top: i32,
    pub primary: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ScreenConfig {
    pub monitor_index: usize,
    pub region: String, // "full" | "top" | "bottom" | "left" | "right" | "center" | "edges"
    pub black_bar_detection: bool,
    pub saturation: f32,
    pub capture_fps: u32,
    pub ambient_mode: String, // "cinematic" | "gaming"
}

impl Default for ScreenConfig {
    fn default() -> Self {
        Self {
            monitor_index: 0,
            region: "full".into(),
            black_bar_detection: true,
            saturation: 1.6,
            capture_fps: 30,
            ambient_mode: "cinematic".into(),
        }
    }
}

unsafe extern "system" fn enum_cb(
    hmon: HMONITOR,
    _hdc: HDC,
    _rect: *mut RECT,
    data: LPARAM,
) -> BOOL {
    let list = &mut *(data.0 as *mut Vec<MonitorInfo>);
    let mut mi = MONITORINFOEXW::default();
    mi.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(hmon, &mut mi as *mut _ as *mut _).as_bool() {
        let r = mi.monitorInfo.rcMonitor;
        let idx = list.len();
        let raw_name = String::from_utf16_lossy(&mi.szDevice);
        let name = raw_name.trim_end_matches('\0').to_string();
        list.push(MonitorInfo {
            index: idx,
            name: if name.is_empty() {
                format!("Display {}", idx + 1)
            } else {
                name
            },
            width: r.right - r.left,
            height: r.bottom - r.top,
            left: r.left,
            top: r.top,
            primary: (mi.monitorInfo.dwFlags & 1) != 0,
        });
    }
    BOOL(1)
}

pub fn list_monitors() -> Vec<MonitorInfo> {
    let mut list: Vec<MonitorInfo> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(enum_cb),
            LPARAM(&mut list as *mut _ as isize),
        );
    }
    if list.is_empty() {
        let (sw, sh) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
        list.push(MonitorInfo {
            index: 0,
            name: "Primary Display".into(),
            width: sw,
            height: sh,
            left: 0,
            top: 0,
            primary: true,
        });
    }
    list
}

pub fn spawn(grid: Arc<Mutex<ScreenGrid>>, on: Arc<AtomicBool>, cfg: Arc<Mutex<ScreenConfig>>) {
    thread::spawn(move || loop {
        if !on.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(200));
            continue;
        }
        let c = cfg.lock().clone();
        if let Some(px) = unsafe { capture(&c) } {
            *grid.lock() = ScreenGrid { w: GW, h: GH, px };
        }
        let fps = c.capture_fps.clamp(10, 60);
        thread::sleep(Duration::from_millis((1000 / fps) as u64));
    });
}

unsafe fn capture(cfg: &ScreenConfig) -> Option<Vec<[f32; 3]>> {
    let mons = list_monitors();
    let mon = mons.get(cfg.monitor_index).or_else(|| mons.first())?;
    let (mut sx, mut sy, mut sw, mut sh) =
        (mon.left, mon.top, mon.width.max(16), mon.height.max(16));

    match cfg.region.as_str() {
        "top" => sh /= 2,
        "bottom" => {
            sy += sh / 2;
            sh /= 2;
        }
        "left" => sw /= 2,
        "right" => {
            sx += sw / 2;
            sw /= 2;
        }
        "center" => {
            sx += sw / 4;
            sy += sh / 4;
            sw /= 2;
            sh /= 2;
        }
        _ => {}
    }

    let (w, h) = ((GW * SUB) as i32, (GH * SUB) as i32);
    let screen = GetDC(None);
    let mem = CreateCompatibleDC(Some(screen));
    let bmp = CreateCompatibleBitmap(screen, w, h);
    let old = SelectObject(mem, bmp.into());
    SetStretchBltMode(mem, COLORONCOLOR);
    let ok = StretchBlt(mem, 0, 0, w, h, Some(screen), sx, sy, sw, sh, SRCCOPY).as_bool();
    let mut info = BITMAPINFO::default();
    info.bmiHeader = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: w,
        biHeight: -h,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        ..Default::default()
    };
    let mut buf = vec![0u8; (w * h * 4) as usize];
    let lines = GetDIBits(
        mem,
        bmp,
        0,
        h as u32,
        Some(buf.as_mut_ptr() as *mut _),
        &mut info,
        DIB_RGB_COLORS,
    );
    SelectObject(mem, old);
    let _ = DeleteObject(bmp.into());
    let _ = DeleteDC(mem);
    ReleaseDC(None, screen);
    if !ok || lines == 0 {
        return None;
    }

    let sat = cfg.saturation.clamp(0.5, 2.5);
    let mut px = vec![[0f32; 3]; GW * GH];
    for gy in 0..GH {
        for gx in 0..GW {
            let mut acc = [0f32; 3];
            for sy_i in 0..SUB {
                for sx_i in 0..SUB {
                    let o = (((gy * SUB + sy_i) * GW * SUB) + gx * SUB + sx_i) * 4;
                    acc[0] += buf[o + 2] as f32;
                    acc[1] += buf[o + 1] as f32;
                    acc[2] += buf[o] as f32;
                }
            }
            let k = 1.0 / (SUB * SUB) as f32;
            let c = [acc[0] * k, acc[1] * k, acc[2] * k];
            let avg = (c[0] + c[1] + c[2]) / 3.0;
            px[gy * GW + gx] = [
                (avg + (c[0] - avg) * sat).clamp(0.0, 255.0),
                (avg + (c[1] - avg) * sat).clamp(0.0, 255.0),
                (avg + (c[2] - avg) * sat).clamp(0.0, 255.0),
            ];
        }
    }

    // Black-bar detection: if top & bottom rows are near-black, copy inner rows outward
    if cfg.black_bar_detection && GH >= 4 {
        let row_lum = |buf: &[[f32; 3]], r: usize| -> f32 {
            (0..GW)
                .map(|x| {
                    let p = buf[r * GW + x];
                    p[0] + p[1] + p[2]
                })
                .sum::<f32>()
                / (GW as f32 * 3.0)
        };
        let top_dark = row_lum(&px, 0) < 10.0 && row_lum(&px, 1) > 18.0;
        let bot_dark = row_lum(&px, GH - 1) < 10.0 && row_lum(&px, GH - 2) > 18.0;
        if top_dark {
            for x in 0..GW {
                px[x] = px[GW + x];
            }
        }
        if bot_dark {
            for x in 0..GW {
                px[(GH - 1) * GW + x] = px[(GH - 2) * GW + x];
            }
        }
    }

    Some(px)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_monitors_returns_at_least_one() {
        let mons = list_monitors();
        assert!(!mons.is_empty());
        assert!(mons[0].width > 0 && mons[0].height > 0);
    }
}
