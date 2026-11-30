//! Minimal rotating diagnostic log.
//!
//! The launcher normally has no terminal (it is started from the menu or the autostart entry),
//! so panics and startup problems would vanish. This writes a single small file under
//! `$XDG_STATE_HOME/dmmgp-native/logs` and rotates it at 1 MiB. It is deliberately tiny: the
//! webview's console is not captured, only Rust-side startup, recovery and panic events.

use crate::paths::AppPaths;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

const MAX_BYTES: u64 = 1024 * 1024;

fn rotate_if_needed(path: &Path) {
    let too_big = fs::metadata(path)
        .map(|meta| meta.len() > MAX_BYTES)
        .unwrap_or(false);
    if !too_big {
        return;
    }
    let rotated = path.with_extension("log.1");
    let _ = fs::remove_file(&rotated);
    let _ = fs::rename(path, rotated);
}

pub fn log_line(paths: &AppPaths, line: &str) {
    let dir = paths.logs_dir();
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join("dmmgp-native.log");
    rotate_if_needed(&path);
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) else {
        return;
    };
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let _ = writeln!(file, "[{stamp}] {line}");
}

/// Panics in a GUI process are invisible; log them before the default hook prints to a terminal
/// nobody is watching.
pub fn install_panic_hook(paths: AppPaths) {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log_line(&paths, &format!("panic: {info}"));
        default_hook(info);
    }));
}
