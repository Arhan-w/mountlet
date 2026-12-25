//! CLI help, flag parsing helpers, and mount execution helpers for **mountlet**.

use mountlet_core::config::DriveConfig;
use mountlet_core::daemon::{find_live_mount, forget_mount, kill_pid, rclone_remote_exists, record_mount};
use mountlet_core::doctor::{run_doctor, HostStatus};
use mountlet_core::icon::{apply_drive_icon, clear_drive_icon, ensure_logo_assets};
use mountlet_core::mount::{build_mount_plan, MountPlan};
use mountlet_core::providers::{find_provider, Protocol};
use mountlet_core::s3::resolve_endpoint;
use mountlet_core::{ftp, webdav, Error, Result};
use std::process::{Command, Stdio};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn print_help() {
    println!(
        "\
mountlet {VERSION} — Mount cloud & object storage as local drives (47 providers, free)

USAGE:
  mountlet [command] [options]

COMMANDS:
  app [--port 7799]              Launch the desktop Control Center app window (default)
  serve [--bind HOST] [--port N] Start local HTTP Control Center & REST API
  doctor [--json]                Check WinFsp/FUSE/macFUSE, rclone, SSH & free drive letters
  providers [--category C] [--search Q] [--json]
                                 List all 47 free cloud, enterprise, S3 & protocol providers
  letters [--json]               List unused Windows drive letters
  add <id> --provider <p> --letter <L> [options]
                                 Save a new cloud drive (unlimited, writable free!)
  list [--json]                  Show all configured drives
  remove <id>                    Remove a saved drive and clear its Explorer icon
  test <id>                      Probe reachability (WebDAV HTTP, FTP banner, S3 URL)
  mount-cmd <id>                 Print the exact free mount/unmount command
  mount <id> [--dry-run]         Mount drive detached (net use or rclone+WinFsp/FUSE) + logo
  unmount <id> [--dry-run]       Unmount drive, stop its PID, and clear its drive icon
  auth <id>                      Launch rclone OAuth/credential setup for this drive
  install-rclone                 Install free rclone via winget (Windows) / brew (macOS)
  status                         Show live mounted drive PIDs and Explorer icon state
  icon export [dir]              Export mountlet.ico, .png, .icns, .svg & desktop files
  icon apply <id>                Attach the mountlet logo to the drive's Windows letter
  icon clear <letter>            Remove the mountlet logo override from a drive letter
  version                        Print version
  help                           Show this help message

ADD OPTIONS (all features unlocked free):
  --label <name>                 Custom volume label shown in Explorer/Finder
  --kind <network|usb|local>     Drive appearance (default: network)
  --endpoint <url>               Custom server/S3 endpoint
  --bucket <name>                S3/object storage bucket name
  --region <region>              Region (default: us-east-1)
  --path <remote_path>           Remote subpath (default: /)
  --user <username>              Username, account ID, or Oracle namespace
  --read-only                    Mount read-only (default: writable free!)
  --path-style                   Force S3 path-style addressing
  --bandwidth <kbps>             Bandwidth cap in KB/s (0 = unlimited)
  --cache-ttl <secs>             Directory cache TTL in seconds (default: 60)
  --cache-mb <mb>                Max VFS cache size in MB (default: 1024)
  --proxy <url>                  HTTP/HTTPS proxy URL
  --no-auto-reconnect            Disable automatic reconnect
  --mount-at-login               Mark drive to mount at login
  --no-logo                      Do not apply the mountlet logo icon to this drive
"
    );
}

/// Parses `--flag value` style options cleanly.
pub fn flag_value(args: &[String], name: &str) -> Option<String> {
    let mut i = 0;
    while i < args.len() {
        if args[i] == name {
            return args.get(i + 1).cloned();
        }
        if let Some(rest) = args[i].strip_prefix(&format!("{name}=")) {
            return Some(rest.to_string());
        }
        i += 1;
    }
    None
}

pub fn has_flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

