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
cargo packager --release --formats nsis,wix

# macOS
cargo packager --release --formats app,dmg

# Linux
APPIMAGE_EXTRACT_AND_RUN=1 cargo packager --release --formats deb,appimage
```

On Windows, the local packaging script also creates a portable binary archive:

```powershell
./scripts/package.ps1
```

Installers and archives are written under `bundle/` (and `dist/` for the portable archive). CI builds and uploads Windows, macOS, and Linux artifacts via `.github/workflows/build.yml`.

## Local data

- Config and cache live under the platform config directory in `GitLabLite/` (for example `%APPDATA%/GitLabLite` on Windows).
- Set `GITLABLITE_DATA_DIR` to store config and cache in a different directory (useful for portable installs or isolated test runs).
- Legacy files from the previous `tes/` directory are copied forward on first run without deleting the originals.
- Tokens are stored in the OS keyring when available, with a base64 config-file fallback otherwise.
- Preferences (`theme` and `language`) are stored in `config.json` and default to light theme and the OS locale language (Chinese → `zh`, otherwise `en`).

## Refreshing data

- **Header Refresh** clears the local cache and all loaded in-memory data, then re-fetches the full Group hierarchy from the GitLab API (it never restores from cache). Expanded nodes are collapsed, so expand Groups again to reload their Projects. A completion toast is shown when the fresh hierarchy is back.
- **Right-click a Group → Refresh Group** re-fetches that Group's direct Projects, applying added, renamed, and removed Projects while keeping its sub-Groups and expansion state. Selection and commit data for Projects that no longer exist are dropped.
- **Right-click a Project → Refresh Project** re-fetches the Project's metadata (name, default branch, last activity, clone URLs, etc.) and its 10 most recent commits, then updates the detail panel and the disk cache.
- Refreshing a Group or Project does not clear the whole cache and does not re-fetch the full Group hierarchy. If a request fails, previously loaded data is kept and an error toast is shown.
