use base64::prelude::*;
use md5::{Digest, Md5};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
#[cfg(target_os = "linux")]
use std::fs::OpenOptions;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
#[cfg(target_os = "linux")]
use std::{
    os::fd::AsRawFd,
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
};

use crate::api_error::local_error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunnerInfo {
    pub name: String,
    pub runner_type: String, // "system_wine", "proton_ge", "steam_proton", "custom"
    pub path: String,
    pub is_proton: bool,
    pub wow64_supported: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PerformanceOptions {
    pub gamemode: bool,
    pub mangohud: bool,
    pub gamescope: bool,
    pub gamescope_width: u32,
    pub gamescope_height: u32,
    pub gamescope_fps: u32,
    pub gamescope_fullscreen: bool,
    pub fps_limit: u32,
    pub hdr: bool,
    pub wayland: bool,
    pub wow64: bool,
}

impl PerformanceOptions {
    pub fn validate(&self) -> Result<(), String> {
        if [self.gamescope_width, self.gamescope_height]
            .into_iter()
            .any(|value| value != 0 && !(320..=16_384).contains(&value))
        {
            return Err("Gamescope dimensions must be 0 or between 320 and 16384".into());
        }
        if self.gamescope_fps != 0 && !(15..=1000).contains(&self.gamescope_fps) {
            return Err("Gamescope FPS must be 0 or between 15 and 1000".into());
        }
        if self.fps_limit != 0 && !(15..=1000).contains(&self.fps_limit) {
            return Err("FPS limit must be 0 or between 15 and 1000".into());
        }
        Ok(())
    }
}

impl RunnerSettings {
    pub fn validate(&self) -> Result<(), String> {
        self.performance_options.validate()?;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunnerSettings {
    pub selected_runner_path: String,
    pub default_wine_prefix: String,
    pub custom_wrapper: String, // e.g. "gamemoderun %command%" or "mangohud %command%"
    pub extra_env: HashMap<String, String>,
    #[serde(default)]
    pub performance_options: PerformanceOptions,
    #[serde(default)]
    pub discord_rich_presence_enabled: bool,
    /// Hand Proton launches to `umu-run` when it is installed. UMU owns the runtime and the Steam
    /// compatibility environment, which is far more robust than assembling `STEAM_COMPAT_*` by
    /// hand. Falls back to direct Proton when missing.
    #[serde(default = "default_use_umu")]
    pub use_umu: bool,
    /// Where new games are installed; updated whenever a download picks a folder, so the choice
    /// survives restarts. Empty means "the default games directory".
    #[serde(default)]
    pub default_install_root: String,
    /// Hide the launcher once a game has started, mirroring the official
    /// 「ゲーム起動後にDMM GAMES PLAYERウィンドウを隠す」 setting.
    #[serde(default)]
    pub hide_window_after_launch: bool,
    /// The first-launch wizard has run once (or was skipped), so it is not shown again.
    #[serde(default)]
    pub onboarding_complete: bool,
    /// 閉じるボタンでトレイに格納: keep running in the tray instead of quitting on close.
    #[serde(default = "default_close_to_tray")]
    pub close_to_tray: bool,
    /// 起動時はトレイに格納: come up without showing the main window.
    #[serde(default)]
    pub start_hidden: bool,
    /// Login autostart through `$XDG_CONFIG_HOME/autostart/io.github.tenshou170.dmmgp-native.desktop`.
    #[serde(default)]
    pub autostart_enabled: bool,
    /// 起動時の表示: which view opens on launch (`mygames` | `store` | `gamelist` |
    /// `subscription`). Defaults to the store top, like the launcher has always opened.
    #[serde(default = "default_page")]
    pub default_page: String,
    /// Skip the 18+ age gate confirmation when switching to FANZA GAMES.
    #[serde(default)]
    pub skip_fanza_warning: bool,
    /// In-app UI theme (`light` | `dark` | `system`), independent of GTK/Qt theming.
    #[serde(default = "default_theme")]
    pub theme: String,
    /// Download speed limit in KiB/s (`0` = unlimited).
    #[serde(default)]
    pub download_speed_limit_kbps: u64,
    /// Hide the launch-popup promotional notice. Per-banner opt-outs remain server-managed.
    #[serde(default)]
    pub hide_launch_advertisements: bool,
}

fn default_theme() -> String {
    "light".to_string()
}

fn default_page() -> String {
    "store".to_string()
}

/// The official client keeps running in the notification area when its window is closed.
fn default_close_to_tray() -> bool {
    true
}

fn default_use_umu() -> bool {
    true
}

impl Default for RunnerSettings {
    fn default() -> Self {
        let prefix = crate::paths::AppPaths::from_xdg()
            .prefixes_root()
            .join("default");

        Self {
            selected_runner_path: String::new(),
            default_wine_prefix: prefix.to_string_lossy().to_string(),
            custom_wrapper: "".to_string(),
            extra_env: HashMap::new(),
            performance_options: PerformanceOptions::default(),
            discord_rich_presence_enabled: false,
            use_umu: true,
            default_install_root: String::new(),
            hide_window_after_launch: false,
            onboarding_complete: false,
            close_to_tray: true,
            start_hidden: false,
            autostart_enabled: false,
            default_page: default_page(),
            skip_fanza_warning: false,
            theme: default_theme(),
            download_speed_limit_kbps: 0,
            hide_launch_advertisements: false,
        }
    }
}

#[derive(Default)]
pub struct ActivePrefixRegistry {
    counts: Mutex<HashMap<PathBuf, usize>>,
}

pub struct ActivePrefixGuard {
    registry: Arc<ActivePrefixRegistry>,
    prefix: PathBuf,
}

impl ActivePrefixRegistry {
    pub fn register(self: &Arc<Self>, prefix: &Path) -> Result<(ActivePrefixGuard, bool), String> {
        let prefix = fs::canonicalize(prefix).unwrap_or_else(|_| prefix.to_path_buf());
        let mut counts = self
            .counts
            .lock()
            .map_err(|error| format!("Could not track active Wine prefix: {error}"))?;
        let count = counts.entry(prefix.clone()).or_default();
        let already_active = *count > 0;
        *count += 1;
        Ok((
            ActivePrefixGuard {
                registry: Arc::clone(self),
                prefix,
            },
            already_active,
        ))
    }
}

impl Drop for ActivePrefixGuard {
    fn drop(&mut self) {
        let mut counts = self
            .registry
            .counts
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(count) = counts.get_mut(&self.prefix) {
            *count -= 1;
            if *count == 0 {
                counts.remove(&self.prefix);
            }
        }
    }
}

#[cfg(target_os = "linux")]
pub struct PrefixLaunchLock {
    _file: fs::File,
}

#[cfg(target_os = "linux")]
impl PrefixLaunchLock {
    pub fn acquire(prefix: &Path) -> Result<Self, String> {
        const TIMEOUT: Duration = Duration::from_secs(75);
        const POLL_INTERVAL: Duration = Duration::from_millis(50);

        let prefix = fs::canonicalize(prefix).unwrap_or_else(|_| prefix.to_path_buf());
        let digest = format!("{:x}", Md5::digest(prefix.to_string_lossy().as_bytes()));
        let lock_dir = crate::paths::AppPaths::from_xdg()
            .state
            .join("prefix-launch-locks");
        fs::create_dir_all(&lock_dir).map_err(|error| error.to_string())?;
        fs::set_permissions(&lock_dir, fs::Permissions::from_mode(0o700))
            .map_err(|error| error.to_string())?;
        let lock_path = lock_dir.join(format!("{digest}.lock"));
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .mode(0o600)
            .open(lock_path)
            .map_err(|error| error.to_string())?;

        let deadline = Instant::now() + TIMEOUT;
        loop {
            let result = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
            if result == 0 {
                return Ok(Self { _file: file });
            }

            let error = std::io::Error::last_os_error();
            if error.kind() != std::io::ErrorKind::WouldBlock
                && error.kind() != std::io::ErrorKind::Interrupted
            {
                return Err(error.to_string());
            }
            if Instant::now() >= deadline {
                return Err("Timed out waiting for another launch using this prefix".to_string());
            }
            std::thread::sleep(POLL_INTERVAL);
        }
    }
}

/// A runner whose file name is `proton` is Proton, even when its tool directory was renamed or
/// lives somewhere the runner scan does not look.
fn is_proton_binary(file: &Path) -> bool {
    file.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.eq_ignore_ascii_case("proton"))
}

/// A Proton tool directory ships `toolmanifest.vdf`, whose manifest names the compatibility tool.
/// Checking it identifies Proton even when the directory was renamed by the user.
fn is_proton_dir(dir: &Path) -> bool {
    let Ok(manifest) = fs::read_to_string(dir.join("toolmanifest.vdf")) else {
        return false;
    };
    let lowered = manifest.to_lowercase();
    lowered.contains("compatmanager_layer_name")
        && (lowered.contains("proton") || lowered.contains("steamplay"))
        || lowered.contains("\"proton\"")
}

/// The Unix login name Wine uses for the interactive profile in a prefix it created itself.
fn host_wine_user() -> String {
    std::env::var("USER")
        .or_else(|_| std::env::var("LOGNAME"))
        .ok()
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "steamuser".to_string())
}

fn is_system_profile(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "public" | "default" | "all users" | "default user"
    )
}

/// Environment UMU needs: it resolves the Proton tool from `PROTONPATH` and derives its compat data
/// path from `WINEPREFIX` (which is the compatdata root, not the `pfx/` tree inside it), so we
/// deliberately do not set `STEAM_COMPAT_DATA_PATH` ourselves.
fn umu_environment(
    proton_root: &Path,
    compat_data: &Path,
    install_dir: &Path,
) -> Vec<(String, String)> {
    vec![
        (
            "PROTONPATH".to_string(),
            proton_root.to_string_lossy().to_string(),
        ),
        ("GAMEID".to_string(), "umu-default".to_string()),
        ("UMU_CONTAINER_NSENTER".to_string(), "1".to_string()),
        (
            "WINEPREFIX".to_string(),
            compat_data.to_string_lossy().to_string(),
        ),
        (
            "STEAM_COMPAT_INSTALL_PATH".to_string(),
            install_dir.to_string_lossy().to_string(),
        ),
    ]
}

fn umu_runner_command(umu_bin: &Path, concurrent_prefix_launch: bool) -> Vec<String> {
    let mut command = vec![umu_bin.to_string_lossy().to_string()];
    if concurrent_prefix_launch {
        command.push("run".to_string());
    }
    command
}

/// Splits the API's `execute_args` the way Windows does for the shapes games actually use:
/// whitespace separates arguments, double quotes group a value and are removed, and quoted
/// segments keep their inner spaces. Naive `split_whitespace` breaks `--path "C:\Program Files"`.
/// Match a Proton build to the Steam root whose library contains it.
pub(crate) fn steam_install_path_for_runner(runner_path: &Path) -> Option<PathBuf> {
    let roots = steam_roots();
    steam_root_for_runner(&roots, runner_path)
}

fn steam_root_for_runner(roots: &[PathBuf], runner_path: &Path) -> Option<PathBuf> {
    for root in roots {
        if steam_library_roots(std::slice::from_ref(root))
            .iter()
            .any(|library| path_is_within(runner_path, library))
        {
            return Some(root.clone());
        }
    }
    roots.first().cloned()
}

fn path_is_within(path: &Path, root: &Path) -> bool {
    let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let root = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    path.starts_with(root)
}

fn steam_roots() -> Vec<PathBuf> {
    let home = dirs::home_dir();
    let data_home = dirs::data_dir();
    steam_roots_for(home.as_deref(), data_home.as_deref())
}

