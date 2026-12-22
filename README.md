# Brisk

A fast, minimal web browser for Windows 11, built on Chromium (CEF) with a Rust core and an
HTML/CSS interface. Adult content is blocked by default: family DNS over HTTPS
(CleanBrowsing Family), a local blocklist (HaGeZi NSFW), forced SafeSearch and YouTube
Restricted Mode, and blocked pop-ups.

Design: [docs/superpowers/specs/2026-12-22-cef-browser-design.md](docs/superpowers/specs/2026-12-22-cef-browser-design.md) ·
Plan: [docs/superpowers/plans/2026-12-22-brisk-browser.md](docs/superpowers/plans/2026-12-22-brisk-browser.md) ·
CEF findings: [docs/cef-notes.md](docs/cef-notes.md) ·
Manual checks: [docs/manual-checklist.md](docs/manual-checklist.md)

## Requirements

- Windows 11 x64
- Visual Studio 2022 or later with the "Desktop development with C++" workload
- Rust (stable) and Node.js 20+
- CEF binaries in `%USERPROFILE%\.local\share\cef`, and the `bundle-cef-app` tool in
  `C:\brisk-build\tools` (one-time setup: see [docs/cef-notes.md](docs/cef-notes.md))

Build output goes to `C:\brisk-build` (kept out of OneDrive by `.cargo/config.toml`).

## Build and run

```powershell
pwsh -NoProfile -File scripts/bundle.ps1      # release bundle in C:\brisk-build\bundle\Brisk\
C:\brisk-build\bundle\Brisk\brisk.exe
```

For development:

```powershell
. ./scripts/dev-env.ps1                       # MSVC + CEF_PATH for this session
cd ui; npm ci; npm run build; npm test; cd ..
cargo test --workspace
C:/brisk-build/tools/bin/bundle-cef-app.exe brisk -o C:/brisk-build/bundle   # debug bundle
```

Debug builds accept `--start-url=<url>` and allow `chrome://sandbox`. The development log is
`C:\brisk-build\brisk.log`. User data lives in `%LOCALAPPDATA%\Brisk\`.

## Updating Chromium

Chromium comes from the `cef` crate, pinned to an exact version in `crates/brisk/Cargo.toml`.
To update: bump that version, download the matching CEF binaries into
`%USERPROFILE%\.local\share\cef`, rebuild `bundle-cef-app` from the matching cef-rs checkout,
run all tests and the manual checklist, and commit the bump on its own.

## Blocklist

`crates/brisk/assets/blocklist-snapshot.txt` is the HaGeZi NSFW list (GPL-3.0, see
`blocklist-NOTICE.txt`), shipped as a separate file next to `brisk.exe`. Refresh it with
`pwsh -File scripts/update-snapshot.ps1`. Installed copies download a fresh list weekly.
