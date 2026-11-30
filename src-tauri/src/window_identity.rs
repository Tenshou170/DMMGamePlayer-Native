use image::imageops::FilterType;
use md5::{Digest, Md5};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt, PropMode, Window};
use x11rb::wrapper::ConnectionExt as WrapperConnectionExt;

const SCAN_INTERVAL: Duration = Duration::from_millis(250);
const MAX_MONITOR_TIME: Duration = Duration::from_secs(180);
const EXIT_GRACE: Duration = Duration::from_secs(10);

pub fn watch_game_windows(launcher_pid: u32, product_id: String, executable_path: PathBuf) {
    let result = thread::Builder::new()
        .name("game-window-identity".to_string())
        .spawn(move || {
            if let Err(error) = monitor(launcher_pid, &product_id, &executable_path) {
                log::debug!("Could not set game window identity: {error}");
            }
        });

    if let Err(error) = result {
        log::warn!("Could not start game window identity watcher: {error}");
    }
}

fn monitor(
    launcher_pid: u32,
    product_id: &str,
    executable_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    if std::env::var_os("DISPLAY").is_none() {
        return Ok(());
    }

    let (connection, screen_num) = x11rb::connect(None)?;
    let root = connection.setup().roots[screen_num].root;
    let client_list = connection
        .intern_atom(false, b"_NET_CLIENT_LIST")?
        .reply()?
        .atom;
    let net_wm_pid = connection.intern_atom(false, b"_NET_WM_PID")?.reply()?.atom;
    let wm_class = connection.intern_atom(false, b"WM_CLASS")?.reply()?.atom;
    let net_wm_icon = connection
        .intern_atom(false, b"_NET_WM_ICON")?
        .reply()?
        .atom;
    let class_value = wm_class_value(product_id);
    let mut fallback_icon: Option<Vec<u32>> = None;
    let mut icon_checked = false;
    let mut applied_icons = HashSet::new();
    let started_at = Instant::now();
    let mut no_process_since: Option<Instant> = None;

    while started_at.elapsed() < MAX_MONITOR_TIME {
        let process_alive = Path::new(&format!("/proc/{launcher_pid}")).exists();
        let windows = client_windows(&connection, root, client_list)?;
        let matched_window = set_matching_game_window_classes(
            &connection,
            &windows,
            net_wm_pid,
            wm_class,
            executable_path,
            &class_value,
        )?;
        if matched_window {
            if !icon_checked {
                icon_checked = true;
                fallback_icon = load_game_icon_argb32(product_id, executable_path);
            }
            if let Some(icon_data) = fallback_icon.as_deref() {
                set_missing_game_window_icons(
                    &connection,
                    &windows,
                    net_wm_pid,
                    net_wm_icon,
                    executable_path,
                    icon_data,
                    &mut applied_icons,
                )?;
            }
        }

        if process_alive || matched_window {
            no_process_since = None;
        } else if let Some(since) = no_process_since {
            if since.elapsed() >= EXIT_GRACE {
                break;
            }
        } else {
            no_process_since = Some(Instant::now());
        }

        thread::sleep(SCAN_INTERVAL);
    }

    Ok(())
}

fn client_windows<C: Connection>(
    connection: &C,
    root: Window,
    client_list: u32,
) -> Result<Vec<Window>, Box<dyn std::error::Error>> {
    let reply = connection
        .get_property(false, root, client_list, AtomEnum::WINDOW, 0, u32::MAX)?
        .reply()?;
    if let Some(windows) = reply.value32() {
        let windows: Vec<_> = windows.collect();
        if !windows.is_empty() {
            return Ok(windows);
        }
    }

    Ok(connection.query_tree(root)?.reply()?.children)
}

fn window_pid<C: Connection>(connection: &C, window: Window, atom: u32) -> Option<u32> {
    connection
        .get_property(false, window, atom, AtomEnum::CARDINAL, 0, 1)
        .ok()?
        .reply()
        .ok()?
        .value32()?
        .next()
}

fn set_window_class<C: Connection>(
    connection: &C,
    window: Window,
    atom: u32,
    class_value: &[u8],
) -> Result<bool, Box<dyn std::error::Error>> {
    let current = connection
        .get_property(false, window, atom, AtomEnum::STRING, 0, 1024)?
        .reply()?;
    if current.value == class_value {
        return Ok(false);
    }

    connection.change_property8(
        PropMode::REPLACE,
        window,
        atom,
        AtomEnum::STRING,
        class_value,
    )?;
    connection.flush()?;
    Ok(true)
}

