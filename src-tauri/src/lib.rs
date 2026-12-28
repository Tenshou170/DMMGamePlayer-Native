mod api_commands;
mod api_error;
mod autostart;
mod cli;
mod config_commands;
mod d3d;
mod desktop_entry;
#[cfg(target_os = "linux")]
mod discord_presence;
mod dmm_api;
mod download_commands;
mod downloader;
mod gpu;
mod linux_diagnostics;
mod logging;
mod paths;
mod portal;
mod proton_catalog;
mod runner;
mod runner_commands;
mod steam_shortcut;
mod storage;
mod umu;
mod uri_scheme;
#[cfg(target_os = "linux")]
mod window_identity;
mod wine_env;

use dmm_api::DmmClient;
use runner::RunnerSettings;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::{Mutex, RwLock, Semaphore};
use uri_scheme::{ParsedDmmUri, UriSchemeHandler};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct GameCustomConfig {
    pub product_id: String,
    pub install_path: Option<String>,
    /// Absolute path of the executable returned by DMM launch authorization.
    #[serde(default)]
    pub launch_executable_path: Option<String>,
    pub runner_path: Option<String>,
    pub wine_prefix: Option<String>,
    pub custom_wrapper: Option<String>,
    #[serde(default)]
    pub extra_env: HashMap<String, String>,
    #[serde(default)]
    pub performance_options: Option<runner::PerformanceOptions>,
    /// Run this game on the discrete GPU on hybrid systems (`__NV_PRIME_RENDER_OFFLOAD`, `DRI_PRIME`).
    #[serde(default)]
    pub discrete_gpu: bool,
    /// Version written when the last download/update finished (`/v5/r2/install/*`
    /// `latest_version`). Compared against `/v5/mygame/updateinfos` by the checker.
    #[serde(default)]
    pub installed_version: Option<String>,
    /// Cumulative local playtime in seconds tracked across launches from this client.
    #[serde(default)]
    pub playtime_seconds: u64,
    /// Unix epoch seconds when this game was last launched from this client.
    #[serde(default)]
    pub last_played_at: Option<u64>,
}

/// Result of `verify_game_files`.
#[derive(Debug, Clone, serde::Serialize)]
struct VerifyResult {
    total_files: usize,
    ok_files: usize,
    missing_files: Vec<String>,
    size_mismatch_files: Vec<String>,
}

/// Result of the per-game "更新を確認" action.
#[derive(Debug, Clone, serde::Serialize)]
struct GameUpdateStatus {
    product_id: String,
    game_type: Option<String>,
    installed_version: Option<String>,
    latest_version: Option<String>,
    has_update: bool,
}

/// Windows installs into `<chosen>\<game folder>` even when `<chosen>` already exists; the only
/// exception is when `<chosen>` already *is* the game folder. Mirrors that so picking `/media/DMM`
/// yields `/media/DMM/<install_dir>` rather than scattering the files directly into `/media/DMM`.
/// Legacy configs may point at either a parent directory or the game's own folder. Detect an
/// existing install by checking whether files from the manifest already exist beneath the path.
fn holds_installed_game(dir: &Path, manifest: &dmm_api::ManifestData) -> bool {
    manifest.file_list.iter().take(512).any(|file| {
        downloader::normalize_local_path(&file.local_path)
            .is_ok_and(|(relative, _)| dir.join(relative).is_file())
    })
}

fn resolve_game_dir(chosen: &Path, install_dir: &str) -> PathBuf {
    let folder = install_dir.trim().trim_end_matches(['/', '\\']);
    if folder.is_empty() {
        return chosen.to_path_buf();
    }
    let already_game_dir = chosen
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.eq_ignore_ascii_case(folder));
    if already_game_dir {
        chosen.to_path_buf()
    } else {
        chosen.join(folder)
    }
}

/// Free space on the filesystem that will hold the install, via `df` (no extra crate).
fn available_bytes(dir: &Path) -> Option<u64> {
    let target = if dir.exists() { dir } else { dir.parent()? };
    let out = std::process::Command::new("df")
        .arg("-Pk")
        .arg("--")
        .arg(target)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().nth(1)?;
    let kb: u64 = line.split_whitespace().nth(3)?.parse().ok()?;
    Some(kb * 1024)
}

/// Human-readable size for the preflight message; the units are locale-neutral.
fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{value:.0} {}", UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// Last known window geometry, restored on the next start. Kept in its own small file so the
/// settings save from the UI never has to know about it.
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct WindowGeometry {
    width: u32,
    height: u32,
    x: i32,
    y: i32,
    maximized: bool,
}

fn window_geometry_file() -> Option<PathBuf> {
    Some(paths::AppPaths::from_xdg().config_file("window.json"))
}

fn restore_window_geometry(window: &tauri::WebviewWindow) {
    let Some(path) = window_geometry_file() else {
        return;
    };
    let storage::Loaded::Present(state) = storage::read_json::<WindowGeometry>(&path) else {
        return;
    };
    let monitors = window.available_monitors().unwrap_or_default();
    let target_monitor = monitors.iter().find(|monitor| {
        let origin = monitor.position();
        let size = monitor.size();
        state.x >= origin.x - 100
            && state.y >= origin.y - 100
            && state.x < origin.x + size.width as i32 - 100
            && state.y < origin.y + size.height as i32 - 100
    });
    let max_w = target_monitor
        .map(|m| m.size().width)
        .unwrap_or(1920)
        .max(1024);
    let max_h = target_monitor
        .map(|m| m.size().height)
        .unwrap_or(1080)
        .max(576);
    // Guard against previously corrupted window.json files that saved maximized/HiDPI-scaled sizes.
    let restore_w = if state.width >= max_w {
        1280.min(max_w)
    } else {
        state.width.max(1024)
    };
    let restore_h = if state.height >= max_h {
        720.min(max_h)
    } else {
        state.height.max(576)
    };

    let _ = window.set_size(tauri::PhysicalSize::new(restore_w, restore_h));
    if target_monitor.is_some() {
        let _ = window.set_position(tauri::PhysicalPosition::new(state.x, state.y));
    }
    if state.maximized {
        let _ = window.maximize();
    }
}

fn save_window_geometry(window: &tauri::Window) {
    let Some(path) = window_geometry_file() else {
        return;
    };
    let is_max = window.is_maximized().unwrap_or(false);
    let state = if is_max {
        // Keep the last unmaximized size/position so dragging out of maximized restores cleanly.
        let prev = match storage::read_json::<WindowGeometry>(&path) {
            storage::Loaded::Present(previous) => Some(previous),
            _ => None,
        };
        WindowGeometry {
            width: prev.map_or(1280, |p| p.width.max(1024)),
            height: prev.map_or(720, |p| p.height.max(576)),
            x: prev.map_or(0, |p| p.x),
            y: prev.map_or(0, |p| p.y),
            maximized: true,
        }
    } else {
        let Ok(size) = window.inner_size() else {
            return;
        };
        if size.width == 0 || size.height == 0 {
            return;
        }
        let position = window.outer_position().unwrap_or_default();
        WindowGeometry {
            width: size.width,
            height: size.height,
            x: position.x,
            y: position.y,
            maximized: false,
        }
    };
    if let Err(error) = storage::write_json(&path, &state, false) {
        log::warn!("Failed to persist window geometry: {error}");
    }
}

