//! Host mount driver diagnostics (WinFsp, macFUSE, FUSE3, rclone, SSH/SFTP, net)
//! and live free Windows drive-letter discovery.

use crate::json_escape;
use crate::providers::PROVIDERS;
use std::env;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct HostStatus {
    pub os: &'static str,
    pub arch: &'static str,
    pub provider_count: usize,
    pub winfsp: bool,
    pub fuse: bool,
    pub rclone: Option<String>,
    pub ssh: Option<String>,
    pub net_use: bool,
    pub free_drive_letters: Vec<String>,
    pub notes: Vec<String>,
}

impl HostStatus {
    pub fn to_json(&self) -> String {
        let letters = self
            .free_drive_letters
            .iter()
            .map(|l| format!("\"{l}\""))
            .collect::<Vec<_>>()
            .join(",");
        let rclone = opt_str(self.rclone.as_deref());
        let ssh = opt_str(self.ssh.as_deref());
        let notes = self
            .notes
            .iter()
            .map(|n| format!("\"{}\"", json_escape(n)))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"os\":\"{}\",\"arch\":\"{}\",\"provider_count\":{},\"winfsp\":{},\"fuse\":{},\"rclone\":{},\"ssh\":{},\"net_use\":{},\"free_drive_letters\":[{}],\"notes\":[{}]}}",
            self.os,
            self.arch,
            self.provider_count,
            self.winfsp,
            self.fuse,
            rclone,
            ssh,
            self.net_use,
            letters,
            notes,
        )
    }
}

/// Probes available mount drivers and free drive letters on this host.
pub fn run_doctor() -> HostStatus {
    let exe = if cfg!(windows) { ".exe" } else { "" };
    let winfsp = cfg!(windows)
        && (Path::new(r"C:\Program Files (x86)\WinFsp\bin\winfsp-x64.dll").is_file()
            || Path::new(r"C:\Program Files\WinFsp\bin\winfsp-x64.dll").is_file());
    let fuse = if cfg!(target_os = "macos") {
        Path::new("/Library/Filesystems/macfuse.fs").exists()
    } else if cfg!(target_os = "linux") {
        Path::new("/dev/fuse").exists()
    } else {
        false
    };
    let rclone = find_in_path(&format!("rclone{exe}"));
    let ssh = find_in_path(&format!("ssh{exe}"));
    let net_use = cfg!(windows) && find_in_path("net.exe").is_some();
    let free_drive_letters = query_free_drive_letters();

    let mut notes = Vec::new();
    if cfg!(windows) && !winfsp {
        notes.push("Install WinFsp (free, open source) to mount drives as real Windows drive letters.".into());
    }
    if rclone.is_none() {
        notes.push("Optional: install rclone (free, open source) to mount all 47 providers including OAuth2/E2EE (Google Drive, OneDrive, Dropbox, MEGA, Filen) directly via WinFsp/FUSE.".into());
    }
    if cfg!(windows) && winfsp {
        notes.push("WinFsp is installed — Windows virtual drive mounting is ready!".into());
    }

    HostStatus {
        os: env::consts::OS,
        arch: env::consts::ARCH,
        provider_count: PROVIDERS.len(),
        winfsp,
        fuse,
        rclone,
        ssh,
        net_use,
        free_drive_letters,
        notes,
    }
}

/// Returns unused Windows drive letters (D..=Z, preferring E..=Y first), or empty on Unix.
pub fn query_free_drive_letters() -> Vec<String> {
    #[cfg(windows)]
    {
        extern "system" {
            fn GetLogicalDrives() -> u32;
        }
        let mask = unsafe { GetLogicalDrives() };
        let mut free = Vec::new();
        for i in 3u32..26u32 {
            // Skip A, B, C; include D..=Z that are unassigned.
            if (mask & (1 << i)) == 0 {
                free.push(((b'A' + i as u8) as char).to_string());
            }
        }
        free
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

fn find_in_path(binary: &str) -> Option<String> {
    let paths = env::var_os("PATH")?;
    for dir in env::split_paths(&paths) {
        let p = dir.join(binary);
        if p.is_file() {
            return Some(p.to_string_lossy().into_owned());
        }
    }
    None
}

fn opt_str(v: Option<&str>) -> String {
    match v {
        Some(s) => format!("\"{}\"", json_escape(s)),
        None => "null".into(),
    }
}
