//! Complete registry of all 47 cloud, enterprise, S3-compatible object storage,
//! and standard protocol providers — all unlocked free with no subscription.

use crate::json_escape;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Personal,
    Enterprise,
    ObjectS3,
    Protocol,
}

impl Category {
    pub fn as_str(self) -> &'static str {
        match self {
            Category::Personal => "personal",
            Category::Enterprise => "enterprise",
            Category::ObjectS3 => "s3-object",
            Category::Protocol => "protocol",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Category::Personal => "Personal Cloud",
            Category::Enterprise => "Enterprise & Suite",
            Category::ObjectS3 => "S3 & Object Storage",
            Category::Protocol => "Protocols & NAS",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    OAuth2Rest,
    S3,
    AzureBlob,
    WebDav,
    Sftp,
    Ftp,
    MegaE2ee,
    FilenE2ee,
    Lsaf,
}

impl Protocol {
    pub fn as_str(self) -> &'static str {
        match self {
            Protocol::OAuth2Rest => "oauth2-rest",
            Protocol::S3 => "s3",
            Protocol::AzureBlob => "azure-blob",
            Protocol::WebDav => "webdav",
            Protocol::Sftp => "sftp",
            Protocol::Ftp => "ftp",
            Protocol::MegaE2ee => "mega-e2ee",
            Protocol::FilenE2ee => "filen-e2ee",
            Protocol::Lsaf => "lsaf-webdav",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthKind {
    OAuth2,
    AccessKey,
    UserPass,
    SshKeyOrPass,
    Token,
}

impl AuthKind {
    pub fn as_str(self) -> &'static str {
        match self {
            AuthKind::OAuth2 => "oauth2",
            AuthKind::AccessKey => "access-key",
            AuthKind::UserPass => "user-pass",
            AuthKind::SshKeyOrPass => "ssh-key-or-pass",
            AuthKind::Token => "token",
        }
    }
}

/// Static descriptor for a supported storage provider.
#[derive(Debug, Clone, Copy)]
pub struct ProviderSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub category: Category,
    pub protocol: Protocol,
    pub auth: AuthKind,
    pub default_endpoint: &'static str,
    pub rclone_type: &'static str,
    pub native_probe: bool,
    pub notes: &'static str,
}

impl ProviderSpec {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"id\":\"{}\",\"name\":\"{}\",\"category\":\"{}\",\"category_label\":\"{}\",\"protocol\":\"{}\",\"auth\":\"{}\",\"default_endpoint\":\"{}\",\"rclone_type\":\"{}\",\"native_probe\":{},\"free\":true,\"notes\":\"{}\"}}",
            json_escape(self.id),
            json_escape(self.name),
            self.category.as_str(),
            json_escape(self.category.label()),
            self.protocol.as_str(),
            self.auth.as_str(),
            json_escape(self.default_endpoint),
            json_escape(self.rclone_type),
            self.native_probe,
            json_escape(self.notes),
        )
    }
}

