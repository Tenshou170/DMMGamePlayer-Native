//! Crash-safe JSON files for settings, state and cache.
//!
//! Every write goes through a unique temporary file in the same directory and is renamed into
//! place; file and directory metadata are synced before reporting success. Sensitive files
//! (session, settings, per-game configs) are created `0600`.
//!
//! Reads never silently reset a file: a parse failure moves it to `<name>.corrupt-<epoch>` and
//! records a warning for the UI, and a file marked with a newer schema is left untouched (the
//! caller keeps defaults but must not write, or it would downgrade the user's config).

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

/// Bumped whenever the on-disk shape changes in a way that needs migration. Files written
/// before this field existed are treated as version 1.
pub const SCHEMA_VERSION: u64 = 1;

/// A warning the UI turns into a localized toast. `key` is a catalog key; `vars` fill its
/// `{placeholders}`.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ConfigWarning {
    pub key: String,
    pub vars: std::collections::BTreeMap<String, String>,
}

fn warnings() -> &'static std::sync::Mutex<Vec<ConfigWarning>> {
    static WARNINGS: OnceLock<std::sync::Mutex<Vec<ConfigWarning>>> = OnceLock::new();
    WARNINGS.get_or_init(|| std::sync::Mutex::new(Vec::new()))
}

/// Files written by a newer build. They are read-only for this run: overwriting them would
/// delete settings this version does not understand.
fn protected() -> &'static std::sync::Mutex<std::collections::HashSet<PathBuf>> {
    static PROTECTED: OnceLock<std::sync::Mutex<std::collections::HashSet<PathBuf>>> =
        OnceLock::new();
    PROTECTED.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()))
}

fn push_warning(key: &str, vars: &[(&str, String)]) {
    let mut map = std::collections::BTreeMap::new();
    for (name, value) in vars {
        map.insert((*name).to_string(), value.clone());
    }
    if let Ok(mut list) = warnings().lock() {
        list.push(ConfigWarning {
            key: key.to_string(),
            vars: map,
        });
    }
}

#[cfg(unix)]
pub fn restrict_permissions(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let metadata = fs::symlink_metadata(path)?;
    if !metadata.file_type().is_file() {
        return Err(std::io::Error::other(
            "refusing to change permissions on a non-regular file",
        ));
    }

    let mut permissions = metadata.permissions();
    if permissions.mode() & 0o7777 != 0o600 {
        permissions.set_mode(0o600);
        fs::set_permissions(path, permissions)?;
    }
    Ok(())
}

/// Drain the warnings collected since the last call (startup file recovery, usually).
pub fn take_warnings() -> Vec<ConfigWarning> {
    warnings()
        .lock()
        .map(|mut list| std::mem::take(&mut *list))
        .unwrap_or_default()
}

pub enum Loaded<T> {
    /// Nothing on disk yet — first run.
    Missing,
    Present(T),
    /// Unreadable: quarantined and defaults are in use.
    Corrupt,
    /// Written by a newer build. Defaults are in use and the file must not be overwritten.
    Newer,
}

fn quarantine(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?.to_string_lossy().to_string();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let backup = path.with_file_name(format!("{name}.corrupt-{stamp}"));
    fs::rename(path, &backup).ok().map(|_| backup)
}

/// Read a JSON file, quarantining it if it cannot be parsed. `T` may be a struct or a map; an
/// object-level `schema` newer than [`SCHEMA_VERSION`] short-circuits to [`Loaded::Newer`].
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Loaded<T> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Loaded::Missing,
        Err(error) => {
            push_warning(
                "could_not_read_the_settings_file",
                &[
                    ("path", path.display().to_string()),
                    ("detail", error.to_string()),
                ],
            );
            return Loaded::Corrupt;
        }
    };

    let value: Value = match serde_json::from_str(&text) {
        Ok(value) => value,
        Err(error) => {
            let backup = quarantine(path);
            push_warning(
                "the_settings_file_was_corrupt_so_defaults_were_loaded_the_original_was_saved_as",
                &[
                    ("path", path.display().to_string()),
                    (
                        "backup",
                        backup
                            .as_ref()
                            .map(|p| p.display().to_string())
                            .unwrap_or_default(),
                    ),
                    ("detail", error.to_string()),
                ],
            );
            return Loaded::Corrupt;
        }
    };

    let schema = value
        .get("schema")
        .and_then(Value::as_u64)
        .unwrap_or(SCHEMA_VERSION);
    if schema > SCHEMA_VERSION {
        if let Ok(mut set) = protected().lock() {
            set.insert(path.to_path_buf());
        }
        push_warning(
            "the_settings_file_was_written_by_a_newer_version_of_the_app_this_version_will_not_overwrite_it",
            &[("path", path.display().to_string())],
        );
        return Loaded::Newer;
    }

    match serde_json::from_value(value) {
        Ok(parsed) => Loaded::Present(parsed),
        Err(error) => {
            let backup = quarantine(path);
            push_warning(
                "the_settings_file_was_corrupt_so_defaults_were_loaded_the_original_was_saved_as",
                &[
                    ("path", path.display().to_string()),
                    (
                        "backup",
                        backup
                            .as_ref()
                            .map(|p| p.display().to_string())
                            .unwrap_or_default(),
                    ),
                    ("detail", error.to_string()),
                ],
            );
            Loaded::Corrupt
        }
    }
}