/// Resize/move events arrive in bursts while dragging; one write per burst is enough, and the
/// close event saves the final values.
fn save_window_geometry_throttled(window: &tauri::Window) {
    use std::sync::atomic::AtomicU64;
    static LAST_SAVE: AtomicU64 = AtomicU64::new(0);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    if now.saturating_sub(LAST_SAVE.load(Ordering::Relaxed)) < 700 {
        return;
    }
    LAST_SAVE.store(now, Ordering::Relaxed);
    save_window_geometry(window);
}

struct ActiveDownload {
    is_paused: Arc<AtomicBool>,
    is_cancelled: Arc<AtomicBool>,
}

struct AppState {
    client: RwLock<DmmClient>,
    settings: Mutex<RunnerSettings>,
    settings_file: PathBuf,
    game_configs: Mutex<HashMap<String, GameCustomConfig>>,
    game_configs_file: PathBuf,
    active_downloads: Mutex<HashMap<String, ActiveDownload>>,
    /// App-launched games keyed by their Wine prefix / Proton compatdata root.
    active_prefixes: Arc<runner::ActivePrefixRegistry>,
    /// One permit, so installs queue instead of writing into the same manifest at once.
    download_slot: Semaphore,
    /// Waiting order for that permit. Front is next; 優先 (`promote_download`) moves an id to
    /// the front, which the waiter loop reads before it queues at the semaphore.
    download_order: Mutex<std::collections::VecDeque<String>>,
    /// Notification ids already surfaced, so the watcher only reports new ones.
    seen_notifications: Mutex<std::collections::HashSet<u64>>,
    /// Copy for native chrome outside the webview (portal file picker, inhibit reason).
    portal_labels: Mutex<PortalLabels>,
    /// Unfinished installs restored from disk after restart.
    download_queue_file: PathBuf,
    /// XDG roots, so commands never rebuild a path from `dirs` literals.
    paths: paths::AppPaths,
}

/// One writer for settings: atomic, and `0600` because `extra_env` can carry secrets.
fn persist_settings(state: &AppState, settings: &RunnerSettings) -> Result<(), String> {
    storage::write_json(&state.settings_file, settings, true).map_err(|error| error.to_string())
}

/// Per-game configs can contain secret environment variables and stay raw to avoid a bogus map
/// entry for the schema field.
fn persist_game_configs(
    state: &AppState,
    configs: &HashMap<String, GameCustomConfig>,
) -> Result<(), String> {
    storage::write_json_raw(&state.game_configs_file, configs, true)
        .map_err(|error| error.to_string())
}

fn persist_settings_best_effort(state: &AppState, settings: &RunnerSettings, context: &str) {
    if let Err(error) = persist_settings(state, settings) {
        log::warn!("Failed to persist {context}: {error}");
    }
}

fn persist_game_configs_best_effort(
    state: &AppState,
    configs: &HashMap<String, GameCustomConfig>,
    context: &str,
) {
    if let Err(error) = persist_game_configs(state, configs) {
        log::warn!("Failed to persist {context}: {error}");
    }
}

#[tauri::command]
async fn select_install_directory(
    current_path: Option<String>,
    state: State<'_, AppState>,
) -> Result<Option<String>, String> {
    // org.freedesktop.portal.FileChooser first (Wayland/sandbox safe), zenity/kdialog after.
    // A cancelled picker and a missing portal are both "nothing chosen", which the UI
    // treats as "keep the current path".
    let (title, accept) = {
        let labels = state.portal_labels.lock().await;
        (labels.install_folder_title.clone(), labels.accept.clone())
    };
    Ok(portal::pick_directory(&title, &accept, current_path.as_deref()).await)
}

/// Background DMM client compatibility version watcher.
///
/// Startup checks the published feed once; long-running sessions check again so a newly
/// published official client version is adopted before the API starts answering 912.
async fn launcher_version_watch(app: AppHandle) {
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(30 * 60)).await;
        let state = app.state::<AppState>();
        let candidate = {
            let client = state.client.read().await;
            client.check_latest_launcher_version().await
        };
        match candidate {
            Ok(Some(version)) => {
                let mut client = state.client.write().await;
                if client.version != version {
                    client.set_launcher_version(version.clone());
                    log::info!("Adopted DMM client compatibility version {version}");
                    let _ = app.emit("launcher-version-updated", &version);
                }
            }
            Ok(None) => {}
            Err(error) => {
                log::warn!("Periodic DMM client version check failed: {error}");
            }
        }
    }
}

/// Background notification watcher.
///
/// The official client receives notifications over a WebSocket service; the same
/// data is available on that host over plain HTTP, so this polls it and turns the
/// delta into two things: a `notifications:new` event (the in-app feed) and a
/// portal notification (a toast the user sees outside the window).
///
/// The first successful pass only records what already exists — logging in must
/// not toast the whole backlog.
async fn notification_watch(app: AppHandle) {
    let mut primed = false;
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(60)).await;

        let items = {
            let state = app.state::<AppState>();
            let mut client = state.client.write().await;
            match client.get_notifications().await {
                Ok(items) => items,
                // Signed out or offline: try again next tick.
                Err(_) => continue,
            }
        };

        let fresh: Vec<dmm_api::NotificationItem> = {
            let state = app.state::<AppState>();
            let mut seen = state.seen_notifications.lock().await;
            items
                .into_iter()
                .filter(|item| item.id != 0 && seen.insert(item.id))
                .collect()
        };

        if !primed {
            primed = true;
            continue;
        }
        if fresh.is_empty() {
            continue;
        }

        for item in &fresh {
            let _ = portal::notify(
                &format!("notification-{}", item.id),
                &item.title,
                &item.body,
            )
            .await;
        }
        let _ = app.emit("notifications:new", &fresh);
    }
}

/// Where this game's shortcuts are right now (application menu / desktop).
#[tauri::command]
fn get_game_shortcut_state(product_id: String) -> desktop_entry::ShortcutState {
    desktop_entry::shortcut_state(&product_id)
}

/// Create the shortcut in the places the user asked for. Used both by the settings
/// flyout (re-add) and by the install dialog, so it is idempotent and overwrites.
#[tauri::command]
fn create_game_shortcut(
    product_id: String,
    title: String,
    game_type: String,
    to_menu: bool,
    to_desktop: bool,
) -> Result<Vec<String>, String> {
    desktop_entry::create_game_entry(&product_id, &title, &game_type, to_menu, to_desktop).map(
        |paths| {
            paths
                .iter()
                .map(|p| p.to_string_lossy().to_string())
                .collect()
        },
    )
}

#[tauri::command]
async fn show_desktop_notification(id: String, title: String, body: String) -> Result<(), String> {
    portal::notify(&id, &title, &body).await
}

#[tauri::command]
async fn withdraw_desktop_notification(id: String) -> Result<(), String> {
    portal::withdraw_notification(&id).await
}

