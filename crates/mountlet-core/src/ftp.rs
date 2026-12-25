//! Native zero-dependency RFC 959 FTP banner/reachability probe client.

use crate::{Error, Result};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::time::Duration;

/// Connects to an FTP server (`host` or `host:port`), reads its `220` greeting,
/// and sends `QUIT` cleanly.
pub fn probe_ftp(endpoint: &str) -> Result<String> {
    let trimmed = endpoint
        .trim()
        .strip_prefix("ftp://")
        .unwrap_or(endpoint.trim());
    let host_port = trimmed.split('/').next().unwrap_or(trimmed);
    let addr = if host_port.contains(':') {
        host_port.to_string()
    } else {
        format!("{host_port}:21")
    };

    let mut stream = TcpStream::connect(&addr)
        .map_err(|e| Error::Network(format!("FTP connect {addr}: {e}")))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    let _ = reader.read_line(&mut line)?;
    let _ = stream.write_all(b"QUIT\r\n");
    let greeting = line.trim().to_string();
    if greeting.is_empty() {
        return Err(Error::Network(format!("no FTP banner from {addr}")));
    }
    Ok(greeting)
}
