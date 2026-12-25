//! Zero-dependency brand logo generator & OS drive-icon integration.
//!
//! Renders the **mountlet** logo (rounded blue squircle with minimal cloud-drive
//! mark) via anti-aliased SDF math and encodes real:
//! - Windows `.ico` (16/32/48/256px BGRA DIB-in-ICO) for File Explorer `DriveIcons`
//! - Linux `.png` (256px stored-zlib PNG) for `.desktop` / Nautilus / Dolphin
//! - macOS `.icns` (ic07/ic08 PNG-in-ICNS) for `.app` bundles & `.VolumeIcon.icns`
//! - Vector `.svg` for UI, README & HiDPI displays
//!
//! On Windows, `apply_drive_icon()` sets `HKCU\...\Explorer\DriveIcons\<L>` so
//! every mounted drive shows the mountlet logo without requiring admin rights.

use crate::{data_dir, Error, Result};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct LogoAssets {
    pub dir: PathBuf,
    pub ico: PathBuf,
    pub png: PathBuf,
    pub icns: PathBuf,
    pub svg: PathBuf,
}

/// Crisp vector SVG of the mountlet logo (original geometric mark).
pub const LOGO_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="256" height="256">
  <defs>
    <linearGradient id="mlBg" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#2a94ff"/>
      <stop offset="100%" stop-color="#0066e0"/>
    </linearGradient>
  </defs>
  <rect x="8" y="8" width="240" height="240" rx="56" fill="url(#mlBg)"/>
  <path fill="#ffffff" d="M84 156h88c22 0 38-15 38-35 0-18-13-33-31-35-5-24-26-42-51-42-27 0-50 21-52 48-18 3-30 17-30 35 0 17 15 29 38 29z"/>
  <rect x="66" y="172" width="124" height="32" rx="12" fill="#ffffff"/>
  <circle cx="92" cy="188" r="6" fill="#0066e0"/>
  <rect x="112" y="185" width="58" height="6" rx="3" fill="#0066e0" opacity="0.35"/>
</svg>
"##;

/// Ensures `mountlet.ico`, `mountlet.png`, `mountlet.icns`, and `mountlet.svg`
/// exist under `data_dir()/icons/` and returns their paths.
pub fn ensure_logo_assets() -> Result<LogoAssets> {
    let dir = data_dir().join("icons");
    fs::create_dir_all(&dir)?;

    let ico = dir.join("mountlet.ico");
    let png = dir.join("mountlet.png");
    let icns = dir.join("mountlet.icns");
    let svg = dir.join("mountlet.svg");

    if !ico.is_file() {
        fs::write(&ico, encode_ico(&[16, 32, 48, 256]))?;
    }
    if !png.is_file() {
        fs::write(&png, encode_png(256))?;
    }
    if !icns.is_file() {
        fs::write(&icns, encode_icns())?;
    }
    if !svg.is_file() {
        fs::write(&svg, LOGO_SVG.as_bytes())?;
    }

    Ok(LogoAssets { dir, ico, png, icns, svg })
}