/// Everything a bug report needs about the runtime, without the session token. The version is the
/// running binary's, so it cannot drift from what the user actually launched.
#[derive(Debug, Clone, serde::Serialize)]
struct DiagnosticsReport {
    app_version: String,
    runner: String,
    prefix: String,
    proton_managed: bool,
    wow64_supported: bool,
    dxvk: bool,
    vkd3d: bool,
    umu_version: Option<String>,
    linux: linux_diagnostics::LinuxRuntimeDiagnostics,
    log_file: String,
    config_dir: String,
    state_dir: String,
    cache_dir: String,
    data_dir: String,
}

/// Outcome of deleting and rebuilding a prefix.
#[derive(Debug, Clone, serde::Serialize)]
struct PrefixReset {
    prefix: String,
    /// True when the new prefix is already initialised. Proton and UMU lay out and seed their own
    /// prefix on the next launch, so for them this is false.
    initialized: bool,
}

#[tauri::command]
fn get_initial_uri() -> Option<ParsedDmmUri> {
    for arg in std::env::args().skip(1) {
        let clean = arg.trim_matches('\'').trim_matches('"');
        if let Some(parsed) = UriSchemeHandler::parse(clean) {
            return Some(parsed);
        }
    }
    None
}

#[tauri::command]
async fn open_browser_url(url: String) -> Result<(), String> {
    let parsed = reqwest::Url::parse(&url).map_err(|_| "invalid_url".to_string())?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err("invalid_url".to_string());
    }
    let host = parsed.host_str().unwrap_or_default().to_ascii_lowercase();
    let is_dmm_host = host == "dmm.com"
        || host.ends_with(".dmm.com")
        || host == "dmm.co.jp"
        || host.ends_with(".dmm.co.jp");
    let is_checkout_payment = is_dmm_host
        && (host.split('.').any(|segment| {
            matches!(
                segment,
                "billing" | "cashier" | "charge" | "checkout" | "pay" | "payment" | "purchase"
            )
        }) || parsed.path_segments().is_some_and(|segments| {
            segments.into_iter().any(|segment| {
                matches!(
                    segment.to_ascii_lowercase().as_str(),
                    "billing" | "cashier" | "charge" | "checkout" | "pay" | "payment" | "purchase"
                )
            })
        }));
    if is_checkout_payment {
        return Err("checkout_payment_disabled".to_string());
    }
    // org.freedesktop.portal.OpenURI first (works sandboxed and on Wayland), xdg-open after.
    portal::open_external_url(&url).await
}

/// Persist elapsed session playtime and notify the frontend so cards update immediately.
fn record_game_session(
    app_handle: &tauri::AppHandle,
    product_id: &str,
    elapsed_secs: u64,
    stamp_last_played: bool,
) {
    let st = app_handle.state::<AppState>();
    let mut configs = st.game_configs.blocking_lock();
    let entry = configs
        .entry(product_id.to_string())
        .or_insert_with(|| GameCustomConfig {
            product_id: product_id.to_string(),
            ..Default::default()
        });
    entry.playtime_seconds = entry.playtime_seconds.saturating_add(elapsed_secs);
    if stamp_last_played {
        entry.last_played_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .ok();
    }
    let total_playtime = entry.playtime_seconds;
    let last_played_at = entry.last_played_at;
    persist_game_configs_best_effort(&st, &configs, "game playtime");
    let _ = app_handle.emit(
        "game-exited",
        serde_json::json!({
            "product_id": product_id,
            "playtime_seconds": total_playtime,
            "last_played_at": last_played_at,
        }),
    );
}

fn is_allowed_dmm_host(host: &str) -> bool {
    let h = host.to_ascii_lowercase();
    h == "dmm.com" || h.ends_with(".dmm.com") || h == "dmm.co.jp" || h.ends_with(".dmm.co.jp")
}

fn validate_dmm_http_url(url: &str) -> Result<tauri::Url, String> {
    let parsed: tauri::Url = url.parse().map_err(|_| "invalid_url".to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("invalid_url".to_string());
    }
    let host = parsed.host_str().ok_or_else(|| "invalid_url".to_string())?;
    if !is_allowed_dmm_host(host) {
        return Err("urls_outside_the_dmm_domains_can_t_be_opened_in_the_app_window".to_string());
    }
    Ok(parsed)
}

fn shared_webview_data_dir() -> std::path::PathBuf {
    let dir = paths::AppPaths::from_xdg().webview_data_dir();
    let _ = std::fs::create_dir_all(&dir);
    dir
}

#[cfg(target_os = "linux")]
#[derive(Default)]
struct WebkitRecoveryState {
    recent_crashes: std::collections::VecDeque<std::time::Instant>,
    recovery_pending: bool,
}

#[cfg(target_os = "linux")]
fn next_webkit_recovery_delay(
    state: &mut WebkitRecoveryState,
    now: std::time::Instant,
) -> Option<(std::time::Duration, bool)> {
    const WINDOW: std::time::Duration = std::time::Duration::from_secs(60);
    const MAX_RECENT_CRASHES: usize = 3;

    if state.recovery_pending {
        return None;
    }

    while state
        .recent_crashes
        .front()
        .is_some_and(|crashed_at| now.saturating_duration_since(*crashed_at) >= WINDOW)
    {
        state.recent_crashes.pop_front();
    }

    let (delay, cooling_down) = if state.recent_crashes.len() >= MAX_RECENT_CRASHES {
        let age = now.saturating_duration_since(*state.recent_crashes.front()?);
        (
            WINDOW.saturating_sub(age) + std::time::Duration::from_secs(1),
            true,
        )
    } else {
        let delay = std::time::Duration::from_secs(1 << state.recent_crashes.len());
        state.recent_crashes.push_back(now);
        (delay, false)
    };

    state.recovery_pending = true;
    Some((delay, cooling_down))
}

#[cfg(target_os = "linux")]
fn install_webkit_crash_recovery(window: &tauri::WebviewWindow, app: tauri::AppHandle) {
    use webkit2gtk::{WebProcessTerminationReason, WebViewExt};

    let label = window.label().to_string();
    let recovery_state = Arc::new(std::sync::Mutex::new(WebkitRecoveryState::default()));
    let state_for_callback = recovery_state.clone();
    let app_for_callback = app.clone();
    let label_for_callback = label.clone();

    if let Err(error) = window.with_webview(move |platform_webview| {
        platform_webview
            .inner()
            .connect_web_process_terminated(move |_, reason| {
                if !matches!(
                    reason,
                    WebProcessTerminationReason::Crashed
                        | WebProcessTerminationReason::ExceededMemoryLimit
                ) {
                    return;
                }

                let schedule = match state_for_callback.lock() {
                    Ok(mut state) => next_webkit_recovery_delay(&mut state, std::time::Instant::now()),
                    Err(error) => {
                        log::error!(
                            "WebKit crash recovery state for window '{label_for_callback}' is unavailable: {error}"
                        );
                        return;
                    }
                };
                let Some((delay, cooling_down)) = schedule else {
                    return;
                };

                if cooling_down {
                    log::warn!(
                        "WebKit web process for window '{label_for_callback}' crashed repeatedly; delaying reload for {delay:?}"
                    );
                } else {
                    log::warn!(
                        "WebKit web process for window '{label_for_callback}' terminated ({reason:?}); reloading in {delay:?}"
                    );
                }

                let app = app_for_callback.clone();
                let label = label_for_callback.clone();
                let state = state_for_callback.clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(delay).await;

                    match state.lock() {
                        Ok(mut state) => state.recovery_pending = false,
                        Err(error) => {
                            log::error!(
                                "WebKit crash recovery state for window '{label}' is unavailable: {error}"
                            );
                            return;
                        }
                    }

                    let Some(window) = app.get_webview_window(&label) else {
                        return;
                    };
                    if let Err(error) = window.reload() {
                        log::error!(
                            "Failed to reload window '{label}' after a WebKit crash: {error}"
                        );
                    }
                });
            });
    }) {
        log::error!("Failed to install WebKit crash recovery for window '{label}': {error}");
    }
}

