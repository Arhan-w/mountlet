# Changelog

## v0.1.0 — Initial Public Release

- Pure Rust, zero external crate dependencies (`mountlet-core` + `mountlet`).
- All **47 providers** unlocked free with zero subscriptions or Pro paywalls (Personal Cloud, Enterprise & Suite, S3 & Object Storage, Protocols & NAS, including SAS LSAF).
- **Drive logo icon engine**: pure-Rust SDF renderer encoding real Windows `.ico` (16/32/48/256px), Linux `.png` (256px), macOS `.icns` (`ic07`/`ic08`), and vector `.svg` — plus automatic user-scoped Windows Explorer `DriveIcons` attachment & cleanup.
- Zero-bloat **Apple HIG Control Center** UI (`mountlet app` / `mountlet serve`) with automatic system Light/Dark mode, reduced-motion/transparency support, live 47-provider search, category filter, Drive management, Mount/Unmount/Test/Copy Command, and Logo toggle.
- Native HTTP WebDAV `OPTIONS`/`PROPFIND` XML parser, RFC 959 FTP banner probe, S3 endpoint resolver, Windows `net use` WebDAV runner, and `rclone mount` + WinFsp/FUSE/macFUSE command planner.
- Cross-platform release packages for Windows (`x86_64`), Linux (`x86_64`), and macOS (`arm64` `.app` bundle).