fn steam_roots_for(home: Option<&Path>, data_home: Option<&Path>) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(home) = home {
        candidates.extend([
            home.join(".steam/steam"),
            home.join(".steam/root"),
            home.join(".steam/debian-installation"),
            home.join(".local/share/Steam"),
            home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
        ]);
    }
    if let Some(data_home) = data_home {
        candidates.push(data_home.join("Steam"));
    }

    let mut roots = Vec::new();
    for path in candidates {
        let is_steam_root = path.join("steamapps").is_dir()
            || path.join("userdata").is_dir()
            || path.join("config").is_dir()
            || path.join("ubuntu12_32").is_dir();
        if path.is_dir() && is_steam_root {
            push_unique_path(&mut roots, path);
        }
    }
    roots
}

fn push_unique_path(paths: &mut Vec<PathBuf>, path: PathBuf) {
    let key = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
    if paths
        .iter()
        .all(|existing| fs::canonicalize(existing).unwrap_or_else(|_| existing.clone()) != key)
    {
        paths.push(path);
    }
}

#[derive(Debug, PartialEq, Eq)]
enum VdfValue {
    Scalar(String),
    Object(Vec<(String, VdfValue)>),
}

#[derive(Debug, PartialEq, Eq)]
enum VdfToken {
    Text(String),
    Open,
    Close,
}

fn tokenize_vdf(input: &str) -> Option<Vec<VdfToken>> {
    let mut chars = input.chars().peekable();
    let mut tokens = Vec::new();
    while let Some(ch) = chars.next() {
        match ch {
            ch if ch.is_whitespace() => {}
            '/' if chars.peek() == Some(&'/') => {
                chars.next();
                for comment_char in chars.by_ref() {
                    if comment_char == '\n' {
                        break;
                    }
                }
            }
            '{' => tokens.push(VdfToken::Open),
            '}' => tokens.push(VdfToken::Close),
            '"' => {
                let mut value = String::new();
                let mut closed = false;
                while let Some(ch) = chars.next() {
                    match ch {
                        '"' => {
                            closed = true;
                            break;
                        }
                        '\\' => match chars.next() {
                            Some('"') => value.push('"'),
                            Some('\\') => value.push('\\'),
                            Some('n') => value.push('\n'),
                            Some('t') => value.push('\t'),
                            Some(other) => {
                                value.push('\\');
                                value.push(other);
                            }
                            None => return None,
                        },
                        other => value.push(other),
                    }
                }
                if !closed {
                    return None;
                }
                tokens.push(VdfToken::Text(value));
            }
            first => {
                let mut value = String::from(first);
                while let Some(&next) = chars.peek() {
                    if next.is_whitespace() || matches!(next, '{' | '}') {
                        break;
                    }
                    value.push(chars.next()?);
                }
                tokens.push(VdfToken::Text(value));
            }
        }
    }
    Some(tokens)
}

fn parse_vdf_entries(
    tokens: &[VdfToken],
    cursor: &mut usize,
    expects_close: bool,
) -> Option<Vec<(String, VdfValue)>> {
    let mut entries = Vec::new();
    loop {
        match tokens.get(*cursor) {
            Some(VdfToken::Close) if expects_close => {
                *cursor += 1;
                return Some(entries);
            }
            Some(VdfToken::Close | VdfToken::Open) => return None,
            None if !expects_close => return Some(entries),
            None => return None,
            Some(VdfToken::Text(key)) => {
                let key = key.clone();
                *cursor += 1;
                let value = match tokens.get(*cursor) {
                    Some(VdfToken::Text(value)) => {
                        *cursor += 1;
                        VdfValue::Scalar(value.clone())
                    }
                    Some(VdfToken::Open) => {
                        *cursor += 1;
                        VdfValue::Object(parse_vdf_entries(tokens, cursor, true)?)
                    }
                    _ => return None,
                };
                entries.push((key, value));
            }
        }
    }
}

fn parse_library_folder_paths(input: &str) -> Option<Vec<PathBuf>> {
    let tokens = tokenize_vdf(input)?;
    let mut cursor = 0;
    let entries = parse_vdf_entries(&tokens, &mut cursor, false)?;
    if cursor != tokens.len() {
        return None;
    }

    let folders = entries
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case("libraryfolders"))?;
    let VdfValue::Object(folders) = &folders.1 else {
        return None;
    };

    Some(
        folders
            .iter()
            .filter_map(|(_, value)| match value {
                VdfValue::Scalar(path) if !path.is_empty() => Some(PathBuf::from(path)),
                VdfValue::Object(fields) => fields
                    .iter()
                    .find(|(key, _)| key.eq_ignore_ascii_case("path"))
                    .and_then(|(_, value)| match value {
                        VdfValue::Scalar(path) if !path.is_empty() => Some(PathBuf::from(path)),
                        _ => None,
                    }),
                _ => None,
            })
            .collect(),
    )
}

fn steam_library_roots(steam_roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut libraries = Vec::new();
    for root in steam_roots {
        push_unique_path(&mut libraries, root.clone());
        let library_file = root.join("steamapps/libraryfolders.vdf");
        match fs::read_to_string(&library_file) {
            Ok(contents) => match parse_library_folder_paths(&contents) {
                Some(paths) => {
                    for path in paths.into_iter().filter(|path| path.is_dir()) {
                        push_unique_path(&mut libraries, path);
                    }
                }
                None => log::warn!(
                    "Could not parse Steam library list at {}",
                    library_file.display()
                ),
            },
            Err(error) if library_file.exists() => {
                log::warn!("Could not read {}: {error}", library_file.display());
            }
            Err(_) => {}
        }
    }
    libraries
}

fn runner_search_dirs(steam_roots: &[PathBuf], system_roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    for root in steam_roots {
        push_unique_path(&mut dirs, root.join("compatibilitytools.d"));
    }
    for library in steam_library_roots(steam_roots) {
        push_unique_path(&mut dirs, library.join("steamapps/common"));
        push_unique_path(&mut dirs, library.join("steamapps/compatibilitytools.d"));
    }
    for root in system_roots {
        push_unique_path(&mut dirs, root.join("compatibilitytools.d"));
        push_unique_path(&mut dirs, root.join("steamapps/common"));
    }
    dirs
}

fn split_args(input: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut has_token = false;

    for ch in input.chars() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                has_token = true;
            }
            c if c.is_whitespace() && !in_quotes => {
                if has_token {
                    args.push(std::mem::take(&mut current));
                    has_token = false;
                }
            }
            c => {
                current.push(c);
                has_token = true;
            }
        }
    }
    if has_token {
        args.push(current);
    }
    args
}

fn find_system_executable(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for directory in std::env::split_paths(&path) {
        let candidate = directory.join(name);
        if !candidate.is_file() {
            continue;
        }
        #[cfg(unix)]
        if fs::metadata(&candidate)
            .ok()
            .is_none_or(|metadata| metadata.permissions().mode() & 0o111 == 0)
        {
            continue;
        }
        return Some(candidate);
    }
    None
}

fn performance_wrapper(
    options: &PerformanceOptions,
    mut find_executable: impl FnMut(&str) -> Option<PathBuf>,
) -> Result<Vec<String>, String> {
    options.validate()?;
    let mut wrapper = Vec::new();
    for (enabled, name, display_name) in [
        (options.gamemode, "gamemoderun", "GameMode"),
        (options.mangohud, "mangohud", "MangoHud"),
        (options.gamescope, "gamescope", "Gamescope"),
    ] {
        if enabled {
            let path = find_executable(name).ok_or_else(|| {
                format!("{display_name} is enabled, but `{name}` was not found on PATH")
            })?;
            wrapper.push(path.to_string_lossy().to_string());
            if name == "gamescope" {
                if options.gamescope_width > 0 {
                    wrapper.extend(["-W".to_string(), options.gamescope_width.to_string()]);
                }
                if options.gamescope_height > 0 {
                    wrapper.extend(["-H".to_string(), options.gamescope_height.to_string()]);
                }
                if options.gamescope_fps > 0 {
                    wrapper.extend(["-r".to_string(), options.gamescope_fps.to_string()]);
                }
                if options.gamescope_fullscreen {
                    wrapper.push("-f".to_string());
                }
                wrapper.push("--".to_string());
            }
        }
    }
    Ok(wrapper)
}

fn wrap_performance_options(
    command: Vec<String>,
    options: &PerformanceOptions,
    find_executable: impl FnMut(&str) -> Option<PathBuf>,
) -> Result<Vec<String>, String> {
    let mut wrapper = performance_wrapper(options, find_executable)?;
    wrapper.extend(command);
    Ok(wrapper)
}

/// A wrapper a Wine runtime has to start itself (a Windows executable) versus a native tool that
/// wraps the whole command from the outside (`gamemoderun`, `mangohud`, `prime-run`, `env`…).
///
/// The distinction matters: launching a `.exe` from outside makes Linux hand it to `binfmt_misc`,
/// whose Wine handler boots plain Wine against `WINEPREFIX` — the compatdata root — and leaves a
/// second, flat Wine tree next to the empty `pfx/`. Started inside Proton/UMU, the same wrapper
/// runs against `<compatdata>/pfx` like the game does.
fn is_windows_program(program: &str) -> bool {
    Path::new(program)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "exe" | "bat" | "cmd" | "com"
            )
        })
}

/// Replaces `%command%` in a wrapper with `command`. A wrapper without the placeholder gets the
/// command appended, which is what it implicitly asks for.
fn substitute_command(template: &[String], command: &[String]) -> Vec<String> {
    let mut result = Vec::new();
    let mut substituted = false;
    for part in template {
        if part == "%command%" {
            result.extend(command.iter().cloned());
            substituted = true;
        } else {
            result.push(part.clone());
        }
    }
    if !substituted {
        result.extend(command.iter().cloned());
    }
    result
}

/// Full argv for a launch: the runner (`umu-run` / `proton run` / Wine) runs the game.
///
/// A custom wrapper mixes two kinds of program, and each belongs on a different side of the
/// runtime. Native tools (`gamemoderun`, `mangohud`, `prime-run`…) wrap the whole command from
/// outside; a Windows executable (a mod loader, `start.exe`) has to run *inside* with the game as
/// its argument. Everything before the first Windows executable therefore wraps outside, and that
/// executable onwards runs inside — so `gamemoderun /mods/start.exe %command%` gives
/// `gamemoderun umu-run /mods/start.exe <game>`.
fn compose_command(runner: &[String], game: &[String], custom_wrapper: &str) -> Vec<String> {
    let wrapper = split_args(custom_wrapper);
    let (outer, inner) = match wrapper.iter().position(|part| is_windows_program(part)) {
        Some(index) => (&wrapper[..index], &wrapper[index..]),
        None => (&wrapper[..], &wrapper[0..0]),
    };

    let mut launch = runner.to_vec();
    launch.extend(if inner.is_empty() {
        game.to_vec()
    } else {
        substitute_command(inner, game)
    });

    if outer.is_empty() {
        launch
    } else {
        substitute_command(outer, &launch)
    }
}

/// Proton keeps its Windows tree in `<compatdata>/pfx` and its bookkeeping (`config_info`,
/// `version`, `tracked_files`, `pfx.lock`, the shader caches) at the compatdata root — the layout
/// Steam itself creates. `WINEPREFIX` is never the compatdata root: Proton derives its prefix from
/// `STEAM_COMPAT_DATA_PATH` and would ignore a root that has no `pfx/` directory to boot.
pub fn proton_prefix(prefix: &Path) -> PathBuf {
    if prefix.file_name().and_then(|n| n.to_str()) == Some("pfx") {
        prefix.to_path_buf()
    } else {
        prefix.join("pfx")
    }
}

pub(crate) fn proton_data_path(prefix: &Path) -> PathBuf {
    if prefix.file_name().and_then(|n| n.to_str()) == Some("pfx") {
        prefix
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| prefix.to_path_buf())
    } else {
        prefix.to_path_buf()
    }
}

