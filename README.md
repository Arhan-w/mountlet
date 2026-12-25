<p align="center">
  <img src="assets/mountlet.svg" width="108" height="108" alt="mountlet logo" />
</p>

<h1 align="center">mountlet</h1>

<p align="center">
  <strong>Mount cloud &amp; object storage as local drives in pure Rust.</strong><br/>
  Zero external crates · Zero bloat · All 47 providers · Unlimited writable mounts · Custom logo on drives
</p>

<p align="center">
  <a href="https://github.com/Arhan-w/mountlet/releases"><img src="https://img.shields.io/github/v/release/Arhan-w/mountlet?style=flat-square" alt="Release" /></a>
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" alt="License MIT" /></a>
  <img src="https://img.shields.io/badge/providers-47%20free-34c759?style=flat-square" alt="47 free providers" />
  <img src="https://img.shields.io/badge/dependencies-0%20crates-007aff?style=flat-square" alt="Zero crate dependencies" />
</p>

---

<p align="center">
  <img src="assets/demo.gif" width="900" alt="mountlet Control Center walkthrough" />
</p>
<p align="center">
  <sub>Prefer HD? Watch or download <a href="assets/demo.mp4"><strong>demo.mp4</strong></a> (1280×760 H.264, ~20s).</sub>
</p>

## Screenshots

| Overview (Light) | Overview (Dark) |
| :---: | :---: |
| ![Overview Light](assets/overview.png) | ![Overview Dark](assets/overview-dark.png) |

| Drives with mountlet Logo (Light) | Drives with mountlet Logo (Dark) |
| :---: | :---: |
| ![Drives Light](assets/drives.png) | ![Drives Dark](assets/drives-dark.png) |

| All 47 Free Providers | Add Cloud Drive Sheet |
| :---: | :---: |
| ![Providers](assets/providers.png) | ![Add Cloud Drive](assets/add-drive.png) |

| Settings & Drive Logo Assets |
| :---: |
| ![Settings](assets/settings.png) |

## Why mountlet?

Popular cloud-drive mounters lock enterprise suites, writable mounts, unlimited concurrent drives, and drive options behind monthly subscriptions. **mountlet** unlocks **everything for free**, compiles to a **tiny single native Rust binary** with **zero external crate dependencies**, and ships for **Windows, macOS, and Linux**.

- **All 47 providers unlocked** — Personal Cloud, Enterprise Suites, S3 & Object Storage, NAS & Standard Protocols (including SAS LSAF).
- **Zero subscriptions or Pro gates** — Unlimited concurrent mounts, read/write enabled by default, custom volume labels, bandwidth caps, VFS cache sizing, auto-reconnect, mount-at-login flag, S3 path-style toggle, proxy URL.
- **Custom mountlet logo on mounted drives** — Pure-Rust SDF icon generator produces real multi-size `.ico` (16/32/48/256px), `.png` (256px), `.icns` (`ic07`/`ic08`), and `.svg` assets. On Windows, `mountlet` attaches its logo to drive letters via user-scoped `HKCU\...\Explorer\DriveIcons\<L>` (no admin rights required) and cleans it up on unmount/remove.
- **Zero-bloat desktop app** — Launches a clean Apple HIG Control Center UI (auto Light/Dark system theme, reduced-motion/transparency support, ≥ 4.5:1 WCAG contrast) using your OS's preinstalled browser in chromeless app mode — **no Electron, no CEF, no bundled runtime**.
- **Honest architecture** — Native zero-dep `std::net` probes for plain `http://` WebDAV, RFC 959 FTP, S3 endpoint resolution, and built-in Windows `net use` WebDAV. OAuth2, E2EE, and S3 virtual-drive mounting run via free, open-source `rclone mount` + `WinFsp` / `macFUSE` / `FUSE3`.

---

## Downloads (Windows, macOS, Linux, Android)

