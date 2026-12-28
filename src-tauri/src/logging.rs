//! Session-scoped file logging for Rust diagnostics.
//!
//! Records use UTC timestamps, severity, and target fields. Secrets (`actauth`, bearer tokens,
//! `access_token`, etc.) are redacted before writing. The active session rotates across up to
//! three archived files (`dmmgp-native.log.1` .. `.3`), with size limits and 14-day retention.
//!
//! The minimum level defaults to `DEBUG` in debug builds and `INFO` in release builds, and can
//! be overridden with `DMMGP_LOG` (or `RUST_LOG`).

use crate::paths::AppPaths;
use log::{Level, LevelFilter, Log, Metadata, Record};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime};

const MAX_FILE_BYTES: u64 = 1024 * 1024;
const MAX_ARCHIVES: usize = 3;
const MAX_MESSAGE_CHARS: usize = 4096;
const TAIL_READ_BYTES: u64 = 256 * 1024;
const LOG_RETENTION: Duration = Duration::from_secs(14 * 24 * 60 * 60);

static LOGGER: OnceLock<FileLogger> = OnceLock::new();
static INITIALIZATION: OnceLock<Result<(), String>> = OnceLock::new();
static WRITE_LOCK: Mutex<()> = Mutex::new(());

struct FileLogger {
    paths: AppPaths,
    level: LevelFilter,
    echo_all_to_stderr: bool,
}

impl Log for FileLogger {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.level() <= self.level
    }

    fn log(&self, record: &Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }

        let message = redact_secrets(&record.args().to_string());
        if self.echo_all_to_stderr || record.level() <= Level::Warn {
            let line = format_record(&timestamp(), record.level(), record.target(), &message);
            let _ = writeln!(io::stderr(), "{line}");
        }

        if let Err(error) = append_record(&self.paths, record.level(), record.target(), &message) {
            eprintln!("Could not write launcher log: {error}");
        }
    }

    fn flush(&self) {
        let _ = io::stderr().flush();
    }
}

pub fn log_file(paths: &AppPaths) -> PathBuf {
    paths.logs_dir().join("dmmgp-native.log")
}

fn archive_file(paths: &AppPaths, index: usize) -> PathBuf {
    paths.logs_dir().join(format!("dmmgp-native.log.{index}"))
}

fn default_level_filter() -> LevelFilter {
    if cfg!(debug_assertions) {
        LevelFilter::Debug
    } else {
        LevelFilter::Info
    }
}

fn parse_level_filter(raw: &str) -> Option<LevelFilter> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "off" => Some(LevelFilter::Off),
        "error" => Some(LevelFilter::Error),
        "warn" | "warning" => Some(LevelFilter::Warn),
        "info" => Some(LevelFilter::Info),
        "debug" => Some(LevelFilter::Debug),
        "trace" => Some(LevelFilter::Trace),
        _ => None,
    }
}

fn configured_level_filter() -> (LevelFilter, bool) {
    for var in ["DMMGP_LOG", "RUST_LOG"] {
        if let Ok(raw) = std::env::var(var)
            && let Some(level) = parse_level_filter(&raw)
        {
            return (level, true);
        }
    }
    (default_level_filter(), cfg!(debug_assertions))
}

pub fn initialize(paths: AppPaths) -> Result<(), String> {
    INITIALIZATION
        .get_or_init(|| {
            let (level, echo_all_to_stderr) = configured_level_filter();
            let logger = LOGGER.get_or_init(|| FileLogger {
                paths,
                level,
                echo_all_to_stderr,
            });
            log::set_logger(logger)
                .map_err(|_| "a global logger is already installed".to_string())?;
            log::set_max_level(level);
            Ok(())
        })
        .clone()
}

/// Start a fresh GUI-session log while rotating up to `MAX_ARCHIVES` recent sessions.
pub fn start_session(paths: &AppPaths) -> io::Result<()> {
    let _guard = WRITE_LOCK.lock().unwrap_or_else(|error| error.into_inner());
    fs::create_dir_all(paths.logs_dir())?;

    let now = SystemTime::now();
    for index in 1..=MAX_ARCHIVES {
        remove_if_stale(&archive_file(paths, index), now)?;
    }
    let active = log_file(paths);
    remove_if_stale(&active, now)?;

    match fs::metadata(&active) {
        Ok(meta) if meta.len() > 0 => rotate_logs(paths)?,
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }

    Ok(())
}