fn umu_prefix_bus_name(prefix: &Path) -> String {
    format!(
        "--bus-name=com.steampowered.App{:x}",
        Md5::digest(prefix.to_string_lossy().as_bytes())
    )
}

fn find_umu_launch_clients() -> Vec<PathBuf> {
    let Some(data_dir) = dirs::data_dir() else {
        return Vec::new();
    };
    let Ok(runtime_dirs) = fs::read_dir(data_dir.join("umu")) else {
        return Vec::new();
    };

    let mut launch_clients: Vec<_> = runtime_dirs
        .flatten()
        .map(|entry| {
            entry
                .path()
                .join("pressure-vessel/bin/steam-runtime-launch-client")
        })
        .filter(|path| path.is_file())
        .collect();
    launch_clients.sort_by_key(|path| path.to_string_lossy().contains("arm64"));
    launch_clients
}

#[cfg(target_os = "linux")]
pub fn umu_prefix_is_ready(prefix: &Path) -> bool {
    let prefix = fs::canonicalize(prefix).unwrap_or_else(|_| prefix.to_path_buf());
    let expected_bus_name = umu_prefix_bus_name(&prefix);
    umu_prefix_is_ready_with_clients(&expected_bus_name, &find_umu_launch_clients())
}

#[cfg(target_os = "linux")]
pub fn release_prefix_launch_lock_when_umu_ready(prefix: PathBuf, lock: PrefixLaunchLock) {
    const TIMEOUT: Duration = Duration::from_secs(60);
    const POLL_INTERVAL: Duration = Duration::from_millis(50);

    let started_at = Instant::now();
    let deadline = started_at + TIMEOUT;
    let prefix = fs::canonicalize(&prefix).unwrap_or(prefix);
    let expected_bus_name = umu_prefix_bus_name(&prefix);
    let launch_clients = find_umu_launch_clients();
    if launch_clients.is_empty() {
        log::warn!("Could not find UMU's steam-runtime-launch-client; releasing launch lock");
        drop(lock);
        return;
    }

    loop {
        if umu_prefix_is_ready_with_clients(&expected_bus_name, &launch_clients) {
            log::debug!(
                "UMU prefix container became ready after {:?}",
                started_at.elapsed()
            );
            drop(lock);
            return;
        }
        if Instant::now() >= deadline {
            log::warn!(
                "Timed out waiting {:?} for the UMU prefix container; releasing launch lock",
                started_at.elapsed()
            );
            drop(lock);
            return;
        }
        std::thread::sleep(POLL_INTERVAL);
    }
}

#[cfg(target_os = "linux")]
fn umu_prefix_is_ready_with_clients(expected_bus_name: &str, launch_clients: &[PathBuf]) -> bool {
    launch_clients.iter().any(|launch_client| {
        umu_launch_client_bus_names(launch_client, Duration::from_millis(250))
            .is_ok_and(|names| names.lines().any(|line| line.trim() == expected_bus_name))
    })
}

fn umu_launch_client_bus_names(launch_client: &Path, timeout: Duration) -> Result<String, String> {
    let mut child = Command::new(launch_client)
        .arg("--list")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| error.to_string())?;
    let deadline = Instant::now() + timeout;

    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let output = child
                    .wait_with_output()
                    .map_err(|error| error.to_string())?;
                if status.success() {
                    return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
                }
                return Err(format!(
                    "steam-runtime-launch-client exited with status {status}"
                ));
            }
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(25));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("steam-runtime-launch-client timed out".to_string());
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error.to_string());
            }
        }
    }
}

/// Entries of a Wine prefix. These are exactly the files and folders that move into `pfx/` when a
/// flat prefix is rewritten into the nested layout; compatdata bookkeeping is deliberately absent
/// because Proton expects it at the root.
const WINE_TREE_ENTRIES: [&str; 9] = [
    "drive_c",
    "dosdevices",
    "system.reg",
    "system.reg.old",
    "user.reg",
    "userdef.reg",
    ".update-timestamp",
    "creation_sync_guard",
    "winetricks.log",
];

/// Normalises a Proton compatdata directory to the Steam layout: a **real** `pfx/` holding the
/// Wine tree (`drive_c`, the `.reg` files, `dosdevices`) with the compatdata bookkeeping
/// (`config_info`, `version`, `tracked_files`, `pfx.lock`, `shadercache`) at the root.
///
/// Three shapes show up in practice:
///
/// * Steam's: `pfx/` already holds the tree — nothing to do.
/// * UMU's (and older builds of this launcher): `pfx -> .`, so the tree *is* the root. The
///   self-symlink is removed and the tree moved into a real `pfx/`. `setup_pfx` only creates that
///   link when `pfx` is not a directory, which is why pre-creating the directory is enough to
///   keep it from coming back.
/// * A Wine run handed the compatdata root as `WINEPREFIX` — which is what happens when a wrapper
///   `.exe` reaches `binfmt_misc`. It leaves a flat tree next to an empty `pfx/`; the tree is
///   moved in as well.
///
/// Only self-references (`pfx -> .` or `pfx -> <root>`) are removed: a `pfx` link pointing
/// elsewhere is a prefix somebody else manages, and is left alone. Entries that already exist in
/// `pfx/` are never overwritten. Returns whether anything was moved.
pub fn migrate_to_pfx_layout(root: &Path) -> bool {
    let pfx = root.join("pfx");
    match fs::symlink_metadata(&pfx) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            let self_reference = matches!(
                fs::read_link(&pfx),
                Ok(target) if target == Path::new(".") || target == root
            );
            if !self_reference {
                return false;
            }
            if fs::remove_file(&pfx).is_err() {
                return false;
            }
        }
        Ok(metadata) if !metadata.is_dir() => return false,
        Ok(_) => {}
        Err(_) => {}
    }
    if fs::create_dir_all(&pfx).is_err() {
        return false;
    }

    let mut moved = false;
    for entry in WINE_TREE_ENTRIES {
        let source = root.join(entry);
        if fs::symlink_metadata(&source).is_err() {
            continue;
        }
        let destination = pfx.join(entry);
        if fs::symlink_metadata(&destination).is_ok() {
            continue;
        }
        if fs::rename(&source, &destination).is_ok() {
            moved = true;
        }
    }
    moved
}

/// Lays out the tree a Proton launch writes into and returns it.
///
/// The compatdata root and a **real** `pfx/` directory are created up front. That is what keeps
/// UMU from replacing the tree with its `pfx -> .` symlink: `setup_pfx` only links when `pfx` is
/// not already a directory. Proton then fills that directory from its `share/default_pfx`.
pub fn prepare_proton_prefix(prefix: &Path) -> std::io::Result<PathBuf> {
    let root = proton_data_path(prefix);
    migrate_to_pfx_layout(&root);
    let tree = root.join("pfx");
    fs::create_dir_all(&tree)?;
    Ok(tree)
}

pub struct RunnerManager;

impl RunnerManager {
    pub fn scan_runners() -> Vec<RunnerInfo> {
        let system_roots = [
            PathBuf::from("/usr/share/steam"),
            PathBuf::from("/usr/local/share/steam"),
            PathBuf::from("/run/current-system/sw/share/steam"),
        ];
        Self::scan_runners_from(&steam_roots(), &system_roots)
    }

    fn scan_runners_from(steam_roots: &[PathBuf], system_roots: &[PathBuf]) -> Vec<RunnerInfo> {
        let mut list = Vec::new();
        let mut seen_paths: HashSet<PathBuf> = HashSet::new();

        // Scan local `<data>/runners/` source directories first, then Steam and system roots.
        let mut search_dirs = crate::proton_catalog::local_proton_scan_dirs(
            &crate::paths::AppPaths::from_xdg().runners_root(),
        );
        search_dirs.extend(runner_search_dirs(steam_roots, system_roots));
        for c_dir in search_dirs {
            if !c_dir.exists() {
                continue;
            }
            if let Ok(entries) = fs::read_dir(c_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    let file_name = path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();

                    let proton_bin = path.join("proton");
                    if proton_bin.exists() && is_proton_dir(&path) {
                        let canon =
                            fs::canonicalize(&proton_bin).unwrap_or_else(|_| proton_bin.clone());
                        if seen_paths.insert(canon) {
                            list.push(RunnerInfo {
                                name: format!("Proton ({})", file_name),
                                runner_type: "proton_ge".to_string(),
                                path: proton_bin.to_string_lossy().to_string(),
                                is_proton: true,
                                wow64_supported: detect_wow64_support(&path),
                            });
                        }
                    }
                }
            }
        }