Grab the latest prebuilt release from [Releases](https://github.com/Arhan-w/mountlet/releases):

| Platform | Package | Included |
| :--- | :--- | :--- |
| **Windows (x64 standalone)** | `mountlet.exe` | Single zero-dependency Windows executable (~400 KiB) |
| **Windows (x64 bundle)** | `mountlet-v2.0.0-windows-x86_64.zip` | `mountlet.exe` + `icons/` (`.ico`, `.png`, `.icns`, `.svg`, `autorun.inf`) |
| **Linux (x64)** | `mountlet-v2.0.0-linux-x86_64.tar.gz` | `mountlet` + `icons/` (`mountlet.png`, `mountlet.desktop`) |
| **macOS (Apple Silicon arm64)** | `mountlet-v2.0.0-macos-arm64.tar.gz` | `mountlet.app` bundle (`mountlet.icns` + launcher) + `mountlet` CLI |
| **macOS (Intel x86_64)** | `mountlet-v2.0.0-macos-x86_64.tar.gz` | `mountlet.app` bundle (`mountlet.icns` + launcher) + `mountlet` CLI |
| **Android (APK)** | `mountlet-v2.0.0-android.apk` | Native Kotlin app w/ 47 providers, WebDAV browser & SAF Files mount |
| **Checksums** | `SHA256SUMS.txt` | SHA-256 verification checksums for all downloads |

Or build from source in seconds with zero crate downloads:

```sh
git clone https://github.com/Arhan-w/mountlet.git
cd mountlet
cargo build --release --bin mountlet
```

---

## Quick Start

```sh
# Launch the desktop Control Center app (default command)
mountlet

# Check WinFsp / FUSE / macFUSE, rclone, SSH & free drive letters
mountlet doctor

# Browse or search all 47 free providers
mountlet providers
mountlet providers --search r2

# Add unlimited writable cloud drives
mountlet add my-r2 --provider cloudflare-r2 --letter R --bucket assets --label "Cloudflare R2"
mountlet add my-dav --provider webdav --letter W --endpoint "http://127.0.0.1:8080/dav"

# Test reachability, inspect mount command, or mount with drive logo attached
mountlet test my-dav
mountlet mount-cmd my-r2
mountlet mount my-r2
mountlet unmount my-r2

# Export logo & OS integration assets (.ico, .png, .icns, .svg, autorun.inf, .desktop, Info.plist)
mountlet icon export ./icons
```

---

## All 47 Supported Providers (All Free)

| Category | Providers |
| :--- | :--- |
| **Personal Cloud (13)** | Google Drive, OneDrive, Dropbox, pCloud, MEGA, Box, Yandex Disk, Mail.ru Cloud, Koofr, Uloz.to, OpenDrive, Filen, SugarSync |
| **Enterprise & Suite (5)** | Google Workspace, Microsoft 365, SharePoint, DirectCloud, SAS LSAF |
| **S3 & Object Storage (25)** | AWS S3, Azure Blob Storage, GCP Cloud Storage, Alibaba Cloud OSS, Backblaze B2, Cloudflare R2, DigitalOcean Spaces, IBM Cloud Object Storage, Oracle Cloud Object Storage, IDrive e2, Wasabi, Cloudian, MinIO, Tencent Cloud COS, NCP Object Storage, NHN Cloud Object Storage, Linode Object Storage, Storj, DreamHost DreamObjects, Leviia, IONOS Object Storage, Synology C2, Ceph, MEGA S4, Garage |
| **Protocols & NAS (4)** | Nextcloud, WebDAV, SFTP, FTP |

---

## Optional Open-Source Mount Drivers

- **Windows**: `WinFsp` (free, open source) — enables real virtual drive letters. Built-in `net use` already handles WebDAV.
- **macOS**: `macFUSE` (or FUSE-T) + `rclone`.
- **Linux**: `fuse3` + `rclone`.
- **All 47 providers**: install [`rclone`](https://rclone.org/) (`winget install Rclone.Rclone` / `brew install rclone` / `apt install rclone`) so `mountlet mount` can mount OAuth2, E2EE, and S3 drives as real writable disks with VFS caching and bandwidth caps.

---

## Android Companion (`android/`)

`mountlet-v2.0.0-android.apk` brings the same zero-subscription cloud storage workflow to Android:
- **All 47 free providers** with real-time search & category chips.
- **Native Storage Access Framework (`DocumentsProvider`)** — configured drives appear right inside Android's system **Files** app with the `mountlet` logo.
- **Built-in WebDAV File Browser** (`PROPFIND` / `OPTIONS` / `GET` with Basic Auth) for Nextcloud, pCloud, Box, Yandex Disk, Mail.ru, Koofr, OpenDrive, DirectCloud, and SAS LSAF.
- Automatic system **Light / Dark** theme matching the desktop Apple HIG palette.

## Drive Logo Attachment

- **Windows**: Enabled by default per drive (`--no-logo` to opt out). Uses `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\DriveIcons\<LETTER>` with the generated multi-resolution `mountlet.ico` and custom volume label. Zero elevation required; cleared cleanly on `unmount` or `remove`.
- **Linux**: `mountlet icon export` generates a 256×256 PNG and `mountlet.desktop` launcher.
- **macOS**: Release builds ship `mountlet.app` with an embedded `mountlet.icns` (`ic07` + `ic08`).

---

## License

MIT — see [LICENSE-MIT](LICENSE-MIT).
