# Prizma Studio — Performance Report

**Test Machine:** ASUS TUF A16 · NVIDIA GeForce RTX 5070 Laptop GPU (`8151 MiB` VRAM) · Windows

## 1. Observed Host & System Measurements
- **Prizma Rust Host Process (`prizma.exe`, `PID 23116`, Idle Window Open):**
  - Working Set RAM: `28.8 MB`
  - Cumulative CPU Time at startup/idle: `0.34 s`
- **GPU (`nvidia-smi` during active Prizma session):**
  - GPU Utilization: `9%`
  - Total System VRAM in use: `3131 MiB / 8151 MiB`
- **Connected HID Device:** `12` PnP device nodes active for `USB\VID_258A&PID_0049` (`OK`).

## 2. Engine Architecture & Optimization Notes
- **Render vs HID Decoupling:** Three.js WebGL preview FPS (`30 / 60 / 120 FPS` configurable) runs independently of the Rust USB HID frame thread.
- **Duplicate-Frame Suppression:** `engine/mod.rs` compares each 382-byte HID frame against `last_sent_frame` and suppresses redundant USB writes (with a 500 ms keepalive), keeping USB traffic within verified hardware limits.
- **Thumbnail GPU Throttling:** `SwPreviewThumb.svelte` uses `IntersectionObserver` and animates Music Studio previews only on hover or selection.
- **Pending Live Mode Benchmarks:** Exact `hid_ms`, `frames_sent`, `frames_skipped`, and multi-workspace CPU/RAM deltas during live Music Sync, Screen Sync, and Cinematic 3D streaming should be recorded from **Settings → Diagnostics → Refresh Telemetry** during your physical session.