/// Renders the mountlet logo at `size x size` RGBA8 with smooth anti-aliasing.
pub fn render_logo_rgba(size: u32) -> Vec<u8> {
    let mut px = vec![0u8; (size * size * 4) as usize];
    let inv = 256.0 / (size as f32);
    let aa = (inv * 0.85).max(0.9);

    for y in 0..size {
        for x in 0..size {
            let cx = (x as f32 + 0.5) * inv;
            let cy = (y as f32 + 0.5) * inv;

            // Outer rounded squircle container: [8..248] with radius 56
            let d_box = sdf_rounded_rect(cx, cy, 128.0, 128.0, 120.0, 120.0, 56.0);
            let bg_a = smoothstep(aa, -aa, d_box);
            if bg_a <= 0.0 {
                continue;
            }

            // Vertical gradient (#2a94ff -> #0066e0)
            let t = ((cy - 8.0) / 240.0).clamp(0.0, 1.0);
            let mut r = lerp(42.0, 0.0, t);
            let mut g = lerp(148.0, 102.0, t);
            let mut b = lerp(255.0, 224.0, t);

            // Subtle top inner rim highlight for crisp depth
            let edge_band = (1.0 - (d_box.abs() / 3.5).clamp(0.0, 1.0)) * (1.0 - t).max(0.0);
            r = lerp(r, 255.0, edge_band * 0.18);
            g = lerp(g, 255.0, edge_band * 0.18);
            b = lerp(b, 255.0, edge_band * 0.18);

            // Cloud mark: base rounded bar + three smooth lobes
            let d_cloud_base = sdf_rounded_rect(cx, cy, 128.0, 130.0, 74.0, 26.0, 25.0);
            let d_lobe_l = sdf_circle(cx, cy, 86.0, 122.0, 32.0);
            let d_lobe_m = sdf_circle(cx, cy, 126.0, 92.0, 44.0);
            let d_lobe_r = sdf_circle(cx, cy, 168.0, 118.0, 36.0);
            let d_cloud = d_cloud_base.min(d_lobe_l).min(d_lobe_m).min(d_lobe_r);

            // Minimal drive bar below the cloud
            let d_drive = sdf_rounded_rect(cx, cy, 128.0, 188.0, 62.0, 16.0, 12.0);
            let white_a = smoothstep(aa, -aa, d_cloud.min(d_drive));
            r = lerp(r, 255.0, white_a);
            g = lerp(g, 255.0, white_a);
            b = lerp(b, 255.0, white_a);

            // Status LED dot on the drive bar
            let d_led = sdf_circle(cx, cy, 92.0, 188.0, 6.2);
            let led_a = smoothstep(aa, -aa, d_led);
            r = lerp(r, 0.0, led_a);
            g = lerp(g, 113.0, led_a);
            b = lerp(b, 236.0, led_a);

            // Subtle slot pill on the drive bar
            let d_slot = sdf_rounded_rect(cx, cy, 141.0, 188.0, 29.0, 3.2, 3.0);
            let slot_a = smoothstep(aa, -aa, d_slot) * 0.35;
            r = lerp(r, 0.0, slot_a);
            g = lerp(g, 102.0, slot_a);
            b = lerp(b, 224.0, slot_a);

            let idx = ((y * size + x) * 4) as usize;
            px[idx] = r.round().clamp(0.0, 255.0) as u8;
            px[idx + 1] = g.round().clamp(0.0, 255.0) as u8;
            px[idx + 2] = b.round().clamp(0.0, 255.0) as u8;
            px[idx + 3] = (bg_a * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
    px
}

/// Generates a multi-resolution Windows `.ico` file using 32-bit BGRA DIB frames.
pub fn encode_ico(sizes: &[u32]) -> Vec<u8> {
    let mut frames: Vec<(u32, Vec<u8>)> = Vec::with_capacity(sizes.len());
    for &sz in sizes {
        let rgba = render_logo_rgba(sz);
        let row_mask_bytes = ((sz + 31) / 32) * 4;
        let pixel_bytes = sz * sz * 4;
        let mask_bytes = sz * row_mask_bytes;
        let mut dib = Vec::with_capacity((40 + pixel_bytes + mask_bytes) as usize);

        // BITMAPINFOHEADER (40 bytes) — height is doubled for XOR + AND masks.
        dib.extend_from_slice(&40u32.to_le_bytes());
        dib.extend_from_slice(&(sz as i32).to_le_bytes());
        dib.extend_from_slice(&((sz * 2) as i32).to_le_bytes());
        dib.extend_from_slice(&1u16.to_le_bytes()); // planes
        dib.extend_from_slice(&32u16.to_le_bytes()); // bpp
        dib.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
        dib.extend_from_slice(&(pixel_bytes + mask_bytes).to_le_bytes());
        dib.extend_from_slice(&0u32.to_le_bytes());
        dib.extend_from_slice(&0u32.to_le_bytes());
        dib.extend_from_slice(&0u32.to_le_bytes());
        dib.extend_from_slice(&0u32.to_le_bytes());

        // Bottom-up BGRA scanlines
        for y in (0..sz).rev() {
            for x in 0..sz {
                let i = ((y * sz + x) * 4) as usize;
                dib.push(rgba[i + 2]); // B
                dib.push(rgba[i + 1]); // G
                dib.push(rgba[i]); // R
                dib.push(rgba[i + 3]); // A
            }
        }
        // AND mask (1 bit per pixel, 0 = use alpha channel)
        dib.resize(dib.len() + mask_bytes as usize, 0);
        frames.push((sz, dib));
    }

    let mut out = Vec::new();
    // ICONDIR
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // type = icon
    out.extend_from_slice(&(frames.len() as u16).to_le_bytes());

    let mut offset = 6 + (frames.len() as u32) * 16;
    for (sz, dib) in &frames {
        let dim = if *sz >= 256 { 0u8 } else { *sz as u8 };
        out.push(dim);
        out.push(dim);
        out.push(0); // colors
        out.push(0); // reserved
        out.extend_from_slice(&1u16.to_le_bytes()); // planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bpp
        out.extend_from_slice(&(dib.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += dib.len() as u32;
    }
    for (_, dib) in frames {
        out.extend_from_slice(&dib);
    }
    out
}

/// Generates a standards-compliant PNG file with zero dependencies (stored zlib blocks).
pub fn encode_png(size: u32) -> Vec<u8> {
    let rgba = render_logo_rgba(size);
    let mut raw = Vec::with_capacity((size * (1 + size * 4)) as usize);
    for y in 0..size {
        raw.push(0u8); // filter type None
        let start = (y * size * 4) as usize;
        raw.extend_from_slice(&rgba[start..start + (size * 4) as usize]);
    }
    let idat = zlib_stored(&raw);

    let mut out = Vec::with_capacity(idat.len() + 64);
    out.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]); // PNG signature

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&size.to_be_bytes());
    ihdr.extend_from_slice(&size.to_be_bytes());
    ihdr.push(8); // bit depth
    ihdr.push(6); // RGBA
    ihdr.push(0); // compression
    ihdr.push(0); // filter
    ihdr.push(0); // interlace
    write_png_chunk(&mut out, *b"IHDR", &ihdr);
    write_png_chunk(&mut out, *b"IDAT", &idat);
    write_png_chunk(&mut out, *b"IEND", &[]);
    out
}

/// Generates a macOS `.icns` container embedding crisp PNG frames (`ic07` 128px, `ic08` 256px).
pub fn encode_icns() -> Vec<u8> {
    let p128 = encode_png(128);
    let p256 = encode_png(256);
    let total = 8 + (8 + p128.len()) + (8 + p256.len());
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"icns");
    out.extend_from_slice(&(total as u32).to_be_bytes());

    out.extend_from_slice(b"ic07");
    out.extend_from_slice(&((8 + p128.len()) as u32).to_be_bytes());
    out.extend_from_slice(&p128);

    out.extend_from_slice(b"ic08");
    out.extend_from_slice(&((8 + p256.len()) as u32).to_be_bytes());
    out.extend_from_slice(&p256);
    out
}

/// Returns standard Windows `autorun.inf` content for removable/USB-style drives.
pub fn autorun_inf(label: &str) -> String {
    let clean = label.replace(['\r', '\n'], " ");
    format!("[autorun]\r\nicon=mountlet.ico\r\nlabel={clean}\r\n")
}

/// Applies the mountlet logo and custom label to a Windows drive letter via
/// user-scoped registry (`HKCU\...\Explorer\DriveIcons\<L>` — zero admin needed).
pub fn apply_drive_icon(letter: &str, label: &str, ico_path: &Path) -> Result<()> {
    let l = letter.trim().trim_end_matches(':').to_ascii_uppercase();
    if l.len() != 1 || !l.as_bytes()[0].is_ascii_uppercase() {
        return Err(Error::InvalidInput(format!("invalid drive letter '{letter}'")));
    }

    #[cfg(windows)]
    {
        let base = format!(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\DriveIcons\{l}");
        let icon_key = format!(r"{base}\DefaultIcon");
        let label_key = format!(r"{base}\DefaultLabel");
        let ico_str = ico_path.to_string_lossy();

        let status = Command::new("reg")
            .args(["add", &icon_key, "/ve", "/d", &ico_str, "/f"])
            .output()?;
        if !status.status.success() {
            return Err(Error::Mount(format!(
                "failed to set DriveIcons icon: {}",
                String::from_utf8_lossy(&status.stderr).trim()
            )));
        }
        if !label.is_empty() {
            let _ = Command::new("reg")
                .args(["add", &label_key, "/ve", "/d", label, "/f"])
                .output();
        }
        Ok(())
    }

    #[cfg(not(windows))]
    {
        let _ = (label, ico_path, Command::new("true"));
        Ok(())
    }
}

/// Removes the mountlet drive icon override from Windows Explorer for `letter`.
pub fn clear_drive_icon(letter: &str) -> Result<()> {
    let l = letter.trim().trim_end_matches(':').to_ascii_uppercase();
    if l.len() != 1 || !l.as_bytes()[0].is_ascii_uppercase() {
        return Err(Error::InvalidInput(format!("invalid drive letter '{letter}'")));
    }

    #[cfg(windows)]
    {
        let base = format!(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\DriveIcons\{l}");
        let _ = Command::new("reg").args(["delete", &base, "/f"]).output();
    }
    Ok(())
}

/// Writes a Linux `.desktop` launcher entry referencing the mountlet PNG logo.
pub fn linux_desktop_entry(exec_path: &str, icon_path: &Path) -> String {
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=mountlet\n\
         Comment=Free open-source cloud storage drive mounter (47 providers)\n\
         Exec={exec_path} app\n\
         Icon={}\n\
         Terminal=false\n\
         Categories=Network;FileTransfer;Utility;\n",
        icon_path.display()
    )
}

/// Writes a macOS `Info.plist` for packaging `mountlet.app` with the native `.icns` logo.
pub fn macos_info_plist(version: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n\
         <dict>\n\
           <key>CFBundleName</key><string>mountlet</string>\n\
           <key>CFBundleDisplayName</key><string>mountlet</string>\n\
           <key>CFBundleIdentifier</key><string>io.github.arhanw.mountlet</string>\n\
           <key>CFBundleVersion</key><string>{version}</string>\n\
           <key>CFBundleShortVersionString</key><string>{version}</string>\n\
           <key>CFBundleExecutable</key><string>mountlet-launcher</string>\n\
           <key>CFBundleIconFile</key><string>mountlet</string>\n\
           <key>CFBundlePackageType</key><string>APPL</string>\n\
           <key>LSMinimumSystemVersion</key><string>12.0</string>\n\
           <key>NSHighResolutionCapable</key><true/>\n\
         </dict>\n\
         </plist>\n"
    )
}

// --- SDF & math helpers ---

fn sdf_circle(px: f32, py: f32, cx: f32, cy: f32, r: f32) -> f32 {
    let dx = px - cx;
    let dy = py - cy;
    (dx * dx + dy * dy).sqrt() - r
}

fn sdf_rounded_rect(px: f32, py: f32, cx: f32, cy: f32, hx: f32, hy: f32, r: f32) -> f32 {
    let qx = (px - cx).abs() - (hx - r);
    let qy = (py - cy).abs() - (hy - r);
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - r
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

// --- Pure-Rust PNG/zlib/CRC32/Adler-32 helpers ---

fn write_png_chunk(out: &mut Vec<u8>, tag: [u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(&tag);
    out.extend_from_slice(data);
    let mut crc_buf = Vec::with_capacity(4 + data.len());
    crc_buf.extend_from_slice(&tag);
    crc_buf.extend_from_slice(data);
    out.extend_from_slice(&crc32(&crc_buf).to_be_bytes());
}

fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() + 64);
    out.push(0x78); // CMF: deflate, 32K window
    out.push(0x01); // FLG: no dict, check bits valid

    let chunks: Vec<&[u8]> = if data.is_empty() {
        vec![&[]]
    } else {
        data.chunks(65535).collect()
    };
    for (i, chunk) in chunks.iter().enumerate() {
        let is_last = i + 1 == chunks.len();
        out.push(if is_last { 0x01 } else { 0x00 });
        let len = chunk.len() as u16;
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(chunk);
    }
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

fn adler32(data: &[u8]) -> u32 {
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_valid_ico_png_and_icns_headers() {
        let ico = encode_ico(&[16, 32]);
        assert!(ico.len() > 200);
        assert_eq!(&ico[0..4], &[0, 0, 1, 0]);
        assert_eq!(ico[4], 2); // 2 images

        let png = encode_png(32);
        assert_eq!(&png[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);

        let icns = encode_icns();
        assert_eq!(&icns[0..4], b"icns");
        let declared = u32::from_be_bytes([icns[4], icns[5], icns[6], icns[7]]) as usize;
        assert_eq!(declared, icns.len());
    }
}
