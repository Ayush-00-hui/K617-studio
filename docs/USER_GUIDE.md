# K617 Studio — User Guide, Troubleshooting & Release Notes

**Application:** `K617 Studio` (`Advanced RGB Control`)  
**Version:** `1.0.2` · **Executable:** `K617.exe` · **Installer:** `K617-Setup`  
**Repository Name:** `k617-studio`

> **Disclaimer:** K617 Studio is an unofficial, independently developed RGB control application and is not affiliated with, endorsed by, or associated with Redragon.

## Supported Hardware
- **Keyboard:** Redragon K617 Fizz (60% US ANSI 61-key layout; USB `VID_258A` / `PID_0049`).
- **Protocol:** Uses volatile host per-key RGB streaming (Effect 21) and restores hardware lighting automatically on Stop, Emergency Stop, or Exit. Does not flash firmware or write permanent memory.

## Workspaces & Features
1. **Overview:** Interactive 3D K617 Fizz preview (Blender GLB + Three.js PBR), quick-access workspace links, theme switcher (Black/Grey/White), quality modes (Eco 2D, Balanced, Ultra, Cinematic), collapsible Diagnostics, and **Emergency Stop & Restore**.
2. **Per-Key Studio:** Individual 61-key RGB & brightness control, Brush/Eraser/Picker/Gradient tools, Undo/Redo, custom zones, JSON import/export, and **Sequential Key Test**.
3. **Music Studio:** Windows WASAPI loopback audio capture, device selector, 1024/2048/4096 FFT, 7 frequency bands, beat/kick/snare/BPM estimation, 6 genre presets, Basic/Advanced DSP tabs, and **30 distinct music-reactive effects** with searchable miniature previews.
4. **Animation Library:** 50+ procedural effects + 17 typing-reactive effects + 5 system-reactive effects (CPU, GPU, RAM, Battery, Caps Lock), with search, category filters, favourites, and recently used.
5. **Animation Creator:** Multi-track keyframe timeline, per-key & music-reactive tracks, easing curves, scrub/zoom, and local JSON project management.
6. **Screen Sync:** Opt-in multi-monitor capture with region selection, black-bar detection, saturation control, and configurable FPS (never saved or uploaded).
7. **Profiles:** 26 built-in presets (Gaming, Productivity, Music, Ambient) plus custom multi-layer scenes.
8. **Settings & Diagnostics:** Dark/Light studio UI, layout selection, opt-in Windows tray startup, real Windows CPU/RAM/GPU/Battery telemetry, RGB Channel Test (25% brightness), and local JSON Diagnostic Report export.

## Troubleshooting
- **Keyboard not detected:** Ensure the official Redragon software is closed so it does not hold exclusive HID access, then reconnect the USB cable.
- **Music Sync shows silence:** Verify the active Windows output device matches your speakers/headphones in **Music Studio -> Audio Source -> Refresh**.
- **Emergency Restore:** Click **Emergency Stop & Restore** in Overview or **Stop & Restore Lighting** from the system tray icon at any time.

## Third-Party License Notices & Attribution
- K617 Studio is licensed under **GPL-3.0-or-later**, based on upstream **Prizma** by **Mert Demirdöven** (`https://github.com/Guidin9/prizma`). Original copyright notices and GPL-3.0-or-later license requirements are preserved.
- Frontend dependencies include Svelte / SvelteKit (MIT), Three.js (MIT), Lucide Icons (ISC), and Inter Variable Font (OFL-1.1).
- Rust dependencies include Tauri (Apache-2.0 / MIT), `hidapi` (MIT / BSD-3-Clause), `windows` (MIT / Apache-2.0), `serde` / `serde_json` (MIT / Apache-2.0), `parking_lot` (MIT / Apache-2.0).

## Rollback Instructions
- Previous verified checkpoint executables are preserved in `backups/` (e.g., `backups/prizma-v1.0.2-v5.1-checkpoint.exe`, Git tag `v5.1-checkpoint`).
- **Note:** Binaries built locally are **unsigned**; Windows SmartScreen may prompt on first run if moved between machines.
