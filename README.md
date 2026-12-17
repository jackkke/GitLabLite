# GitLabLite

A lightweight native GitLab browser written in pure Rust with `eframe`/`egui`.

Browse GitLab groups and projects, lazily load projects per group, inspect group/project details, copy HTTP/SSH clone commands, view recent commits, and open commits or web URLs in your default browser. The interface supports light, dark, and follow-system themes plus Chinese/English localization, and preferences, credentials, and cache are persisted locally.

## Requirements

- Rust stable (edition 2024)
- On Linux, the usual `eframe`/X11 or Wayland development libraries and a CJK-capable system font for Chinese text

No Node.js, pnpm, webview, or Tauri toolchain is required.

## Build and run

```bash
cargo run
```

Release build:

```bash
cargo build --release
```

The release executable is written to `target/release/gitlab-lite` (or `gitlab-lite.exe` on Windows) and runs directly without a webview.

## Tests

```bash
cargo test
```

## Packaging

Packaging metadata lives under `[package.metadata.packager]` in `Cargo.toml`. Each platform has its own formats, alongside a portable executable archive.

Install the packager once:

```bash
cargo install cargo-packager --locked
```

Package the current platform:

```bash
# Windows
cargo packager --release --formats nsis,msi

# macOS
cargo packager --release --formats app,dmg

# Linux
APPIMAGE_EXTRACT_AND_RUN=1 cargo packager --release --formats deb,rpm,appimage
```

On Windows, the local packaging script also creates a portable binary archive:

```powershell
./scripts/package.ps1
```

Installers and archives are written under `bundle/` (and `dist/` for the portable archive). CI builds and uploads Windows, macOS, and Linux artifacts via `.github/workflows/build.yml`.

## Local data

- Config and cache live under the platform config directory in `GitLabLite/` (for example `%APPDATA%/GitLabLite` on Windows).
- Legacy files from the previous `tes/` directory are copied forward on first run without deleting the originals.
- Tokens are stored in the OS keyring when available, with a base64 config-file fallback otherwise.
- Preferences (`theme` and `language`) are stored in `config.json` and default to light theme and the OS locale language (Chinese → `zh`, otherwise `en`).