        list.sort_by(|left, right| left.name.cmp(&right.name));
        list
    }

    /// Resolves a configured Proton runner path, falling back to the first detected Proton build
    /// when none is configured or a legacy non-Proton path was stored.
    pub fn resolve_proton_runner(configured: &str) -> Result<String, String> {
        let trimmed = configured.trim();
        if !trimmed.is_empty() && Self::is_proton_runner(trimmed) && Path::new(trimmed).exists() {
            return Ok(trimmed.to_string());
        }
        Self::scan_runners()
            .into_iter()
            .next()
            .map(|runner| runner.path)
            .ok_or_else(|| "no_proton_runner_found".to_string())
    }

    /// Ensures a Proton prefix has completed its first-time `default_pfx` setup before prefix
    /// tools (winetricks, WebView2 installer) modify it.
    pub fn ensure_proton_prefix_initialized(
        runner_path: &str,
        prefix: &Path,
        use_umu: bool,
    ) -> Result<(), String> {
        let effective = prepare_proton_prefix(prefix).map_err(|e| {
            local_error(
                "could_not_recreate_the_prefix",
                &[("detail", e.to_string())],
            )
        })?;
        if effective.join("system.reg").is_file() && effective.join("user.reg").is_file() {
            return Ok(());
        }

        let compat_data = proton_data_path(prefix);
        let proton_root = Self::proton_root(runner_path);
        let umu = if use_umu { Self::find_umu_run() } else { None };
        let mut cmd = if let Some(umu_bin) = &umu {
            let mut c = Command::new(umu_bin);
            c.arg("cmd")
                .arg("/c")
                .arg("exit")
                .arg("0")
                .env("WINEPREFIX", &compat_data)
                .env("PROTONPATH", &proton_root)
                .env("GAMEID", "0");
            c
        } else {
            let steam_root =
                steam_install_path_for_runner(Path::new(runner_path)).ok_or_else(|| {
                    "steam_not_found_a_proton_runner_needs_the_steam_client".to_string()
                })?;
            let mut c = Command::new(runner_path);
            c.arg("run")
                .arg("cmd")
                .arg("/c")
                .arg("exit")
                .arg("0")
                .env("STEAM_COMPAT_DATA_PATH", &compat_data)
                .env("STEAM_COMPAT_CLIENT_INSTALL_PATH", steam_root);
            c
        };

        let status = cmd
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map_err(|e| {
                local_error(
                    "could_not_recreate_the_prefix",
                    &[("detail", e.to_string())],
                )
            })?;
        if !status.success() {
            return Err(local_error(
                "could_not_recreate_the_prefix",
                &[("detail", format!("Proton prefix init exited with {status}"))],
            ));
        }
        Ok(())
    }

    /// The DRM token lives in `%USERPROFILE%\.DMMGamePlayer\<base64(productId)>`, which the
    /// official client writes with `home/.DMMGamePlayer/<base64>` (`createDrmFile`).
    ///
    /// Proton runs games as `steamuser`, while a prefix created by system Wine has a profile named
    /// after the Unix login. Writing only `steamuser` (or only the existing directories) misses the
    /// profile the game actually reads on a prefix that has not booted yet, so the token goes to
    /// every existing profile plus the one this runner will use.
    pub fn write_drm_token(
        product_id: &str,
        token: &str,
        wine_prefix: &Path,
        is_proton: bool,
    ) -> Result<(), String> {
        let encoded_id = BASE64_STANDARD.encode(product_id.as_bytes());

        // 1. Write to ~/.DMMGamePlayer/<base64>
        if let Some(home) = dirs::home_dir() {
            let host_drm_dir = home.join(".DMMGamePlayer");
            let _ = fs::create_dir_all(&host_drm_dir);
            let token_path = host_drm_dir.join(&encoded_id);
            fs::write(&token_path, token)
                .map_err(|e| format!("Failed to write host DRM token: {}", e))?;
        }

        // 2. Write to Wine prefix: $WINEPREFIX/drive_c/users/<user>/.DMMGamePlayer/<base64>
        Self::write_prefix_drm_token(&encoded_id, token, wine_prefix, is_proton);

        Ok(())
    }

    /// The prefix half of [`Self::write_drm_token`], without the host copy so it is testable.
    fn write_prefix_drm_token(encoded_id: &str, token: &str, wine_prefix: &Path, is_proton: bool) {
        let users_dir = wine_prefix.join("drive_c/users");
        let mut targets: Vec<String> = Vec::new();
        if let Ok(entries) = fs::read_dir(&users_dir) {
            for entry in entries.flatten() {
                if !entry.path().is_dir() {
                    continue;
                }
                targets.push(entry.file_name().to_string_lossy().to_string());
            }
        }

        let primary = if is_proton {
            "steamuser".to_string()
        } else {
            host_wine_user()
        };
        targets.retain(|name| !is_system_profile(name));
        if !targets.iter().any(|name| name == &primary) {
            targets.push(primary);
        }

        for name in targets {
            let prefix_drm_dir = users_dir.join(name).join(".DMMGamePlayer");
            if fs::create_dir_all(&prefix_drm_dir).is_ok() {
                let _ = fs::write(prefix_drm_dir.join(encoded_id), token);
            }
        }
    }

    /// Prefixes a settings string may name. An empty value would otherwise become the process CWD
    /// (or Wine's fallback `~/.wine`), so it resolves to the standard per-app prefix instead.
    pub fn resolve_prefix(prefix: &str) -> PathBuf {
        let trimmed = prefix.trim();
        if trimmed.is_empty() {
            crate::paths::AppPaths::from_xdg()
                .prefixes_root()
                .join("default")
        } else {
            PathBuf::from(trimmed)
        }
    }

    /// Proton is identified by the scanned runner list, then by its `toolmanifest.vdf` (the
    /// authoritative marker Steam itself writes), and only then by the binary name — a renamed
    /// build or a plain Wine sitting in a directory called "proton" both defeated the old check.
    pub fn is_proton_runner(path: &str) -> bool {
        let file = Path::new(path);
        is_proton_binary(file) || file.ancestors().take(4).any(is_proton_dir)
    }

    /// Directory that holds the `proton` script for a runner path (`…/files/bin/wine` included).
    pub fn proton_root(runner_path: &str) -> PathBuf {
        let file = Path::new(runner_path);
        if is_proton_dir(file) {
            return file.to_path_buf();
        }
        let parent = file.parent().unwrap_or(file);
        // `files/bin/wine` sits two levels below the tool root, so walk a few ancestors up.
        parent
            .ancestors()
            .take(4)
            .find(|dir| is_proton_dir(dir))
            .map(Path::to_path_buf)
            .unwrap_or_else(|| parent.to_path_buf())
    }

    /// The tree a game and every prefix tool actually write to.
    ///
    /// * Proton: `<compatdata>/pfx`, after laying out (or migrating) the prefix. UMU and a direct
    ///   `proton run` therefore share one layout and can be switched between freely.
    /// * Wine: the configured prefix itself.
    ///
    /// This is also the repair path: every layout this launcher ever produced (`pfx -> .`, or a
    /// flat `drive_c` beside an empty `pfx/`) is normalised here on first use, which is why the
    /// call sites do not have to care.
    pub fn effective_prefix(runner_path: &str, prefix: &Path) -> PathBuf {
        if !Self::is_proton_runner(runner_path) {
            return prefix.to_path_buf();
        }
        prepare_proton_prefix(prefix).unwrap_or_else(|_| proton_prefix(prefix))
    }

    /// Locates `umu-run` on PATH or in UMU's per-user install locations. Validation (asking the
    /// launcher for its version) is a separate command, so a launch never waits on it.
    pub fn find_umu_run() -> Option<PathBuf> {
        crate::umu::find_installed()
    }

    fn wine_path(runner_path: &str, is_proton: bool) -> Option<PathBuf> {
        if is_proton {
            let root = Self::proton_root(runner_path);
            for candidate in [
                root.join("files/bin/wine"),
                root.join("files/bin/wine64"),
                root.join("dist/bin/wine"),
                root.join("dist/bin/wine64"),
            ] {
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
            return None;
        }
        let candidate = Path::new(runner_path);
        (candidate.components().count() > 1 && candidate.is_file()).then(|| candidate.to_path_buf())
    }

    /// The `wineserver` shipped with the runner, used to tell whether it understands ntsync.
    fn wineserver_path(runner_path: &str, is_proton: bool) -> Option<PathBuf> {
        if is_proton {
            let root = Self::proton_root(runner_path);
            for candidate in [
                root.join("files/bin/wineserver"),
                root.join("dist/bin/wineserver"),
            ] {
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
            return None;
        }
        let candidate = Path::new(runner_path).parent()?.join("wineserver");
        candidate.is_file().then_some(candidate)
    }

    pub fn find_executable(game_dir: &Path, exec_file_name: &str) -> Option<PathBuf> {
        // The API reports Windows separators in nested paths (`bin\\game.exe`).
        let exec_file_name = &exec_file_name.replace('\\', "/");
        let direct = game_dir.join(exec_file_name);
        if direct.exists() {
            return Some(direct);
        }

        // Case-insensitive search in direct folder
        if let Ok(entries) = fs::read_dir(game_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file()
                    && let Some(name) = path.file_name().and_then(|n| n.to_str())
                    && name.eq_ignore_ascii_case(exec_file_name)
                {
                    return Some(path);
                }
            }
        }

        // Recursive search (up to 3 levels deep)
        fn search_recursive(dir: &Path, target: &str, depth: usize) -> Option<PathBuf> {
            if depth > 3 {
                return None;
            }
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        if let Some(found) = search_recursive(&path, target, depth + 1) {
                            return Some(found);
                        }
                    } else if path.is_file()
                        && let Some(name) = path.file_name().and_then(|n| n.to_str())
                        && name.eq_ignore_ascii_case(target)
                    {
                        return Some(path);
                    }
                }
            }
            None
        }

        search_recursive(game_dir, exec_file_name, 1)
    }

    // Positional launch/download arguments mirror the Tauri command surface; grouping them
    // into a struct would just move the same parameters one level down.
    #[allow(clippy::too_many_arguments)]
    pub fn spawn_game(
        runner_path: &str,
        is_proton: bool,
        wine_prefix: &Path,
        game_dir: &Path,
        exec_file_name: &str,
        execute_args: &str,
        custom_wrapper: &str,
        extra_env: &HashMap<String, String>,
        use_umu: bool,
        concurrent_prefix_launch: bool,
        prefer_discrete_gpu: bool,
        performance_options: &PerformanceOptions,
        game_id: Option<&str>,
    ) -> Result<(std::process::Child, PathBuf), String> {
        let umu = if is_proton && use_umu {
            Self::find_umu_run()
        } else {
            None
        };
        if !Path::new(runner_path).exists() {
            return Err(local_error(
                "runner_not_found",
                &[("detail", runner_path.to_string())],
            ));
        }
        let game_exe = Self::find_executable(game_dir, exec_file_name).ok_or_else(|| {
            local_error(
                "game_executable_not_found",
                &[("detail", format!("{exec_file_name} in {game_dir:?}"))],
            )
        })?;

        let work_dir = game_exe.parent().unwrap_or(game_dir);
        let proton_root = is_proton.then(|| Self::proton_root(runner_path));
        // One layout for every Proton launch: `<compatdata>/pfx` is the Wine tree, the compatdata
        // root holds Proton's bookkeeping. UMU gets the root as WINEPREFIX and keeps the tree.
        let effective_prefix = Self::effective_prefix(runner_path, wine_prefix);
        let compat_data = is_proton.then(|| proton_data_path(wine_prefix));

        // Ensure the prefix / compatdata root exists before Proton or Wine boots into it.
        if let Some(data_dir) = &compat_data {
            let _ = fs::create_dir_all(data_dir);
        }
        let _ = fs::create_dir_all(&effective_prefix);

        // A prefix that predates this runner may lack the vkd3d DLLs and fonts Proton ships; top
        // it up before the game starts. Proton's own setup handles a fresh prefix.
        if let Some(root) = &proton_root {
            crate::wine_env::seed_proton_prefix(root, &effective_prefix);
        }

        // With UMU the executable is the game itself; UMU resolves the Proton tool from
        // PROTONPATH, so no `proton run` verb and no Steam env from us.
        let mut runner_cmd = Vec::new();
        if let Some(umu_bin) = &umu {
            runner_cmd = umu_runner_command(umu_bin, concurrent_prefix_launch);
        } else if is_proton {
            runner_cmd.push(runner_path.to_string());
            runner_cmd.push("run".to_string());
        } else {
            runner_cmd.push(runner_path.to_string());
        }

        let mut game_cmd = vec![game_exe.to_string_lossy().to_string()];
        game_cmd.extend(split_args(execute_args));

        let final_cmd = wrap_performance_options(
            compose_command(&runner_cmd, &game_cmd, custom_wrapper),
            performance_options,
            find_system_executable,
        )?;
        if final_cmd.is_empty() {
            return Err("the_command_is_empty".to_string());
        }

        let mut process = Command::new(&final_cmd[0]);
        if final_cmd.len() > 1 {
            process.args(&final_cmd[1..]);
        }

        process.current_dir(work_dir);

        if umu.is_some() {
            if let Some(root) = &proton_root {
                let compat_data = compat_data.as_deref().unwrap_or(wine_prefix);
                for (key, value) in umu_environment(root, compat_data, game_dir) {
                    process.env(key, value);
                }
            }
        } else if is_proton {
            // Proton is not wine: without the Steam compatibility env it aborts early (or silently
            // runs the wrong runtime), so set the sane defaults before spawning.
            let root = steam_install_path_for_runner(Path::new(runner_path)).ok_or_else(|| {
                "steam_not_found_a_proton_runner_needs_the_steam_client".to_string()
            })?;
            process.env(
                "STEAM_COMPAT_CLIENT_INSTALL_PATH",
                root.to_string_lossy().to_string(),
            );
            if let Some(data_dir) = &compat_data {
                process.env(
                    "STEAM_COMPAT_DATA_PATH",
                    data_dir.to_string_lossy().to_string(),
                );
            }
            // Point WINEPREFIX at `<compatdata>/pfx`, never at the compatdata root itself,
            // so Proton does not mix `drive_c` and `pfx -> .` into the parent directory.
            process.env("WINEPREFIX", effective_prefix.to_string_lossy().to_string());
        } else {
            process.env("WINEPREFIX", effective_prefix.to_string_lossy().to_string());
        }

        process.env("LANG", "ja_JP.UTF-8");
        process.env("LC_ALL", "ja_JP.UTF-8");
        process.env("WINEDEBUG", "-all");

        let wineserver = Self::wineserver_path(runner_path, is_proton);
        let mut launch_env = crate::wine_env::sync_environment(wineserver.as_deref());
        let cache_root = compat_data.as_deref().unwrap_or(&effective_prefix);
        launch_env.extend(crate::wine_env::shader_cache_environment(cache_root));
        if is_proton {
            // Run Proton's binaries under its own seccomp profile and keep Steam-specific ids
            // neutral; otherwise Proton and Steam Input make assumptions about the game.
            launch_env.push(("PROTON_USE_SECCOMP".to_string(), "1".to_string()));
            if umu.is_none() {
                launch_env.push(("SteamAppId".to_string(), "0".to_string()));
                launch_env.push(("SteamGameId".to_string(), "0".to_string()));
            }
        }
        if umu.is_some() {
            // UMU owns the runtime; do not let it hand the game to a Steam client.
            launch_env.push(("UMU_USE_STEAM".to_string(), "0".to_string()));
        }
        launch_env.extend(crate::gpu::environment(prefer_discrete_gpu));
        let wayland_available = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty())
            || std::env::var_os("WAYLAND_SOCKET").is_some_and(|v| !v.is_empty());
        let (perf_env, unset_display) =
            performance_environment(performance_options, wayland_available);
        launch_env.extend(perf_env);
        for (key, value) in launch_env {
            process.env(key, value);
        }
        if unset_display {
            process.env_remove("DISPLAY");
        }
        if let Some(id) = game_id.map(str::trim).filter(|id| !id.is_empty()) {
            process.env("DMMGP_GAME_ID", id);
        }

        // User overrides win over non-reserved generated variables above.
        apply_user_extra_env(&mut process, extra_env);

        // UMU defaults to `waitforexitandrun`, which waits for the shared prefix's wineserver
        // to exit. When this prefix already has an app-managed game, explicitly select Proton's
        // `run` verb both as UMU's CLI verb and environment override.
        if umu.is_some() && concurrent_prefix_launch {
            process.env("PROTON_VERB", "run");
        }

        let child = process
            .spawn()
            .map_err(|e| local_error("game_launch_failed", &[("detail", e.to_string())]))?;
        Ok((child, game_exe))
    }

    fn apply_winetricks_runner_env(cmd: &mut Command, runner_path: &str, is_proton: bool) {
        if let Some(wine) = Self::wine_path(runner_path, is_proton) {
            cmd.env("WINE", wine);
        }
        if let Some(wineserver) = Self::wineserver_path(runner_path, is_proton) {
            cmd.env("WINESERVER", wineserver);
        }
    }

    fn build_umu_winetricks_command(
        umu_run: &Path,
        proton_root: &Path,
        prefix: &Path,
        arg: &str,
    ) -> Command {
        let compat_data = proton_data_path(prefix);
        let _ = prepare_proton_prefix(&compat_data);
        let mut cmd = Command::new(umu_run);
        cmd.arg("winetricks")
            .arg(arg)
            .env("PROTONPATH", proton_root.to_string_lossy().to_string())
            .env("GAMEID", "umu-default")
            .env("WINEPREFIX", compat_data.to_string_lossy().to_string())
            .env("LANG", "ja_JP.UTF-8");
        // steamrt4 (Debian-based) has /etc/ssl/certs/ca-certificates.crt but not /etc/ssl/cert.pem.
        if Path::new("/etc/ssl/certs/ca-certificates.crt").exists() {
            cmd.env("SSL_CERT_FILE", "/etc/ssl/certs/ca-certificates.crt")
                .env("CURL_CA_BUNDLE", "/etc/ssl/certs/ca-certificates.crt");
        }
        cmd
    }

    pub fn launch_umu_winetricks_gui(
        umu_run: &Path,
        proton_root: &Path,
        prefix: &Path,
    ) -> Result<(), String> {
        Self::build_umu_winetricks_command(umu_run, proton_root, prefix, "--gui")
            .spawn()
            .map_err(|e| {
                local_error(
                    "could_not_start_the_winetricks_gui",
                    &[("detail", e.to_string())],
                )
            })?;
        Ok(())
    }

    pub fn launch_winetricks_gui(
        runner_path: &str,
        is_proton: bool,
        wine_prefix: &Path,
    ) -> Result<(), String> {
        let _ = fs::create_dir_all(wine_prefix);
        let mut cmd = Command::new("winetricks");
        cmd.arg("--gui")
            .env("WINEPREFIX", wine_prefix.to_string_lossy().to_string())
            .env("LANG", "ja_JP.UTF-8");
        Self::apply_winetricks_runner_env(&mut cmd, runner_path, is_proton);
        cmd.spawn().map_err(|e| {
            local_error(
                "could_not_start_the_winetricks_gui",
                &[("detail", e.to_string())],
            )
        })?;
        Ok(())
    }

    /// Winetricks verbs are passed to a shell script, so accept only the shape a verb has.
    fn validate_winetricks_verb(verb: &str) -> Result<String, String> {
        let verb = verb.trim();
        let valid = !verb.is_empty()
            && verb.len() <= 64
            && !verb.starts_with('-')
            && verb
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '+' | '-'));
        if !valid {
            return Err(local_error(
                "invalid_winetricks_verb",
                &[("detail", verb.to_string())],
            ));
        }
        Ok(verb.to_string())
    }

    fn spawn_and_stream(mut cmd: Command, mut on_line: impl FnMut(&str)) -> Result<String, String> {
        use std::io::{BufRead, BufReader};
        use std::process::Stdio;

        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = cmd
            .spawn()
            .map_err(|e| local_error("winetricks_failed", &[("detail", e.to_string())]))?;

        let mut stdout_buf = String::new();
        let mut stderr_buf = String::new();

        if let Some(stdout) = child.stdout.take() {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                on_line(&line);
                stdout_buf.push_str(&line);
                stdout_buf.push('\n');
            }
        }
        if let Some(stderr) = child.stderr.take() {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                on_line(&line);
                stderr_buf.push_str(&line);
                stderr_buf.push('\n');
            }
        }

        let status = child
            .wait()
            .map_err(|e| local_error("winetricks_failed", &[("detail", e.to_string())]))?;
        if status.success() {
            Ok(stdout_buf)
        } else {
            Err(stderr_buf)
        }
    }

    /// Runs a verb through UMU so it lands in the Proton prefix UMU manages. System winetricks
    /// against a Proton `pfx` sees a different DLL set than the game does.
    ///
    /// UMU derives the compatdata layout from `WINEPREFIX`, which must be the compatdata **root**
    /// (not `pfx/`), exactly like a launch: passing the tree would make UMU nest a second `pfx/`
    /// inside it.
    pub fn run_umu_winetricks(
        umu_run: &Path,
        proton_root: &Path,
        prefix: &Path,
        verb: &str,
        on_line: impl FnMut(&str),
    ) -> Result<String, String> {
        let verb = Self::validate_winetricks_verb(verb)?;
        let cmd = Self::build_umu_winetricks_command(umu_run, proton_root, prefix, &verb);
        Self::spawn_and_stream(cmd, on_line)
    }

    pub fn run_winetricks(
        runner_path: &str,
        is_proton: bool,
        wine_prefix: &Path,
        verb: &str,
        on_line: impl FnMut(&str),
    ) -> Result<String, String> {
        let verb = Self::validate_winetricks_verb(verb)?;
        let mut cmd = Command::new("winetricks");
        cmd.arg("-q")
            .arg(&verb)
            .env("WINEPREFIX", wine_prefix.to_string_lossy().to_string())
            .env("LANG", "ja_JP.UTF-8");
        Self::apply_winetricks_runner_env(&mut cmd, runner_path, is_proton);
        Self::spawn_and_stream(cmd, on_line)
    }

    fn winetricks_has_verb(verb: &str) -> bool {
        let Ok(list) = Command::new("winetricks").arg("list-all").output() else {
            return false;
        };
        if !list.status.success() {
            return false;
        }
        let verbs = String::from_utf8_lossy(&list.stdout);
        verbs
            .lines()
            .any(|line| line.split_whitespace().next() == Some(verb))
    }

    /// WebView2 runtime. Prefers the `winetricks webview2` verb (through UMU for Proton when
    /// enabled, or with the configured runner's `WINE`/`WINESERVER`), and falls back to
    /// Microsoft's Evergreen bootstrapper when `winetricks` is absent or lacks the verb.
    pub fn install_webview2(
        runner_path: &str,
        is_proton: bool,
        prefix: &Path,
        use_umu: bool,
    ) -> Result<String, String> {
        if Self::winetricks_has_verb("webview2") {
            let result = if is_proton
                && use_umu
                && let Some(umu_run) = Self::find_umu_run()
            {
                let proton_root = Self::proton_root(runner_path);
                Self::run_umu_winetricks(&umu_run, &proton_root, prefix, "webview2", |_| {})
            } else {
                let effective_prefix = Self::effective_prefix(runner_path, prefix);
                Self::run_winetricks(
                    runner_path,
                    is_proton,
                    &effective_prefix,
                    "webview2",
                    |_| {},
                )
            };
            return result
                .map(|_| "webview2_runtime_installed".to_string())
                .map_err(|detail| {
                    local_error("webview2_installation_failed", &[("detail", detail)])
                });
        }

        let installer = std::env::temp_dir().join("MicrosoftEdgeWebview2Setup.exe");
        let download = Command::new("curl")
            .args(["-fsSL", "-o"])
            .arg(&installer)
            .arg("https://go.microsoft.com/fwlink/p/?LinkId=2124703")
            .output()
            .map_err(|e| {
                local_error(
                    "could_not_download_the_webview2_installer",
                    &[("detail", e.to_string())],
                )
            })?;
        if !download.status.success() || !installer.exists() {
            return Err(local_error(
                "could_not_download_the_webview2_installer",
                &[(
                    "detail",
                    String::from_utf8_lossy(&download.stderr).trim().to_string(),
                )],
            ));
        }

        let installed = if is_proton {
            install_webview2_proton(runner_path, prefix, use_umu, &installer)
        } else {
            install_webview2_wine(runner_path, prefix, &installer)
        };
        match installed {
            Ok(()) => {
                let _ = fs::remove_file(&installer);
                Ok("webview2_runtime_installed".to_string())
            }
            Err(detail) => Err(local_error(
                "webview2_installation_failed",
                &[("detail", detail)],
            )),
        }
    }
}