/// Open the DMM OAuth login flow inside a dedicated in-app WebviewWindow sharing the
/// browser game `data_directory`. Intercepts the `dmmgameplayer://` callback redirect so
/// the user doesn't need to copy/paste codes and WebKitGTK persists `.dmm.com` / `.dmm.co.jp`
/// session cookies for browser games.
#[tauri::command]
async fn open_login_window(app: tauri::AppHandle, url: String) -> Result<(), String> {
    let parsed = validate_dmm_http_url(&url)?;
    const LOGIN_LABEL: &str = "dmm-login";

    if let Some(existing) = app.get_webview_window(LOGIN_LABEL) {
        let _ = existing.unminimize();
        let _ = existing.show();
        let _ = existing.set_focus();
        return Ok(());
    }

    let app_handle = app.clone();
    let window =
        tauri::WebviewWindowBuilder::new(&app, LOGIN_LABEL, tauri::WebviewUrl::External(parsed))
            .title("DMM Account Login — DMM Game Player (Native)")
            .inner_size(520.0, 720.0)
            .min_inner_size(420.0, 560.0)
            .resizable(true)
            .center()
            .data_directory(shared_webview_data_dir())
            .on_navigation(move |nav_url| {
                if nav_url.scheme() == "dmmgameplayer" {
                    if let Some(parsed_uri) = UriSchemeHandler::parse(nav_url.as_str()) {
                        let _ = app_handle.emit("uri-scheme-opened", parsed_uri);
                    }
                    if let Some(win) = app_handle.get_webview_window(LOGIN_LABEL) {
                        let _ = win.close();
                    }
                    return false;
                }
                true
            })
            .build()
            .map_err(|e| {
                api_error::local_error(
                    "could_not_create_the_browser_game_window",
                    &[("e", e.to_string())],
                )
            })?;

    #[cfg(target_os = "linux")]
    install_webkit_crash_recovery(&window, app.clone());

    Ok(())
}

/// Open a DMM browser game inside an in-app Tauri WebviewWindow instead of spawning
/// the system browser. Reuses an existing window for the same product_id when open.
#[tauri::command]
async fn open_browser_game_window(
    app: tauri::AppHandle,
    url: String,
    title: Option<String>,
    product_id: Option<String>,
) -> Result<(), String> {
    let parsed = validate_dmm_http_url(&url)?;

    let safe_id: String = product_id
        .as_deref()
        .unwrap_or("browser")
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let label = format!(
        "browser-game-{}",
        if safe_id.is_empty() {
            "browser"
        } else {
            safe_id.as_str()
        }
    );

    if let Some(existing) = app.get_webview_window(&label) {
        let _ = existing.unminimize();
        let _ = existing.show();
        let _ = existing.set_focus();
        return Ok(());
    }

    let window_title = title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|t| format!("{t} — DMM Game Player (Native)"))
        .unwrap_or_else(|| "DMM Game Player (Native)".to_string());

    // Pre-seed age_check_done for FANZA browser games and isolate the game iframe on
    // play.games.dmm.{com,co.jp} so top bars, ad banners, and popups stay hidden without
    // breaking the parent container's postMessage / osapi bridge.
    let init_script = r#"
      try {
        if (location.hostname.endsWith('dmm.co.jp')) {
          document.cookie = 'age_check_done=1; domain=.dmm.co.jp; path=/; SameSite=Lax';
        } else if (location.hostname.endsWith('dmm.com')) {
          document.cookie = 'age_check_done=1; domain=.dmm.com; path=/; SameSite=Lax';
        }

        const isPlayHost =
          location.hostname === 'play.games.dmm.com' ||
          location.hostname === 'play.games.dmm.co.jp';

        if (isPlayHost && window === window.top) {
          const styleId = 'dmmgp-native-frame-isolation';
          const injectStyle = () => {
            if (document.getElementById(styleId)) return;
            const style = document.createElement('style');
            style.id = styleId;
            style.textContent = `
              html, body {
                margin: 0 !important;
                padding: 0 !important;
                width: 100% !important;
                height: 100% !important;
                overflow: hidden !important;
                background: #000 !important;
              }
              iframe.dmmgp-game-frame {
                position: fixed !important;
                inset: 0 !important;
                width: 100vw !important;
                height: 100vh !important;
                max-width: none !important;
                max-height: none !important;
                border: none !important;
                margin: 0 !important;
                padding: 0 !important;
                z-index: 2147483647 !important;
                background: #000 !important;
              }
            `;
            (document.head || document.documentElement).appendChild(style);
          };

          const markGameFrame = () => {
            injectStyle();
            const frames = Array.from(document.querySelectorAll('iframe'));
            const match =
              frames.find((f) => f.id === 'game_frame' || f.name === 'game_frame') ||
              frames.find((f) => /osapi\.dmm|gadgets/i.test(f.src || '')) ||
              frames
                .filter((f) => {
                  const r = f.getBoundingClientRect();
                  return r.width >= 300 && r.height >= 200;
                })
                .sort((a, b) => {
                  const ra = a.getBoundingClientRect();
                  const rb = b.getBoundingClientRect();
                  return rb.width * rb.height - ra.width * ra.height;
                })[0];
            if (!match) return;
            for (const f of frames) {
              if (f !== match) f.classList.remove('dmmgp-game-frame');
            }
            match.classList.add('dmmgp-game-frame');
          };

          const observer = new MutationObserver(() => markGameFrame());
          const start = () => {
            markGameFrame();
            if (document.documentElement) {
              observer.observe(document.documentElement, {
                childList: true,
                subtree: true,
                attributes: true,
                attributeFilter: ['src', 'id', 'name', 'style'],
              });
            }
          };

          if (document.readyState === 'loading') {
            document.addEventListener('DOMContentLoaded', start, { once: true });
          } else {
            start();
          }
          window.addEventListener('load', markGameFrame, { once: true });
        }
      } catch (_) {}
    "#;

    let win = tauri::WebviewWindowBuilder::new(&app, &label, tauri::WebviewUrl::External(parsed))
        .title(&window_title)
        .inner_size(1280.0, 720.0)
        .min_inner_size(960.0, 540.0)
        .resizable(true)
        .center()
        .data_directory(shared_webview_data_dir())
        .initialization_script(init_script)
        .on_new_window(|new_url, _features| {
            if matches!(new_url.scheme(), "http" | "https")
                && new_url.host_str().is_some_and(is_allowed_dmm_host)
            {
                return tauri::webview::NewWindowResponse::Allow;
            }
            if matches!(new_url.scheme(), "http" | "https") {
                let target = new_url.to_string();
                tauri::async_runtime::spawn(async move {
                    let _ = portal::open_external_url(&target).await;
                });
            }
            tauri::webview::NewWindowResponse::Deny
        })
        .build()
        .map_err(|e| {
            api_error::local_error(
                "could_not_create_the_browser_game_window",
                &[("e", e.to_string())],
            )
        })?;

    #[cfg(target_os = "linux")]
    install_webkit_crash_recovery(&win, app.clone());

    let inhibit_reason = title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|t| format!("Playing {t}"))
        .unwrap_or_else(|| "Playing browser game".to_string());
    let game_inhibitor = std::sync::Mutex::new(Some(portal::inhibit_while(&inhibit_reason)));
    let app_handle = app.clone();
    let tracked_id = product_id.filter(|s| !s.trim().is_empty());
    let started_at = std::time::Instant::now();
    win.on_window_event(move |event| {
        if matches!(event, tauri::WindowEvent::Destroyed) {
            if let Ok(mut guard) = game_inhibitor.lock() {
                let _ = guard.take();
            }
            if let Some(pid) = tracked_id.clone() {
                let elapsed = started_at.elapsed().as_secs();
                let ah = app_handle.clone();
                tauri::async_runtime::spawn_blocking(move || {
                    record_game_session(&ah, &pid, elapsed, true);
                });
            }
        }
    });

    Ok(())
}

