//! **mountlet** — Mount cloud & object storage as local drives in pure Rust.
//!
//! All 47 cloud, enterprise, S3-compatible & protocol providers unlocked free,
//! unlimited mounts, writable drives, custom Explorer/Finder logo on drives,
//! and a zero-bloat Apple HIG Control Center.

mod cli;
mod server;

use cli::{
    execute_mount, execute_unmount, flag_value, has_flag, launch_auth, launch_install_rclone,
    open_app_window, print_help, probe_drive, VERSION,
};
use mountlet_core::config::{DriveConfig, DriveKind};
use mountlet_core::daemon::load_live_mounts;
use mountlet_core::doctor::run_doctor;
use mountlet_core::icon::{
    apply_drive_icon, autorun_inf, clear_drive_icon, encode_icns, encode_ico, encode_png,
    ensure_logo_assets, linux_desktop_entry, macos_info_plist, LOGO_SVG,
};
use mountlet_core::mount::build_mount_plan;
use mountlet_core::providers::filter_providers;
use mountlet_core::store::{add_drive, get_drive, load_drives, remove_drive};
use mountlet_core::{Error, Result};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        process::exit(1);
    }
}

fn run() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("app");
    let rest = if args.is_empty() { &[][..] } else { &args[1..] };

    match cmd {
        "app" => {
            let port: u16 = flag_value(rest, "--port")
                .and_then(|v| v.parse().ok())
                .unwrap_or(7799);
            let _ = ensure_logo_assets();
            server::serve("127.0.0.1", port, |actual_port| {
                let url = format!("http://127.0.0.1:{actual_port}");
                println!("mountlet {VERSION} Control Center running at {url}");
                open_app_window(&url);
            })
        }
        "serve" => {
            let bind = flag_value(rest, "--bind").unwrap_or_else(|| "127.0.0.1".into());
            let port: u16 = flag_value(rest, "--port")
                .and_then(|v| v.parse().ok())
                .unwrap_or(7799);
            let _ = ensure_logo_assets();
            server::serve(&bind, port, |actual_port| {
                println!("mountlet {VERSION} listening on http://{bind}:{actual_port}");
            })
        }
        "doctor" => {
            let st = run_doctor();
            if has_flag(rest, "--json") {
                println!("{}", st.to_json());
            } else {
                println!("mountlet {VERSION} host diagnostics ({}/{})", st.os, st.arch);
                println!("  providers     : {} (all FREE, zero subscription)", st.provider_count);
                println!("  winfsp        : {}", if st.winfsp { "installed" } else { "missing" });
                println!("  fuse/macfuse  : {}", if st.fuse { "installed" } else { "missing" });
                println!("  rclone        : {}", st.rclone.as_deref().unwrap_or("not installed"));
                println!("  ssh           : {}", st.ssh.as_deref().unwrap_or("not installed"));
                println!("  windows net   : {}", if st.net_use { "available" } else { "n/a" });
                if !st.free_drive_letters.is_empty() {
                    println!("  free letters  : {}", st.free_drive_letters.join(", "));
                }
                for note in &st.notes {
                    println!("  note          : {note}");
                }
            }
            Ok(())
        }
        "providers" => {
            let cat = flag_value(rest, "--category");
            let search = flag_value(rest, "--search");
            let list = filter_providers(cat.as_deref(), search.as_deref());
            if has_flag(rest, "--json") {
                let items = list.iter().map(|p| p.to_json()).collect::<Vec<_>>().join(",");
                println!("{{\"providers\":[{items}]}}");
            } else {
                println!("{} free providers (no subscription required):", list.len());
                for p in list {
                    println!(
                        "  {:<22} {:<26} {:<11} [{}]",
                        p.id,
                        p.name,
                        p.protocol.as_str(),
                        p.category.as_str()
                    );
                }
            }
            Ok(())
        }
        "letters" => {
            let st = run_doctor();
            if has_flag(rest, "--json") {
                let items = st
                    .free_drive_letters
                    .iter()
                    .map(|l| format!("\"{l}\""))
                    .collect::<Vec<_>>()
                    .join(",");
                println!("{{\"letters\":[{items}]}}");
            } else if st.free_drive_letters.is_empty() {
                println!("Drive letters are Windows-only (Unix uses ~/mountlet/<id>).");
            } else {
                println!("Free Windows drive letters: {}", st.free_drive_letters.join(" "));
            }
            Ok(())
        }
        "add" => {
            let id = rest
                .first()
                .filter(|s| !s.starts_with('-'))
                .cloned()
                .ok_or_else(|| Error::InvalidInput("usage: mountlet add <id> --provider <p> --letter <L>".into()))?;
            let provider = flag_value(rest, "--provider")
                .ok_or_else(|| Error::InvalidInput("missing --provider <provider-id>".into()))?;
            let letter = flag_value(rest, "--letter").unwrap_or_else(|| "G".into());
            let label = flag_value(rest, "--label").unwrap_or_else(|| id.clone());
            let mut cfg = DriveConfig::new(id.clone(), label.clone(), provider, letter)?;

            if let Some(k) = flag_value(rest, "--kind") {
                cfg.kind = DriveKind::parse(&k)?;
            }
            if let Some(v) = flag_value(rest, "--endpoint") {
                cfg.endpoint = v;
            }
            if let Some(v) = flag_value(rest, "--bucket") {
                cfg.bucket = v;
            }
            if let Some(v) = flag_value(rest, "--region") {
                cfg.region = v;
            }
            if let Some(v) = flag_value(rest, "--path") {
                cfg.remote_path = v;
            }
            if let Some(v) = flag_value(rest, "--user") {
                cfg.username = v;
            }
            if let Some(v) = flag_value(rest, "--proxy") {
                cfg.proxy_url = v;
            }
            if has_flag(rest, "--read-only") {
                cfg.read_only = true;
            }
            if has_flag(rest, "--path-style") {
                cfg.path_style = true;
            }
            if has_flag(rest, "--no-auto-reconnect") {
                cfg.auto_reconnect = false;
            }
            if has_flag(rest, "--mount-at-login") {
                cfg.mount_at_login = true;
            }
            if has_flag(rest, "--no-logo") {
                cfg.logo_on_drive = false;
            }
            if let Some(v) = flag_value(rest, "--bandwidth") {
                cfg.bandwidth_kbps = v.parse().unwrap_or(0);
            }
            if let Some(v) = flag_value(rest, "--cache-ttl") {
                cfg.cache_ttl_secs = v.parse().unwrap_or(60);
            }
            if let Some(v) = flag_value(rest, "--cache-mb") {
                cfg.cache_max_mb = v.parse().unwrap_or(1024);
            }

            add_drive(cfg.clone())?;
            if cfg.logo_on_drive {
                if let Ok(assets) = ensure_logo_assets() {
                    let _ = apply_drive_icon(&cfg.drive_letter, &label, &assets.ico);
                }
            }
            println!(
                "Added drive '{}' ({}) -> {}: [{}]",
                cfg.id,
                cfg.provider_id,
                cfg.drive_letter,
                if cfg.read_only { "read-only" } else { "read/write free" }
            );
            Ok(())
        }
        "list" => {
            let drives = load_drives()?;
            if has_flag(rest, "--json") {
                let items = drives.iter().map(|d| d.to_json()).collect::<Vec<_>>().join(",");
                println!("{{\"drives\":[{items}]}}");
            } else if drives.is_empty() {
                println!("No drives configured yet. Run 'mountlet add' or 'mountlet app'.");
            } else {
                for d in drives {
                    println!(
                        "  {}: {:<18} {:<18} {:<10} logo={}",
                        d.drive_letter,
                        d.id,
                        d.provider_id,
                        if d.read_only { "RO" } else { "RW" },
                        if d.logo_on_drive { "on" } else { "off" }
                    );
                }
            }
            Ok(())
        }
        "remove" => {
            let id = rest
                .first()
                .ok_or_else(|| Error::InvalidInput("usage: mountlet remove <id>".into()))?;
            let removed = remove_drive(id)?;
            let _ = clear_drive_icon(&removed.drive_letter);
            println!("Removed drive '{}' and cleared drive icon.", removed.id);
            Ok(())
        }
        "test" => {
            let id = rest
                .first()
                .ok_or_else(|| Error::InvalidInput("usage: mountlet test <id>".into()))?;
            let cfg = get_drive(id)?;
            let (ok, msg) = probe_drive(&cfg);
            println!("[{}] {msg}", if ok { "OK" } else { "ERR" });
            if ok { Ok(()) } else { Err(Error::Network(msg)) }
        }
        "mount-cmd" => {
            let id = rest
                .first()
                .ok_or_else(|| Error::InvalidInput("usage: mountlet mount-cmd <id>".into()))?;
            let cfg = get_drive(id)?;
            let plan = build_mount_plan(&cfg, &run_doctor());
            println!("backend : {}", plan.backend);
            println!("ready   : {}", plan.ready);
            println!("mount   : {}", plan.command);
            println!("unmount : {}", plan.unmount_command);
            if let Some(hint) = plan.hint {
                println!("note    : {hint}");
            }
            Ok(())
        }
        "mount" => {
            let id = rest
                .first()
                .filter(|s| !s.starts_with('-'))
                .ok_or_else(|| Error::InvalidInput("usage: mountlet mount <id> [--dry-run]".into()))?;
            let cfg = get_drive(id)?;
            let (plan, msg) = execute_mount(&cfg, has_flag(rest, "--dry-run"))?;
            println!("{msg}");
            if has_flag(rest, "--dry-run") {
                println!("  {}", plan.command);
            }
            Ok(())
        }
        "unmount" => {
            let id = rest
                .first()
                .filter(|s| !s.starts_with('-'))
                .ok_or_else(|| Error::InvalidInput("usage: mountlet unmount <id> [--dry-run]".into()))?;
            let cfg = get_drive(id)?;
            let (plan, msg) = execute_unmount(&cfg, has_flag(rest, "--dry-run"))?;
            println!("{msg}");
            if has_flag(rest, "--dry-run") {
                println!("  {}", plan.unmount_command);
            }
            Ok(())
        }
        "auth" => {
            let id = rest
                .first()
                .ok_or_else(|| Error::InvalidInput("usage: mountlet auth <id>".into()))?;
            let cfg = get_drive(id)?;
            let msg = launch_auth(&cfg)?;
            println!("{msg}");
            Ok(())
        }
        "install-rclone" => {
            let msg = launch_install_rclone()?;
            println!("{msg}");
            Ok(())
        }
        "status" => {
            let live = load_live_mounts();
            if live.is_empty() {
                println!("No background mounts currently running.");
            } else {
                for m in live {
                    println!("  {}: {:<18} pid={:<7} backend={}", m.drive_letter, m.id, m.pid, m.backend);
                }
            }
            Ok(())
        }
        "icon" => handle_icon(rest),
        "version" | "--version" | "-V" => {
            println!("mountlet {VERSION}");
            Ok(())
        }
        "help" | "--help" | "-h" => {
            print_help();
            Ok(())
        }
        other => Err(Error::InvalidInput(format!(
            "unknown command '{other}' (run 'mountlet help')"
        ))),
    }
}

