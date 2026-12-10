# Prizma Studio — Security & Privacy Report

## 1. Dependency Audit Results
- **Rust (`cargo audit --file src-tauri\Cargo.lock`, 491 crates):** **`0` vulnerabilities** (`10` allowed transitive warnings: `chrono`, `proc-macro-error`, `zbus_names`, `zvariant`, `zvariant_derive`, `glib`, `pin-project-lite`, `serde`, `serde_core`, `serde_derive` — none directly exposed in Windows HID/audio/rendering paths).
- **npm (`npm audit`, 74 packages):** **`3` advisories** (`2` low, `1` high) in `@sveltejs/kit <=3.1.0` and `cookie <0.7.0`.
  - **Exposure Assessment:** Both `@sveltejs/kit` and `cookie` are **build-time `devDependencies` only** used by `@sveltejs/adapter-static` to emit static assets into `build/`. Neither the SvelteKit server runtime nor `cookie` is shipped or executed inside `prizma.exe`. Upgrading to `@sveltejs/kit@3.5.2` is a breaking major change and was intentionally avoided.

## 2. Malware Scan & Checksums
- **Microsoft Defender (`MpCmdRun.exe -Scan -ScanType 3`):**
  - `prizma.exe`: **0 threats found** (SHA-256: `6FE989EC482A016D1989AB9BA46F246290637AA242B19B79961C8415A7521066`)
  - `Prizma_1.0.2_x64-setup.exe`: **0 threats found** (SHA-256: `2458A77455486BF588FA672A771FD836EC9328A6A2019101F19B3C2CF3E8825A`)
  - `Prizma_1.0.2_x64_en-US.msi`: SHA-256: `11A6BE8F9FAB5FA0990585028DA0FA74623522402467FDAC4331F4943A594AF3`
- **Code Signing:** Locally compiled binaries and installers are **unsigned** (`authenticode` not applied).

## 3. Privacy & Hardware Safety Controls
- **Standard User Privileges:** Runs without Administrator elevation.
- **No Firmware Flashing:** Uses volatile Effect 21 per-key streaming only; hardware lighting is restored on Stop, Emergency Stop, or Exit.
- **Opt-In Capture & Local Processing:**
  - Keyboard hook (`input.rs`) observes transient scan codes only when a reactive effect is active—never records text, passwords, or keystroke logs.
  - Screen Sync (`screen.rs`) captures only while explicitly enabled and never saves or uploads frames.
  - System telemetry (`automation.rs`) and audio DSP (`audio.rs`) process strictly locally with zero network telemetry or external CDN requests (`tauri.conf.json` CSP enforced).
  - Windows autostart (`--hidden` tray) remains disabled by default.
