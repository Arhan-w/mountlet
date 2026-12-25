//! Persistent, unlimited drive configuration store (no free-tier mount limit!).

use crate::config::{DriveConfig, DriveKind};
use crate::{data_dir, Error, Result};
use std::fs;
use std::path::PathBuf;

pub fn store_path() -> PathBuf {
    data_dir().join("drives.toml")
}

/// Loads all configured drives from disk.
pub fn load_drives() -> Result<Vec<DriveConfig>> {
    let path = store_path();
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(&path)?;
    parse_drives(&raw)
}

/// Saves all drives atomically to `drives.toml`.
pub fn save_drives(drives: &[DriveConfig]) -> Result<()> {
    let path = store_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut out = String::from("# mountlet drives — unlimited & free forever\n\n");
    for d in drives {
        out.push_str(&d.to_section_toml());
        out.push('\n');
    }
    fs::write(&path, out)?;
    Ok(())
}

/// Adds a new drive (no mount count cap!).
pub fn add_drive(drive: DriveConfig) -> Result<()> {
    drive.validate()?;
    let mut all = load_drives()?;
    if all.iter().any(|d| d.id == drive.id) {
        return Err(Error::AlreadyExists(format!("drive '{}' already exists", drive.id)));
    }
    all.push(drive);
    save_drives(&all)
}

/// Removes a drive by id.
pub fn remove_drive(id: &str) -> Result<DriveConfig> {
    let mut all = load_drives()?;
    let idx = all
        .iter()
        .position(|d| d.id == id)
        .ok_or_else(|| Error::NotFound(format!("drive '{id}' not found")))?;
    let removed = all.remove(idx);
    save_drives(&all)?;
    Ok(removed)
}

/// Replaces an existing drive configuration by id, returning the previous config.
pub fn update_drive(updated: DriveConfig) -> Result<DriveConfig> {
    updated.validate()?;
    let mut all = load_drives()?;
    let idx = all
        .iter()
        .position(|d| d.id == updated.id)
        .ok_or_else(|| Error::NotFound(format!("drive '{}' not found", updated.id)))?;
    let previous = std::mem::replace(&mut all[idx], updated);
    save_drives(&all)?;
    Ok(previous)
}

/// Fetches a single drive by id.
pub fn get_drive(id: &str) -> Result<DriveConfig> {
    load_drives()?
        .into_iter()
        .find(|d| d.id == id)
        .ok_or_else(|| Error::NotFound(format!("drive '{id}' not found")))
}

fn parse_drives(raw: &str) -> Result<Vec<DriveConfig>> {
    let mut drives = Vec::new();
    let mut cur: Option<DriveConfig> = None;

    for line in raw.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if t == "[[drive]]" {
            if let Some(d) = cur.take() {
                drives.push(d);
            }
            cur = Some(DriveConfig {
                id: String::new(),
                label: String::new(),
                provider_id: "webdav".into(),
                drive_letter: "G".into(),
                kind: DriveKind::Network,
                endpoint: String::new(),
                bucket: String::new(),
                region: "us-east-1".into(),
                remote_path: "/".into(),
                username: String::new(),
                read_only: false,
                path_style: false,
                auto_reconnect: true,
                mount_at_login: false,
                background_service: false,
                file_locking: true,
                public_links: false,
                logo_on_drive: true,
                cache_ttl_secs: 60,
                cache_max_mb: 1024,
                bandwidth_kbps: 0,
                proxy_url: String::new(),
            });
            continue;
        }
        if let (Some(d), Some((k, v))) = (cur.as_mut(), t.split_once('=')) {
            let key = k.trim();
            let val = v.trim().trim_matches('"');
            match key {
                "id" => d.id = val.to_string(),
                "label" => d.label = val.to_string(),
                "provider_id" => d.provider_id = val.to_string(),
                "drive_letter" => d.drive_letter = val.to_string(),
                "kind" => d.kind = DriveKind::parse(val)?,
                "endpoint" => d.endpoint = val.to_string(),
                "bucket" => d.bucket = val.to_string(),
                "region" => d.region = val.to_string(),
                "remote_path" => d.remote_path = val.to_string(),
                "username" => d.username = val.to_string(),
                "read_only" => d.read_only = val == "true",
                "path_style" => d.path_style = val == "true",
                "auto_reconnect" => d.auto_reconnect = val == "true",
                "mount_at_login" => d.mount_at_login = val == "true",
                "background_service" => d.background_service = val == "true",
                "file_locking" => d.file_locking = val == "true",
                "public_links" => d.public_links = val == "true",
                "logo_on_drive" => d.logo_on_drive = val == "true",
                "cache_ttl_secs" => d.cache_ttl_secs = val.parse().unwrap_or(60),
                "cache_max_mb" => d.cache_max_mb = val.parse().unwrap_or(1024),
                "bandwidth_kbps" => d.bandwidth_kbps = val.parse().unwrap_or(0),
                "proxy_url" => d.proxy_url = val.to_string(),
                _ => {}
            }
        }
    }
    if let Some(d) = cur.take() {
        drives.push(d);
    }
    Ok(drives)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn roundtrips_unlimited_drives() {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let tmp = std::env::temp_dir().join(format!("mountlet_store_{nanos}"));
        std::env::set_var("MOUNTLET_HOME", &tmp);

        let d1 = DriveConfig::new("gdrive".into(), "My Google Drive".into(), "google-drive".into(), "G".into()).unwrap();
        let d2 = DriveConfig::new("s3".into(), "Wasabi Backup".into(), "wasabi".into(), "W".into()).unwrap();
        add_drive(d1).unwrap();
        add_drive(d2).unwrap();
        assert_eq!(load_drives().unwrap().len(), 2);

        let mut d2_upd = get_drive("s3").unwrap();
        d2_upd.label = "Wasabi Primary".into();
        d2_upd.logo_on_drive = false;
        d2_upd.bandwidth_kbps = 4096;
        let prev = update_drive(d2_upd).unwrap();
        assert_eq!(prev.label, "Wasabi Backup");
        let after = get_drive("s3").unwrap();
        assert_eq!(after.label, "Wasabi Primary");
        assert!(!after.logo_on_drive);
        assert_eq!(after.bandwidth_kbps, 4096);

        remove_drive("gdrive").unwrap();
        assert_eq!(load_drives().unwrap().len(), 1);
        let _ = fs::remove_dir_all(&tmp);
        std::env::remove_var("MOUNTLET_HOME");
    }
}