/// Remove the active log and all archived session logs.
pub fn clear_logs(paths: &AppPaths) -> Result<(), String> {
    let _guard = WRITE_LOCK.lock().unwrap_or_else(|error| error.into_inner());
    let mut targets = vec![log_file(paths)];
    for index in 1..=MAX_ARCHIVES {
        targets.push(archive_file(paths, index));
    }
    for path in targets {
        match fs::remove_file(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(format!("Could not remove log {}: {error}", path.display()));
            }
        }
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

/// Read the trailing entries of the current session's log without loading unbounded files.
pub fn read_tail(paths: &AppPaths, max_lines: usize) -> Result<String, String> {
    let path = log_file(paths);
    let mut file = match File::open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(String::new()),
        Err(error) => return Err(format!("Could not read the log file: {error}")),
    };
    let len = file
        .metadata()
        .map_err(|error| format!("Could not read the log metadata: {error}"))?
        .len();
    let start = len.saturating_sub(TAIL_READ_BYTES);
    if start > 0 {
        file.seek(SeekFrom::Start(start))
            .map_err(|error| format!("Could not seek the log file: {error}"))?;
    }
    let mut buf = Vec::new();
    file.read_to_end(&mut buf)
        .map_err(|error| format!("Could not read the log file: {error}"))?;
    let lossy = String::from_utf8_lossy(&buf);
    let trimmed = if start > 0 {
        // Drop a potentially partial first line after seeking into the middle of the file.
        lossy
            .split_once('\n')
            .map(|(_, rest)| rest)
            .unwrap_or(&lossy)
    } else {
        &lossy
    };
    Ok(tail_lines(trimmed, max_lines))
}

/// Record a fallback message when the global logger could not be installed.
pub fn log_line(paths: &AppPaths, line: &str) {
    let sanitized = redact_secrets(line);
    if let Err(error) = append_record(paths, Level::Error, "logging", &sanitized) {
        eprintln!("Could not write launcher log: {error}");
    }
}

