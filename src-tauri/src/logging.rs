//! Minimal rotating diagnostic log.
//!
//! The launcher normally has no terminal (it is started from the menu or the autostart entry),
//! so panics and startup problems would vanish. This writes a single small file under
//! `$XDG_STATE_HOME/dmmgp-native/logs` and rotates it at 1 MiB. It is deliberately tiny: the
//! webview's console is not captured, only Rust-side startup, recovery and panic events.

use crate::paths::AppPaths;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

const MAX_BYTES: u64 = 1024 * 1024;

pub fn log_file(paths: &AppPaths) -> PathBuf {
    paths.logs_dir().join("dmmgp-native.log")
}

/// Return the last `max_lines` lines of a text block, keeping the newest entries.
pub fn tail_lines(text: &str, max_lines: usize) -> String {
    if max_lines == 0 {
        return String::new();
    }
    let mut lines: Vec<&str> = text.lines().collect();
    if lines.len() > max_lines {
        lines = lines.split_off(lines.len() - max_lines);
    }
    lines.join("\n")
}

/// Read the launcher log tail; a missing log file is an empty log, not an error.
pub fn read_tail(paths: &AppPaths, max_lines: usize) -> Result<String, String> {
    match fs::read_to_string(log_file(paths)) {
        Ok(text) => Ok(tail_lines(&text, max_lines)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(format!("Could not read the log file: {error}")),
    }
}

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
    let path = log_file(paths);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tail_lines_keeps_only_the_newest_entries() {
        let text = "one\ntwo\nthree\nfour\n";
        assert_eq!(tail_lines(text, 2), "three\nfour");
        assert_eq!(tail_lines(text, 10), "one\ntwo\nthree\nfour");
        assert_eq!(tail_lines(text, 0), "");
    }
}
