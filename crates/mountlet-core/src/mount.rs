//! Real cross-platform mount command planner & runner.
//!
//! Uses zero-cost open-source mount engines:
//! - Windows WebDAV: built-in `net use X: <url>` (no subscription!)
//! - All 47 providers via `rclone mount` + WinFsp / FUSE / macFUSE (writable,
//!   VFS cache, bandwidth cap, custom volume name, network/USB label — ALL FREE!)
//! - Unix SFTP: `sshfs`

use crate::config::{DriveConfig, DriveKind};
use crate::doctor::HostStatus;
use crate::json_escape;
use crate::providers::{find_provider, Protocol};
use crate::s3::resolve_endpoint;

/// Planned mount command ready to inspect or run.
#[derive(Debug, Clone)]
pub struct MountPlan {
    pub backend: &'static str,
    pub target: String,
    pub command: String,
    pub unmount_command: String,
    pub logo_on_drive: bool,
    pub ready: bool,
    pub hint: Option<String>,
}

impl MountPlan {
    pub fn to_json(&self) -> String {
        let hint = match self.hint.as_deref() {
            Some(h) => format!("\"{}\"", json_escape(h)),
            None => "null".into(),
        };
        format!(
            "{{\"backend\":\"{}\",\"target\":\"{}\",\"command\":\"{}\",\"unmount_command\":\"{}\",\"logo_on_drive\":{},\"ready\":{},\"hint\":{}}}",
            json_escape(self.backend),
            json_escape(&self.target),
            json_escape(&self.command),
            json_escape(&self.unmount_command),
            self.logo_on_drive,
            self.ready,
            hint,
        )
    }
}

/// Generates the exact mount & unmount commands for a drive with ALL Pro flags free.
pub fn build_mount_plan(cfg: &DriveConfig, host: &HostStatus) -> MountPlan {
    let spec = find_provider(&cfg.provider_id);
    let target = if cfg!(windows) {
        format!("{}:", cfg.drive_letter)
    } else {
        format!("~/mountlet/{}", cfg.id)
    };

    // Prefer native Windows WebDAV `net use` when no rclone is installed.
    if cfg!(windows)
        && host.rclone.is_none()
        && matches!(
            spec.map(|s| s.protocol),
            Some(Protocol::WebDav | Protocol::Lsaf)
        )
    {
        return MountPlan {
            backend: "windows-webdav",
            target: target.clone(),
            command: format!("net use {target} \"{}\" /persistent:{}", cfg.endpoint, if cfg.auto_reconnect { "yes" } else { "no" }),
            unmount_command: format!("net use {target} /delete /yes"),
            logo_on_drive: cfg.logo_on_drive,
            ready: host.net_use,
            hint: Some("Windows built-in WebDAV client (works immediately with HTTP/HTTPS WebDAV).".into()),
        };
    }

    // Universal 47-provider engine via rclone + WinFsp / FUSE / macFUSE
    let remote_spec = match spec.map(|s| s.protocol) {
        Some(Protocol::S3) => {
            let _ = resolve_endpoint(cfg);
            format!("{}:{}", cfg.id, cfg.bucket)
        }
        _ => format!("{}:{}", cfg.id, cfg.remote_path.trim_start_matches('/')),
    };

    let mut flags = vec![
        format!("--volname \"{}\"", if cfg.label.is_empty() { &cfg.id } else { &cfg.label }),
        format!("--dir-cache-time {}s", cfg.cache_ttl_secs),
        format!("--vfs-cache-max-size {}M", cfg.cache_max_mb),
        "--vfs-cache-mode full".to_string(),
    ];
    if cfg.read_only {
        flags.push("--read-only".into());
    }
    if cfg.bandwidth_kbps > 0 {
        flags.push(format!("--bwlimit {}k", cfg.bandwidth_kbps));
    }
    if matches!(cfg.kind, DriveKind::Network) && cfg!(windows) {
        flags.push("--network-mode".into());
    }
    if cfg.path_style && matches!(spec.map(|s| s.protocol), Some(Protocol::S3)) {
        flags.push("--s3-force-path-style".into());
    }
    if !cfg.proxy_url.is_empty() {
        flags.push(format!("--http-proxy \"{}\"", cfg.proxy_url));
    }

    let rclone_ready = host.rclone.is_some() && (host.winfsp || host.fuse);
    let hint = if !rclone_ready {
        if host.winfsp {
            Some("WinFsp is already installed! Install rclone (free) to mount all 47 providers as real drive letters.".into())
        } else {
            Some("Install WinFsp/FUSE + rclone (both free & open source) to mount all 47 providers.".into())
        }
    } else {
        None
    };

    MountPlan {
        backend: if cfg!(windows) { "rclone+winfsp" } else { "rclone+fuse" },
        target: target.clone(),
        command: format!("rclone mount \"{remote_spec}\" {target} {}", flags.join(" ")),
        unmount_command: if cfg!(windows) {
            format!("powershell -Command \"Get-CimInstance Win32_Process -Filter \\\"Name='rclone.exe'\\\" | Where-Object {{ $_.CommandLine -like '* {target} *' }} | ForEach-Object {{ Stop-Process -Id $_.ProcessId -Force }}\"")
        } else {
            format!("fusermount -u {target} || umount {target}")
        },
        logo_on_drive: cfg.logo_on_drive,
        ready: rclone_ready,
        hint,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doctor::HostStatus;

    #[test]
    fn builds_free_writable_rclone_mount_command() {
        let mut d = DriveConfig::new("r2".into(), "Media R2".into(), "cloudflare-r2".into(), "R".into()).unwrap();
        d.bucket = "assets".into();
        d.bandwidth_kbps = 2048;
        let host = HostStatus {
            os: "windows",
            arch: "x86_64",
            provider_count: 47,
            winfsp: true,
            fuse: false,
            rclone: Some("rclone.exe".into()),
            ssh: None,
            net_use: true,
            free_drive_letters: vec!["R".into()],
            notes: vec![],
        };
        let plan = build_mount_plan(&d, &host);
        assert!(plan.ready);
        assert!(plan.command.contains("--vfs-cache-mode full"));
        assert!(plan.command.contains("--bwlimit 2048k"));
        assert!(!plan.command.contains("--read-only"));
    }
}
