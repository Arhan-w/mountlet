# Changelog

## v2.0.0 — Desktop Mount Daemon & Android App

### Desktop (Windows, macOS, Linux)
- **Live detached background mount daemon** (`mountlet-core::daemon`): spawns `rclone mount` hidden (`CREATE_NO_WINDOW`) on Windows, tracks real OS PIDs in `mounts.toml`, checks live process state for accurate `● Mounted (PID ...)` badges, and kills only that drive's PID on `Unmount`.
- **One-click Sign In & rclone setup**: `mountlet auth <id>` / UI **Sign In** button launches interactive `rclone config create` (browser OAuth2 or S3/WebDAV/FTP keys); `mountlet install-rclone` / Overview **Install rclone** banner runs `winget install Rclone.Rclone` on Windows or prints exact `brew`/`apt` commands.
- **Mount All / Unmount All** buttons & API routes (`POST /api/drives/mount-all`, `POST /api/drives/unmount-all`) plus `mountlet status`.
- Clean standalone wording across CLI help, Cargo metadata, README, and docs.

### Android (`mountlet-v2.0.0-android.apk`)
- Native zero-bloat Kotlin app (`io.github.arhanw.mountlet`) matching the desktop Light/Dark Apple HIG palette and adaptive **mountlet** logo icon.
- **All 47 free providers** with live search & category chips.
- **Real Storage Access Framework (`MountletDocumentsProvider`)** exposing cloud drives directly inside Android's system **Files** app and document pickers.
- **Built-in WebDAV File Browser** (`PROPFIND`/`OPTIONS`/`GET` with Basic Auth) for Nextcloud, pCloud, Box, Yandex Disk, Mail.ru, Koofr, OpenDrive, DirectCloud, and SAS LSAF.
- Unlimited persistent drives with Add / Edit / Test / Remove dialogs.

## v1.0.0 — General Availability Release

- Live drive editing (`Edit` button + `POST /api/drives/update` + `store::update_drive`) with automatic Explorer `DriveIcons` migration & cleanup.
- Smart auto-unique Drive ID & next free drive letter defaults.
- Standalone `mountlet.exe`, Windows ZIP, Linux `.tar.gz`, Apple Silicon & Intel macOS `.app` bundles, `demo.mp4`, and `SHA256SUMS.txt`.

## v0.1.0 — Initial Public Release

- Pure Rust, zero external crate dependencies (`mountlet-core` + `mountlet`).
- All **47 providers** unlocked free, pure-Rust SDF logo generator (`.ico`, `.png`, `.icns`, `.svg`), Windows `DriveIcons` attachment, and Apple HIG Control Center UI.
