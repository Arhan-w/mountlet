//! S3-compatible endpoint resolver supporting all 25 object storage providers.

use crate::config::DriveConfig;

/// Resolves endpoint templates (`{region}`, `{account}`, `{namespace}`) and
/// builds a path-style or virtual-host URL for the configured bucket.
pub fn resolve_endpoint(cfg: &DriveConfig) -> String {
    let mut url = cfg.endpoint.trim_end_matches('/').to_string();
    let region = if cfg.region.is_empty() { "us-east-1" } else { &cfg.region };
    url = url.replace("{region}", region);
    let acct = if cfg.username.is_empty() { "account" } else { &cfg.username };
    url = url.replace("{account}", acct);
    url = url.replace("{namespace}", acct);

    if cfg.bucket.is_empty() {
        return url;
    }

    if cfg.path_style {
        format!("{url}/{}", cfg.bucket)
    } else if let Some((scheme, rest)) = url.split_once("://") {
        format!("{scheme}://{}.{}", cfg.bucket, rest)
    } else {
        format!("{url}/{}", cfg.bucket)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_virtual_host_and_path_style_s3_urls() {
        let mut aws = DriveConfig::new("a".into(), "AWS".into(), "aws-s3".into(), "S".into()).unwrap();
        aws.region = "ap-south-1".into();
        aws.bucket = "my-bucket".into();
        assert_eq!(
            resolve_endpoint(&aws),
            "https://my-bucket.s3.ap-south-1.amazonaws.com"
        );

        let mut minio = DriveConfig::new("m".into(), "MinIO".into(), "minio".into(), "M".into()).unwrap();
        minio.bucket = "backups".into();
        assert_eq!(resolve_endpoint(&minio), "http://127.0.0.1:9000/backups");
    }
}
