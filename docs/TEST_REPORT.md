# Prizma Studio — Automated & Guided Hardware Test Report

## 1. Automated Software Verification (Executed & Passing)
- **Frontend Typecheck (`npm run check`):** `0` errors, `0` warnings (`svelte-check`).
- **Frontend Production Build (`npm run build`):** Succeeded (`vite build` + `@sveltejs/adapter-static`).
- **Rust Unit Tests (`cargo test --manifest-path src-tauri\Cargo.toml`):** **`27 passed; 0 failed`**:
  - `colour::tests`: 3 passed (sRGB/LED gamma & black/white)
  - `k617::effects::tests`: 4 passed (offsets, profiles, palette)
  - `engine::effects::tests`: 3 passed (all 50+ library effects, 17 typing-reactive effects, 30 music effects, 5 system effects, 61-key brightness cap)
  - `engine::layers::tests`: 3 passed (hidden layers, masks, 5 blend modes)
  - `engine::audio::tests`: 4 passed (FFT sine, 7 bands, spectral flux BPM, silence/noise gate)
  - `engine::timeline::tests`: 2 passed (easing curves, multi-track interpolation)
  - `engine::screen::tests`: 1 passed (`list_monitors_returns_at_least_one`)
  - `automation::tests`: 1 passed (`telemetry_sampler_returns_finite_values`)
  - Persistence (`scenes`, `perkey_presets`, `creator_projects`, `resume`): 6 passed.
- **Playwright Browser QA (`1280×720`, `1440×900`, `1920×1080`, SwiftShader WebGL, simulated preview):** `0` console errors, `0` page errors across Overview (Black/White), Music Studio, Per-Key Studio, Library, Creator, and Settings (Light).

## 2. Guided Physical Hardware Verification Checklist (User Confirmation Required)
*Note: Automated tests do not send USB HID commands to physical hardware. Run the following in the open `prizma.exe` window at **20%–35% brightness**:*
1. **61-Key Mapping:** Open **Per-Key** → click **Sequential Key Test** → click **Stream** and verify every physical key lights `1:1` with the 3D preview.
2. **RGB Channel Check:** Open **Settings → Diagnostics** → test **Red (25%)**, **Green (25%)**, and **Blue (25%)**.
3. **Typing-Reactive:** In **Profiles**, select a reactive effect (`Ripple` or `Reactive Fire`) → click **Stream** → type normally and confirm typing is unaffected.
4. **Music Sync:** Open **Music**, play audio, click **Start Music Sync**, and verify spectrum/waveform/BPM & physical LEDs.
5. **Screen Sync:** Open **Screen**, select monitor + region, click **Enable Screen Sync**, and verify ambient response.
6. **USB Reconnect & Emergency Stop:** Unplug and replug K617 Fizz to verify automatic recovery; click **Emergency Stop & Restore** (or tray **Stop & Restore Lighting**) to confirm immediate restoration of firmware lighting.