fn append_record(paths: &AppPaths, level: Level, target: &str, message: &str) -> io::Result<()> {
    let _guard = WRITE_LOCK.lock().unwrap_or_else(|error| error.into_inner());
    let directory = paths.logs_dir();
    fs::create_dir_all(&directory)?;

    let sanitized = redact_secrets(message);
    let line = format_record(&timestamp(), level, target, &sanitized);
    let line_bytes = line.len() as u64 + 1;
    let path = log_file(paths);
    let current_bytes = match fs::metadata(&path) {
        Ok(metadata) => metadata.len(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => 0,
        Err(error) => return Err(error),
    };
    if current_bytes.saturating_add(line_bytes) > MAX_FILE_BYTES {
        rotate_logs(paths)?;
    }

    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(line.as_bytes())?;
    file.write_all(b"\n")
}

fn rotate_logs(paths: &AppPaths) -> io::Result<()> {
    let oldest = archive_file(paths, MAX_ARCHIVES);
    match fs::remove_file(&oldest) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }

    for index in (1..MAX_ARCHIVES).rev() {
        let src = archive_file(paths, index);
        let dst = archive_file(paths, index + 1);
        match fs::rename(&src, &dst) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }

    let active = log_file(paths);
    let first_archive = archive_file(paths, 1);
    match fs::rename(&active, &first_archive) {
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

/// Redact common credential/token patterns before persisting or printing log lines.
fn redact_secrets(text: &str) -> String {
    const SECRET_KEYS: [&str; 5] = [
        "actauth",
        "access_token",
        "refresh_token",
        "service_token",
        "bearer ",
    ];
    let mut out = text.to_string();
    for key in SECRET_KEYS {
        out = redact_key_value(&out, key);
    }
    out
}

fn redact_key_value(input: &str, key: &str) -> String {
    let lower = input.to_ascii_lowercase();
    let mut result = String::with_capacity(input.len());
    let mut cursor = 0;

    while let Some(rel) = lower[cursor..].find(key) {
        let key_start = cursor + rel;
        let key_end = key_start + key.len();
        result.push_str(&input[cursor..key_end]);

        let rest = &input[key_end..];
        let (sep_len, value_start_offset) = if key == "bearer " {
            (0, 0)
        } else if let Some(after_quote) = rest.strip_prefix("\":\"") {
            (3, after_quote.len() - after_quote.len())
        } else if let Some(stripped) = rest.strip_prefix("\": \"") {
            let _ = stripped;
            (4, 0)
        } else if rest.starts_with('=') || rest.starts_with(':') {
            let trimmed_len = rest[1..].len() - rest[1..].trim_start().len();
            (1 + trimmed_len, 0)
        } else {
            cursor = key_end;
            continue;
        };
        let _ = value_start_offset;

        result.push_str(&rest[..sep_len]);
        let val_slice = &rest[sep_len..];
        let val_end = val_slice
            .find(|c: char| {
                c.is_whitespace() || matches!(c, '"' | '\'' | ',' | ';' | '}' | ']' | '&')
            })
            .unwrap_or(val_slice.len());
        if val_end > 0 {
            result.push_str("[REDACTED]");
        }
        cursor = key_end + sep_len + val_end;
    }

    result.push_str(&input[cursor..]);
    result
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
    fn parses_supported_level_filters() {
        assert_eq!(parse_level_filter("off"), Some(LevelFilter::Off));
        assert_eq!(parse_level_filter("ERROR"), Some(LevelFilter::Error));
        assert_eq!(parse_level_filter("warning"), Some(LevelFilter::Warn));
        assert_eq!(parse_level_filter("info"), Some(LevelFilter::Info));
        assert_eq!(parse_level_filter("debug"), Some(LevelFilter::Debug));
        assert_eq!(parse_level_filter("trace"), Some(LevelFilter::Trace));
        assert_eq!(parse_level_filter("invalid"), None);
    }

    #[test]
    fn redacts_tokens_and_auth_headers() {
        assert_eq!(
            redact_secrets("actauth=secret123&foo=bar"),
            "actauth=[REDACTED]&foo=bar"
        );
        assert_eq!(
            redact_secrets(r#"{"access_token":"tok_abc","ok":true}"#),
            r#"{"access_token":"[REDACTED]","ok":true}"#
        );
        assert_eq!(
            redact_secrets("Authorization: Bearer ghp_secret999 done"),
            "Authorization: Bearer [REDACTED] done"
        );
    }

    #[test]
    fn facade_records_are_written_with_their_severity_and_target() {
        let paths = test_paths();
        let logger = FileLogger {
            paths: paths.clone(),
            level: LevelFilter::Debug,
            echo_all_to_stderr: false,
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
    fn new_session_rotates_multiple_archives_and_viewer_shows_current_session() {
        let paths = test_paths();
        let active = log_file(&paths);
        fs::create_dir_all(active.parent().unwrap()).unwrap();
        fs::write(&active, "session 1\n").unwrap();

        start_session(&paths).unwrap();
        fs::write(&active, "session 2\n").unwrap();
        start_session(&paths).unwrap();
        log_line(&paths, "session 3");

        assert_eq!(
            read_tail(&paths, 10).unwrap().split(": ").last(),
            Some("session 3")
        );
        assert_eq!(
            fs::read_to_string(archive_file(&paths, 1)).unwrap(),
            "session 2\n"
        );
        assert_eq!(
            fs::read_to_string(archive_file(&paths, 2)).unwrap(),
            "session 1\n"
        );

        clear_logs(&paths).unwrap();
        assert!(!active.exists());
        assert!(!archive_file(&paths, 1).exists());
        assert!(!archive_file(&paths, 2).exists());

        fs::remove_dir_all(paths.state.parent().unwrap()).unwrap();
    }

    #[test]
    fn new_session_removes_logs_older_than_the_retention_period() {
        let paths = test_paths();
        let active = log_file(&paths);
        let archive = archive_file(&paths, 1);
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
            fs::metadata(archive_file(&paths, 1)).unwrap().len(),
            MAX_FILE_BYTES
        );
        assert!(read_tail(&paths, 1).unwrap().ends_with("new record"));

        fs::remove_dir_all(paths.state.parent().unwrap()).unwrap();
    }
}
