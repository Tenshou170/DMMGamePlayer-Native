//! Minimal Steam binary VDF (`shortcuts.vdf`) export helper borrowed from faugus-launcher.

use std::fs;
use std::path::{Path, PathBuf};

const VDF_MAP: u8 = 0x00;
const VDF_STRING: u8 = 0x01;
const VDF_INT: u8 = 0x02;
const VDF_END: u8 = 0x08;

/// Standard IEEE CRC-32 used by Steam's non-Steam shortcut AppID formula.
fn crc32_ieee(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xedb8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

/// Steam's non-Steam shortcut AppID (`crc32(exe + appname) | 0x80000000`).
pub fn shortcut_appid(exe: &str, app_name: &str) -> u32 {
    let mut data = Vec::with_capacity(exe.len() + app_name.len());
    data.extend_from_slice(exe.as_bytes());
    data.extend_from_slice(app_name.as_bytes());
    crc32_ieee(&data) | 0x8000_0000
}

fn write_cstring(buf: &mut Vec<u8>, s: &str) {
    buf.extend_from_slice(s.as_bytes());
    buf.push(0);
}

fn write_str_field(buf: &mut Vec<u8>, key: &str, value: &str) {
    buf.push(VDF_STRING);
    write_cstring(buf, key);
    write_cstring(buf, value);
}

fn write_int_field(buf: &mut Vec<u8>, key: &str, value: u32) {
    buf.push(VDF_INT);
    write_cstring(buf, key);
    buf.extend_from_slice(&value.to_le_bytes());
}

fn encode_entry(
    index: usize,
    app_name: &str,
    exe: &str,
    start_dir: &str,
    launch_options: &str,
) -> Vec<u8> {
    let mut buf = Vec::new();
    buf.push(VDF_MAP);
    write_cstring(&mut buf, &index.to_string());
    write_int_field(&mut buf, "appid", shortcut_appid(exe, app_name));
    write_str_field(&mut buf, "AppName", app_name);
    write_str_field(&mut buf, "Exe", exe);
    write_str_field(&mut buf, "StartDir", start_dir);
    write_str_field(&mut buf, "icon", "");
    write_str_field(&mut buf, "ShortcutPath", "");
    write_str_field(&mut buf, "LaunchOptions", launch_options);
    write_int_field(&mut buf, "IsHidden", 0);
    write_int_field(&mut buf, "AllowDesktopConfig", 1);
    write_int_field(&mut buf, "AllowOverlay", 1);
    write_int_field(&mut buf, "OpenVR", 0);
    write_int_field(&mut buf, "Devkit", 0);
    write_str_field(&mut buf, "DevkitGameID", "");
    write_int_field(&mut buf, "DevkitOverrideAppID", 0);
    write_int_field(&mut buf, "LastPlayTime", 0);
    write_str_field(&mut buf, "FlatpakAppID", "");
    buf.push(VDF_MAP);
    write_cstring(&mut buf, "tags");
    buf.push(VDF_END);
    buf.push(VDF_END);
    buf
}

fn find_userdata_config_dirs() -> Vec<PathBuf> {
    let Some(home) = dirs::home_dir() else {
        return Vec::new();
    };
    let roots = [
        home.join(".local/share/Steam/userdata"),
        home.join(".steam/steam/userdata"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam/userdata"),
    ];
    let mut out = Vec::new();
    let mut seen = Vec::new();
    for root in roots {
        let Ok(entries) = fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            if !name.to_string_lossy().bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            let config = entry.path().join("config");
            if config.is_dir() {
                let canon = fs::canonicalize(&config).unwrap_or_else(|_| config.clone());
                if !seen.contains(&canon) {
                    seen.push(canon);
                    out.push(config);
                }
            }
        }
    }
    out
}

/// Appends a non-Steam shortcut entry to an existing (or new) `shortcuts.vdf` blob.
fn append_shortcut_vdf(
    existing: &[u8],
    app_name: &str,
    exe: &str,
    start_dir: &str,
    launch_options: &str,
) -> Vec<u8> {
    // Match the full null-delimited LaunchOptions field so `launch game` does not collide with
    // `launch game_2`.
    let mut existing_needle =
        Vec::with_capacity(b"LaunchOptions\0".len() + launch_options.len() + 1);
    existing_needle.extend_from_slice(b"LaunchOptions\0");
    existing_needle.extend_from_slice(launch_options.as_bytes());
    existing_needle.push(0);
    if !existing.is_empty()
        && existing
            .windows(existing_needle.len())
            .any(|window| window == existing_needle.as_slice())
    {
        return existing.to_vec();
    }

    let next_index = existing
        .windows(b"AppName\0".len())
        .filter(|w| *w == b"AppName\0")
        .count();

    let mut out = if existing.len() >= 2 && existing.ends_with(&[VDF_END, VDF_END]) {
        existing[..existing.len() - 2].to_vec()
    } else {
        let mut header = Vec::new();
        header.push(VDF_MAP);
        write_cstring(&mut header, "shortcuts");
        header
    };
    out.extend_from_slice(&encode_entry(
        next_index,
        app_name,
        exe,
        start_dir,
        launch_options,
    ));
    out.push(VDF_END);
    out.push(VDF_END);
    out
}

/// Download cover artwork bytes for Steam's grid cache (`<appid>p.png`).
/// Returns `None` on failure so shortcut export still succeeds offline.
fn fetch_cover_bytes(cover_url: &str) -> Option<Vec<u8>> {
    let url = cover_url.trim();
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return None;
    }
    let output = std::process::Command::new("curl")
        .arg("-fsSL")
        .arg("--max-time")
        .arg("10")
        .arg(url)
        .output()
        .ok()?;
    if output.status.success() && !output.stdout.is_empty() {
        Some(output.stdout)
    } else {
        None
    }
}

