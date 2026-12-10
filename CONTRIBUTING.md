# Contributing to K617 Studio

Thank you for your interest in contributing to **K617 Studio**!

## Hardware Safety Rules (Mandatory)
- **No Firmware Flashing:** Never add undocumented HID commands or permanent flash-memory writes.
- **Volatile RGB Only:** Keep all software effects within the verified volatile per-key protocol (Effect 21) and preserve Emergency Stop / hardware restoration.
- **Local-Only Privacy:** Never add telemetry, analytics, remote CDNs, keylogging, or background audio/screen recording.

## Development Workflow
1. Fork `Ayush-00-hui/k617-studio` and create a feature branch from `main`.
2. Install dependencies with `npm ci`.
3. Verify your changes before opening a PR:
   ```powershell
   npm run check
   npm run build
   cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
   cargo clippy --manifest-path src-tauri/Cargo.toml
   cargo test --manifest-path src-tauri/Cargo.toml
   ```
4. Clearly state whether changes were tested only in software/simulation or on physical Redragon K617 Fizz hardware.