const TRAY_ID: &str = "launcher-tray";

/// 「閉じるボタンでトレイに格納」. The window-close hook runs on the GTK thread without access to
/// the async settings mutex, so the current value is mirrored here whenever settings are saved.
static CLOSE_TO_TRAY: AtomicBool = AtomicBool::new(true);

/// Tray text, sent from the frontend so the native menu follows the same catalog as the UI.
/// The defaults are Japanese, matching the catalog's source keys, and are only visible for the
/// moment between tray creation and the first sync.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct TrayRecentGame {
    product_id: String,
    title: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct TrayMenuLabels {
    show: String,
    mygames: String,
    store: String,
    settings: String,
    quit: String,
    #[serde(default)]
    recent_games: Vec<TrayRecentGame>,
}

impl Default for TrayMenuLabels {
    fn default() -> Self {
        Self {
            show: "ウィンドウを表示".to_string(),
            mygames: "マイゲーム".to_string(),
            store: "ストア".to_string(),
            settings: "設定".to_string(),
            quit: "終了".to_string(),
            recent_games: Vec::new(),
        }
    }
}

/// 「ウィンドウを表示」 / マイゲーム / ストア / 設定 / [最近のゲーム] / 終了.
/// Navigation and game-launch entries are handled by the frontend (`tray-action`).
fn build_tray_menu(app: &AppHandle, labels: &TrayMenuLabels) -> tauri::Result<Menu<tauri::Wry>> {
    let show = MenuItem::with_id(app, "show", labels.show.as_str(), true, None::<&str>)?;
    let mygames = MenuItem::with_id(app, "mygames", labels.mygames.as_str(), true, None::<&str>)?;
    let store = MenuItem::with_id(app, "store", labels.store.as_str(), true, None::<&str>)?;
    let settings = MenuItem::with_id(
        app,
        "settings",
        labels.settings.as_str(),
        true,
        None::<&str>,
    )?;
    let menu = Menu::with_items(app, &[&show, &mygames, &store, &settings])?;
    if !labels.recent_games.is_empty() {
        menu.append(&PredefinedMenuItem::separator(app)?)?;
        for game in labels.recent_games.iter().take(5) {
            let item = MenuItem::with_id(
                app,
                format!("launch:{}", game.product_id),
                game.title.as_str(),
                true,
                None::<&str>,
            )?;
            menu.append(&item)?;
        }
    }
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    let quit = MenuItem::with_id(app, "quit", labels.quit.as_str(), true, None::<&str>)?;
    menu.append(&quit)?;
    Ok(menu)
}

/// Native chrome the desktop draws rather than the webview: the folder picker's title and
/// accept button, and the reason shown while a download inhibits suspend.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct PortalLabels {
    install_folder_title: String,
    accept: String,
    download_reason: String,
}

impl Default for PortalLabels {
    fn default() -> Self {
        Self {
            install_folder_title: "インストール先フォルダを選択".to_string(),
            accept: "選択".to_string(),
            download_reason: "ゲームをダウンロード中".to_string(),
        }
    }
}

/// Push the active locale's copy for [`PortalLabels`]; the UI calls this whenever the
/// language changes, next to `set_tray_menu`.
#[tauri::command]
async fn set_portal_labels(labels: PortalLabels, state: State<'_, AppState>) -> Result<(), String> {
    *state.portal_labels.lock().await = labels;
    Ok(())
}

/// List known online Proton release sources (borrowed from LeyLine).
#[tauri::command]
fn list_proton_sources() -> Vec<proton_catalog::ProtonSourceInfo> {
    proton_catalog::known_sources()
}

/// Fetch releases for an online Proton source and channel.
#[tauri::command]
async fn list_proton_releases(
    source: proton_catalog::ProtonSourceId,
    channel: Option<proton_catalog::ProtonReleaseChannel>,
) -> Result<Vec<proton_catalog::ProtonRelease>, String> {
    proton_catalog::list_releases(source, channel.unwrap_or_default()).await
}

/// Download and extract an online Proton release into `<data>/runners/`, streaming progress
/// events (`proton:download-progress`) and honouring cancellation.
static PROTON_INSTALL_CANCEL: AtomicBool = AtomicBool::new(false);

#[tauri::command]
async fn install_proton_release(
    app: AppHandle,
    release: proton_catalog::ProtonRelease,
    state: State<'_, AppState>,
) -> Result<String, String> {
    PROTON_INSTALL_CANCEL.store(false, Ordering::Relaxed);
    let path = proton_catalog::install_release_with_progress(
        &release,
        &state.paths.runners_root(),
        &PROTON_INSTALL_CANCEL,
        |progress| {
            let _ = app.emit("proton:download-progress", progress);
        },
    )
    .await?;
    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
fn cancel_proton_install() {
    PROTON_INSTALL_CANCEL.store(true, Ordering::Relaxed);
}

/// Remove a locally managed Proton release from `<data>/runners/`.
#[tauri::command]
fn remove_proton_release(
    source: proton_catalog::ProtonSourceId,
    version: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    proton_catalog::remove_installed_release(source, &version, &state.paths.runners_root())
}

/// Replace the tray menu with the labels for the active locale.
#[tauri::command]
fn set_tray_menu(app: AppHandle, labels: TrayMenuLabels) -> Result<(), String> {
    let menu = build_tray_menu(&app, &labels).map_err(|e| e.to_string())?;
    let tray = app.tray_by_id(TRAY_ID).ok_or("tray is not available")?;
    tray.set_menu(Some(menu)).map_err(|e| e.to_string())
}

/// Bring the launcher back: the single-instance handler and the tray both use this.
fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
    // The tray entry is context-sensitive, so the UI needs to know the window is back.
    let _ = app.emit("window-visibility", true);
}

