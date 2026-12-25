# Changelog

## v1.0.0 — General Availability Release

- **Edit saved drives directly in the Control Center** (`Edit` button + `POST /api/drives/update` + `store::update_drive`) — change volume label, drive letter, drive kind, endpoint, bucket, region, bandwidth cap, VFS cache, proxy, read-only, or logo toggle with automatic Windows Explorer `DriveIcons` migration & cleanup.
- **Smart auto-unique Drive ID & next free drive letter** when adding multiple drives for the same cloud provider.
- **Cross-platform release matrix expanded**:
  - Standalone **`mountlet.exe`** + **`mountlet-v1.0.0-windows-x86_64.zip`**
  - **`mountlet-v1.0.0-linux-x86_64.tar.gz`** (`mountlet` + `.png` + `.desktop`)
  - **`mountlet-v1.0.0-macos-arm64.tar.gz`** (Apple Silicon `mountlet.app` bundle + CLI)
  - **`mountlet-v1.0.0-macos-x86_64.tar.gz`** (Intel Mac `mountlet.app` bundle + CLI)
  - **`SHA256SUMS.txt`** verification checksums & **`demo.mp4`** walkthrough video
- Upgraded GitHub Actions to Node 24–native `actions/checkout@v7`, `actions/upload-artifact@v7`, `actions/download-artifact@v7`, and `softprops/action-gh-release@v3`.

## v0.1.0 — Initial Public Release

- Pure Rust, zero external crate dependencies (`mountlet-core` + `mountlet`).
- All **47 providers** unlocked free with zero subscriptions or Pro paywalls (Personal Cloud, Enterprise & Suite, S3 & Object Storage, Protocols & NAS, including SAS LSAF).
- **Drive logo icon engine**: pure-Rust SDF renderer encoding real Windows `.ico` (16/32/48/256px), Linux `.png` (256px), macOS `.icns` (`ic07`/`ic08`), and vector `.svg` — plus automatic user-scoped Windows Explorer `DriveIcons` attachment & cleanup.
- Zero-bloat **Apple HIG Control Center** UI (`mountlet app` / `mountlet serve`) with automatic system Light/Dark mode, reduced-motion/transparency support, live 47-provider search, category filter, Drive management, Mount/Unmount/Test/Copy Command, and Logo toggle.
- Native HTTP WebDAV `OPTIONS`/`PROPFIND` XML parser, RFC 959 FTP banner probe, S3 endpoint resolver, Windows `net use` WebDAV runner, and `rclone mount` + WinFsp/FUSE/macFUSE command planner.
