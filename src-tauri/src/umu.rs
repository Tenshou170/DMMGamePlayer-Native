//! UMU launcher discovery.
//!
//! `umu-run` can come from the distribution, from the per-user UMU data directory, or from a
//! managed install. Existence alone is not enough: an interrupted download leaves a file that
//! fails at launch, so every candidate is asked for its version before it is trusted.

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const VERSION_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Serialize)]
pub struct UmuStatus {
    pub available: bool,
    pub path: Option<String>,
    pub version: Option<String>,
    pub error: Option<String>,
}

/// Candidates in preference order: whatever is on `PATH`, then UMU's own install locations.
pub fn candidate_paths() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(path) = std::env::var("PATH") {
        for dir in path.split(':').filter(|dir| !dir.is_empty()) {
            candidates.push(Path::new(dir).join("umu-run"));
        }
    }
    if let Some(data) = dirs::data_dir() {
        candidates.push(data.join("umu/umu-run"));
        candidates.push(data.join("umu/launcher/umu-run"));
    }
    candidates
}

/// First candidate that exists, without running it.
pub fn find_installed() -> Option<PathBuf> {
    candidate_paths().into_iter().find(|path| path.is_file())
}

/// Checks each candidate and reports the first one that answers with a version.
pub fn status() -> UmuStatus {
    let mut last_error = None;
    for path in candidate_paths() {
        if !path.is_file() {
            continue;
        }
        match version_of(&path) {
            Ok(version) => {
                return UmuStatus {
                    available: true,
                    path: Some(path.to_string_lossy().to_string()),
                    version: Some(version),
                    error: None,
                };
            }
            Err(error) => last_error = Some(format!("{}: {error}", path.display())),
        }
    }
    UmuStatus {
        available: false,
        path: None,
        version: None,
        error: last_error,
    }
}

/// Runs `umu-run --version` with a short deadline. The launcher is a Python entry point, so a
/// broken install can hang; a launch must not wait on it forever.
fn version_of(path: &Path) -> Result<String, String> {
    let mut child = Command::new(path)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| error.to_string())?;

    let deadline = Instant::now() + VERSION_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(50));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("timed_out_while_checking_the_version".to_string());
            }
            Err(error) => return Err(error.to_string()),
        }
    }

    let output = child
        .wait_with_output()
        .map_err(|error| error.to_string())?;
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    match version_from_output(&text) {
        Some(version) if output.status.success() => Ok(version),
        Some(version) => Err(crate::api_error::local_error(
            "reported_version_but_the_exit_code_was_abnormal",
            &[("version", version)],
        )),
        None => Err("could_not_parse_the_version".to_string()),
    }
}

/// `umu-launcher version 1.2.3 (…)` is the documented shape; fall back to a digit-bearing token
/// on any line that mentions a version, so a wrapper that prefixes output still works.
fn version_from_output(text: &str) -> Option<String> {
    for line in text.lines() {
        let lowered = line.to_lowercase();
        let Some(index) = lowered.find("version") else {
            continue;
        };
        let rest = &line[index + "version".len()..];
        for token in rest.split_whitespace() {
            let token = token.trim_matches(|c: char| {
                !(c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
            });
            if token.chars().any(|c| c.is_ascii_digit()) {
                return Some(token.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documented_version_line_is_parsed() {
        assert_eq!(
            version_from_output("umu-launcher version 1.2.3 (2025-01-01)\n"),
            Some("1.2.3".to_string())
        );
    }

    #[test]
    fn prefixed_output_is_still_parsed() {
        assert_eq!(
            version_from_output("warning: using fallback\nUMU version: v1.3.0\n"),
            Some("v1.3.0".to_string())
        );
    }

    #[test]
    fn unrelated_output_has_no_version() {
        assert_eq!(version_from_output("command not found"), None);
    }
}