/// Hide the launcher (tray or 「ゲーム起動後にウィンドウを隠す」).
fn hide_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
    let _ = app.emit("window-visibility", false);
}

/// The tray's first entry follows the window: hide it when it is in front, otherwise show it.
fn toggle_main_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let visible = window.is_visible().unwrap_or(false);
    let focused = window.is_focused().unwrap_or(false);
    if visible && focused {
        hide_main_window(app);
    } else {
        show_main_window(app);
    }
}

fn open_directory(path: PathBuf) -> Result<(), String> {
    if !path.exists() {
        let _ = fs::create_dir_all(&path);
    }
    std::process::Command::new("xdg-open")
        .arg(&path)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn verify_game_files(
    product_id: String,
    game_type: String,
    state: State<'_, AppState>,
) -> Result<VerifyResult, String> {
    let (install_info, manifest) = {
        let client = state.client.read().await;
        let info = client.get_install_info(&product_id, &game_type).await?;
        let file_list = client.get_file_list_info(&product_id, &game_type).await?;
        let manifest = client.get_manifest(&file_list.file_list_url).await?;
        (info, manifest)
    };
    let game_dir = {
        let configs = state.game_configs.lock().await;
        configs
            .get(&product_id)
            .and_then(|c| c.install_path.clone())
            .filter(|p| !p.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| state.paths.games_root().join(&install_info.install_dir))
    };
    if !game_dir.exists() {
        return Err("install_folder_not_found".to_string());
    }

    let mut ok_files = 0usize;
    let mut missing_files = Vec::new();
    let mut size_mismatch_files = Vec::new();
    for file in &manifest.file_list {
        let (relative, rel) = downloader::normalize_local_path(&file.local_path)?;
        let target = game_dir.join(relative);
        match fs::metadata(&target) {
            Ok(meta) => {
                if file.size > 0 && meta.len() != file.size {
                    size_mismatch_files.push(rel);
                } else {
                    ok_files += 1;
                }
            }
            Err(_) => missing_files.push(rel),
        }
    }
    Ok(VerifyResult {
        total_files: manifest.file_list.len(),
        ok_files,
        missing_files,
        size_mismatch_files,
    })
}

pub fn run_cli(args: &[String]) -> Option<i32> {
    let app_paths = paths::AppPaths::from_xdg();
    if let Err(error) = logging::initialize(app_paths.clone()) {
        logging::log_line(
            &app_paths,
            &format!("Failed to initialize file logging: {error}"),
        );
    }
    cli::run_if_requested(args)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_paths = paths::AppPaths::from_xdg();
    let directory_error = app_paths.ensure_dirs().err();
    if let Err(error) = logging::initialize(app_paths.clone()) {
        logging::log_line(
            &app_paths,
            &format!("Failed to initialize file logging: {error}"),
        );
    }
    logging::install_panic_hook(app_paths.clone());
    if let Some(error) = directory_error {
        log::error!("Failed to create application data directories: {error}");
    }
    if let Err(error) = logging::start_session(&app_paths) {
        log::warn!("Could not rotate logs for the new session: {error}");
    }
    log::info!(
        "Application session started (version {})",
        env!("CARGO_PKG_VERSION")
    );
    let initial_client = DmmClient::new();

    let settings_file = app_paths.config_file("settings.json");
    let mut initial_settings = RunnerSettings::default();
    if let storage::Loaded::Present(parsed) = storage::read_json::<RunnerSettings>(&settings_file) {
        initial_settings = parsed;
    }

    let game_configs_file = app_paths.config_file("game_configs.json");
    #[cfg(unix)]
    if game_configs_file.exists()
        && let Err(error) = storage::restrict_permissions(&game_configs_file)
    {
        log::warn!("Failed to restrict game config permissions: {error}");
    }
    let mut initial_game_configs: HashMap<String, GameCustomConfig> = HashMap::new();
    if let storage::Loaded::Present(parsed) =
        storage::read_json::<HashMap<String, GameCustomConfig>>(&game_configs_file)
    {
        initial_game_configs = parsed;
    }

    // The queue is machine state, not settings: it lives in `$XDG_STATE_HOME` now. Migrate the
    // old config copy atomically and only remove it after the state copy is readable.
    let download_queue_file = app_paths.state_file("download-queue.json");
    let legacy_queue = app_paths.config_file("download-queue.json");
    #[cfg(unix)]
    for path in [&download_queue_file, &legacy_queue] {
        if path.exists()
            && let Err(error) = storage::restrict_permissions(path)
        {
            log::warn!("Failed to restrict download queue permissions: {error}");
        }
    }
    if legacy_queue.exists() {
        let state_status = if download_queue_file.exists() {
            storage::read_json::<Vec<download_commands::SavedDownload>>(&download_queue_file)
        } else {
            storage::Loaded::Missing
        };
        match state_status {
            storage::Loaded::Present(_) => {
                if let Err(error) = fs::remove_file(&legacy_queue) {
                    log::warn!("Failed to remove migrated download queue: {error}");
                }
            }
            storage::Loaded::Newer => {
                log::warn!(
                    "Kept legacy download queue because the state queue uses a newer format"
                );
            }
            storage::Loaded::Corrupt if download_queue_file.exists() => {
                log::warn!("Kept legacy download queue because the state queue could not be read");
            }
            storage::Loaded::Missing | storage::Loaded::Corrupt => {
                match storage::read_json::<Vec<download_commands::SavedDownload>>(&legacy_queue) {
                    storage::Loaded::Present(tasks) => {
                        match storage::write_json_raw(&download_queue_file, &tasks, true) {
                            Ok(()) => {
                                if let Err(error) = fs::remove_file(&legacy_queue) {
                                    log::warn!("Failed to remove migrated download queue: {error}");
                                }
                            }
                            Err(error) => log::warn!("Failed to migrate download queue: {error}"),
                        }
                    }
                    storage::Loaded::Missing => {}
                    storage::Loaded::Corrupt => {
                        log::warn!("Could not migrate the unreadable legacy download queue");
                    }
                    storage::Loaded::Newer => {
                        log::warn!("Kept legacy download queue because it uses a newer format");
                    }
                }
            }
        }
    }

    // Housekeeping: only abandoned download staging files, in the default games folder and in
    // any user-chosen install folder. A running download keeps touching its `.dmm-part`, so it
    // is never old enough to be swept.
    let mut sweep_roots = vec![app_paths.games_root()];
    for config in initial_game_configs.values() {
        if let Some(path) = &config.install_path {
            sweep_roots.push(PathBuf::from(path));
        }
    }
    if let Err(error) = std::thread::Builder::new()
        .name("stale-download-sweep".into())
        .spawn(move || {
            let max_age = std::time::Duration::from_secs(7 * 24 * 60 * 60);
            let removed: usize = sweep_roots
                .iter()
                .map(|root| storage::sweep_stale_parts(root, max_age))
                .sum();
            if removed > 0 {
                log::info!("Removed {removed} stale download staging files");
            }
        })
    {
        log::warn!("Could not start stale download cleanup: {error}");
    }

    // Kept aside for setup: the settings themselves move into `AppState` below.
    let bootstrap_settings = initial_settings.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            let mut show_window = true;
            for arg in &args {
                let clean = arg.trim_matches('\'').trim_matches('"');
                if let Some(parsed) = UriSchemeHandler::parse(clean) {
                    show_window = parsed.action != "login";
                    let _ = app.emit("uri-scheme-opened", parsed);
                    break;
                }
            }
            if show_window {
                show_main_window(app);
            }
        }))
        .manage(AppState {
            client: RwLock::new(initial_client),
            settings: Mutex::new(initial_settings),
            settings_file,
            game_configs: Mutex::new(initial_game_configs),
            game_configs_file,
            active_downloads: Mutex::new(HashMap::new()),
            active_prefixes: Arc::new(runner::ActivePrefixRegistry::default()),
            download_slot: Semaphore::new(1),
            download_order: Mutex::new(std::collections::VecDeque::new()),
            seen_notifications: Mutex::new(std::collections::HashSet::new()),
            portal_labels: Mutex::new(PortalLabels::default()),
            download_queue_file,
            paths: app_paths.clone(),
        })
        .setup(move |app| {
            // Tray: the launcher can hide itself after a game launch, so keep a permanent way
            // back to it (and a way to quit) that does not depend on a second launch.
            let tray_menu = build_tray_menu(app.handle(), &TrayMenuLabels::default())?;
            // The menu is the only interaction: on Linux the tray goes through
            // libappindicator, which hands left click to the panel, ignores
            // `show_menu_on_left_click` and never emits a `TrayIconEvent`, so a click handler
            // would be dead code there. Panels open the attached menu on left click.
            let mut tray = TrayIconBuilder::with_id(TRAY_ID)
                .tooltip("DMM Game Player (Native)")
                .menu(&tray_menu)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => toggle_main_window(app),
                    "quit" => app.exit(0),
                    action @ ("mygames" | "store" | "settings") => {
                        show_main_window(app);
                        let _ = app.emit("tray-action", action);
                    }
                    _ => {}
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;

            // Remembered window size/position, so the launcher comes back the way it was left.
            if let Some(window) = app.get_webview_window("main") {
                restore_window_geometry(&window);
                #[cfg(target_os = "linux")]
                install_webkit_crash_recovery(&window, app.handle().clone());
            }

            // 自動起動: rewrite the XDG entry when it is enabled, so a moved binary is picked up.
            if bootstrap_settings.autostart_enabled {
                let _ = autostart::set_enabled(true);
            }
            CLOSE_TO_TRAY.store(bootstrap_settings.close_to_tray, Ordering::Relaxed);

            // 起動時はトレイに格納, and the autostart entry's `--hidden`.
            if bootstrap_settings.start_hidden
                || std::env::args().any(|arg| arg == autostart::HIDDEN_ARG)
                || get_initial_uri().is_some_and(|uri| uri.action == "login")
            {
                hide_main_window(app.handle());
            }

            // Live notification feed: poll the notification host and turn new entries
            // into a `notifications:new` event plus a desktop toast.
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(notification_watch(handle));
            let version_handle = app.handle().clone();
            tauri::async_runtime::spawn(launcher_version_watch(version_handle));
            #[cfg(target_os = "linux")]
            cli::start_ipc_server(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            match event {
                tauri::WindowEvent::Resized(_) | tauri::WindowEvent::Moved(_) => {
                    save_window_geometry_throttled(window);
                }
                tauri::WindowEvent::CloseRequested { .. } | tauri::WindowEvent::Destroyed => {
                    save_window_geometry(window);
                }
                _ => {}
            }
            // 「閉じるボタンでトレイに格納」: close hides the window and leaves the tray running;
            // 終了 in the tray menu is the way out. Without it, close quits as before.
            if let tauri::WindowEvent::CloseRequested { api, .. } = event
                && CLOSE_TO_TRAY.load(Ordering::Relaxed)
            {
                api.prevent_close();
                let _ = window.hide();
                let _ = window.app_handle().emit("window-visibility", false);
                // Some panels need an extension to show appindicator items, so tell the user
                // once where the launcher went and how to quit it.
                let _ = window.app_handle().emit("window-hidden-to-tray", ());
            }
        })
        .invoke_handler(tauri::generate_handler![
            api_commands::get_login_url,
            api_commands::issue_token,
            api_commands::check_login,
            api_commands::get_user_session,
            api_commands::refresh_user_info,
            api_commands::logout,
            api_commands::get_my_games,
            runner_commands::scan_runners,
            runner_commands::get_umu_status,
            runner_commands::get_d3d_status,
            config_commands::get_settings,
            config_commands::save_settings,
            config_commands::get_autostart_state,
            config_commands::get_game_config,
            config_commands::save_game_config,
            config_commands::link_existing_game_install,
            download_commands::uninstall_game,
            config_commands::get_game_configs,
            download_commands::open_game_folder,
            download_commands::pause_download,
            download_commands::resume_download,
            download_commands::cancel_download,
            download_commands::save_download_queue,
            download_commands::load_download_queue,
            download_commands::download_game,
            download_commands::promote_download,
            download_commands::update_game,
            download_commands::check_game_update,
            runner_commands::launch_game,
            runner_commands::open_winetricks_gui,
            runner_commands::run_winetricks_verb,
            runner_commands::install_webview2,
            runner_commands::reset_wine_prefix,
            get_initial_uri,
            open_browser_url,
            open_login_window,
            open_browser_game_window,
            api_commands::get_home_new_releases,
            api_commands::get_home_paid_ranking,
            api_commands::get_free_popular_ranking,
            api_commands::get_free_start_ranking,
            api_commands::get_store_top_banners,
            api_commands::check_launcher_update,
            api_commands::apply_launcher_update,
            api_commands::get_launcher_version,
            api_commands::sync_launcher_version,
            download_commands::check_game_installed,
            download_commands::check_games_installed,
            download_commands::get_default_install_path,
            api_commands::get_subscription_pickup_games,
            api_commands::get_rotation_banners,
            api_commands::get_mission_catalog_data,
            api_commands::get_mission_terms,
            api_commands::get_mission_detail,
            api_commands::get_mission_catalog_detail,
            api_commands::send_mission_user_action,
            api_commands::claim_mission_reward,
            api_commands::claim_mission_catalog_rewards,
            api_commands::search_store_games,
            api_commands::get_prerelease_games,
            api_commands::pre_register_game,
            api_commands::get_document_agreement_prompt,
            api_commands::submit_document_agreement,
            api_commands::check_gameplayer_agreement_required,
            api_commands::agree_document,
            api_commands::get_subscription_ranking,
            api_commands::get_mygame_update_infos,
            api_commands::get_basket,
            api_commands::add_to_basket,
            api_commands::remove_from_basket,
            api_commands::set_game_favorite,
            api_commands::set_game_visibility,
            api_commands::remove_game_from_mygames,
            api_commands::resend_serial,
            download_commands::get_pending_updates,
            api_commands::get_my_browser_games,
            api_commands::launch_browser_game,
            api_commands::get_deleted_games,
            api_commands::restore_game,
            api_commands::get_game_agreements,
            api_commands::confirm_game_agreement,
            api_commands::cancel_game_agreement,
            api_commands::get_hardware_list,
            api_commands::send_hardware_auth_code,
            api_commands::register_hardware,
            api_commands::reject_hardware,
            api_commands::update_device_authentication_setting,
            api_commands::update_store_start_to_adult,
            api_commands::update_allow_minimize_on_launch,
            api_commands::update_allow_background_process,
            api_commands::get_mission_progressions,
            api_commands::get_startup_info,
            api_commands::get_genre_list,
            api_commands::get_notifications,
            api_commands::get_notification_config,
            api_commands::update_notification_config,
            api_commands::allow_all_notifications,
            api_commands::get_user_rank,
            api_commands::get_mission_headline,
            api_commands::get_product_detail,
            api_commands::resolve_product_web_url,
            api_commands::get_product_extras,
            api_commands::get_related_products,
            api_commands::get_new_items,
            api_commands::get_recommend_games,
            api_commands::get_store_announcements,
            api_commands::get_generic_banners,
            api_commands::opt_out_generic_banner,
            api_commands::get_account_startup_page,
            api_commands::set_account_startup_page,
            api_commands::get_appeal_coupons,
            api_commands::acquire_coupon,
            api_commands::get_special_coupon,
            api_commands::acquire_special_coupon,
            select_install_directory,
            api_commands::confirm_activation_code,
            api_commands::activate_product,
            get_game_shortcut_state,
            create_game_shortcut,
            api_commands::mark_notifications_read,
            show_desktop_notification,
            withdraw_desktop_notification,
            set_tray_menu,
            list_proton_sources,
            list_proton_releases,
            install_proton_release,
            cancel_proton_install,
            remove_proton_release,
            runner_commands::list_savedata_backups,
            runner_commands::restore_prefix_savedata,
            runner_commands::run_file_in_prefix,
            runner_commands::pick_prefix_file,
            runner_commands::stop_game,
            runner_commands::export_steam_shortcut,
            set_portal_labels,
            config_commands::take_config_warnings,
            config_commands::load_ui_cache,
            config_commands::save_ui_cache,
            config_commands::clear_ui_cache,
            config_commands::get_library_view_preferences,
            config_commands::save_library_view_preferences,
            config_commands::open_config_folder,
            config_commands::open_data_folder,
            config_commands::open_log_folder,
            config_commands::read_log_tail,
            config_commands::clear_logs,
            config_commands::load_ui_state,
            config_commands::save_ui_state,
            config_commands::export_settings_bundle,
            config_commands::import_settings_bundle,
            runner_commands::open_prefix_folder,
            runner_commands::get_default_game_prefix,
            runner_commands::backup_prefix_savedata,
            runner_commands::open_savedata_backups_folder,
            verify_game_files,
            runner_commands::get_diagnostics,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod install_path_tests {
    //! Windows creates `<chosen>\<game folder>` even inside an existing directory; only a folder
    //! that already carries the game's name is used as-is.
    use super::*;

    #[test]
    fn existing_parent_gets_game_folder_appended() {
        let resolved = resolve_game_dir(Path::new("/media/extra/DMM"), "girls_creation_r");
        assert_eq!(resolved, PathBuf::from("/media/extra/DMM/girls_creation_r"));
    }

    #[test]
    fn folder_already_named_after_game_is_kept() {
        for chosen in [
            "/media/extra/DMM/girls_creation_r",
            "/media/extra/DMM/girls_creation_r/",
        ] {
            let resolved = resolve_game_dir(Path::new(chosen), "girls_creation_r");
            assert_eq!(resolved, PathBuf::from("/media/extra/DMM/girls_creation_r"));
        }
    }

    #[test]
    fn folder_name_match_is_case_insensitive() {
        let resolved =
            resolve_game_dir(Path::new("/media/DMM/Girls_Creation_R"), "girls_creation_r");
        assert_eq!(resolved, PathBuf::from("/media/DMM/Girls_Creation_R"));
    }

    #[test]
    fn empty_install_dir_keeps_chosen_path() {
        let resolved = resolve_game_dir(Path::new("/media/extra/DMM"), "  ");
        assert_eq!(resolved, PathBuf::from("/media/extra/DMM"));
    }

    #[test]
    fn existing_manifest_files_identify_the_game_directory() {
        let dir = std::env::temp_dir().join("dmmgp-native-legacy-config");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("data")).unwrap();
        fs::write(dir.join("data/game.exe"), b"").unwrap();

        let manifest = dmm_api::ManifestData {
            domain: "example".to_string(),
            file_list: vec![dmm_api::ManifestFile {
                path: "data/game.exe".to_string(),
                local_path: "\\data\\game.exe".to_string(),
                size: 0,
                hash: String::new(),
                check_hash_flg: false,
                force_delete_flg: false,
            }],
        };

        assert!(holds_installed_game(&dir, &manifest));

        let empty = dir.join("empty");
        fs::create_dir_all(&empty).unwrap();
        assert!(!holds_installed_game(&empty, &manifest));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn game_config_drops_legacy_install_flags_but_keeps_update_version() {
        let legacy = serde_json::json!({
            "product_id": "game",
            "install_path": "/games/game",
            "install_is_game_dir": true,
            "installed_by_client": false,
            "installed_version": "v1"
        });
        let config: GameCustomConfig = serde_json::from_value(legacy).unwrap();
        let saved = serde_json::to_value(config).unwrap();

        assert!(saved.get("install_is_game_dir").is_none());
        assert!(saved.get("installed_by_client").is_none());
        assert_eq!(
            saved.get("installed_version").and_then(|v| v.as_str()),
            Some("v1")
        );
    }
}

#[cfg(all(test, target_os = "linux"))]
mod webkit_recovery_tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn retries_webkit_crashes_with_backoff_and_a_cooldown() {
        let started_at = Instant::now();
        let mut state = WebkitRecoveryState::default();

        assert_eq!(
            next_webkit_recovery_delay(&mut state, started_at),
            Some((Duration::from_secs(1), false))
        );
        assert!(next_webkit_recovery_delay(&mut state, started_at).is_none());

        state.recovery_pending = false;
        assert_eq!(
            next_webkit_recovery_delay(&mut state, started_at + Duration::from_secs(2)),
            Some((Duration::from_secs(2), false))
        );

        state.recovery_pending = false;
        assert_eq!(
            next_webkit_recovery_delay(&mut state, started_at + Duration::from_secs(4)),
            Some((Duration::from_secs(4), false))
        );

        state.recovery_pending = false;
        assert_eq!(
            next_webkit_recovery_delay(&mut state, started_at + Duration::from_secs(10)),
            Some((Duration::from_secs(51), true))
        );
    }
}