/// Runs the downloaded bootstrapper with the configured Wine binary (falling back to `wine`/`wine64`).
fn install_webview2_wine(runner_path: &str, prefix: &Path, installer: &Path) -> Result<(), String> {
    let mut last_error = String::new();
    let mut candidates = Vec::new();
    if let Some(configured) = RunnerManager::wine_path(runner_path, false) {
        candidates.push(configured.to_string_lossy().into_owned());
    }
    candidates.push("wine".to_string());
    candidates.push("wine64".to_string());
    for wine in candidates {
        match Command::new(&wine)
            .arg(installer)
            .args(["/silent", "/install"])
            .env("WINEPREFIX", prefix)
            .env("LANG", "ja_JP.UTF-8")
            .env("WINEDEBUG", "-all")
            .output()
        {
            Ok(out) if out.status.success() => return Ok(()),
            Ok(out) => last_error = String::from_utf8_lossy(&out.stderr).to_string(),
            Err(e) => last_error = e.to_string(),
        }
    }
    Err(last_error)
}

/// Runs the bootstrapper inside the Proton runtime, so it installs into the same tree the game
/// boots. UMU owns the launch when it is enabled; otherwise `proton run` is called directly.
fn install_webview2_proton(
    runner_path: &str,
    prefix: &Path,
    use_umu: bool,
    installer: &Path,
) -> Result<(), String> {
    let proton_root = RunnerManager::proton_root(runner_path);
    let root = proton_data_path(prefix);
    let tree = prepare_proton_prefix(&root).map_err(|e| e.to_string())?;
    let work_dir = installer.parent().unwrap_or(Path::new("."));

    if use_umu && let Some(umu) = RunnerManager::find_umu_run() {
        let mut cmd = Command::new(umu);
        cmd.arg(installer).args(["/silent", "/install"]);
        for (key, value) in umu_environment(&proton_root, &root, work_dir) {
            cmd.env(key, value);
        }
        cmd.env("UMU_USE_STEAM", "0");
        return run_installer(cmd);
    }

    let steam_root = steam_install_path_for_runner(Path::new(runner_path))
        .ok_or_else(|| "steam_not_found_a_proton_runner_needs_the_steam_client".to_string())?;
    let mut cmd = Command::new(runner_path);
    cmd.arg("run")
        .arg(installer)
        .args(["/silent", "/install"])
        .env("STEAM_COMPAT_CLIENT_INSTALL_PATH", steam_root)
        .env("STEAM_COMPAT_DATA_PATH", &root)
        .env("WINEPREFIX", &tree)
        .env("SteamAppId", "0")
        .env("SteamGameId", "0")
        .env("LANG", "ja_JP.UTF-8");
    run_installer(cmd)
}

