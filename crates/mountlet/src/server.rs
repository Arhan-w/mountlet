//! Zero-dependency local HTTP Control Center server & REST API for **mountlet**.

use crate::cli::{execute_mount, execute_unmount, launch_auth, launch_install_rclone, probe_drive, VERSION};
use mountlet_core::config::{DriveConfig, DriveKind};
use mountlet_core::daemon::{load_live_mounts, rclone_remote_exists};
use mountlet_core::doctor::run_doctor;
use mountlet_core::icon::{apply_drive_icon, clear_drive_icon, encode_ico, encode_png, ensure_logo_assets, LOGO_SVG};
use mountlet_core::mount::build_mount_plan;
use mountlet_core::providers::filter_providers;
use mountlet_core::store::{add_drive, get_drive, load_drives, remove_drive, save_drives, update_drive};
use mountlet_core::{json_escape, Error, Result};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

const INDEX_HTML: &str = include_str!("../../../ui/index.html");

/// Binds to `bind:port` and serves the Apple HIG Control Center + REST API.
pub fn serve(bind: &str, port: u16, on_ready: impl FnOnce(u16)) -> Result<()> {
    let listener = TcpListener::bind(format!("{bind}:{port}"))
        .or_else(|_| TcpListener::bind(format!("{bind}:0")))
        .map_err(|e| Error::Network(format!("failed to bind HTTP server: {e}")))?;
    let actual_port = listener.local_addr()?.port();
    on_ready(actual_port);

    for incoming in listener.incoming() {
        let Ok(stream) = incoming else {
            continue;
        };
        thread::spawn(move || {
            let _ = handle_client(stream);
        });
    }
    Ok(())
}