fn set_matching_game_window_classes<C: Connection>(
    connection: &C,
    windows: &[Window],
    net_wm_pid: u32,
    wm_class: u32,
    executable_path: &Path,
    class_value: &[u8],
) -> Result<bool, Box<dyn std::error::Error>> {
    let mut matched_window = false;
    for window in windows {
        if let Some(pid) = window_pid(connection, *window, net_wm_pid)
            && process_runs_executable(pid, executable_path)
        {
            matched_window = true;
            match set_window_class(connection, *window, wm_class, class_value) {
                Ok(true) => {
                    log::debug!("Set game-specific WM_CLASS for window {window:#x}");
                }
                Ok(false) => {}
                Err(error) => {
                    log::debug!("Could not set WM_CLASS for window {window:#x}: {error}");
                }
            }
        }
    }
    Ok(matched_window)
}

fn encode_net_wm_icon(rgba: &image::RgbaImage) -> Vec<u32> {
    let width = rgba.width();
    let height = rgba.height();
    let mut out = Vec::with_capacity(2 + (width as usize) * (height as usize));
    out.push(width);
    out.push(height);
    for pixel in rgba.pixels() {
        let [r, g, b, a] = pixel.0;
        out.push(((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32));
    }
    out
}

fn load_game_icon_argb32(product_id: &str, executable_path: &Path) -> Option<Vec<u32>> {
    let icon_path = crate::desktop_entry::game_icon_path(product_id);
    if !icon_path.is_file() {
        let _ = crate::desktop_entry::refresh_game_icon(product_id, executable_path);
    }
    if !icon_path.is_file() {
        return None;
    }
    let img = image::open(&icon_path).ok()?;
    let resized = if img.width() > 128 || img.height() > 128 {
        img.resize(128, 128, FilterType::Lanczos3)
    } else {
        img
    };
    Some(encode_net_wm_icon(&resized.to_rgba8()))
}

fn set_missing_game_window_icons<C: Connection>(
    connection: &C,
    windows: &[Window],
    net_wm_pid: u32,
    net_wm_icon: u32,
    executable_path: &Path,
    icon_data: &[u32],
    applied_icons: &mut HashSet<Window>,
) -> Result<(), Box<dyn std::error::Error>> {
    for &window in windows {
        if applied_icons.contains(&window) {
            continue;
        }
        let Some(pid) = window_pid(connection, window, net_wm_pid) else {
            continue;
        };
        if !process_runs_executable(pid, executable_path) {
            continue;
        }
        applied_icons.insert(window);
        let current = connection
            .get_property(false, window, net_wm_icon, AtomEnum::CARDINAL, 0, 1)?
            .reply()?;
        if current.value_len == 0 {
            connection.change_property32(
                PropMode::REPLACE,
                window,
                net_wm_icon,
                AtomEnum::CARDINAL,
                icon_data,
            )?;
            connection.flush()?;
            log::debug!("Set fallback _NET_WM_ICON for window {window:#x}");
        }
    }
    Ok(())
}

fn process_runs_executable(pid: u32, executable_path: &Path) -> bool {
    let Ok(command_line) = fs::read(format!("/proc/{pid}/cmdline")) else {
        return false;
    };

    command_line_runs_executable(&command_line, executable_path)
}

fn command_line_runs_executable(command_line: &[u8], executable_path: &Path) -> bool {
    let Some(expected_path) =
        normalize_executable_path(executable_path.to_string_lossy().as_bytes())
    else {
        return false;
    };

    command_line
        .split(|byte| *byte == 0)
        .filter(|argument| !argument.is_empty())
        .any(|argument| normalize_executable_path(argument).as_ref() == Some(&expected_path))
}

fn normalize_executable_path(path: &[u8]) -> Option<PathBuf> {
    let path = std::str::from_utf8(path).ok()?.replace('\\', "/");
    let path = path
        .strip_prefix("Z:")
        .or_else(|| path.strip_prefix("z:"))
        .unwrap_or(&path);
    let path = PathBuf::from(path);
    path.is_absolute().then_some(path)
}

pub(crate) fn game_window_class(product_id: &str) -> String {
    let slug: String = product_id
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    let digest = Md5::digest(product_id.as_bytes());
    format!(
        "dmmgp_native_game_{}_{}",
        slug,
        digest[..4]
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    )
}

fn wm_class_value(product_id: &str) -> Vec<u8> {
    let class = game_window_class(product_id);
    let mut value = Vec::with_capacity(class.len() * 2 + 2);
    value.extend_from_slice(class.as_bytes());
    value.push(0);
    value.extend_from_slice(class.as_bytes());
    value.push(0);
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_window_class_is_unique_and_uses_x11_safe_bytes() {
        let first = wm_class_value("umamusume");
        let second = wm_class_value("princess-connect");
        assert_ne!(first, second);
        assert!(first.is_ascii());
        assert_eq!(first.last(), Some(&0));
        assert_eq!(first.iter().filter(|byte| **byte == 0).count(), 2);
    }

    #[test]
    fn game_window_class_has_a_stable_desktop_entry_name() {
        assert_eq!(
            game_window_class("priconner"),
            "dmmgp_native_game_priconner_1debd4c4"
        );
    }

    #[test]
    fn executable_match_uses_command_line_not_shared_prefix_ancestry() {
        let current_executable = std::env::current_exe().unwrap();
        assert!(process_runs_executable(
            std::process::id(),
            &current_executable
        ));
    }

    #[test]
    fn executable_matching_requires_the_install_path_not_only_its_basename() {
        let command_line = b"/usr/bin/wine\0/games/one/game.exe\0";
        assert!(command_line_runs_executable(
            command_line,
            Path::new("/games/one/game.exe")
        ));
        assert!(!command_line_runs_executable(
            command_line,
            Path::new("/games/two/game.exe")
        ));
        assert!(!command_line_runs_executable(
            command_line,
            Path::new("/games/one/other.exe")
        ));
    }

    #[test]
    fn executable_matching_normalizes_wine_z_drive_paths() {
        assert!(command_line_runs_executable(
            b"wine\0Z:\\games\\one\\game.exe\0",
            Path::new("/games/one/game.exe")
        ));
        assert!(!command_line_runs_executable(
            b"wine\0Z:\\games\\two\\game.exe\0",
            Path::new("/games/one/game.exe")
        ));
    }

    #[test]
    fn net_wm_icon_encoding_packs_dimensions_and_argb_pixels() {
        let mut img = image::RgbaImage::new(2, 1);
        img.put_pixel(0, 0, image::Rgba([0x11, 0x22, 0x33, 0xff]));
        img.put_pixel(1, 0, image::Rgba([0xaa, 0xbb, 0xcc, 0x80]));
        assert_eq!(
            encode_net_wm_icon(&img),
            vec![2, 1, 0xff11_2233, 0x80aa_bbcc]
        );
    }

    #[test]
    #[ignore = "requires an accessible X11 or XWayland server"]
    fn x11_window_identity_updates_class_without_touching_icon()
    -> Result<(), Box<dyn std::error::Error>> {
        let (connection, screen_num) = x11rb::connect(None)?;
        let screen = &connection.setup().roots[screen_num];
        let window = connection.generate_id()?;
        connection
            .create_window(
                screen.root_depth,
                window,
                screen.root,
                0,
                0,
                1,
                1,
                0,
                x11rb::protocol::xproto::WindowClass::INPUT_OUTPUT,
                screen.root_visual,
                &x11rb::protocol::xproto::CreateWindowAux::new(),
            )?
            .check()?;

        let net_wm_pid = connection.intern_atom(false, b"_NET_WM_PID")?.reply()?.atom;
        let wm_class = connection.intern_atom(false, b"WM_CLASS")?.reply()?.atom;
        let net_wm_icon = connection
            .intern_atom(false, b"_NET_WM_ICON")?
            .reply()?
            .atom;
        connection.change_property32(
            PropMode::REPLACE,
            window,
            net_wm_pid,
            AtomEnum::CARDINAL,
            &[std::process::id()],
        )?;
        connection.change_property8(
            PropMode::REPLACE,
            window,
            wm_class,
            AtomEnum::STRING,
            b"old-class\0old-class\0",
        )?;
        let icon = [1, 1, 0xff12_3456];
        connection.change_property32(
            PropMode::REPLACE,
            window,
            net_wm_icon,
            AtomEnum::CARDINAL,
            &icon,
        )?;
        connection.flush()?;

        let class_value = wm_class_value("x11-integration-test");
        let executable_path = std::env::current_exe()?;
        assert!(set_matching_game_window_classes(
            &connection,
            &[window],
            net_wm_pid,
            wm_class,
            &executable_path,
            &class_value,
        )?);
        assert_eq!(
            connection
                .get_property(false, window, wm_class, AtomEnum::STRING, 0, 1024)?
                .reply()?
                .value,
            class_value
        );
        assert_eq!(
            connection
                .get_property(false, window, net_wm_icon, AtomEnum::CARDINAL, 0, 16)?
                .reply()?
                .value32()
                .unwrap()
                .collect::<Vec<_>>(),
            icon
        );

        assert!(!set_matching_game_window_classes(
            &connection,
            &[window],
            net_wm_pid,
            wm_class,
            Path::new("/not/the/test/executable"),
            &wm_class_value("wrong-game"),
        )?);
        Ok(())
    }
}