fn run_installer(mut cmd: Command) -> Result<(), String> {
    let output = cmd.output().map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

/// Detects whether a Proton runner supports WoW64 mode (`PROTON_USE_WOW64=1` or pure WoW64
/// layout without 32-bit Unix ELF binaries).
pub fn detect_wow64_support(proton_root: &Path) -> bool {
    let script = proton_root.join("proton");
    if let Ok(content) = fs::read_to_string(&script)
        && content.contains("PROTON_USE_WOW64")
    {
        return true;
    }
    for sub in ["files", "dist"] {
        let dist = proton_root.join(sub);
        if !dist.is_dir() {
            continue;
        }
        let has_wine64_only = dist.join("bin/wine64").is_file() && !dist.join("bin/wine").is_file();
        if has_wine64_only {
            return true;
        }
        let has_i386_windows = dist.join("lib/wine/i386-windows").is_dir()
            || dist.join("lib64/wine/i386-windows").is_dir();
        let has_i386_unix =
            dist.join("lib/wine/i386-unix").is_dir() || dist.join("lib64/wine/i386-unix").is_dir();
        if has_i386_windows && !has_i386_unix {
            return true;
        }
    }
    false
}

/// Environment variables owned by the launcher / Proton / UMU pipeline. User `extra_env`
/// entries must not silently overwrite them and corrupt prefix or runtime selection.
fn is_reserved_env_key(key: &str) -> bool {
    matches!(
        key,
        "DMMGP_GAME_ID"
            | "EXE"
            | "GAMEID"
            | "PROTONPATH"
            | "PROTON_VERB"
            | "RUNTIMEPATH"
            | "STORE"
            | "SteamAppId"
            | "SteamGameId"
            | "UMU_ID"
            | "UMU_NO_RUNTIME"
            | "WINEPREFIX"
            | "WINESERVER"
    ) || key.starts_with("STEAM_COMPAT_")
}

fn performance_environment(
    options: &PerformanceOptions,
    wayland_available: bool,
) -> (Vec<(String, String)>, bool) {
    let mut env = Vec::new();
    let mut unset_display = false;
    if options.fps_limit > 0 {
        let fps = options.fps_limit;
        env.push((
            "DXVK_CONFIG".to_string(),
            format!("dxgi.maxFrameRate={fps};d3d9.maxFrameRate={fps}"),
        ));
        env.push(("VKD3D_FRAME_RATE".to_string(), fps.to_string()));
    }
    let use_wayland = options.wayland && wayland_available;
    if use_wayland {
        env.push(("PROTON_ENABLE_WAYLAND".to_string(), "1".to_string()));
        env.push(("WINE_USE_EGL".to_string(), "1".to_string()));
        env.push(("WINE_DISABLE_FULLSCREEN_HACK".to_string(), "1".to_string()));
        env.push(("PROTON_USE_XALIA".to_string(), "0".to_string()));
        env.push(("PROTON_NO_STEAMINPUT".to_string(), "1".to_string()));
        unset_display = true;
    }
    if options.hdr && (options.gamescope || use_wayland) {
        env.push(("DXVK_HDR".to_string(), "1".to_string()));
        env.push(("ENABLE_GAMESCOPE_WSI".to_string(), "1".to_string()));
    }
    if options.wow64 {
        env.push(("PROTON_USE_WOW64".to_string(), "1".to_string()));
    }
    (env, unset_display)
}

/// Finds running processes tagged with `DMMGP_GAME_ID=<product_id>` and stops them cleanly
/// (`SIGTERM`, then `SIGKILL` for survivors after a short grace period).
#[cfg(target_os = "linux")]
pub fn stop_game_by_id(product_id: &str) -> Result<usize, String> {
    let trimmed = product_id.trim();
    if trimmed.is_empty() {
        return Err("Product ID cannot be empty".into());
    }
    let needle = format!("DMMGP_GAME_ID={trimmed}");
    let my_pid = std::process::id();
    let mut pids: Vec<i32> = Vec::new();

    if let Ok(entries) = fs::read_dir("/proc") {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(pid) = name.to_string_lossy().parse::<i32>().ok() else {
                continue;
            };
            if pid <= 0 || pid as u32 == my_pid {
                continue;
            }
            let Ok(environ) = fs::read(entry.path().join("environ")) else {
                continue;
            };
            if environ
                .split(|b| *b == 0)
                .any(|item| item == needle.as_bytes())
            {
                pids.push(pid);
            }
        }
    }

    if pids.is_empty() {
        return Ok(0);
    }

    for &pid in &pids {
        unsafe {
            libc::kill(pid, libc::SIGTERM);
        }
    }

    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(1500);
    while std::time::Instant::now() < deadline {
        if pids
            .iter()
            .all(|&pid| !Path::new(&format!("/proc/{pid}")).exists())
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }

    for &pid in &pids {
        if Path::new(&format!("/proc/{pid}")).exists() {
            unsafe {
                libc::kill(pid, libc::SIGKILL);
            }
        }
    }

    Ok(pids.len())
}

fn apply_user_extra_env(
    process: &mut Command,
    extra_env: &std::collections::HashMap<String, String>,
) {
    for (k, v) in extra_env {
        if is_reserved_env_key(k) {
            log::warn!("Ignoring reserved environment variable override: {k}");
            continue;
        }
        process.env(k, v);
    }
}

#[cfg(test)]
mod execution_tests {
    use super::*;

    fn test_temp_dir(name: &str) -> PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "dmmgp-native-{name}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn libraryfolders_parser_handles_modern_legacy_and_escaped_paths() {
        let parsed = parse_library_folder_paths(
            r#"
            // Steam library locations
            "libraryfolders"
            {
                "0" { "path" "/home/user/.local/share/Steam" "apps" { "123" "1" } }
                "1" "/mnt/Steam Library"
                "2" { "path" "C:\\Games\\Steam" }
            }
            "#,
        )
        .unwrap();