fn handle_icon(rest: &[String]) -> Result<()> {
    let sub = rest.first().map(String::as_str).unwrap_or("export");
    match sub {
        "export" => {
            let out_dir = rest
                .get(1)
                .map(PathBuf::from)
                .unwrap_or_else(|| mountlet_core::data_dir().join("icons"));
            fs::create_dir_all(&out_dir)?;
            let ico = out_dir.join("mountlet.ico");
            let png = out_dir.join("mountlet.png");
            let icns = out_dir.join("mountlet.icns");
            let svg = out_dir.join("mountlet.svg");
            let inf = out_dir.join("autorun.inf");
            let desktop = out_dir.join("mountlet.desktop");
            let plist = out_dir.join("Info.plist");

            fs::write(&ico, encode_ico(&[16, 32, 48, 256]))?;
            fs::write(&png, encode_png(256))?;
            fs::write(&icns, encode_icns())?;
            fs::write(&svg, LOGO_SVG.as_bytes())?;
            fs::write(&inf, autorun_inf("mountlet Cloud Drive").as_bytes())?;
            fs::write(&desktop, linux_desktop_entry("mountlet", &png).as_bytes())?;
            fs::write(&plist, macos_info_plist(VERSION).as_bytes())?;
            println!("Exported mountlet logo & OS integration assets to {}", out_dir.display());
            Ok(())
        }
        "apply" => {
            let id = rest
                .get(1)
                .ok_or_else(|| Error::InvalidInput("usage: mountlet icon apply <drive-id>".into()))?;
            let cfg = get_drive(id)?;
            let assets = ensure_logo_assets()?;
            let label = if cfg.label.is_empty() { &cfg.id } else { &cfg.label };
            apply_drive_icon(&cfg.drive_letter, label, &assets.ico)?;
            println!(
                "Applied mountlet logo icon to {}: ({})",
                cfg.drive_letter,
                assets.ico.display()
            );
            Ok(())
        }
        "clear" => {
            let letter = rest
                .get(1)
                .ok_or_else(|| Error::InvalidInput("usage: mountlet icon clear <letter>".into()))?;
            clear_drive_icon(letter)?;
            println!("Cleared Explorer drive icon override for {letter}:.");
            Ok(())
        }
        other => Err(Error::InvalidInput(format!(
            "unknown icon subcommand '{other}' (expected: export, apply, clear)"
        ))),
    }
}