fn write_bytes(path: &Path, bytes: &[u8], private: bool) -> std::io::Result<()> {
    static TEMP_FILE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

    let is_protected = protected()
        .lock()
        .map(|set| set.contains(path))
        .unwrap_or(false);
    if is_protected {
        return Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "refusing to overwrite a file written by a newer version",
        ));
    }
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;

    let file_name = path.file_name().unwrap_or_default().to_string_lossy();
    let (tmp, mut file) = loop {
        let sequence = TEMP_FILE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let tmp = path.with_file_name(format!(
            ".{file_name}.tmp-{}-{sequence}",
            std::process::id()
        ));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        if private {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }

        match options.open(&tmp) {
            Ok(file) => break (tmp, file),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    };

    let write_result = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    if let Err(error) = write_result {
        let _ = fs::remove_file(&tmp);
        return Err(error);
    }

    match fs::rename(&tmp, path) {
        Ok(()) => {}
        Err(error) => {
            let _ = fs::remove_file(&tmp);
            return Err(error);
        }
    }

    #[cfg(unix)]
    fs::File::open(parent)?.sync_all()?;

    Ok(())
}

/// Serialize and atomically replace `path`. Objects gain `"schema": 1`, which struct
/// deserialization ignores. Map-valued files must use [`write_json_raw`] instead: a schema key
/// there would become a bogus entry in the map.
pub fn write_json<T: Serialize>(path: &Path, value: &T, private: bool) -> std::io::Result<()> {
    let mut value = serde_json::to_value(value).map_err(std::io::Error::other)?;
    if let Value::Object(map) = &mut value {
        map.insert("schema".to_string(), Value::from(SCHEMA_VERSION));
    }
    let json = serde_json::to_string_pretty(&value).map_err(std::io::Error::other)?;
    write_bytes(path, json.as_bytes(), private)
}

/// Same as [`write_json`] but never adds a schema field — for `HashMap<_, _>` files such as
/// `game-configs`, and for the download queue (an array).
pub fn write_json_raw<T: Serialize>(path: &Path, value: &T, private: bool) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(value).map_err(std::io::Error::other)?;
    write_bytes(path, json.as_bytes(), private)
}

fn download_parts_lock() -> Arc<tokio::sync::RwLock<()>> {
    static LOCK: OnceLock<Arc<tokio::sync::RwLock<()>>> = OnceLock::new();
    Arc::clone(LOCK.get_or_init(|| Arc::new(tokio::sync::RwLock::new(()))))
}

pub async fn lock_download_parts() -> tokio::sync::OwnedRwLockReadGuard<()> {
    download_parts_lock().read_owned().await
}