/// All 47 requested providers — zero paid/Pro gates.
pub const PROVIDERS: &[ProviderSpec] = &[
    // --- Personal Cloud (13) ---
    ProviderSpec { id: "google-drive", name: "Google Drive", category: Category::Personal, protocol: Protocol::OAuth2Rest, auth: AuthKind::OAuth2, default_endpoint: "https://www.googleapis.com/drive/v3", rclone_type: "drive", native_probe: false, notes: "Free read/write, Shared Drives & shortcuts supported." },
    ProviderSpec { id: "onedrive", name: "OneDrive", category: Category::Personal, protocol: Protocol::OAuth2Rest, auth: AuthKind::OAuth2, default_endpoint: "https://graph.microsoft.com/v1.0/me/drive", rclone_type: "onedrive", native_probe: false, notes: "Microsoft Graph personal & family drives." },
    ProviderSpec { id: "dropbox", name: "Dropbox", category: Category::Personal, protocol: Protocol::OAuth2Rest, auth: AuthKind::OAuth2, default_endpoint: "https://api.dropboxapi.com/2", rclone_type: "dropbox", native_probe: false, notes: "Full read/write & team folders." },
    ProviderSpec { id: "pcloud", name: "pCloud", category: Category::Personal, protocol: Protocol::WebDav, auth: AuthKind::UserPass, default_endpoint: "https://webdav.pcloud.com", rclone_type: "pcloud", native_probe: true, notes: "Native WebDAV probe + EU/US endpoints." },
    ProviderSpec { id: "mega", name: "MEGA", category: Category::Personal, protocol: Protocol::MegaE2ee, auth: AuthKind::UserPass, default_endpoint: "https://g.api.mega.co.nz", rclone_type: "mega", native_probe: false, notes: "End-to-end encrypted consumer MEGA drive." },
    ProviderSpec { id: "box", name: "Box", category: Category::Personal, protocol: Protocol::WebDav, auth: AuthKind::OAuth2, default_endpoint: "https://dav.box.com/dav", rclone_type: "box", native_probe: true, notes: "Box API or WebDAV endpoint." },
    ProviderSpec { id: "yandex-disk", name: "Yandex Disk", category: Category::Personal, protocol: Protocol::WebDav, auth: AuthKind::UserPass, default_endpoint: "https://webdav.yandex.com", rclone_type: "yandex", native_probe: true, notes: "Native WebDAV with app password." },
    ProviderSpec { id: "mailru", name: "Mail.ru Cloud", category: Category::Personal, protocol: Protocol::WebDav, auth: AuthKind::UserPass, default_endpoint: "https://webdav.cloud.mail.ru", rclone_type: "mailru", native_probe: true, notes: "Native WebDAV with external app password." },
    ProviderSpec { id: "koofr", name: "Koofr", category: Category::Personal, protocol: Protocol::WebDav, auth: AuthKind::UserPass, default_endpoint: "https://app.koofr.net/dav/Koofr", rclone_type: "koofr", native_probe: true, notes: "Privacy-focused EU cloud via WebDAV." },
    ProviderSpec { id: "ulozto", name: "Uloz.to", category: Category::Personal, protocol: Protocol::OAuth2Rest, auth: AuthKind::Token, default_endpoint: "https://apis.uloz.to", rclone_type: "ulozto", native_probe: false, notes: "API key / token authentication." },
    ProviderSpec { id: "opendrive", name: "OpenDrive", category: Category::Personal, protocol: Protocol::WebDav, auth: AuthKind::UserPass, default_endpoint: "https://webdav.opendrive.com", rclone_type: "opendrive", native_probe: true, notes: "Native WebDAV endpoint." },
    ProviderSpec { id: "filen", name: "Filen", category: Category::Personal, protocol: Protocol::FilenE2ee, auth: AuthKind::UserPass, default_endpoint: "https://gateway.filen.io", rclone_type: "filen", native_probe: false, notes: "Zero-knowledge E2EE cloud storage." },
    ProviderSpec { id: "sugarsync", name: "SugarSync", category: Category::Personal, protocol: Protocol::OAuth2Rest, auth: AuthKind::Token, default_endpoint: "https://api.sugarsync.com", rclone_type: "sugarsync", native_probe: false, notes: "REST API token sync drive." },

    // --- Enterprise & Suite (5) ---
    ProviderSpec { id: "google-workspace", name: "Google Workspace", category: Category::Enterprise, protocol: Protocol::OAuth2Rest, auth: AuthKind::OAuth2, default_endpoint: "https://www.googleapis.com/drive/v3", rclone_type: "drive", native_probe: false, notes: "Shared Drives & domain-wide team drives (free!)." },
    ProviderSpec { id: "microsoft-365", name: "Microsoft 365", category: Category::Enterprise, protocol: Protocol::OAuth2Rest, auth: AuthKind::OAuth2, default_endpoint: "https://graph.microsoft.com/v1.0/me/drive", rclone_type: "onedrive", native_probe: false, notes: "OneDrive for Business with writable mounts free." },
    ProviderSpec { id: "sharepoint", name: "SharePoint", category: Category::Enterprise, protocol: Protocol::OAuth2Rest, auth: AuthKind::OAuth2, default_endpoint: "https://graph.microsoft.com/v1.0/sites", rclone_type: "onedrive", native_probe: false, notes: "Document libraries & site drives (free!)." },
    ProviderSpec { id: "directcloud", name: "DirectCloud", category: Category::Enterprise, protocol: Protocol::WebDav, auth: AuthKind::UserPass, default_endpoint: "https://dav.directcloud.jp", rclone_type: "webdav", native_probe: true, notes: "Enterprise Japanese cloud via WebDAV." },
    ProviderSpec { id: "sas-lsaf", name: "SAS LSAF", category: Category::Enterprise, protocol: Protocol::Lsaf, auth: AuthKind::UserPass, default_endpoint: "https://lsaf.example.com/lsaf/webdav/repo", rclone_type: "webdav", native_probe: true, notes: "SAS Life Science Analytics Framework WebDAV repository." },

    // --- S3 & Object Storage (25) ---
    ProviderSpec { id: "aws-s3", name: "AWS S3", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://s3.{region}.amazonaws.com", rclone_type: "s3", native_probe: true, notes: "Standard S3 virtual-host or path style." },
    ProviderSpec { id: "azure-blob", name: "Azure Blob Storage", category: Category::ObjectS3, protocol: Protocol::AzureBlob, auth: AuthKind::AccessKey, default_endpoint: "https://{account}.blob.core.windows.net", rclone_type: "azureblob", native_probe: false, notes: "Account key or SAS token." },
    ProviderSpec { id: "gcp-storage", name: "GCP Cloud Storage", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://storage.googleapis.com", rclone_type: "google cloud storage", native_probe: true, notes: "Native GCS or S3 HMAC interoperability." },
    ProviderSpec { id: "alibaba-oss", name: "Alibaba Cloud OSS", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://oss-{region}.aliyuncs.com", rclone_type: "s3", native_probe: true, notes: "S3-compatible Alibaba OSS." },
    ProviderSpec { id: "backblaze-b2", name: "Backblaze B2", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://s3.{region}.backblazeb2.com", rclone_type: "b2", native_probe: true, notes: "Native B2 or S3-compatible endpoint." },
    ProviderSpec { id: "cloudflare-r2", name: "Cloudflare R2", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://{account}.r2.cloudflarestorage.com", rclone_type: "s3", native_probe: true, notes: "Zero-egress S3-compatible storage." },
    ProviderSpec { id: "digitalocean-spaces", name: "DigitalOcean Spaces", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://{region}.digitaloceanspaces.com", rclone_type: "s3", native_probe: true, notes: "S3-compatible Spaces." },
    ProviderSpec { id: "ibm-cos", name: "IBM Cloud Object Storage", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://s3.{region}.cloud-object-storage.appdomain.cloud", rclone_type: "s3", native_probe: true, notes: "IBM COS S3 API." },
    ProviderSpec { id: "oracle-os", name: "Oracle Cloud Object Storage", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://{namespace}.compat.objectstorage.{region}.oraclecloud.com", rclone_type: "s3", native_probe: true, notes: "Oracle S3 Compatibility API." },
    ProviderSpec { id: "idrive-e2", name: "IDrive e2", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://{region}.idrivee2.com", rclone_type: "s3", native_probe: true, notes: "S3-compatible hot cloud storage." },
    ProviderSpec { id: "wasabi", name: "Wasabi", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://s3.{region}.wasabisys.com", rclone_type: "s3", native_probe: true, notes: "Hot S3-compatible object storage." },
    ProviderSpec { id: "cloudian", name: "Cloudian", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://s3.cloudian.local", rclone_type: "s3", native_probe: true, notes: "Self-hosted HyperStore S3." },
    ProviderSpec { id: "minio", name: "MinIO", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "http://127.0.0.1:9000", rclone_type: "s3", native_probe: true, notes: "Self-hosted high-speed S3 (path-style)." },
    ProviderSpec { id: "tencent-cos", name: "Tencent Cloud COS", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://cos.{region}.myqcloud.com", rclone_type: "s3", native_probe: true, notes: "S3-compatible Tencent COS." },
    ProviderSpec { id: "ncp", name: "NCP Object Storage", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://kr.object.ncloudstorage.com", rclone_type: "s3", native_probe: true, notes: "Naver Cloud Platform S3 endpoint." },
    ProviderSpec { id: "nhn", name: "NHN Cloud Object Storage", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://kr1-api-object-storage.nhncloudservice.com", rclone_type: "s3", native_probe: true, notes: "NHN Cloud S3-compatible storage." },
    ProviderSpec { id: "linode", name: "Linode Object Storage", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://{region}.linodeobjects.com", rclone_type: "s3", native_probe: true, notes: "Akamai / Linode S3 storage." },
    ProviderSpec { id: "storj", name: "Storj", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://gateway.storjshare.io", rclone_type: "s3", native_probe: true, notes: "Decentralized encrypted S3 gateway." },
    ProviderSpec { id: "dreamhost", name: "DreamHost DreamObjects", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://objects-us-east-1.dream.io", rclone_type: "s3", native_probe: true, notes: "DreamObjects S3 API." },
    ProviderSpec { id: "leviia", name: "Leviia", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://s3.leviia.com", rclone_type: "s3", native_probe: true, notes: "Sovereign EU S3-compatible storage." },
    ProviderSpec { id: "ionos", name: "IONOS Object Storage", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://s3-{region}.ionoscloud.com", rclone_type: "s3", native_probe: true, notes: "IONOS S3-compatible storage." },
    ProviderSpec { id: "synology-c2", name: "Synology C2", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://s3.{region}.synologyc2.net", rclone_type: "s3", native_probe: true, notes: "Synology C2 Object Storage (S3)." },
    ProviderSpec { id: "ceph", name: "Ceph", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "http://ceph-rgw.local:7480", rclone_type: "s3", native_probe: true, notes: "Ceph RADOS Gateway (path-style S3)." },
    ProviderSpec { id: "mega-s4", name: "MEGA S4", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "https://s3.{region}.s4.mega.io", rclone_type: "s3", native_probe: true, notes: "MEGA S4 S3-compatible object storage." },
    ProviderSpec { id: "garage", name: "Garage", category: Category::ObjectS3, protocol: Protocol::S3, auth: AuthKind::AccessKey, default_endpoint: "http://127.0.0.1:3900", rclone_type: "s3", native_probe: true, notes: "Self-hosted geo-distributed Rust S3 store." },

    // --- Standard Protocols & NAS (4) ---
    ProviderSpec { id: "nextcloud", name: "Nextcloud", category: Category::Protocol, protocol: Protocol::WebDav, auth: AuthKind::UserPass, default_endpoint: "https://cloud.example.com/remote.php/dav/files/{user}", rclone_type: "webdav", native_probe: true, notes: "Native WebDAV client + Windows net use support." },
    ProviderSpec { id: "webdav", name: "WebDAV", category: Category::Protocol, protocol: Protocol::WebDav, auth: AuthKind::UserPass, default_endpoint: "https://dav.example.com", rclone_type: "webdav", native_probe: true, notes: "Native HTTP PROPFIND/OPTIONS client + net use." },
    ProviderSpec { id: "sftp", name: "SFTP", category: Category::Protocol, protocol: Protocol::Sftp, auth: AuthKind::SshKeyOrPass, default_endpoint: "sftp://host:22/path", rclone_type: "sftp", native_probe: true, notes: "SSH/SFTP with key or password auth." },
    ProviderSpec { id: "ftp", name: "FTP", category: Category::Protocol, protocol: Protocol::Ftp, auth: AuthKind::UserPass, default_endpoint: "ftp://host:21/", rclone_type: "ftp", native_probe: true, notes: "Native RFC 959 FTP probe & writable mount." },
];

/// Looks up a provider by id or case-insensitive display name.
pub fn find_provider(query: &str) -> Option<&'static ProviderSpec> {
    let q = query.trim().to_ascii_lowercase();
    PROVIDERS
        .iter()
        .find(|p| p.id == q || p.name.to_ascii_lowercase() == q)
}

/// Filters providers by optional category string and search substring.
pub fn filter_providers(category: Option<&str>, search: Option<&str>) -> Vec<&'static ProviderSpec> {
    let cat = category.map(|s| s.trim().to_ascii_lowercase());
    let q = search.map(|s| s.trim().to_ascii_lowercase());
    PROVIDERS
        .iter()
        .filter(|p| {
            let cat_ok = match cat.as_deref() {
                None | Some("") | Some("all") => true,
                Some(c) => p.category.as_str() == c,
            };
            let q_ok = match q.as_deref() {
                None | Some("") => true,
                Some(s) => {
                    p.id.contains(s)
                        || p.name.to_ascii_lowercase().contains(s)
                        || p.protocol.as_str().contains(s)
                        || p.notes.to_ascii_lowercase().contains(s)
                }
            };
            cat_ok && q_ok
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn contains_all_47_unique_providers() {
        assert_eq!(PROVIDERS.len(), 47);
        let ids: HashSet<&str> = PROVIDERS.iter().map(|p| p.id).collect();
        assert_eq!(ids.len(), 47);
        for req in [
            "google-drive", "onedrive", "dropbox", "pcloud", "mega", "box", "yandex-disk",
            "mailru", "google-workspace", "microsoft-365", "sharepoint", "aws-s3", "azure-blob",
            "gcp-storage", "alibaba-oss", "backblaze-b2", "cloudflare-r2", "digitalocean-spaces",
            "ibm-cos", "oracle-os", "idrive-e2", "wasabi", "cloudian", "minio", "tencent-cos",
            "directcloud", "ncp", "nhn", "koofr", "ulozto", "opendrive", "linode", "storj",
            "filen", "sugarsync", "dreamhost", "leviia", "ionos", "synology-c2", "ceph",
            "mega-s4", "garage", "nextcloud", "webdav", "sftp", "ftp", "sas-lsaf",
        ] {
            assert!(find_provider(req).is_some(), "missing provider: {req}");
        }
    }
}
