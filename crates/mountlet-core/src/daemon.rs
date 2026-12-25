//! Real background mount process tracker & detached runner (zero dependencies).
//!
//! Windows does not support `rclone --daemon`, so mountlet spawns `rclone mount`
//! hidden (`CREATE_NO_WINDOW`) and tracks live PIDs in `data_dir()/mounts.toml`.
//! Status checks always query the OS so the UI never fakes a "mounted" state.

use crate::{data_dir, json_escape, Result};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveMount {
    pub id: String,
    pub pid: u32,
    pub drive_letter: String,
    pub backend: String,
    pub started_at: u64,
}

impl ActiveMount {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"id\":\"{}\",\"pid\":{},\"drive_letter\":\"{}\",\"backend\":\"{}\",\"started_at\":{}}}",
            json_escape(&self.id),
            self.pid,
            json_escape(&self.drive_letter),
            json_escape(&self.backend),
            self.started_at,
        )
    }
}

pub fn mounts_path() -> PathBuf {
    data_dir().join("mounts.toml")
}

/// Loads tracked mounts and prunes entries whose OS process is no longer alive.
pub fn load_live_mounts() -> Vec<ActiveMount> {
    let path = mounts_path();
    let Ok(raw) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    let parsed = parse_mounts(&raw);
    let live: Vec<ActiveMount> = parsed
        .into_iter()
        .filter(|m| m.backend == "windows-webdav" || is_pid_alive(m.pid))
        .collect();
    let _ = save_mounts(&live);
    live
}

pub fn record_mount(id: &str, pid: u32, drive_letter: &str, backend: &str) -> Result<()> {
    let mut all = load_live_mounts();
    all.retain(|m| m.id != id);
    let started_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    all.push(ActiveMount {
        id: id.to_string(),
        pid,
        drive_letter: drive_letter.to_string(),
        backend: backend.to_string(),
        started_at,
    });
    save_mounts(&all)
}

pub fn forget_mount(id: &str) -> Option<ActiveMount> {
    let mut all = load_live_mounts();
    let pos = all.iter().position(|m| m.id == id)?;
    let removed = all.remove(pos);
    let _ = save_mounts(&all);
    Some(removed)
}

pub fn find_live_mount(id: &str) -> Option<ActiveMount> {
    load_live_mounts().into_iter().find(|m| m.id == id)
}

/// Checks if a PID is currently running on the host OS.
pub fn is_pid_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    #[cfg(windows)]
    {
        let out = Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"])
            .output();
        match out {
            Ok(o) => {
                let s = String::from_utf8_lossy(&o.stdout);
                s.contains(&format!("\"{pid}\""))
            }
            Err(_) => false,
        }
    }
    #[cfg(not(windows))]
    {
        Command::new("kill")
            .args(["-0", &pid.to_string()])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
}

/// Terminates a tracked OS process cleanly.
pub fn kill_pid(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    #[cfg(windows)]
    {
        Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/F", "/T"])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
}

/// Checks whether `rclone` already has a remote named `id` configured.
pub fn rclone_remote_exists(rclone_bin: &str, id: &str) -> bool {
    let Ok(out) = Command::new(rclone_bin).arg("listremotes").output() else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let needle = format!("{id}:");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .any(|line| line.trim() == needle)
}

fn save_mounts(mounts: &[ActiveMount]) -> Result<()> {
    let path = mounts_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut out = String::from("# mountlet live mounts\n\n");
    for m in mounts {
        out.push_str(&format!(
            "[[mount]]\nid = \"{}\"\npid = {}\ndrive_letter = \"{}\"\nbackend = \"{}\"\nstarted_at = {}\n\n",
            m.id, m.pid, m.drive_letter, m.backend, m.started_at
        ));
    }
    fs::write(&path, out)?;
    Ok(())
}

fn parse_mounts(raw: &str) -> Vec<ActiveMount> {
    let mut list = Vec::new();
    let mut cur: Option<ActiveMount> = None;
    for line in raw.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if t == "[[mount]]" {
            if let Some(m) = cur.take() {
                list.push(m);
            }
            cur = Some(ActiveMount {
                id: String::new(),
                pid: 0,
                drive_letter: String::new(),
                backend: String::new(),
                started_at: 0,
            });
            continue;
        }
        if let (Some(m), Some((k, v))) = (cur.as_mut(), t.split_once('=')) {
            let val = v.trim().trim_matches('"');
            match k.trim() {
                "id" => m.id = val.to_string(),
                "pid" => m.pid = val.parse().unwrap_or(0),
                "drive_letter" => m.drive_letter = val.to_string(),
                "backend" => m.backend = val.to_string(),
                "started_at" => m.started_at = val.parse().unwrap_or(0),
                _ => {}
            }
        }
    }
    if let Some(m) = cur.take() {
        list.push(m);
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_mounts_toml() {
        let m = ActiveMount {
            id: "gdrive".into(),
            pid: 12345,
            drive_letter: "G".into(),
            backend: "rclone+winfsp".into(),
            started_at: 1700000000,
        };
        let raw = format!(
            "[[mount]]\nid = \"{}\"\npid = {}\ndrive_letter = \"{}\"\nbackend = \"{}\"\nstarted_at = {}\n",
            m.id, m.pid, m.drive_letter, m.backend, m.started_at
        );
        let parsed = parse_mounts(&raw);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0], m);
    }
}