/// Remove abandoned download staging files older than `max_age`. Only `.dmm-part` files are
/// touched: completed installs are never deleted, and a running download keeps refreshing its
/// staging file, so its mtime stays recent.
pub fn sweep_stale_parts(root: &Path, max_age: std::time::Duration) -> usize {
    fn walk(dir: &Path, cutoff: std::time::SystemTime, removed: &mut usize) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                walk(&path, cutoff, removed);
                continue;
            }
            if !path
                .to_string_lossy()
                .ends_with(crate::downloader::PART_SUFFIX)
            {
                continue;
            }
            let old = entry
                .metadata()
                .and_then(|meta| meta.modified())
                .map(|modified| modified < cutoff)
                .unwrap_or(false);
            if old && fs::remove_file(&path).is_ok() {
                *removed += 1;
            }
        }
    }

    let parts_lock = download_parts_lock();
    let _guard = parts_lock.blocking_write();
    let cutoff = std::time::SystemTime::now()
        .checked_sub(max_age)
        .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
    let mut removed = 0;
    walk(root, cutoff, &mut removed);
    removed
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;
    use std::collections::BTreeMap;

    #[derive(Debug, PartialEq, serde::Serialize, Deserialize)]
    struct Sample {
        name: String,
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dmmgp-native-storage-{name}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn round_trip_with_schema() {
        let dir = temp_dir("round-trip");
        let path = dir.join("settings.json");
        let value = Sample {
            name: "value".to_string(),
        };
        write_json(&path, &value, false).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"schema\": 1"));
        match read_json::<Sample>(&path) {
            Loaded::Present(parsed) => assert_eq!(parsed.name, "value"),
            _ => panic!("expected Loaded"),
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_file_is_quarantined() {
        let dir = temp_dir("corrupt");
        let path = dir.join("settings.json");
        fs::write(&path, "{not json").unwrap();
        match read_json::<BTreeMap<String, String>>(&path) {
            Loaded::Corrupt => {}
            _ => panic!("expected Corrupt"),
        }
        assert!(!path.exists());
        let backups: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().contains(".corrupt-"))
            .collect();
        assert_eq!(backups.len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn newer_schema_is_left_alone() {
        let dir = temp_dir("newer");
        let path = dir.join("settings.json");
        fs::write(&path, r#"{"schema": 99}"#).unwrap();
        assert!(matches!(
            read_json::<BTreeMap<String, String>>(&path),
            Loaded::Newer
        ));
        assert!(path.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn newer_schema_cannot_be_overwritten() {
        let dir = temp_dir("newer-write");
        let path = dir.join("settings.json");
        fs::write(&path, r#"{"schema": 99}"#).unwrap();
        assert!(matches!(read_json::<Sample>(&path), Loaded::Newer));
        let write = write_json(&path, &Sample { name: "x".into() }, false);
        assert_eq!(
            write.unwrap_err().kind(),
            std::io::ErrorKind::PermissionDenied
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), r#"{"schema": 99}"#);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn raw_writes_do_not_inject_schema() {
        let dir = temp_dir("raw");
        let path = dir.join("game-configs.json");
        let value: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        write_json_raw(&path, &value, false).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap().trim(), "{}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn stale_part_sweep_does_not_follow_symlinked_directories() {
        let dir = temp_dir("sweep-symlink");
        let root = dir.join("install");
        let outside = dir.join("outside");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&outside).unwrap();
        let partial = outside.join("game.dmm-part");
        fs::write(&partial, b"partial").unwrap();
        std::os::unix::fs::symlink(&outside, root.join("linked")).unwrap();

        assert_eq!(
            sweep_stale_parts(&root, std::time::Duration::ZERO),
            0,
            "the stale-file sweep must not recurse through symlinked directories"
        );
        assert!(partial.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn concurrent_writes_use_independent_temporary_files() {
        let dir = temp_dir("concurrent");
        let path = dir.join("state.json");
        let writers: Vec<_> = (0..8)
            .map(|writer| {
                let path = path.clone();
                std::thread::spawn(move || {
                    for sequence in 0..10 {
                        write_json_raw(
                            &path,
                            &serde_json::json!({ "writer": writer, "sequence": sequence }),
                            false,
                        )
                        .unwrap();
                    }
                })
            })
            .collect();
        for writer in writers {
            writer.join().unwrap();
        }

        let value: Value = match read_json(&path) {
            Loaded::Present(value) => value,
            _ => panic!("expected a complete JSON document"),
        };
        assert!(value["writer"].as_u64().unwrap() < 8);
        assert!(value["sequence"].as_u64().unwrap() < 10);
        assert!(
            fs::read_dir(&dir)
                .unwrap()
                .flatten()
                .all(|entry| !entry.file_name().to_string_lossy().contains(".tmp-"))
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn private_files_are_created_with_restricted_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let dir = temp_dir("private");
        let path = dir.join("session.json");
        write_json_raw(&path, &serde_json::json!({ "token": "secret" }), true).unwrap();
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn existing_private_files_can_be_restricted() {
        use std::os::unix::fs::PermissionsExt;

        let dir = temp_dir("restrict-permissions");
        let path = dir.join("game-configs.json");
        fs::write(&path, "{}").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        restrict_permissions(&path).unwrap();
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