fn handle_client(mut stream: TcpStream) -> Result<()> {
    let mut buf = vec![0u8; 65536];
    let n = stream.read(&mut buf)?;
    if n == 0 {
        return Ok(());
    }
    let req = String::from_utf8_lossy(&buf[..n]);
    let mut lines = req.lines();
    let Some(first) = lines.next() else {
        return Ok(());
    };
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let raw_target = parts.next().unwrap_or("/");
    let (path, query) = match raw_target.split_once('?') {
        Some((p, q)) => (p, q),
        None => (raw_target, ""),
    };
    let body = req.split_once("\r\n\r\n").map(|(_, b)| b).unwrap_or("");
    let params = parse_params(query, body);

    match (method, path) {
        ("GET", "/") | ("GET", "/index.html") => {
            respond_bytes(&mut stream, "200 OK", "text/html; charset=utf-8", INDEX_HTML.as_bytes())
        }
        ("GET", "/logo.svg") => {
            respond_bytes(&mut stream, "200 OK", "image/svg+xml", LOGO_SVG.as_bytes())
        }
        ("GET", "/logo.png") => {
            let png = encode_png(128);
            respond_bytes(&mut stream, "200 OK", "image/png", &png)
        }
        ("GET", "/logo.ico") | ("GET", "/favicon.ico") => {
            let ico = encode_ico(&[16, 32, 48]);
            respond_bytes(&mut stream, "200 OK", "image/x-icon", &ico)
        }
        ("GET", "/api/health") => respond_json(
            &mut stream,
            "200 OK",
            &format!(
                "{{\"ok\":true,\"name\":\"mountlet\",\"version\":\"{VERSION}\",\"free\":true,\"providers\":47}}"
            ),
        ),
        ("GET", "/api/doctor") => respond_json(&mut stream, "200 OK", &run_doctor().to_json()),
        ("GET", "/api/letters") => {
            let host = run_doctor();
            let list = host
                .free_drive_letters
                .iter()
                .map(|l| format!("\"{l}\""))
                .collect::<Vec<_>>()
                .join(",");
            respond_json(&mut stream, "200 OK", &format!("{{\"letters\":[{list}]}}"))
        }
        ("GET", "/api/providers") => {
            let cat = params.get("category").map(String::as_str);
            let search = params.get("search").map(String::as_str);
            let items = filter_providers(cat, search)
                .into_iter()
                .map(|p| p.to_json())
                .collect::<Vec<_>>()
                .join(",");
            respond_json(&mut stream, "200 OK", &format!("{{\"providers\":[{items}]}}"))
        }
        ("GET", "/api/drives") => match load_drives() {
            Ok(drives) => {
                let live = load_live_mounts();
                let host = run_doctor();
                let items = drives
                    .iter()
                    .map(|d| {
                        let m = live.iter().find(|x| x.id == d.id);
                        let mounted = m.is_some();
                        let pid = m.map(|x| x.pid).unwrap_or(0);
                        let signed_in = host
                            .rclone
                            .as_deref()
                            .map(|bin| rclone_remote_exists(bin, &d.id))
                            .unwrap_or(false);
                        let base = d.to_json();
                        let trimmed = base.trim_end_matches('}');
                        format!(
                            "{trimmed},\"mounted\":{mounted},\"pid\":{pid},\"signed_in\":{signed_in}}}"
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                respond_json(&mut stream, "200 OK", &format!("{{\"drives\":[{items}]}}"))
            }
            Err(e) => respond_error(&mut stream, "500 Internal Server Error", &e.to_string()),
        },
        ("POST", "/api/drives/auth") => {
            let Some(id) = params.get("id") else {
                return respond_error(&mut stream, "400 Bad Request", "missing id");
            };
            match get_drive(id) {
                Ok(cfg) => match launch_auth(&cfg) {
                    Ok(msg) => respond_json(
                        &mut stream,
                        "200 OK",
                        &format!("{{\"ok\":true,\"message\":\"{}\"}}", json_escape(&msg)),
                    ),
                    Err(e) => respond_json(
                        &mut stream,
                        "200 OK",
                        &format!("{{\"ok\":false,\"message\":\"{}\"}}", json_escape(&e.to_string())),
                    ),
                },
                Err(e) => respond_error(&mut stream, "404 Not Found", &e.to_string()),
            }
        }
        ("POST", "/api/rclone/install") => match launch_install_rclone() {
            Ok(msg) => respond_json(
                &mut stream,
                "200 OK",
                &format!("{{\"ok\":true,\"message\":\"{}\"}}", json_escape(&msg)),
            ),
            Err(e) => respond_json(
                &mut stream,
                "200 OK",
                &format!("{{\"ok\":false,\"message\":\"{}\"}}", json_escape(&e.to_string())),
            ),
        },
        ("POST", "/api/drives/mount-all") => match load_drives() {
            Ok(drives) => {
                let mut ok_n = 0usize;
                let mut fail_n = 0usize;
                for d in &drives {
                    if execute_mount(d, false).is_ok() { ok_n += 1; } else { fail_n += 1; }
                }
                respond_json(
                    &mut stream,
                    "200 OK",
                    &format!("{{\"ok\":true,\"message\":\"Mounted {ok_n} drive(s), {fail_n} skipped/failed.\"}}"),
                )
            }
            Err(e) => respond_error(&mut stream, "500 Internal Server Error", &e.to_string()),
        },
        ("POST", "/api/drives/unmount-all") => match load_drives() {
            Ok(drives) => {
                let mut n = 0usize;
                for d in &drives {
                    if execute_unmount(d, false).is_ok() { n += 1; }
                }
                respond_json(
                    &mut stream,
                    "200 OK",
                    &format!("{{\"ok\":true,\"message\":\"Unmounted {n} drive(s).\"}}"),
                )
            }
            Err(e) => respond_error(&mut stream, "500 Internal Server Error", &e.to_string()),
        },
        ("POST", "/api/drives") => handle_add_drive(&mut stream, &params),
        ("POST", "/api/drives/update") => handle_update_drive(&mut stream, &params),
        ("POST", "/api/drives/remove") => {
            let Some(id) = params.get("id") else {
                return respond_error(&mut stream, "400 Bad Request", "missing id");
            };
            match remove_drive(id) {
                Ok(removed) => {
                    let _ = clear_drive_icon(&removed.drive_letter);
                    respond_json(
                        &mut stream,
                        "200 OK",
                        &format!("{{\"ok\":true,\"removed\":\"{}\"}}", json_escape(id)),
                    )
                }
                Err(e) => respond_error(&mut stream, "404 Not Found", &e.to_string()),
            }
        }
        ("POST", "/api/drives/test") => {
            let Some(id) = params.get("id") else {
                return respond_error(&mut stream, "400 Bad Request", "missing id");
            };
            match get_drive(id) {
                Ok(cfg) => {
                    let (ok, msg) = probe_drive(&cfg);
                    respond_json(
                        &mut stream,
                        "200 OK",
                        &format!("{{\"ok\":{ok},\"message\":\"{}\"}}", json_escape(&msg)),
                    )
                }
                Err(e) => respond_error(&mut stream, "404 Not Found", &e.to_string()),
            }
        }
        ("GET", "/api/drives/mount-cmd") => {
            let Some(id) = params.get("id") else {
                return respond_error(&mut stream, "400 Bad Request", "missing id");
            };
            match get_drive(id) {
                Ok(cfg) => {
                    let plan = build_mount_plan(&cfg, &run_doctor());
                    respond_json(&mut stream, "200 OK", &plan.to_json())
                }
                Err(e) => respond_error(&mut stream, "404 Not Found", &e.to_string()),
            }
        }
        ("POST", "/api/drives/mount") => {
            let Some(id) = params.get("id") else {
                return respond_error(&mut stream, "400 Bad Request", "missing id");
            };
            match get_drive(id) {
                Ok(cfg) => match execute_mount(&cfg, false) {
                    Ok((plan, msg)) => respond_json(
                        &mut stream,
                        "200 OK",
                        &format!(
                            "{{\"ok\":true,\"message\":\"{}\",\"plan\":{}}}",
                            json_escape(&msg),
                            plan.to_json()
                        ),
                    ),
                    Err(e) => {
                        let plan = build_mount_plan(&cfg, &run_doctor());
                        respond_json(
                            &mut stream,
                            "200 OK",
                            &format!(
                                "{{\"ok\":false,\"message\":\"{}\",\"plan\":{}}}",
                                json_escape(&e.to_string()),
                                plan.to_json()
                            ),
                        )
                    }
                },
                Err(e) => respond_error(&mut stream, "404 Not Found", &e.to_string()),
            }
        }
        ("POST", "/api/drives/unmount") => {
            let Some(id) = params.get("id") else {
                return respond_error(&mut stream, "400 Bad Request", "missing id");
            };
            match get_drive(id) {
                Ok(cfg) => match execute_unmount(&cfg, false) {
                    Ok((_, msg)) => respond_json(
                        &mut stream,
                        "200 OK",
                        &format!("{{\"ok\":true,\"message\":\"{}\"}}", json_escape(&msg)),
                    ),
                    Err(e) => respond_json(
                        &mut stream,
                        "200 OK",
                        &format!("{{\"ok\":false,\"message\":\"{}\"}}", json_escape(&e.to_string())),
                    ),
                },
                Err(e) => respond_error(&mut stream, "404 Not Found", &e.to_string()),
            }
        }
        ("POST", "/api/drives/logo") => {
            let Some(id) = params.get("id") else {
                return respond_error(&mut stream, "400 Bad Request", "missing id");
            };
            let enabled = params
                .get("enabled")
                .map(|v| v == "true" || v == "1")
                .unwrap_or(true);
            match load_drives() {
                Ok(mut drives) => {
                    let Some(d) = drives.iter_mut().find(|d| d.id == *id) else {
                        return respond_error(&mut stream, "404 Not Found", "drive not found");
                    };
                    d.logo_on_drive = enabled;
                    let letter = d.drive_letter.clone();
                    let label = if d.label.is_empty() { d.id.clone() } else { d.label.clone() };
                    let _ = save_drives(&drives);
                    if enabled {
                        if let Ok(assets) = ensure_logo_assets() {
                            let _ = apply_drive_icon(&letter, &label, &assets.ico);
                        }
                    } else {
                        let _ = clear_drive_icon(&letter);
                    }
                    respond_json(
                        &mut stream,
                        "200 OK",
                        &format!("{{\"ok\":true,\"logo_on_drive\":{enabled}}}"),
                    )
                }
                Err(e) => respond_error(&mut stream, "500 Internal Server Error", &e.to_string()),
            }
        }
        _ => respond_error(&mut stream, "404 Not Found", "route not found"),
    }
}

fn build_drive_from_params(params: &HashMap<String, String>) -> Result<DriveConfig> {
    let provider_id = params.get("provider_id").cloned().unwrap_or_default();
    let letter = params.get("drive_letter").cloned().unwrap_or_else(|| "G".into());
    let id = params
        .get("id")
        .cloned()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("{}-{}", provider_id, letter.to_ascii_lowercase()));
    let label = params
        .get("label")
        .cloned()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| id.clone());

    let mut cfg = DriveConfig::new(id, label, provider_id, letter)?;

    if let Some(k) = params.get("kind").filter(|s| !s.is_empty()) {
        if let Ok(kind) = DriveKind::parse(k) {
            cfg.kind = kind;
        }
    }
    if let Some(v) = params.get("endpoint").filter(|s| !s.is_empty()) {
        cfg.endpoint = v.clone();
    }
    if let Some(v) = params.get("bucket") {
        cfg.bucket = v.clone();
    }
    if let Some(v) = params.get("region").filter(|s| !s.is_empty()) {
        cfg.region = v.clone();
    }
    if let Some(v) = params.get("remote_path").filter(|s| !s.is_empty()) {
        cfg.remote_path = v.clone();
    }
    if let Some(v) = params.get("username") {
        cfg.username = v.clone();
    }
    if let Some(v) = params.get("proxy_url") {
        cfg.proxy_url = v.clone();
    }
    if let Some(v) = params.get("read_only") {
        cfg.read_only = parse_bool(v);
    }
    if let Some(v) = params.get("path_style") {
        cfg.path_style = parse_bool(v);
    }
    if let Some(v) = params.get("auto_reconnect") {
        cfg.auto_reconnect = parse_bool(v);
    }
    if let Some(v) = params.get("mount_at_login") {
        cfg.mount_at_login = parse_bool(v);
    }
    if let Some(v) = params.get("logo_on_drive") {
        cfg.logo_on_drive = parse_bool(v);
    }
    if let Some(v) = params.get("bandwidth_kbps") {
        cfg.bandwidth_kbps = v.parse().unwrap_or(0);
    }
    if let Some(v) = params.get("cache_ttl_secs") {
        cfg.cache_ttl_secs = v.parse().unwrap_or(60);
    }
    if let Some(v) = params.get("cache_max_mb") {
        cfg.cache_max_mb = v.parse().unwrap_or(1024);
    }
    Ok(cfg)
}

fn handle_add_drive(stream: &mut TcpStream, params: &HashMap<String, String>) -> Result<()> {
    let cfg = match build_drive_from_params(params) {
        Ok(c) => c,
        Err(e) => return respond_error(stream, "400 Bad Request", &e.to_string()),
    };
    match add_drive(cfg.clone()) {
        Ok(()) => {
            if cfg.logo_on_drive {
                if let Ok(assets) = ensure_logo_assets() {
                    let _ = apply_drive_icon(&cfg.drive_letter, &cfg.label, &assets.ico);
                }
            }
            respond_json(stream, "201 Created", &format!("{{\"ok\":true,\"drive\":{}}}", cfg.to_json()))
        }
        Err(e) => respond_error(stream, "400 Bad Request", &e.to_string()),
    }
}

fn handle_update_drive(stream: &mut TcpStream, params: &HashMap<String, String>) -> Result<()> {
    let cfg = match build_drive_from_params(params) {
        Ok(c) => c,
        Err(e) => return respond_error(stream, "400 Bad Request", &e.to_string()),
    };
    match update_drive(cfg.clone()) {
        Ok(prev) => {
            if prev.drive_letter != cfg.drive_letter || !cfg.logo_on_drive {
                let _ = clear_drive_icon(&prev.drive_letter);
            }
            if cfg.logo_on_drive {
                if let Ok(assets) = ensure_logo_assets() {
                    let _ = apply_drive_icon(&cfg.drive_letter, &cfg.label, &assets.ico);
                }
            } else {
                let _ = clear_drive_icon(&cfg.drive_letter);
            }
            respond_json(stream, "200 OK", &format!("{{\"ok\":true,\"drive\":{}}}", cfg.to_json()))
        }
        Err(e) => respond_error(stream, "404 Not Found", &e.to_string()),
    }
}

fn parse_bool(s: &str) -> bool {
    matches!(s.trim().to_ascii_lowercase().as_str(), "true" | "1" | "yes" | "on")
}

/// Parses query string, form-urlencoded body, or flat JSON body into key/value map.
fn parse_params(query: &str, body: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            map.insert(url_decode(k), url_decode(v));
        }
    }
    let trimmed = body.trim();
    if trimmed.starts_with('{') && trimmed.ends_with('}') {
        let inner = &trimmed[1..trimmed.len() - 1];
        for item in split_json_fields(inner) {
            if let Some((k, v)) = item.split_once(':') {
                let key = k.trim().trim_matches('"').to_string();
                let val = v.trim().trim_matches('"').to_string();
                if !key.is_empty() {
                    map.insert(key, val);
                }
            }
        }
    } else if !trimmed.is_empty() {
        for pair in trimmed.split('&') {
            if let Some((k, v)) = pair.split_once('=') {
                map.insert(url_decode(k), url_decode(v));
            }
        }
    }
    map
}

fn split_json_fields(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut in_quotes = false;
    let mut esc = false;
    let mut start = 0;
    for (i, ch) in s.char_indices() {
        if esc {
            esc = false;
            continue;
        }
        match ch {
            '\\' if in_quotes => esc = true,
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                out.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = &s[i + 1..i + 3];
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                } else {
                    out.push(b'%');
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn respond_json(stream: &mut TcpStream, status: &str, json: &str) -> Result<()> {
    respond_bytes(stream, status, "application/json; charset=utf-8", json.as_bytes())
}

fn respond_error(stream: &mut TcpStream, status: &str, message: &str) -> Result<()> {
    respond_json(
        stream,
        status,
        &format!("{{\"ok\":false,\"error\":\"{}\"}}", json_escape(message)),
    )
}

fn respond_bytes(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) -> Result<()> {
    let header = format!(
        "HTTP/1.1 {status}\r\n\
         Content-Type: {content_type}\r\n\
         Content-Length: {}\r\n\
         X-Content-Type-Options: nosniff\r\n\
         Cache-Control: no-store\r\n\
         Connection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()?;
    Ok(())
}