        assert_eq!(
            parsed,
            vec![
                PathBuf::from("/home/user/.local/share/Steam"),
                PathBuf::from("/mnt/Steam Library"),
                PathBuf::from(r"C:\Games\Steam"),
            ]
        );
        assert!(parse_library_folder_paths(r#""libraryfolders" { "0" { "path" } }"#).is_none());
    }

    #[test]
    fn runner_scan_finds_proton_in_a_secondary_steam_library() {
        let root = test_temp_dir("steam-libraries");
        let home = root.join("home");
        let steam = home.join(".local/share/Steam");
        let secondary = root.join("secondary-library");
        fs::create_dir_all(steam.join("steamapps")).unwrap();
        fs::create_dir_all(steam.join("config")).unwrap();
        let proton_dir = secondary.join("steamapps/common/GE-Proton-Test");
        fs::create_dir_all(&proton_dir).unwrap();
        fs::write(proton_dir.join("proton"), b"").unwrap();
        fs::write(
            proton_dir.join("toolmanifest.vdf"),
            r#""manifest" { "compatmanager_layer_name" "proton" }"#,
        )
        .unwrap();
        let invalid_dir = secondary.join("steamapps/common/Not-Proton");
        fs::create_dir_all(&invalid_dir).unwrap();
        fs::write(invalid_dir.join("proton"), b"").unwrap();

        let libraryfolders = format!(
            r#""libraryfolders" {{ "0" {{ "path" "{}" }} "1" {{ "path" "{}" }} }}"#,
            steam.display(),
            secondary.display()
        );
        fs::write(steam.join("steamapps/libraryfolders.vdf"), libraryfolders).unwrap();

        let roots = steam_roots_for(Some(&home), Some(&home.join(".local/share")));
        let runners = RunnerManager::scan_runners_from(&roots, &[]);

        assert!(runners.iter().any(|runner| {
            runner.name == "Proton (GE-Proton-Test)"
                && runner.path == proton_dir.join("proton").to_string_lossy()
        }));
        assert!(
            runners
                .iter()
                .all(|runner| runner.name != "Proton (Not-Proton)")
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn steam_roots_include_flatpak_and_custom_xdg_data_locations() {
        let root = test_temp_dir("steam-roots");
        let home = root.join("home");
        let xdg_data = root.join("xdg-data");
        let flatpak = home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam");
        let custom = xdg_data.join("Steam");
        fs::create_dir_all(flatpak.join("steamapps")).unwrap();
        fs::create_dir_all(custom.join("steamapps")).unwrap();

        let roots = steam_roots_for(Some(&home), Some(&xdg_data));
        assert!(roots.contains(&flatpak));
        assert!(roots.contains(&custom));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn proton_runner_uses_the_steam_root_for_its_library() {
        let root = test_temp_dir("steam-runner-root");
        let native = root.join("native-steam");
        let flatpak = root.join("flatpak-steam");
        let library = root.join("external-library");
        fs::create_dir_all(native.join("steamapps")).unwrap();
        fs::create_dir_all(flatpak.join("steamapps")).unwrap();
        fs::create_dir_all(library.join("steamapps/common/GE-Proton")).unwrap();
        fs::write(
            flatpak.join("steamapps/libraryfolders.vdf"),
            format!(
                r#""libraryfolders" {{ "0" {{ "path" "{}" }} "1" {{ "path" "{}" }} }}"#,
                flatpak.display(),
                library.display()
            ),
        )
        .unwrap();

        assert_eq!(
            steam_root_for_runner(
                &[native.clone(), flatpak.clone()],
                &library.join("steamapps/common/GE-Proton/proton")
            ),
            Some(flatpak)
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn args_are_split_on_whitespace() {
        assert_eq!(
            split_args("--dmm-game-id 1234 -mode full"),
            vec!["--dmm-game-id", "1234", "-mode", "full"]
        );
    }

    #[test]
    fn quoted_args_keep_their_spaces() {
        assert_eq!(
            split_args(r#"--datadir "C:\Program Files\Game\" -log"#),
            vec!["--datadir", r"C:\Program Files\Game\", "-log"]
        );
    }

    #[test]
    fn empty_args_produce_nothing() {
        assert!(split_args("").is_empty());
        assert!(split_args("   ").is_empty());
    }

    #[test]
    fn arguments_without_quotes_are_untouched() {
        assert_eq!(
            split_args("-screen-fullscreen 1"),
            vec!["-screen-fullscreen", "1"]
        );
    }

    fn argv(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|part| part.to_string()).collect()
    }

    #[test]
    fn structured_performance_options_wrap_the_runner_in_order() {
        let options = PerformanceOptions {
            gamemode: true,
            mangohud: true,
            gamescope: true,
            gamescope_width: 1920,
            gamescope_height: 1080,
            gamescope_fps: 60,
            gamescope_fullscreen: true,
            ..PerformanceOptions::default()
        };
        let command = wrap_performance_options(
            argv(&["/usr/bin/umu-run", "/games/game.exe"]),
            &options,
            |name| Some(PathBuf::from(format!("/usr/bin/{name}"))),
        )
        .unwrap();
        assert_eq!(
            command,
            argv(&[
                "/usr/bin/gamemoderun",
                "/usr/bin/mangohud",
                "/usr/bin/gamescope",
                "-W",
                "1920",
                "-H",
                "1080",
                "-r",
                "60",
                "-f",
                "--",
                "/usr/bin/umu-run",
                "/games/game.exe",
            ])
        );
    }

    #[test]
    fn discord_rich_presence_is_opt_in() {
        let settings = RunnerSettings::default();
        assert!(settings.validate().is_ok());
        let mut settings = settings;
        settings.discord_rich_presence_enabled = true;
        assert!(settings.validate().is_ok());
    }

    #[test]
    fn enabled_performance_tool_must_be_installed() {
        let options = PerformanceOptions {
            mangohud: true,
            ..PerformanceOptions::default()
        };
        assert_eq!(
            wrap_performance_options(argv(&["/usr/bin/proton", "run"]), &options, |_| None)
                .unwrap_err(),
            "MangoHud is enabled, but `mangohud` was not found on PATH"
        );
    }

    #[test]
    fn invalid_gamescope_values_are_rejected() {
        let options = PerformanceOptions {
            gamescope_fps: 1,
            ..PerformanceOptions::default()
        };
        assert!(options.validate().is_err());
    }

    #[test]
    fn a_native_wrapper_surrounds_the_whole_launch() {
        assert_eq!(
            compose_command(
                &argv(&["/usr/bin/umu-run"]),
                &argv(&["/games/game.exe", "-fullscreen"]),
                "gamemoderun %command%",
            ),
            argv(&[
                "gamemoderun",
                "/usr/bin/umu-run",
                "/games/game.exe",
                "-fullscreen"
            ])
        );
    }

    /// A `.exe` wrapper started from outside the runtime is handed to `binfmt_misc`, which boots
    /// plain Wine against the compatdata root and leaves a flat prefix there. It belongs inside.
    #[test]
    fn a_windows_wrapper_runs_inside_the_runner() {
        assert_eq!(
            compose_command(
                &argv(&["/tool/proton", "run"]),
                &argv(&["/games/game.exe", "-mode", "full"]),
                "/mods/start.exe %command%",
            ),
            argv(&[
                "/tool/proton",
                "run",
                "/mods/start.exe",
                "/games/game.exe",
                "-mode",
                "full"
            ])
        );
    }

    /// One wrapper string can carry both kinds: the native tools in front wrap the whole launch,
    /// the Windows executable after them runs inside the runtime.
    #[test]
    fn a_native_tool_in_front_of_a_windows_wrapper_stays_outside() {
        assert_eq!(
            compose_command(
                &argv(&["/usr/bin/umu-run"]),
                &argv(&["/games/game.exe"]),
                "gamemoderun /mods/start.exe %command%",
            ),
            argv(&[
                "gamemoderun",
                "/usr/bin/umu-run",
                "/mods/start.exe",
                "/games/game.exe"
            ])
        );
    }

    #[test]
    fn a_wrapper_without_command_gets_the_launch_appended() {
        assert_eq!(
            compose_command(
                &argv(&["/usr/bin/wine"]),
                &argv(&["/games/game.exe"]),
                "mangohud",
            ),
            argv(&["mangohud", "/usr/bin/wine", "/games/game.exe"])
        );
        assert_eq!(
            compose_command(&argv(&["/usr/bin/wine"]), &argv(&["/games/game.exe"]), ""),
            argv(&["/usr/bin/wine", "/games/game.exe"])
        );
    }

    #[test]
    fn winetricks_verbs_are_validated_before_reaching_a_shell() {
        for invalid in ["", "   ", "-q", "cjkfonts;uname", "a b", "../x", "x|y"] {
            assert!(
                RunnerManager::validate_winetricks_verb(invalid).is_err(),
                "{invalid:?} must be rejected"
            );
        }
        assert_eq!(
            RunnerManager::validate_winetricks_verb(" vcrun2022 ").unwrap(),
            "vcrun2022"
        );
        assert!(RunnerManager::validate_winetricks_verb("dotnet48").is_ok());
        assert!(RunnerManager::validate_winetricks_verb("win10").is_ok());
        assert!(RunnerManager::validate_winetricks_verb("d3dx9_43").is_ok());
    }

    #[test]
    fn winetricks_uses_proton_wine_and_wineserver_when_present() {
        let dir = tool_manifest_dir("winetricks-env");
        fs::create_dir_all(dir.join("files/bin")).unwrap();
        let wine = dir.join("files/bin/wine");
        let wineserver = dir.join("files/bin/wineserver");
        fs::write(&wine, b"").unwrap();
        fs::write(&wineserver, b"").unwrap();

        let mut cmd = Command::new("winetricks");
        RunnerManager::apply_winetricks_runner_env(
            &mut cmd,
            &dir.join("proton").to_string_lossy(),
            true,
        );
        let envs: HashMap<_, _> = cmd
            .get_envs()
            .filter_map(|(k, v)| Some((k.to_str()?.to_string(), v?.to_str()?.to_string())))
            .collect();
        assert_eq!(envs.get("WINE"), Some(&wine.to_string_lossy().to_string()));
        assert_eq!(
            envs.get("WINESERVER"),
            Some(&wineserver.to_string_lossy().to_string())
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn proton_prefix_nests_inside_data_path() {
        assert_eq!(
            proton_prefix(Path::new(
                "/home/u/.local/share/dmmgp-native/prefixes/default"
            )),
            PathBuf::from("/home/u/.local/share/dmmgp-native/prefixes/default/pfx")
        );
    }

    #[test]
    fn proton_prefix_is_not_doubled_when_already_pfx() {
        let pfx = Path::new("/data/compatdata/123/pfx");
        assert_eq!(proton_prefix(pfx), PathBuf::from(pfx));
        assert_eq!(proton_data_path(pfx), PathBuf::from("/data/compatdata/123"));
    }

    #[test]
    fn proton_data_path_is_the_prefix_itself_otherwise() {
        let prefix = Path::new("/data/compatdata/123");
        assert_eq!(proton_data_path(prefix), PathBuf::from(prefix));
    }

    #[test]
    fn umu_prefix_bus_name_uses_md5_of_the_compatdata_path() {
        assert_eq!(
            umu_prefix_bus_name(Path::new("abc")),
            "--bus-name=com.steampowered.App900150983cd24fb0d6963f7d28e17f72"
        );
    }

    /// UMU's `setup_pfx` (and older builds) leave `drive_c` next to `pfx -> .`. Steam never does,
    /// and neither may the launcher: the Wine tree belongs in `pfx/`, Proton's bookkeeping at the
    /// root.
    #[cfg(unix)]
    fn flat_prefix(tag: &str) -> PathBuf {
        use std::os::unix::fs::symlink;

        let root = std::env::temp_dir().join(format!("dmmgp-native-flat-{tag}"));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("drive_c/windows/system32")).unwrap();
        fs::create_dir_all(root.join("dosdevices")).unwrap();
        symlink("../drive_c", root.join("dosdevices/c:")).unwrap();
        for file in ["system.reg", "user.reg", "userdef.reg", ".update-timestamp"] {
            fs::write(root.join(file), b"wine").unwrap();
        }
        fs::write(root.join("config_info"), b"proton").unwrap();
        fs::write(root.join("version"), b"dwproton-11.0-16").unwrap();
        fs::write(root.join("tracked_files"), b"system.reg\n").unwrap();
        fs::write(root.join("winetricks.log"), b"cjkfonts\n").unwrap();
        symlink(".", root.join("pfx")).unwrap();
        root
    }

    #[cfg(unix)]
    #[test]
    fn a_flat_prefix_is_migrated_into_the_steam_layout() {
        let root = flat_prefix("migrate");
        assert!(
            migrate_to_pfx_layout(&root),
            "the flat layout must be rewritten"
        );

        let pfx = root.join("pfx");
        assert!(!fs::symlink_metadata(&pfx).unwrap().file_type().is_symlink());
        assert!(pfx.join("drive_c/windows/system32").is_dir());
        assert!(pfx.join("system.reg").is_file());
        assert!(pfx.join("winetricks.log").is_file());
        assert!(
            fs::read_link(pfx.join("dosdevices/c:")).unwrap() == Path::new("../drive_c"),
            "relative drive links keep working inside pfx/"
        );
        for kept in ["config_info", "version", "tracked_files"] {
            assert!(
                root.join(kept).is_file(),
                "{kept} belongs to the compatdata root"
            );
        }
        assert!(!root.join("drive_c").exists(), "nothing may be left flat");

        assert!(
            !migrate_to_pfx_layout(&root),
            "migration must be idempotent"
        );
        let _ = fs::remove_dir_all(&root);
    }

    /// The regression this repairs: a Wine process started with the compatdata root as
    /// `WINEPREFIX` (a wrapper `.exe` reaching `binfmt_misc`) writes a flat tree next to the real,
    /// but empty, `pfx/` directory that Proton is supposed to fill.
    #[cfg(unix)]
    #[test]
    fn a_tree_beside_an_empty_pfx_is_moved_inside() {
        use std::os::unix::fs::symlink;

        let root = std::env::temp_dir().join("dmmgp-native-stray-tree");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("pfx")).unwrap();
        fs::create_dir_all(root.join("drive_c/users/tenshou170")).unwrap();
        fs::create_dir_all(root.join("dosdevices")).unwrap();
        symlink("../drive_c", root.join("dosdevices/c:")).unwrap();
        for file in ["system.reg", "user.reg", "userdef.reg"] {
            fs::write(root.join(file), b"wine").unwrap();
        }

        assert!(migrate_to_pfx_layout(&root));
        let pfx = root.join("pfx");
        assert!(pfx.join("drive_c/users/tenshou170").is_dir());
        assert!(pfx.join("system.reg").is_file());
        assert!(
            fs::read_link(pfx.join("dosdevices/c:")).unwrap() == Path::new("../drive_c"),
            "drive links stay relative to the tree"
        );
        assert!(
            !root.join("drive_c").exists() && !root.join("system.reg").exists(),
            "the root keeps only compatdata bookkeeping"
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn a_pfx_linked_to_another_prefix_is_left_alone() {
        use std::os::unix::fs::symlink;

        let root = std::env::temp_dir().join("dmmgp-native-foreign-pfx");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("drive_c")).unwrap();
        fs::write(root.join("system.reg"), b"wine").unwrap();
        symlink("/somewhere/else/pfx", root.join("pfx")).unwrap();

        assert!(!migrate_to_pfx_layout(&root));
        assert!(
            fs::read_link(root.join("pfx")).unwrap() == Path::new("/somewhere/else/pfx"),
            "somebody else's prefix is not ours to rewrite"
        );
        assert!(root.join("drive_c").is_dir());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn preparing_a_proton_prefix_creates_a_real_pfx_tree() {
        let root = std::env::temp_dir().join("dmmgp-native-prepare-proton");
        let _ = fs::remove_dir_all(&root);

        let tree = prepare_proton_prefix(&root).expect("the tree is created");
        assert_eq!(tree, root.join("pfx"));
        assert!(tree.is_dir());
        assert!(
            !fs::symlink_metadata(&tree)
                .unwrap()
                .file_type()
                .is_symlink(),
            "a real directory keeps UMU's setup_pfx from linking pfx back to the root"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn proton_always_targets_pfx_and_wine_targets_the_prefix_itself() {
        let root = std::env::temp_dir().join("dmmgp-native-prefix-tree");
        let _ = fs::remove_dir_all(&root);
        let tool = tool_manifest_dir("prefix-tree");
        let proton = tool.join("proton").to_string_lossy().to_string();

        assert_eq!(
            RunnerManager::effective_prefix(&proton, &root),
            root.join("pfx")
        );

        let wine = root.join("bin/wine");
        fs::create_dir_all(wine.parent().unwrap()).unwrap();
        fs::write(&wine, b"").unwrap();
        assert_eq!(
            RunnerManager::effective_prefix(&wine.to_string_lossy(), &root),
            root,
            "system Wine writes drive_c straight into the configured prefix"
        );

        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&tool);
    }

    #[test]
    fn windows_separators_in_exec_name_are_normalised() {
        let dir = std::env::temp_dir().join("dmmgp-native-exec-test");
        let nested = dir.join("bin");
        fs::create_dir_all(&nested).unwrap();
        fs::write(nested.join("game.exe"), b"").unwrap();
        let found = RunnerManager::find_executable(&dir, r"bin\game.exe");
        assert_eq!(found, Some(nested.join("game.exe")));
        let _ = fs::remove_dir_all(&dir);
    }

    fn fresh_prefix(tag: &str) -> PathBuf {
        let prefix = std::env::temp_dir().join(format!("dmmgp-native-prefix-{tag}"));
        let _ = fs::remove_dir_all(&prefix);
        fs::create_dir_all(&prefix).unwrap();
        prefix
    }

    fn token_in(prefix: &Path, user: &str, file_name: &str) -> PathBuf {
        prefix
            .join("drive_c/users")
            .join(user)
            .join(".DMMGamePlayer")
            .join(file_name)
    }

    #[test]
    fn drm_token_for_proton_is_seeded_into_a_fresh_prefix() {
        let prefix = fresh_prefix("drm-proton");
        RunnerManager::write_prefix_drm_token("encoded-id", "token-value", &prefix, true);
        assert_eq!(
            fs::read_to_string(token_in(&prefix, "steamuser", "encoded-id")).unwrap(),
            "token-value"
        );
        let _ = fs::remove_dir_all(&prefix);
    }

    /// System Wine runs the game as the Unix login, not `steamuser` (Bottles creates
    /// `drive_c/users/<login>` for that reason); the token has to follow the same profile.
    #[test]
    fn drm_token_for_wine_targets_the_login_profile() {
        let prefix = fresh_prefix("drm-wine");
        RunnerManager::write_prefix_drm_token("encoded-id", "token-value", &prefix, false);
        let user = host_wine_user();
        assert_eq!(
            fs::read_to_string(token_in(&prefix, &user, "encoded-id")).unwrap(),
            "token-value"
        );
        let _ = fs::remove_dir_all(&prefix);
    }

    #[test]
    fn drm_token_fills_every_existing_profile() {
        let prefix = fresh_prefix("drm-all");
        for user in ["alice", "steamuser", "Public"] {
            fs::create_dir_all(prefix.join("drive_c/users").join(user)).unwrap();
        }
        RunnerManager::write_prefix_drm_token("encoded-id", "token-value", &prefix, false);
        let primary = host_wine_user();
        for user in ["alice", "steamuser", primary.as_str()] {
            assert_eq!(
                fs::read_to_string(token_in(&prefix, user, "encoded-id")).unwrap(),
                "token-value",
                "{user} should receive the token"
            );
        }
        assert!(
            !token_in(&prefix, "Public", "encoded-id").exists(),
            "system profiles must not receive the token"
        );
        let _ = fs::remove_dir_all(&prefix);
    }

    #[test]
    fn an_empty_prefix_setting_falls_back_to_the_app_prefix() {
        assert_eq!(
            RunnerManager::resolve_prefix("   "),
            crate::paths::AppPaths::from_xdg()
                .prefixes_root()
                .join("default")
        );
        assert_eq!(
            RunnerManager::resolve_prefix("/tmp/custom-prefix"),
            PathBuf::from("/tmp/custom-prefix")
        );
    }

    fn tool_manifest_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dmmgp-native-proton-ru-{}", tag));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("files/bin")).unwrap();
        fs::write(
            dir.join("toolmanifest.vdf"),
            "\"manifest\"\n{\n\t\"version\" \"2\"\n\t\"commandline\" \"%command%\"\n\t\"compatmanager_layer_name\" \"proton\"\n}\n",
        )
        .unwrap();
        fs::write(dir.join("proton"), b"").unwrap();
        fs::write(dir.join("files/bin/wine"), b"").unwrap();
        dir
    }

    #[test]
    fn proton_directory_is_detected_from_tool_manifest() {
        let dir = tool_manifest_dir("detect");
        assert!(is_proton_dir(&dir));
        assert!(!is_proton_dir(&dir.join("files/bin")));
        let renamed = dir.join("GE-Custom-Name");
        fs::create_dir_all(&renamed).unwrap();
        fs::copy(
            dir.join("toolmanifest.vdf"),
            renamed.join("toolmanifest.vdf"),
        )
        .unwrap();
        assert!(
            is_proton_dir(&renamed),
            "renamed tool must still be recognised"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn proton_root_resolves_from_nested_binary() {
        let dir = tool_manifest_dir("root");
        assert_eq!(
            RunnerManager::proton_root(&dir.join("files/bin/wine").to_string_lossy()),
            dir
        );
        assert!(RunnerManager::is_proton_runner(
            &dir.join("files/bin/wine").to_string_lossy()
        ));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn umu_environment_carries_tool_prefix_and_no_compat_data_path() {
        let env = umu_environment(
            Path::new("/games/GE-Proton9-20"),
            Path::new("/home/u/.local/share/dmmgp-native/prefixes/default"),
            Path::new("/games/dmm/girls_creation_r"),
        );
        let map: HashMap<_, _> = env.into_iter().collect();
        assert_eq!(map.get("PROTONPATH").unwrap(), "/games/GE-Proton9-20");
        assert_eq!(map.get("GAMEID").unwrap(), "umu-default");
        assert_eq!(map.get("UMU_CONTAINER_NSENTER").unwrap(), "1");
        assert_eq!(
            map.get("WINEPREFIX").unwrap(),
            "/home/u/.local/share/dmmgp-native/prefixes/default"
        );
        assert_eq!(
            map.get("STEAM_COMPAT_INSTALL_PATH").unwrap(),
            "/games/dmm/girls_creation_r"
        );
        assert!(!map.contains_key("STEAM_COMPAT_DATA_PATH"));
    }

    #[test]
    fn concurrent_umu_launch_selects_the_run_verb() {
        assert_eq!(
            umu_runner_command(Path::new("/usr/bin/umu-run"), true),
            vec!["/usr/bin/umu-run", "run"]
        );
        assert_eq!(
            umu_runner_command(Path::new("/usr/bin/umu-run"), false),
            vec!["/usr/bin/umu-run"]
        );
    }

    #[test]
    fn active_prefix_registry_tracks_overlapping_launches() {
        let root = test_temp_dir("active-prefixes");
        let prefix = root.join("pfx");
        fs::create_dir_all(&prefix).unwrap();
        let registry = Arc::new(ActivePrefixRegistry::default());

        let (first, first_is_concurrent) = registry.register(&prefix).unwrap();
        assert!(!first_is_concurrent);
        let (second, second_is_concurrent) = registry.register(&prefix).unwrap();
        assert!(second_is_concurrent);
        drop(first);
        let (third, third_is_concurrent) = registry.register(&prefix).unwrap();
        assert!(third_is_concurrent);
        drop(second);
        drop(third);
        let (last, last_is_concurrent) = registry.register(&prefix).unwrap();
        assert!(!last_is_concurrent);
        drop(last);

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn reserved_env_keys_cannot_be_overridden_by_user_extra_env() {
        assert!(is_reserved_env_key("DMMGP_GAME_ID"));
        assert!(is_reserved_env_key("WINEPREFIX"));
        assert!(is_reserved_env_key("PROTONPATH"));
        assert!(is_reserved_env_key("GAMEID"));
        assert!(is_reserved_env_key("STEAM_COMPAT_DATA_PATH"));
        assert!(is_reserved_env_key("STEAM_COMPAT_CLIENT_INSTALL_PATH"));
        assert!(is_reserved_env_key("UMU_ID"));
        assert!(is_reserved_env_key("PROTON_VERB"));
        assert!(!is_reserved_env_key("PROTON_ENABLE_WAYLAND"));
        assert!(!is_reserved_env_key("MANGOHUD_CONFIG"));
        assert!(!is_reserved_env_key("LC_ALL"));
    }

    #[test]
    fn performance_environment_applies_fps_wayland_and_hdr() {
        let options = PerformanceOptions {
            fps_limit: 60,
            hdr: true,
            wayland: true,
            wow64: true,
            ..PerformanceOptions::default()
        };
        let (env_list, unset_display) = performance_environment(&options, true);
        let env: HashMap<_, _> = env_list.into_iter().collect();
        assert!(unset_display);
        assert_eq!(
            env.get("DXVK_CONFIG").map(String::as_str),
            Some("dxgi.maxFrameRate=60;d3d9.maxFrameRate=60")
        );
        assert_eq!(env.get("VKD3D_FRAME_RATE").map(String::as_str), Some("60"));
        assert_eq!(
            env.get("PROTON_ENABLE_WAYLAND").map(String::as_str),
            Some("1")
        );
        assert_eq!(env.get("DXVK_HDR").map(String::as_str), Some("1"));
        assert_eq!(
            env.get("ENABLE_GAMESCOPE_WSI").map(String::as_str),
            Some("1")
        );
        assert_eq!(env.get("PROTON_USE_WOW64").map(String::as_str), Some("1"));

        let (no_wayland_env, unset_no_wayland) = performance_environment(&options, false);
        assert!(!unset_no_wayland);
        let no_wayland_map: HashMap<_, _> = no_wayland_env.into_iter().collect();
        assert!(!no_wayland_map.contains_key("PROTON_ENABLE_WAYLAND"));
        assert!(!no_wayland_map.contains_key("DXVK_HDR"));
    }

    #[test]
    fn detect_wow64_support_recognises_script_and_layouts() {
        let root = test_temp_dir("wow64-detect");

        // 1. Proton script advertises PROTON_USE_WOW64
        let script_proton = root.join("script-proton");
        fs::create_dir_all(&script_proton).unwrap();
        fs::write(
            script_proton.join("proton"),
            "if env.get('PROTON_USE_WOW64'): pass\n",
        )
        .unwrap();
        assert!(detect_wow64_support(&script_proton));

        // 2. Pure WoW64 layout (i386-windows present, no i386-unix)
        let pure_wow64 = root.join("pure-wow64");
        fs::create_dir_all(pure_wow64.join("files/lib/wine/i386-windows")).unwrap();
        fs::write(pure_wow64.join("proton"), "#!/usr/bin/env python3\n").unwrap();
        assert!(detect_wow64_support(&pure_wow64));

        // 3. wine64-only layout
        let wine64_only = root.join("wine64-only");
        fs::create_dir_all(wine64_only.join("files/bin")).unwrap();
        fs::write(wine64_only.join("files/bin/wine64"), b"").unwrap();
        assert!(detect_wow64_support(&wine64_only));

        // 4. Legacy 32-bit Unix ELF layout without script switch
        let legacy = root.join("legacy-proton");
        fs::create_dir_all(legacy.join("dist/lib/wine/i386-windows")).unwrap();
        fs::create_dir_all(legacy.join("dist/lib/wine/i386-unix")).unwrap();
        fs::write(legacy.join("proton"), "#!/usr/bin/env python3\n").unwrap();
        assert!(!detect_wow64_support(&legacy));

        let _ = fs::remove_dir_all(&root);
    }
}