/// Runs an honest connectivity probe for `cfg` based on its provider protocol.
pub fn probe_drive(cfg: &DriveConfig) -> (bool, String) {
    let Some(spec) = find_provider(&cfg.provider_id) else {
        return (false, format!("unknown provider '{}'", cfg.provider_id));
    };
    match spec.protocol {
        Protocol::WebDav | Protocol::Lsaf => {
            if cfg.endpoint.starts_with("http://") {
                match webdav::probe_http_webdav(&cfg.endpoint) {
                    Ok(line) => (true, format!("WebDAV OPTIONS responded: {line}")),
                    Err(e) => (false, e.to_string()),
                }
            } else {
                (
                    true,
                    format!(
                        "HTTPS WebDAV endpoint configured ({}). Native OPTIONS probe supports plain http://; mount via Windows net use or rclone+WinFsp for TLS.",
                        cfg.endpoint
                    ),
                )
            }
        }
        Protocol::Ftp => match ftp::probe_ftp(&cfg.endpoint) {
            Ok(banner) => (true, format!("FTP banner: {banner}")),
            Err(e) => (false, e.to_string()),
        },
        Protocol::S3 => {
            let resolved = resolve_endpoint(cfg);
            if resolved.starts_with("http://") {
                match webdav::probe_http_webdav(&resolved) {
                    Ok(line) => (true, format!("S3 endpoint {resolved} responded: {line}")),
                    Err(e) => (false, format!("S3 URL {resolved} unreachable: {e}")),
                }
            } else {
                (
                    true,
                    format!(
                        "Resolved S3 URL: {resolved} ({})",
                        if cfg.path_style { "path-style" } else { "virtual-host" }
                    ),
                )
            }
        }
        Protocol::Sftp => (
            true,
            format!(
                "SFTP endpoint ready ({}). Install/use rclone+WinFsp or SSHFS to mount.",
                cfg.endpoint
            ),
        ),
        other => (
            true,
            format!(
                "{} ({}) uses rclone + WinFsp/FUSE for OAuth2/E2EE mounting.",
                spec.name,
                other.as_str()
            ),
        ),
    }
}

/// Executes a real detached mount when the backend is ready, tracks its PID,
/// and attaches the mountlet logo icon.
pub fn execute_mount(cfg: &DriveConfig, dry_run: bool) -> Result<(MountPlan, String)> {
    let host: HostStatus = run_doctor();
    let plan = build_mount_plan(cfg, &host);

    if dry_run {
        return Ok((plan, "Dry run only — no system command executed.".into()));
    }
    if !plan.ready {
        return Err(Error::Mount(
            plan.hint
                .clone()
                .unwrap_or_else(|| "mount backend is not installed on this machine".into()),
        ));
    }

    if let Some(live) = find_live_mount(&cfg.id) {
        return Ok((
            plan,
            format!(
                "{} is already mounted (PID {}, {}:).",
                cfg.id, live.pid, live.drive_letter
            ),
        ));
    }

    let mut logo_note = String::new();
    if cfg.logo_on_drive {
        if let Ok(assets) = ensure_logo_assets() {
            let label = if cfg.label.is_empty() { &cfg.id } else { &cfg.label };
            if apply_drive_icon(&cfg.drive_letter, label, &assets.ico).is_ok() && cfg!(windows) {
                logo_note = format!(" Attached mountlet logo icon to {}:", cfg.drive_letter);
            }
        }
    }

    // For rclone mounts, verify remote exists first and spawn detached!
    if plan.backend.starts_with("rclone") {
        let rclone_bin = host.rclone.as_deref().unwrap_or("rclone");
        if !rclone_remote_exists(rclone_bin, &cfg.id) {
            return Err(Error::Mount(format!(
                "Remote '{}' is not signed in yet. Click 'Sign In' (or run 'mountlet auth {}') first.",
                cfg.id, cfg.id
            )));
        }
        let pid = spawn_detached(&plan.command)?;
        let _ = record_mount(&cfg.id, pid, &cfg.drive_letter, plan.backend);
        return Ok((
            plan,
            format!(
                "Mounted {} in background (PID {}) at {}.{}",
                cfg.id,
                pid,
                if cfg!(windows) {
                    format!("{}:", cfg.drive_letter)
                } else {
                    format!("~/mountlet/{}", cfg.id)
                },
                logo_note
            ),
        ));
    }

    let output = run_shell_command(&plan.command)?;
    if output.status.success() {
        let _ = record_mount(&cfg.id, 0, &cfg.drive_letter, plan.backend);
        Ok((
            plan,
            format!(
                "Mounted {} at {}.{}",
                cfg.id,
                if cfg!(windows) {
                    format!("{}:", cfg.drive_letter)
                } else {
                    format!("~/mountlet/{}", cfg.id)
                },
                logo_note
            ),
        ))
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let detail = if !stderr.is_empty() { stderr } else { stdout };
        Err(Error::Mount(format!("mount failed: {detail}")))
    }
}

/// Executes unmount for `cfg`, kills its tracked PID if running, and cleans up its icon.
pub fn execute_unmount(cfg: &DriveConfig, dry_run: bool) -> Result<(MountPlan, String)> {
    let host: HostStatus = run_doctor();
    let plan = build_mount_plan(cfg, &host);

    if dry_run {
        return Ok((plan, "Dry run only — no unmount command executed.".into()));
    }

    let _ = clear_drive_icon(&cfg.drive_letter);

    if let Some(live) = forget_mount(&cfg.id) {
        if live.backend == "windows-webdav" {
            let output = run_shell_command(&plan.unmount_command)?;
            if output.status.success() {
                return Ok((plan, format!("Unmounted {} and cleared drive icon.", cfg.id)));
            }
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(Error::Mount(format!("unmount returned error: {stderr}")));
        }
        let killed = kill_pid(live.pid);
        if killed {
            return Ok((
                plan,
                format!("Stopped {} (PID {}) and cleared drive icon.", cfg.id, live.pid),
            ));
        }
    }

    let output = run_shell_command(&plan.unmount_command)?;
    if output.status.success() {
        Ok((plan, format!("Unmounted {} and cleared drive icon.", cfg.id)))
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(Error::Mount(format!("unmount returned error: {stderr}")))
    }
}

