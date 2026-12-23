# K617 Studio

**Advanced RGB Control** for the Redragon K617 Fizz 60% mechanical keyboard.

K617 Studio is an open-source Windows desktop RGB customization studio built with Rust, Tauri, Svelte 5, TypeScript, and Three.js. It uses volatile per-key USB HID streaming (Effect 21) and restores hardware lighting automatically when stopped or closed—without flashing firmware or writing permanent keyboard memory.

> **Disclaimer:** K617 Studio is an independent, unofficial RGB control application for compatible Redragon K617 Fizz keyboards. It is not affiliated with, endorsed by, or sponsored by Redragon.

---

## Screenshots

| Overview (Matte Black) | Overview (Matte White) |
| :---: | :---: |
| ![Overview Black](docs/screenshots/overview-black.png) | ![Overview White](docs/screenshots/overview-white.png) |

| Music Studio | Per-Key Studio |
| :---: | :---: |
| ![Music Studio](docs/screenshots/music-studio.png) | ![Per-Key Studio](docs/screenshots/perkey-studio.png) |

*(Screenshots captured from the production frontend build using the local Blender-generated K617 GLB model.)*

---

## Verified Hardware Compatibility

| Device | USB VID / PID | Layout | Protocol | Verification Status |
| :--- | :--- | :--- | :--- | :--- |
| **Redragon K617 Fizz** | `258A` / `0049` | 61-key US ANSI (`ansi`) | Volatile Effect 21 per-key HID | USB enumeration & v1.x/Studio builds verified; latest `K617.exe` build pending user physical confirmation |
| Redragon K617 (TR ISO) | `258A` / `0049` | 62-key Turkish Q (`tr_iso`) | Volatile Effect 21 per-key HID | Layout definition inherited from upstream Prizma |

---

## Features

- **Interactive 3D Keyboard:** Blender-generated K617 Fizz 60% GLB model (`static/models/k617.glb`) aligned to the official 61-key US ANSI layout with dual primary/shifted shine-through legends, Three.js PBR matte ABS materials, **Black / Grey / White / Red Inner / Custom** body themes, camera controls (`Studio`, `Top`, `Front`, `Side`, `Macro`, `Fit`, `Snap`), **Showcase** mode (`Studio`, `Low`, `Macro`, `Side`, `Explode`/`Assemble`, `Snapshot`, `Fullscreen`), and four quality modes (`Eco` 2D fallback, `Balanced`, `Ultra`, `Cinematic`).
- **Cinematic Startup & Motion Director:** GSAP-powered startup sequence (`cinematic`, `quick`, or `off`, skippable and reduced-motion aware), smooth camera transitions, exploded-view labels, and 6 RGB transition modes (`crossfade`, `wipe`, `center`, `ignition`, `dissolve`, `sequential`).
- **Studio Design System & Navigation:** Collapsible 6-item sidebar (**Overview**, **Lighting**, **Music**, **Effects**, **Profiles**, **Settings**) with **Graphite** (default), **Midnight** (OLED black), and **Porcelain** (light) UI themes, plus collapsible inspector and tabbed Settings (`General`, `Appearance`, `Device`, `Performance`, `Accessibility`, `Advanced`, `About`).
- **Per-Key RGB Studio:** Independent colour and brightness for all 61 keys, Select/Brush/Eraser/Eyedropper/Gradient tools, custom key zones, Undo/Redo, JSON preset import/export, and **Sequential Key Test**.
- **Music Synchronization (30 Effects):** Windows WASAPI loopback audio capture with device selector, 1024/2048/4096 FFT, 7 frequency bands, spectral flux beat/kick/snare/BPM estimation, 6 genre presets (`EDM`, `Phonk`, `Hip-Hop`, `Rock`, `Lo-Fi`, `Cinematic`), Basic/Advanced DSP tabs, and 30 distinct music-reactive effects.
- **Animation Library (50+ Effects):** Procedural space, natural, fire/energy, cyberpunk, motion, and abstract animations with search, category filters, favourites, and recently used tracking.
- **Typing-Reactive & System-Reactive Lighting:** 17 typing-reactive effects (transient scan codes only—zero keylogging) and 5 system-reactive effects (CPU, RAM, GPU, Battery, Caps Lock).
- **Multi-Layer Composition & Creator Studio:** Combine layers with `Normal`, `Add`, `Max`, `Multiply`, and `Screen` blend modes, opacity, and per-key masks, or author multi-track keyframe timelines with easing curves.
- **Opt-In Screen Sync:** Multi-monitor GDI capture with region selection, black-bar detection, saturation control, and 15/30/60 FPS cap (never saved or uploaded).
- **Profiles & Presets:** 26 built-in curated presets across Gaming, Productivity, Music, and Ambient categories, plus custom multi-layer scene management.
- **Hardware Diagnostics & Safety:** Live Render FPS, HID frame timing, duplicate-frame skip counts, 25% R/G/B channel tests, local diagnostic JSON export, system tray **Stop & Restore Lighting**, and **Emergency Stop & Restore**.

