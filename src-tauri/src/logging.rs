//! Session-scoped file logging for Rust diagnostics.
//!
//! Records use UTC timestamps and severity/target fields. The active session is kept separate
//! from one archived session, with both files size-limited and stale files pruned at startup.

use crate::paths::AppPaths;
use log::{Level, LevelFilter, Log, Metadata, Record};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime};

const MAX_FILE_BYTES: u64 = 1024 * 1024;
const MAX_MESSAGE_CHARS: usize = 4096;
const LOG_RETENTION: Duration = Duration::from_secs(14 * 24 * 60 * 60);
const ARCHIVE_EXTENSION: &str = "log.1";

static LOGGER: OnceLock<FileLogger> = OnceLock::new();
static INITIALIZATION: OnceLock<Result<(), String>> = OnceLock::new();
static WRITE_LOCK: Mutex<()> = Mutex::new(());

struct FileLogger {
    paths: AppPaths,
}

impl Log for FileLogger {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.level() <= Level::Debug
    }

    fn log(&self, record: &Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }

        if let Err(error) = append_record(
            &self.paths,
            record.level(),
            record.target(),
            &record.args().to_string(),
        ) {
            eprintln!("Could not write launcher log: {error}");
        }
    }

    fn flush(&self) {}
}

pub fn log_file(paths: &AppPaths) -> PathBuf {
    paths.logs_dir().join("dmmgp-native.log")
}

fn archive_file(paths: &AppPaths) -> PathBuf {
    log_file(paths).with_extension(ARCHIVE_EXTENSION)
}

pub fn initialize(paths: AppPaths) -> Result<(), String> {
    INITIALIZATION
        .get_or_init(|| {
            let logger = LOGGER.get_or_init(|| FileLogger { paths });
            log::set_logger(logger)
                .map_err(|_| "a global logger is already installed".to_string())?;
            log::set_max_level(LevelFilter::Debug);
            Ok(())
        })
        .clone()
}

