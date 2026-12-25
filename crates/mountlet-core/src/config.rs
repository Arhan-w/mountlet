//! Drive configuration exposing ALL RaiDrive features free — no subscription.

use crate::providers::find_provider;
use crate::{json_escape, Error, Result};

/// How a drive is presented in the host OS file manager.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriveKind {
    Network,
    RemovableUsb,
    LocalDisk,
}

impl DriveKind {
    pub fn as_str(self) -> &'static str {
        match self {
            DriveKind::Network => "network",
            DriveKind::RemovableUsb => "usb",
            DriveKind::LocalDisk => "local",
        }
    }

    pub fn parse(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "network" | "net" => Ok(DriveKind::Network),
            "usb" | "removable" | "removable-usb" => Ok(DriveKind::RemovableUsb),
            "local" | "fixed" => Ok(DriveKind::LocalDisk),
            other => Err(Error::InvalidInput(format!(
                "invalid drive kind '{other}' (expected: network, usb, local)"
            ))),
        }
    }
}

/// Complete persistent configuration for one cloud drive mount.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveConfig {
    pub id: String,
    pub label: String,
    pub provider_id: String,
    /// Drive letter on Windows (e.g. `"G"`), or mount subpath name on Unix.
    pub drive_letter: String,
    pub kind: DriveKind,
    pub endpoint: String,
    pub bucket: String,
    pub region: String,
    pub remote_path: String,
    pub username: String,
    pub read_only: bool,
    pub path_style: bool,
    pub auto_reconnect: bool,
    pub mount_at_login: bool,
    pub background_service: bool,
    pub file_locking: bool,
    pub public_links: bool,
    pub logo_on_drive: bool,
    pub cache_ttl_secs: u32,
    pub cache_max_mb: u32,
    /// 0 = unlimited.
    pub bandwidth_kbps: u32,
    pub proxy_url: String,
}

impl DriveConfig {
    pub fn new(id: String, label: String, provider_id: String, drive_letter: String) -> Result<Self> {
        let spec = find_provider(&provider_id)
            .ok_or_else(|| Error::NotFound(format!("unknown provider '{provider_id}'")))?;
        let cfg = Self {
            id,
            label,
            provider_id: spec.id.to_string(),
            drive_letter: normalize_letter(&drive_letter)?,
            kind: DriveKind::Network,
            endpoint: spec.default_endpoint.to_string(),
            bucket: String::new(),
            region: "us-east-1".to_string(),
            remote_path: "/".to_string(),
            username: String::new(),
            read_only: false, // Writable mounts are FREE in mountlet!
            path_style: matches!(spec.id, "minio" | "ceph" | "garage"),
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
        };
        cfg.validate()?;
        Ok(cfg)
    }

    pub fn validate(&self) -> Result<()> {
        validate_id(&self.id)?;
        if find_provider(&self.provider_id).is_none() {
            return Err(Error::Config(format!("unknown provider '{}'", self.provider_id)));
        }
        let _ = normalize_letter(&self.drive_letter)?;
        Ok(())
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\"id\":\"{}\",\"label\":\"{}\",\"provider_id\":\"{}\",\"drive_letter\":\"{}\",\"kind\":\"{}\",\"endpoint\":\"{}\",\"bucket\":\"{}\",\"region\":\"{}\",\"remote_path\":\"{}\",\"username\":\"{}\",\"read_only\":{},\"path_style\":{},\"auto_reconnect\":{},\"mount_at_login\":{},\"background_service\":{},\"file_locking\":{},\"public_links\":{},\"logo_on_drive\":{},\"cache_ttl_secs\":{},\"cache_max_mb\":{},\"bandwidth_kbps\":{},\"proxy_url\":\"{}\"}}",
            json_escape(&self.id),
            json_escape(&self.label),
            json_escape(&self.provider_id),
            json_escape(&self.drive_letter),
            self.kind.as_str(),
            json_escape(&self.endpoint),
            json_escape(&self.bucket),
            json_escape(&self.region),
            json_escape(&self.remote_path),
            json_escape(&self.username),
            self.read_only,
            self.path_style,
            self.auto_reconnect,
            self.mount_at_login,
            self.background_service,
            self.file_locking,
            self.public_links,
            self.logo_on_drive,
            self.cache_ttl_secs,
            self.cache_max_mb,
            self.bandwidth_kbps,
            json_escape(&self.proxy_url),
        )
    }

    pub fn to_section_toml(&self) -> String {
        format!(
            "[[drive]]\n\
             id = \"{}\"\n\
             label = \"{}\"\n\
             provider_id = \"{}\"\n\
             drive_letter = \"{}\"\n\
             kind = \"{}\"\n\
             endpoint = \"{}\"\n\
             bucket = \"{}\"\n\
             region = \"{}\"\n\
             remote_path = \"{}\"\n\
             username = \"{}\"\n\
             read_only = {}\n\
             path_style = {}\n\
             auto_reconnect = {}\n\
             mount_at_login = {}\n\
             background_service = {}\n\
             file_locking = {}\n\
             public_links = {}\n\
             logo_on_drive = {}\n\
             cache_ttl_secs = {}\n\
             cache_max_mb = {}\n\
             bandwidth_kbps = {}\n\
             proxy_url = \"{}\"\n",
            self.id,
            self.label.replace('"', ""),
            self.provider_id,
            self.drive_letter,
            self.kind.as_str(),
            self.endpoint,
            self.bucket,
            self.region,
            self.remote_path,
            self.username,
            self.read_only,
            self.path_style,
            self.auto_reconnect,
            self.mount_at_login,
            self.background_service,
            self.file_locking,
            self.public_links,
            self.logo_on_drive,
            self.cache_ttl_secs,
            self.cache_max_mb,
            self.bandwidth_kbps,
            self.proxy_url,
        )
    }
}

pub fn normalize_letter(s: &str) -> Result<String> {
    let trimmed = s.trim().trim_end_matches(':').to_ascii_uppercase();
    if trimmed.len() == 1 && trimmed.as_bytes()[0].is_ascii_uppercase() {
        Ok(trimmed)
    } else {
        Err(Error::InvalidInput(format!(
            "invalid drive letter '{s}' (expected single letter A-Z)"
        )))
    }
}

pub fn validate_id(id: &str) -> Result<()> {
    if id.is_empty() || id.len() > 48 {
        return Err(Error::InvalidInput("drive id must be 1..=48 characters".into()));
    }
    if !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err(Error::InvalidInput(format!(
            "invalid drive id '{id}' (use letters, digits, '-' or '_')"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_free_writable_mount() {
        let d = DriveConfig::new("my-r2".into(), "Cloudflare R2".into(), "cloudflare-r2".into(), "r:".into()).unwrap();
        assert_eq!(d.drive_letter, "R");
        assert!(!d.read_only);
        assert!(d.auto_reconnect);
    }
}