/// Export an installed game as a non-Steam shortcut launching `dmmgp-native launch <product_id>`.
/// Optionally copies cover artwork into Steam's `userdata/<uid>/config/grid/<appid>p.png`.
/// Returns the list of updated `shortcuts.vdf` paths.
pub fn export_game_shortcut(
    product_id: &str,
    title: &str,
    cover_url: Option<&str>,
) -> Result<Vec<String>, String> {
    let config_dirs = find_userdata_config_dirs();
    if config_dirs.is_empty() {
        return Err("No Steam userdata directory found".to_string());
    }
    let exe_path = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe = format!("\"{}\"", exe_path.to_string_lossy());
    let start_dir = format!(
        "\"{}\"",
        exe_path
            .parent()
            .unwrap_or_else(|| Path::new("/"))
            .to_string_lossy()
    );
    let launch_options = format!("launch {product_id}");
    let appid = shortcut_appid(&exe, title);
    let cover_bytes = cover_url.and_then(fetch_cover_bytes);

    let mut updated = Vec::new();
    for config_dir in config_dirs {
        let vdf_path = config_dir.join("shortcuts.vdf");
        let existing = fs::read(&vdf_path).unwrap_or_default();
        let next = append_shortcut_vdf(&existing, title, &exe, &start_dir, &launch_options);
        if next != existing {
            let tmp_path = config_dir.join("shortcuts.vdf.tmp");
            fs::write(&tmp_path, &next).map_err(|e| e.to_string())?;
            fs::rename(&tmp_path, &vdf_path).map_err(|e| e.to_string())?;
        }
        if let Some(bytes) = &cover_bytes {
            let grid_dir = config_dir.join("grid");
            if fs::create_dir_all(&grid_dir).is_ok() {
                let grid_path = grid_dir.join(format!("{appid}p.png"));
                let grid_tmp = grid_dir.join(format!("{appid}p.png.tmp"));
                if fs::write(&grid_tmp, bytes).is_ok() {
                    let _ = fs::rename(&grid_tmp, &grid_path);
                }
            }
        }
        updated.push(vdf_path.to_string_lossy().to_string());
    }
    Ok(updated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcut_appid_sets_high_bit() {
        let id = shortcut_appid("\"/usr/bin/dmmgp-native\"", "Example Game");
        assert_ne!(id & 0x8000_0000, 0);
    }

    #[test]
    fn append_shortcut_is_idempotent() {
        let first = append_shortcut_vdf(
            &[],
            "Example",
            "\"/usr/bin/dmmgp-native\"",
            "\"/usr/bin\"",
            "launch game-1",
        );
        assert!(first.starts_with(b"\x00shortcuts\x00"));
        assert!(first.ends_with(&[VDF_END, VDF_END]));
        let second = append_shortcut_vdf(
            &first,
            "Example",
            "\"/usr/bin/dmmgp-native\"",
            "\"/usr/bin\"",
            "launch game-1",
        );
        assert_eq!(first, second);
    }

    #[test]
    fn prefix_product_id_does_not_collide() {
        let first = append_shortcut_vdf(
            &[],
            "Game 10",
            "\"/usr/bin/dmmgp-native\"",
            "\"/usr/bin\"",
            "launch game-10",
        );
        let second = append_shortcut_vdf(
            &first,
            "Game 1",
            "\"/usr/bin/dmmgp-native\"",
            "\"/usr/bin\"",
            "launch game-1",
        );
        assert_ne!(first, second);
        assert_eq!(
            second
                .windows(b"AppName\0".len())
                .filter(|w| *w == b"AppName\0")
                .count(),
            2
        );
    }
}
