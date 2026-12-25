//! Native zero-dependency WebDAV client (`OPTIONS` / `PROPFIND`) + XML entry parser.

use crate::{Error, Result};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

/// Single file or directory parsed from a WebDAV `PROPFIND` XML response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DavEntry {
    pub href: String,
    pub display_name: String,
    pub is_collection: bool,
    pub size_bytes: u64,
}

/// Parses `<d:href>`, `<d:displayname>`, `<d:getcontentlength>`, and `<d:collection/>`
/// from standard WebDAV multistatus XML (namespace-prefix agnostic).
pub fn parse_propfind_xml(xml: &str) -> Vec<DavEntry> {
    let mut entries = Vec::new();
    let lower = xml.to_ascii_lowercase();
    let mut pos = 0;

    while let Some(rel_start) = lower[pos..].find("response>") {
        let start = pos + rel_start;
        // Look for matching closing tag (</d:response> or </response>)
        let Some(rel_end) = lower[start..].find("response>") else {
            break;
        };
        let search_after = start + rel_end + 9;
        let Some(close_rel) = lower[search_after..].find("response>") else {
            break;
        };
        let block = &xml[start..search_after + close_rel];
        let block_l = &lower[start..search_after + close_rel];

        let href = extract_tag_value(block, block_l, "href").unwrap_or_default();
        if !href.is_empty() {
            let display_name = extract_tag_value(block, block_l, "displayname")
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| {
                    href.trim_end_matches('/')
                        .rsplit('/')
                        .next()
                        .unwrap_or(&href)
                        .to_string()
                });
            let size_bytes = extract_tag_value(block, block_l, "getcontentlength")
                .and_then(|s| s.trim().parse::<u64>().ok())
                .unwrap_or(0);
            let is_collection =
                block_l.contains(":collection") || block_l.contains("<collection");
            entries.push(DavEntry {
                href,
                display_name,
                is_collection,
                size_bytes,
            });
        }
        pos = search_after + close_rel + 9;
    }
    entries
}

/// Sends a real HTTP/1.1 `OPTIONS` probe to a plain `http://` WebDAV endpoint.
pub fn probe_http_webdav(url: &str) -> Result<String> {
    let Some(rest) = url.strip_prefix("http://") else {
        return Err(Error::Network(
            "native probe supports plain http:// directly; use rclone/WinFsp WebDAV for TLS https:// endpoints".into(),
        ));
    };
    let (host_port, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    let addr = if host_port.contains(':') {
        host_port.to_string()
    } else {
        format!("{host_port}:80")
    };
    let mut stream = TcpStream::connect(&addr)
        .map_err(|e| Error::Network(format!("connect {addr}: {e}")))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let req = format!(
        "OPTIONS {path} HTTP/1.1\r\nHost: {host_port}\r\nUser-Agent: mountlet/0.1\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(req.as_bytes())?;
    let mut resp = String::new();
    let _ = stream.read_to_string(&mut resp);
    let first = resp.lines().next().unwrap_or("(empty response)");
    Ok(first.to_string())
}

fn extract_tag_value(orig: &str, lower: &str, tag: &str) -> Option<String> {
    let open_needle = format!("{tag}>");
    let start_pos = lower.find(&open_needle)? + open_needle.len();
    let close_needle = format!("</");
    let rel_close = lower[start_pos..].find(&close_needle)?;
    Some(orig[start_pos..start_pos + rel_close].trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multistatus_webdav_xml() {
        let xml = r#"<D:multistatus xmlns:D="DAV:">
          <D:response>
            <D:href>/dav/docs/</D:href>
            <D:propstat><D:prop>
              <D:displayname>docs</D:displayname>
              <D:resourcetype><D:collection/></D:resourcetype>
            </D:prop></D:propstat>
          </D:response>
          <D:response>
            <D:href>/dav/notes.txt</D:href>
            <D:propstat><D:prop>
              <D:displayname>notes.txt</D:displayname>
              <D:getcontentlength>4096</D:getcontentlength>
            </D:prop></D:propstat>
          </D:response>
        </D:multistatus>"#;
        let items = parse_propfind_xml(xml);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].display_name, "docs");
        assert!(items[0].is_collection);
        assert_eq!(items[1].display_name, "notes.txt");
        assert_eq!(items[1].size_bytes, 4096);
        assert!(!items[1].is_collection);
    }
}