/// Start a fresh GUI-session log while keeping one recent session for troubleshooting.
pub fn start_session(paths: &AppPaths) -> io::Result<()> {
    let _guard = WRITE_LOCK.lock().unwrap_or_else(|error| error.into_inner());
    fs::create_dir_all(paths.logs_dir())?;

    let now = SystemTime::now();
    let active = log_file(paths);
    let archive = archive_file(paths);
    remove_if_stale(&archive, now)?;
    remove_if_stale(&active, now)?;

    match fs::metadata(&active) {
        Ok(_) => rotate_file(&active, &archive)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }

    Ok(())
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

/// Read the current session's log; the previous session remains available in the log folder.
pub fn read_tail(paths: &AppPaths, max_lines: usize) -> Result<String, String> {
    match fs::read_to_string(log_file(paths)) {
        Ok(text) => Ok(tail_lines(&text, max_lines)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(format!("Could not read the log file: {error}")),
    }
}

/// Record a fallback message when the global logger could not be installed.
pub fn log_line(paths: &AppPaths, line: &str) {
    if let Err(error) = append_record(paths, Level::Error, "logging", line) {
        eprintln!("Could not write launcher log: {error}");
    }
}

fn append_record(paths: &AppPaths, level: Level, target: &str, message: &str) -> io::Result<()> {
    let _guard = WRITE_LOCK.lock().unwrap_or_else(|error| error.into_inner());
    let directory = paths.logs_dir();
    fs::create_dir_all(&directory)?;

    let line = format_record(&timestamp(), level, target, message);
    let line_bytes = line.len() as u64 + 1;
    let path = log_file(paths);
    let current_bytes = match fs::metadata(&path) {
        Ok(metadata) => metadata.len(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => 0,
        Err(error) => return Err(error),
    };
    if current_bytes.saturating_add(line_bytes) > MAX_FILE_BYTES {
        rotate_file(&path, &archive_file(paths))?;
    }

    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(line.as_bytes())?;
    file.write_all(b"\n")
}

fn rotate_file(active: &Path, archive: &Path) -> io::Result<()> {
    match fs::remove_file(archive) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }

    match fs::rename(active, archive) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn remove_if_stale(path: &Path, now: SystemTime) -> io::Result<()> {
    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    let modified = metadata.modified()?;
    if is_stale(modified, now) {
        fs::remove_file(path)?;
    }
    Ok(())
}

fn is_stale(modified: SystemTime, now: SystemTime) -> bool {
    now.duration_since(modified).unwrap_or_default() > LOG_RETENTION
}

fn timestamp() -> String {
    let now = time::OffsetDateTime::now_utc();
    now.format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_else(|_| now.unix_timestamp().to_string())
}

fn format_record(timestamp: &str, level: Level, target: &str, message: &str) -> String {
    format!(
        "{timestamp} {level:<5} {}: {}",
        single_line(target),
        single_line(message)
    )
}

fn single_line(text: &str) -> String {
    let mut chars = text.chars();
    let mut line: String = chars
        .by_ref()
        .take(MAX_MESSAGE_CHARS)
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .collect();
    if chars.next().is_some() {
        line.push_str("...");
    }
    line
}

/// Panics in a GUI process are invisible; log them before the default hook prints to a terminal
/// nobody is watching.
pub fn install_panic_hook(paths: AppPaths) {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Err(error) = append_record(&paths, Level::Error, "panic", &info.to_string()) {
            eprintln!("Could not write panic to launcher log: {error}");
        }
        default_hook(info);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_paths() -> AppPaths {
        let unique = format!(
            "dmmgp-logging-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let root = std::env::temp_dir().join(unique);
        AppPaths {
            config: root.join("config"),
            state: root.join("state"),
            cache: root.join("cache"),
            data: root.join("data"),
        }
    }

    #[test]
    fn tail_lines_keeps_only_the_newest_entries() {
        let text = "one\ntwo\nthree\nfour\n";
        assert_eq!(tail_lines(text, 2), "three\nfour");
        assert_eq!(tail_lines(text, 10), "one\ntwo\nthree\nfour");
        assert_eq!(tail_lines(text, 0), "");
    }

    #[test]
    fn records_include_level_and_target_and_collapse_newlines() {
        assert_eq!(
            format_record(
                "2026-12-21T00:00:00Z",
                Level::Warn,
                "app::tests",
                "first\nsecond"
            ),
            "2026-12-21T00:00:00Z WARN  app::tests: first second"
        );
    }

    #[test]
    fn facade_records_are_written_with_their_severity_and_target() {
        let paths = test_paths();
        let logger = FileLogger {
            paths: paths.clone(),
        };
        let args = format_args!("captured warning");
        let record = Record::builder()
            .args(args)
            .level(Level::Warn)
            .target("test::source")
            .build();

        logger.log(&record);

        assert!(
            read_tail(&paths, 1)
                .unwrap()
                .ends_with("WARN  test::source: captured warning")
        );
        fs::remove_dir_all(paths.state.parent().unwrap()).unwrap();
    }

    #[test]
    fn long_messages_are_capped() {
        let record = format_record(
            "now",
            Level::Info,
            "app",
            &"x".repeat(MAX_MESSAGE_CHARS + 1),
        );
        assert_eq!(
            record.len(),
            "now INFO  app: ".len() + MAX_MESSAGE_CHARS + 3
        );
        assert!(record.ends_with("..."));
    }

    #[test]
    fn stale_log_boundary_is_fourteen_days() {
        let now = SystemTime::now();
        assert!(!is_stale(now - LOG_RETENTION, now));
        assert!(is_stale(now - LOG_RETENTION - Duration::from_secs(1), now));
    }

    #[test]
    fn new_session_archives_old_entries_and_viewer_shows_only_current_session() {
        let paths = test_paths();
        let active = log_file(&paths);
        fs::create_dir_all(active.parent().unwrap()).unwrap();
        fs::write(&active, "old startup version 0.3.0\n").unwrap();

        start_session(&paths).unwrap();
        log_line(&paths, "current session started");

        assert_eq!(
            read_tail(&paths, 10).unwrap().split(": ").last(),
            Some("current session started")
        );
        assert_eq!(
            fs::read_to_string(archive_file(&paths)).unwrap(),
            "old startup version 0.3.0\n"
        );

        fs::remove_dir_all(paths.state.parent().unwrap()).unwrap();
    }

    #[test]
    fn new_session_removes_logs_older_than_the_retention_period() {
        let paths = test_paths();
        let active = log_file(&paths);
        let archive = archive_file(&paths);
        fs::create_dir_all(active.parent().unwrap()).unwrap();
        let stale_time = SystemTime::now() - LOG_RETENTION - Duration::from_secs(60);
        for path in [&active, &archive] {
            fs::write(path, "stale entry\n").unwrap();
            OpenOptions::new()
                .write(true)
                .open(path)
                .unwrap()
                .set_times(fs::FileTimes::new().set_modified(stale_time))
                .unwrap();
        }

        start_session(&paths).unwrap();

        assert!(!active.exists());
        assert!(!archive.exists());
        fs::remove_dir_all(paths.state.parent().unwrap()).unwrap();
    }

    #[test]
    fn records_rotate_before_exceeding_the_size_limit() {
        let paths = test_paths();
        let active = log_file(&paths);
        fs::create_dir_all(active.parent().unwrap()).unwrap();
        fs::write(&active, vec![b'x'; MAX_FILE_BYTES as usize]).unwrap();

        log_line(&paths, "new record");

        assert_eq!(
            fs::metadata(archive_file(&paths)).unwrap().len(),
            MAX_FILE_BYTES
        );
        assert!(read_tail(&paths, 1).unwrap().ends_with("new record"));

        fs::remove_dir_all(paths.state.parent().unwrap()).unwrap();
    }
}
