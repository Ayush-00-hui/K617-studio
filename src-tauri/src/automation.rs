//! Phase 9: Real Windows System Telemetry, Foreground App Detection & Local Automation.
//! Strictly local-only; never uploads usage, process names, or telemetry.

use serde::{Deserialize, Serialize};
use std::os::windows::process::CommandExt;
use std::process::Command;
use windows::Win32::Foundation::{CloseHandle, FILETIME};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::{
    GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX,
};
use windows::Win32::System::Threading::{
    GetSystemTimes, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, GetLastInputInfo, LASTINPUTINFO, VK_CAPITAL,
};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Debug, Default, Serialize)]
pub struct SystemTelemetry {
    pub cpu_pct: f32,
    pub ram_pct: f32,
    pub battery_pct: Option<u8>,
    pub ac_online: Option<bool>,
    pub gpu_pct: Option<f32>,
    pub gpu_temp_c: Option<f32>,
    pub caps_lock: bool,
    pub idle_secs: u64,
    pub foreground_exe: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AppProfileRule {
    pub exe_name: String,
    pub profile_name: String,
    pub enabled: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AutomationConfig {
    pub app_rules_enabled: bool,
    pub restore_previous: bool,
    pub rules: Vec<AppProfileRule>,
    pub night_mode_enabled: bool,
    pub night_start_hour: u8,
    pub night_end_hour: u8,
    pub night_brightness: f32,
    pub idle_timeout_secs: u64,
}

impl Default for AutomationConfig {
    fn default() -> Self {
        Self {
            app_rules_enabled: false,
            restore_previous: true,
            rules: vec![
                AppProfileRule {
                    exe_name: "Code.exe".into(),
                    profile_name: "Coding Focus".into(),
                    enabled: true,
                },
                AppProfileRule {
                    exe_name: "Spotify.exe".into(),
                    profile_name: "Heavy Bass".into(),
                    enabled: true,
                },
            ],
            night_mode_enabled: false,
            night_start_hour: 22,
            night_end_hour: 7,
            night_brightness: 0.35,
            idle_timeout_secs: 0,
        }
    }
}

#[derive(Default)]
pub struct TelemetrySampler {
    prev_idle: u64,
    prev_kernel: u64,
    prev_user: u64,
    last_gpu: Option<(f32, f32)>,
    gpu_tick: u32,
}

fn ft_to_u64(ft: FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
}

impl TelemetrySampler {
    pub fn sample(&mut self) -> SystemTelemetry {
        let mut out = SystemTelemetry::default();

        // 1. CPU utilization via GetSystemTimes
        unsafe {
            let (mut idle, mut kernel, mut user) = (
                FILETIME::default(),
                FILETIME::default(),
                FILETIME::default(),
            );
            if GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).is_ok() {
                let i = ft_to_u64(idle);
                let k = ft_to_u64(kernel);
                let u = ft_to_u64(user);
                if self.prev_kernel > 0 {
                    let di = i.saturating_sub(self.prev_idle);
                    let dk = k.saturating_sub(self.prev_kernel);
                    let du = u.saturating_sub(self.prev_user);
                    let sys = dk + du;
                    if sys > 0 {
                        out.cpu_pct = ((sys.saturating_sub(di)) as f32 / sys as f32 * 100.0)
                            .clamp(0.0, 100.0);
                    }
                }
                self.prev_idle = i;
                self.prev_kernel = k;
                self.prev_user = u;
            }

            // 2. RAM utilization via GlobalMemoryStatusEx
            let mut mem = MEMORYSTATUSEX {
                dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
                ..Default::default()
            };
            if GlobalMemoryStatusEx(&mut mem).is_ok() {
                out.ram_pct = mem.dwMemoryLoad as f32;
            }

            // 3. Battery & AC status via GetSystemPowerStatus
            let mut pwr = SYSTEM_POWER_STATUS::default();
            if GetSystemPowerStatus(&mut pwr).is_ok() {
                if pwr.BatteryLifePercent <= 100 {
                    out.battery_pct = Some(pwr.BatteryLifePercent);
                }
                if pwr.ACLineStatus == 0 || pwr.ACLineStatus == 1 {
                    out.ac_online = Some(pwr.ACLineStatus == 1);
                }
            }

            // 4. Caps Lock & Idle time
            out.caps_lock = (GetKeyState(VK_CAPITAL.0 as i32) & 1) != 0;
            let mut lii = LASTINPUTINFO {
                cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
                dwTime: 0,
            };
            if GetLastInputInfo(&mut lii).as_bool() {
                let now_ms = GetTickCount64();
                let last_ms = lii.dwTime as u64;
                if now_ms >= last_ms {
                    out.idle_secs = (now_ms - last_ms) / 1000;
                }
            }
        }

        // 5. Foreground process basename (opt-in app profile switching)
        out.foreground_exe = foreground_process_name();

        // 6. Optional NVIDIA GPU telemetry via nvidia-smi (sampled every 3rd call, hidden window)
        self.gpu_tick = self.gpu_tick.wrapping_add(1);
        if self.gpu_tick % 3 == 1 {
            self.last_gpu = query_nvidia_smi();
        }
        if let Some((util, temp)) = self.last_gpu {
            out.gpu_pct = Some(util);
            out.gpu_temp_c = Some(temp);
        }

        out
    }
}

fn foreground_process_name() -> Option<String> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return None;
        }
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return None;
        };
        let mut buf = [0u16; 260];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_FORMAT(0),
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(handle);
        if !ok || len == 0 {
            return None;
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        std::path::Path::new(&full)
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
    }
}

fn query_nvidia_smi() -> Option<(f32, f32)> {
    let out = Command::new("nvidia-smi")
        .args([
            "--query-gpu=utilization.gpu,temperature.gpu",
            "--format=csv,noheader,nounits",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout);
    let line = s.lines().next()?;
    let mut parts = line.split(',').map(|p| p.trim().parse::<f32>().ok());
    let util = parts.next()??;
    let temp = parts.next()??;
    Some((util, temp))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn telemetry_sampler_returns_finite_values() {
        let mut s = TelemetrySampler::default();
        let t = s.sample();
        assert!(t.cpu_pct.is_finite() && (0.0..=100.0).contains(&t.cpu_pct));
        assert!(t.ram_pct.is_finite() && (0.0..=100.0).contains(&t.ram_pct));
    }
}
