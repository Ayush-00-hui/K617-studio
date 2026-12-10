# Security Policy

## Scope & Guarantees
K617 Studio is a local-only Windows desktop application running with standard user privileges:
- No administrator elevation required.
- Restrictive Tauri Content Security Policy (`default-src 'self' ipc: http://ipc.localhost`).
- No external network telemetry or remote script loading.
- Passive scan-code hook is opt-in only for reactive effects and never records typed text or passwords.
- Screen capture and WASAPI loopback audio are opt-in only and never saved or uploaded.
- Uses volatile per-key RGB frames only; never flashes keyboard firmware.

## Reporting a Vulnerability
Please report security issues privately via GitHub Security Advisories on `Ayush-00-hui/k617-studio` rather than opening a public issue with exploit details. Include reproduction steps, affected version, and impact.