---

## Download & Installation

Download binaries from the **GitHub Releases** page:
- **Portable:** `K617.exe` (run directly, no installation required)
- **Installers:** `K617-Setup.exe` (NSIS) or `K617-Setup.msi` (MSI)

> **Unsigned Binary Notice:** Local/community release executables and installers are **unsigned**. Windows SmartScreen may display an unrecognized-app prompt on first launch.

### System Requirements
- Windows 10 / 11 (64-bit) with WebView2 Runtime
- Redragon K617 Fizz (`USB\VID_258A&PID_0049`)
- Close official Redragon software before running K617 Studio so it can open the keyboard HID interface

---

## Build From Source

Prerequisites: **Node.js 20+ LTS**, **Rust & Cargo**, **Microsoft C++ Build Tools + Windows 10/11 SDK**, **WebView2 Runtime**.

```powershell
npm ci
npm run check
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri build
```

> **Windows PowerShell tip:** If PowerShell's execution policy blocks `npm.ps1`, use `npm.cmd` instead (e.g., `npm.cmd ci`, `npm.cmd run check`, `npm.cmd run tauri build`).
>
> **Faster portable-only build:** Run `npm.cmd run tauri build -- --no-bundle` to build just `src-tauri/target/release/K617.exe` without generating NSIS/MSI installers.
>
> **Browser preview (no Rust / hardware required):** Run `npm.cmd run dev` and open `http://localhost:1420/` to preview the UI with the built-in mock backend (`src/lib/mockPreview.ts`).

Outputs are generated under `src-tauri/target/release/K617.exe` and `src-tauri/target/release/bundle/`.

---

## Architecture & Tech Stack

- **Frontend:** Svelte 5, SvelteKit (`@sveltejs/adapter-static`), TypeScript, Three.js (`GLTFLoader`, `OrbitControls`, `UnrealBloomPass`), GSAP, Lucide Icons, Inter Variable font
- **Backend:** Rust, Tauri v2, `hidapi` (Windows native), `windows` crate (WASAPI loopback, GDI multi-monitor capture, low-level passive hook, system telemetry)
- **3D Asset Pipeline:** Reusable Blender Python generator (`scripts/generate_k617_glb.py`) → `scripts/k617_fizz.blend` → `static/models/k617.glb`

---

## Security, Privacy & Known Limitations

- **Local-Only Processing:** Zero telemetry uploads, zero runtime CDN/network requests, strict Tauri CSP (`tauri.conf.json`), standard user privileges only.
- **No Firmware Writes:** Uses volatile host per-key RGB frames only; never writes to keyboard flash memory.
- **Known Limitations:** See [KNOWN_LIMITATIONS.md](docs/KNOWN_LIMITATIONS.md) and [USER_GUIDE.md](docs/USER_GUIDE.md).

---

## Attribution & License

K617 Studio is licensed under the **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)**. See [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

Based on upstream **Prizma** by **Mert Demirdöven** (`https://github.com/Guidin9/prizma`). Original copyright notices and GPL-3.0-or-later terms are preserved.