/// Launches interactive `rclone config create <id> <type>` so users can sign in
/// via browser OAuth2 or enter S3/WebDAV/FTP keys easily.
pub fn launch_auth(cfg: &DriveConfig) -> Result<String> {
    let host = run_doctor();
    let Some(rclone_bin) = host.rclone else {
        return Err(Error::Mount(
            "rclone is not installed yet. Click 'Install rclone' (or run 'mountlet install-rclone') first.".into(),
        ));
    };
    let spec = find_provider(&cfg.provider_id)
        .ok_or_else(|| Error::NotFound(format!("unknown provider '{}'", cfg.provider_id)))?;

    let mut args = vec!["config".to_string(), "create".to_string(), cfg.id.clone(), spec.rclone_type.to_string()];
    if !cfg.endpoint.is_empty() && matches!(spec.protocol, Protocol::WebDav | Protocol::Lsaf | Protocol::S3) {
        if matches!(spec.protocol, Protocol::WebDav | Protocol::Lsaf) {
            args.push(format!("url={}", cfg.endpoint));
        } else {
            args.push(format!("endpoint={}", resolve_endpoint(cfg)));
        }
    }

    #[cfg(windows)]
    {
        let joined = args
            .iter()
            .map(|a| if a.contains(' ') { format!("\"{a}\"") } else { a.clone() })
            .collect::<Vec<_>>()
            .join(" ");
        let _ = Command::new("cmd")
            .args(["/C", "start", &format!("mountlet Sign In — {}", cfg.id), &rclone_bin])
            .args(joined.split_whitespace())
            .spawn()?;
        Ok(format!(
            "Opened sign-in window for '{}' ({}). Finish login in the terminal/browser, then click Mount!",
            cfg.id, spec.name
        ))
    }
    #[cfg(not(windows))]
    {
        let _ = Command::new(&rclone_bin).args(&args).spawn()?;
        Ok(format!("Started rclone auth for '{}' ({}).", cfg.id, spec.name))
    }
}

/// Launches the official free package manager command to install `rclone`.
pub fn launch_install_rclone() -> Result<String> {
    #[cfg(windows)]
    {
        Command::new("cmd")
            .args(["/C", "start", "Install rclone", "winget", "install", "Rclone.Rclone", "--accept-package-agreements", "--accept-source-agreements"])
            .spawn()?;
        Ok("Opened winget installer for rclone. Once finished, refresh mountlet to unlock all 47 providers!".into())
    }
    #[cfg(target_os = "macos")]
    {
        Ok("Run in Terminal: brew install rclone && brew install --cask macfuse".into())
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        Ok("Run in Terminal: sudo apt install rclone fuse3 (or your distro package manager)".into())
    }
}

fn spawn_detached(cmd: &str) -> Result<u32> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let child = Command::new("cmd")
            .args(["/C", cmd])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()?;
        Ok(child.id())
    }
    #[cfg(not(windows))]
    {
        let child = Command::new("sh")
            .args(["-c", cmd])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        Ok(child.id())
    }
}

fn run_shell_command(cmd: &str) -> Result<std::process::Output> {
    #[cfg(windows)]
    {
        Ok(Command::new("cmd").args(["/C", cmd]).output()?)
    }
    #[cfg(not(windows))]
    {
        Ok(Command::new("sh").args(["-c", cmd]).output()?)
    }
}

/// Opens the Control Center in a native-feel chromeless app window using the
/// OS's preinstalled browser (zero Electron / CEF / WebKitGTK bloat).
pub fn open_app_window(url: &str) {
    #[cfg(windows)]
    {
        let candidates = [
            r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
            r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
        ];
        for bin in candidates {
            if std::path::Path::new(bin).is_file() {
                if Command::new(bin)
                    .args([
                        &format!("--app={url}"),
                        "--window-size=1180,760",
                        "--disable-features=msHubAppsSidebar",
                    ])
                    .spawn()
                    .is_ok()
                {
                    return;
                }
            }
        }
        let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
    }

    #[cfg(target_os = "macos")]
    {
        let chrome = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
        if std::path::Path::new(chrome).is_file() {
            if Command::new(chrome)
                .args([&format!("--app={url}"), "--window-size=1180,760"])
                .spawn()
                .is_ok()
            {
                return;
            }
        }
        let _ = Command::new("open").arg(url).spawn();
    }

    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        for bin in ["google-chrome", "chromium", "chromium-browser", "brave-browser"] {
            if Command::new(bin)
                .args([&format!("--app={url}"), "--window-size=1180,760"])
                .spawn()
                .is_ok()
            {
                return;
            }
        }
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
}
