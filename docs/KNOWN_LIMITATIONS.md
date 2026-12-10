# Prizma Studio — Known Limitations

1. **Physical Hardware Verification Pending on `f12ba5b`:** New Phase 8–12 effects, multi-monitor Screen Sync, and Diagnostics RGB tests passed automated Rust/frontend checks, but physical LED output on the K617 Fizz for this build awaits user confirmation.
2. **Partial Phase 9–11 UI Controls:**
   - Backend `Layer.speed` and `AutomationConfig` (app-profile rules, day/night brightness, idle timeout) are implemented in Rust, while dedicated UI rule-editor/Pomodoro/block-builder panels were deferred to keep the 5.1 UI frozen and minimal.
   - `Per-Key` and `LayerPanel` continue to support full multi-layer editing, masks, opacity, and 5 blend modes.
3. **Protected / Exclusive-Fullscreen Content in Screen Sync:** GDI `StretchBlt` capture cannot read DRM-protected video (HDCP) or exclusive-fullscreen DirectX surfaces that block desktop composition.
4. **GPU Telemetry Availability:** `gpu_pct` and `gpu_temp_c` rely on `nvidia-smi`; systems without NVIDIA drivers display `Unavailable` rather than estimating values.
5. **Unsigned Binaries:** Local release artifacts (`prizma.exe`, `.exe` NSIS, `.msi`) are unsigned.
6. **Installer Sandbox Test:** NSIS/MSI installers were generated and Defender-scanned cleanly, but interactive install/uninstall execution in a separate VM/sandbox was not run.
