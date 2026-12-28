use super::*;
use crate::runner::{RunnerInfo, RunnerManager, proton_data_path};

#[tauri::command]
pub(super) fn scan_runners() -> Vec<RunnerInfo> {
    RunnerManager::scan_runners()
}

/// Whether the installed `umu-run` really answers with a version, so the settings page can show
/// "installed but broken" instead of silently falling back to direct Proton at launch.
#[tauri::command]
pub(super) async fn get_umu_status() -> Result<umu::UmuStatus, String> {
    // Asking a broken launcher for its version can take seconds; keep it off the UI thread.
    tokio::task::spawn_blocking(umu::status)
        .await
        .map_err(|e| e.to_string())
}

/// Runner, configured prefix and UMU flag a prefix tool has to act on. A per-game override wins
/// over the global setting, so the component buttons write into the prefix the game really
/// launches in instead of the shared one.
async fn prefix_tool_targets(
    product_id: Option<&str>,
    state: &AppState,
) -> (String, PathBuf, bool) {
    let settings = state.settings.lock().await;
    let configs = state.game_configs.lock().await;
    let cfg = product_id.and_then(|id| configs.get(id));
    let runner = cfg
        .and_then(|c| c.runner_path.clone())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| settings.selected_runner_path.clone());
    let prefix = cfg
        .and_then(|c| c.wine_prefix.clone())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| settings.default_wine_prefix.clone());
    (
        runner,
        RunnerManager::resolve_prefix(&prefix),
        settings.use_umu,
    )
}

/// Which Direct3D translation layers the prefix used by the selected Proton runner actually loads.
/// Proton deploys its own DXVK/VKD3D-Proton during launch. `product_id` scopes the answer to a
/// per-game runner or prefix, and the result carries the resolved path so the UI can name it.
#[tauri::command]
pub(super) async fn get_d3d_status(
    product_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<d3d::D3dStatus, String> {
    let (runner, prefix, _) = prefix_tool_targets(product_id.as_deref(), state.inner()).await;
    let proton_managed = RunnerManager::is_proton_runner(&runner);
    let effective_prefix = RunnerManager::effective_prefix(&runner, &prefix);
    Ok(d3d::status(&effective_prefix, proton_managed))
}

#[tauri::command]
pub(super) async fn get_diagnostics(
    product_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<DiagnosticsReport, String> {
    let (runner, prefix, use_umu) = prefix_tool_targets(product_id.as_deref(), state.inner()).await;
    let proton_managed = RunnerManager::is_proton_runner(&runner);
    let wow64_supported =
        proton_managed && crate::runner::detect_wow64_support(&RunnerManager::proton_root(&runner));
    let effective_prefix = RunnerManager::effective_prefix(&runner, &prefix);
    let layers = d3d::status(&effective_prefix, proton_managed);
    // UMU version probing can take seconds on a broken install; keep it off the UI thread.
    let umu_version = if proton_managed && use_umu {
        tokio::task::spawn_blocking(umu::status)
            .await
            .ok()
            .and_then(|status| status.version)
    } else {
        None
    };
    let linux = crate::linux_diagnostics::collect().await;
    let paths = &state.paths;
    Ok(DiagnosticsReport {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        runner,
        prefix: effective_prefix.to_string_lossy().to_string(),
        proton_managed,
        wow64_supported,
        dxvk: layers.dxvk,
        vkd3d: layers.vkd3d,
        umu_version,
        linux,
        log_file: crate::logging::log_file(paths)
            .to_string_lossy()
            .to_string(),
        config_dir: paths.config.to_string_lossy().to_string(),
        state_dir: paths.state.to_string_lossy().to_string(),
        cache_dir: paths.cache.to_string_lossy().to_string(),
        data_dir: paths.data.to_string_lossy().to_string(),
    })
}

#[tauri::command]
pub(super) async fn launch_game(
    app: AppHandle,
    product_id: String,
    game_type: String,
    custom_wrapper_override: Option<String>,
    state: State<'_, AppState>,
) -> Result<u32, String> {
    perform_launch(product_id, game_type, custom_wrapper_override, &app, &state).await
}

pub(super) async fn perform_launch(
    product_id: String,
    game_type: String,
    custom_wrapper_override: Option<String>,
    app: &AppHandle,
    state: &AppState,
) -> Result<u32, String> {
    let launch_started_at = std::time::Instant::now();

    let (
        runner_path,
        wine_prefix,
        custom_wrapper,
        extra_env,
        game_dir,
        use_umu,
        prefer_discrete_gpu,
        hide_after_launch,
        performance_options,
        discord_rich_presence_enabled,
    ) = {
        let settings = state.settings.lock().await;
        let configs = state.game_configs.lock().await;
        let cfg = configs.get(&product_id);

        let runner = cfg
            .and_then(|c| c.runner_path.clone())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| settings.selected_runner_path.clone());

        let prefix_str = cfg
            .and_then(|c| c.wine_prefix.clone())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| settings.default_wine_prefix.clone());

        // Per-game wrapper overrides the global wrapper; fall back to global when unset.
        let wrapper = custom_wrapper_override
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                cfg.and_then(|c| c.custom_wrapper.clone())
                    .filter(|s| !s.trim().is_empty())
            })
            .or_else(|| {
                let g = settings.custom_wrapper.trim();
                (!g.is_empty()).then(|| g.to_string())
            })
            .unwrap_or_default();

        let mut merged_env = settings.extra_env.clone();
        if let Some(c) = cfg {
            for (k, v) in &c.extra_env {
                merged_env.insert(k.clone(), v.clone());
            }
        }
        let performance_options = cfg
            .and_then(|c| c.performance_options.clone())
            .unwrap_or_else(|| settings.performance_options.clone());

        let dir = cfg
            .and_then(|c| c.install_path.clone())
            .filter(|p| !p.trim().is_empty() && Path::new(p).exists())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                dirs::data_dir()
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join("dmmgp-native")
                    .join("games")
                    .join(&product_id)
            });

        (
            runner,
            RunnerManager::resolve_prefix(&prefix_str),
            wrapper,
            merged_env,
            dir,
            settings.use_umu,
            cfg.is_some_and(|c| c.discrete_gpu),
            settings.hide_window_after_launch,
            performance_options,
            settings.discord_rich_presence_enabled,
        )
    };

    let runner_path = RunnerManager::resolve_proton_runner(&runner_path)?;
    let is_proton = true;

    let prefix_key = proton_data_path(&wine_prefix);
    // Reserve before authorization so near-simultaneous clicks cannot both classify themselves
    // as the first launch while their network requests are still in flight.
    let (active_prefix_guard, registered_concurrent_prefix_launch) =
        state.active_prefixes.register(&prefix_key)?;

    let authorization_started_at = std::time::Instant::now();
    let launch_result = {
        let client = state.client.read().await;
        client.launch_game(&product_id, &game_type).await
    };
    let launch_res = match launch_result {
        Ok(result) => result,
        Err(error) => return Err(error),
    };
    log::debug!(
        "Launch authorization for {product_id} completed in {:?}",
        authorization_started_at.elapsed()
    );

    // Proton always runs inside `<compatdata>/pfx`, whether UMU drives the launch or Proton is
    // called directly, so the DRM token has to land in that tree.
    let effective_prefix = RunnerManager::effective_prefix(&runner_path, &wine_prefix);

    // Write DRM token if present
    if let Some(token) = &launch_res.drm_auth_token {
        RunnerManager::write_drm_token(&product_id, token, &effective_prefix, is_proton)?;
    }

    #[cfg(target_os = "linux")]
    let (concurrent_prefix_launch, umu_launch_lock) =
        if is_proton && use_umu && RunnerManager::find_umu_run().is_some() {
            let lock_prefix = prefix_key.clone();
            let lock = tokio::task::spawn_blocking(move || {
                crate::runner::PrefixLaunchLock::acquire(&lock_prefix)
            })
            .await
            .map_err(|error| error.to_string())??;
            let readiness_prefix = prefix_key.clone();
            let is_ready = tokio::task::spawn_blocking(move || {
                crate::runner::umu_prefix_is_ready(&readiness_prefix)
            })
            .await
            .map_err(|error| error.to_string())?;
            (is_ready, Some(lock))
        } else {
            (registered_concurrent_prefix_launch, None)
        };
    #[cfg(not(target_os = "linux"))]
    let concurrent_prefix_launch = registered_concurrent_prefix_launch;

    let (mut child, launch_executable) = RunnerManager::spawn_game(
        &runner_path,
        is_proton,
        &wine_prefix,
        &game_dir,
        &launch_res.exec_file_name,
        &launch_res.execute_args,
        &custom_wrapper,
        &extra_env,
        use_umu,
        concurrent_prefix_launch,
        prefer_discrete_gpu,
        &performance_options,
        Some(&product_id),
    )?;
    let pid = child.id();
    #[cfg(target_os = "linux")]
    if let Some(lock) = umu_launch_lock
        && !concurrent_prefix_launch
    {
        let prefix = prefix_key.clone();
        tokio::task::spawn_blocking(move || {
            crate::runner::release_prefix_launch_lock_when_umu_ready(prefix, lock)
        });
    }
    log::debug!(
        "Spawned game {product_id} as PID {pid} after {:?}",
        launch_started_at.elapsed()
    );
    #[cfg(target_os = "linux")]
    crate::window_identity::watch_game_windows(pid, product_id.clone(), launch_executable.clone());
    let started_at = std::time::Instant::now();
    let launched_epoch = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .ok();

    {
        let mut configs = state.game_configs.lock().await;
        let entry = configs
            .entry(product_id.clone())
            .or_insert_with(|| GameCustomConfig {
                product_id: product_id.clone(),
                ..Default::default()
            });
        entry.last_played_at = launched_epoch;
        entry.launch_executable_path = Some(launch_executable.to_string_lossy().to_string());
        persist_game_configs_best_effort(state, &configs, "last played game metadata");
    }

    #[cfg(target_os = "linux")]
    {
        let icon_product_id = product_id.clone();
        let executable = launch_executable.clone();
        tokio::task::spawn_blocking(move || {
            if let Err(error) =
                crate::desktop_entry::refresh_game_icon(&icon_product_id, &executable)
            {
                log::warn!("Could not refresh game shortcut icon for {icon_product_id}: {error}");
            }
        });
    }

    let game_inhibitor = portal::inhibit_while(&format!("Playing {product_id}"));
    let app_handle = app.clone();
    let tracked_id = product_id.clone();
    let game_title = launch_res
        .title
        .clone()
        .unwrap_or_else(|| product_id.clone());
    tokio::task::spawn_blocking(move || {
        let _active_prefix_guard = active_prefix_guard;
        let _game_inhibitor = game_inhibitor;
        #[cfg(target_os = "linux")]
        let _presence = discord_rich_presence_enabled
            .then(|| crate::discord_presence::PresenceGuard::start(&product_id, &game_title));
        let _ = child.wait();
        let elapsed = started_at.elapsed().as_secs();
        record_game_session(&app_handle, &tracked_id, elapsed, false);
    });

    // 「ゲーム起動後にDMM GAMES PLAYERウィンドウを隠す」: the game is up, so get the launcher
    // out of the way before the portal round-trip below. Starting the client again (menu entry,
    // shortcut or a `dmmgameplayer://` link) reaches the single-instance handler, which shows
    // this same window again.
    if hide_after_launch {
        hide_main_window(app);
    }

    // Let the GameMode portal switch the session to its gaming profile.
    tokio::spawn(async move {
        portal::register_game_mode(pid).await;
    });
    Ok(pid)
}

#[tauri::command]
pub(super) async fn open_winetricks_gui(
    product_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    // Same resolution as a launch: a Proton tree lives in `<prefix>/pfx`, and opening winetricks on
    // the parent would create an empty second prefix next to it. Under UMU, pass the compatdata
    // root and let `umu-run winetricks --gui` drive the Proton runtime instead of system Wine.
    let (runner, prefix, use_umu) = prefix_tool_targets(product_id.as_deref(), state.inner()).await;
    let runner = RunnerManager::resolve_proton_runner(&runner)?;
    let init_runner = runner.clone();
    let init_prefix = prefix.clone();
    tokio::task::spawn_blocking(move || {
        RunnerManager::ensure_proton_prefix_initialized(&init_runner, &init_prefix, use_umu)
    })
    .await
    .map_err(|e| e.to_string())??;
    let is_proton = true;
    if is_proton
        && use_umu
        && let Some(umu_run) = RunnerManager::find_umu_run()
    {
        let proton_root = RunnerManager::proton_root(&runner);
        return RunnerManager::launch_umu_winetricks_gui(&umu_run, &proton_root, &prefix);
    }
    let effective_prefix = RunnerManager::effective_prefix(&runner, &prefix);
    RunnerManager::launch_winetricks_gui(&runner, is_proton, &effective_prefix)
}

/// Refuses paths that are obviously not somebody's prefix: a bare top-level directory, the home
/// folder or one of its ancestors, and the shared prefixes root the app itself owns.
fn prefix_can_be_removed(target: &Path) -> bool {
    if !target.is_absolute() || target.components().count() < 3 {
        return false;
    }
    let Some(parent) = target.parent() else {
        return false;
    };
    if parent.as_os_str().is_empty() {
        return false;
    }
    if let Some(home) = dirs::home_dir()
        && (target == home || home.starts_with(target))
    {
        return false;
    }
    target != crate::paths::AppPaths::from_xdg().prefixes_root()
}

fn remove_prefix_tree(target: &Path) -> std::io::Result<()> {
    if fs::symlink_metadata(target)?.file_type().is_symlink() {
        fs::remove_file(target)
    } else {
        fs::remove_dir_all(target)
    }
}

/// Deletes the prefix and rebuilds it for the runner that will launch it. System Wine is booted
/// right away with `wineboot` (as Bottles does), so the new prefix is complete before the game
/// starts. A Proton prefix is left empty apart from a real `pfx/` directory, so the next launch
/// (through UMU or directly) fills the same tree instead of creating a second layout.
#[tauri::command]
pub(super) async fn reset_wine_prefix(
    product_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<PrefixReset, String> {
    let (runner, prefix, _) = prefix_tool_targets(product_id.as_deref(), state.inner()).await;
    let is_proton = RunnerManager::is_proton_runner(&runner);
    // A Proton prefix is the whole compatdata folder (`pfx/`, `config_info`, `version`,
    // `tracked_files`, `pfx.lock`, the shader caches); removing only `pfx/` would leave stale
    // bookkeeping that Proton then applies to the rebuilt tree. Wine keeps its whole tree in the
    // configured prefix.
    let target = if is_proton {
        crate::runner::proton_data_path(&prefix)
    } else {
        prefix.clone()
    };

    if !prefix_can_be_removed(&target) {
        return Err("this_folder_is_not_deleted_for_safety".to_string());
    }
    if fs::symlink_metadata(&target).is_ok() {
        remove_prefix_tree(&target).map_err(|e| {
            api_error::local_error(
                "could_not_recreate_the_prefix",
                &[("detail", e.to_string())],
            )
        })?;
    }
    fs::create_dir_all(&target).map_err(|e| {
        api_error::local_error(
            "could_not_recreate_the_prefix",
            &[("detail", e.to_string())],
        )
    })?;

    let initialized = {
        // Lay out the compatdata root and a real `pfx/` tree now: the next launch (Proton directly
        // or through UMU) fills that directory instead of replacing it with `pfx -> .`.
        let root = target.clone();
        tokio::task::spawn_blocking(move || {
            crate::runner::prepare_proton_prefix(&root)
                .map(|_| ())
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())??;
        let _ = is_proton;
        false
    };

    Ok(PrefixReset {
        prefix: target.to_string_lossy().to_string(),
        initialized,
    })
}

#[tauri::command]
pub(super) async fn run_winetricks_verb(
    verb: String,
    product_id: Option<String>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let (runner, prefix, use_umu) = prefix_tool_targets(product_id.as_deref(), state.inner()).await;
    let runner = RunnerManager::resolve_proton_runner(&runner)?;
    let init_runner = runner.clone();
    let init_prefix = prefix.clone();
    tokio::task::spawn_blocking(move || {
        RunnerManager::ensure_proton_prefix_initialized(&init_runner, &init_prefix, use_umu)
    })
    .await
    .map_err(|e| e.to_string())??;
    let is_proton = true;
    // Proton copies its own DXVK/VKD3D-Proton into the prefix on every launch, so a second copy
    // from winetricks would shadow the runner's build and go stale on the next Proton update.
    if is_proton && matches!(verb.as_str(), "dxvk" | "vkd3d") {
        return Err("proton_provides_dxvk_vkd3d_itself_so_no_installation_is_needed".to_string());
    }
    // A Proton tree always lives in `<prefix>/pfx`, and winetricks has to write into the same tree
    // the game runs in. UMU is the exception: it wants the compatdata root and creates `pfx/`
    // itself, so it gets the configured prefix below.
    let effective_prefix = RunnerManager::effective_prefix(&runner, &prefix);
    let umu = (is_proton && use_umu)
        .then(RunnerManager::find_umu_run)
        .flatten();

    tokio::task::spawn_blocking(move || {
        let emit_line = |line: &str| {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                let _ = app.emit("winetricks-progress", trimmed);
            }
        };
        match umu {
            Some(umu_run) => {
                let proton_root = RunnerManager::proton_root(&runner);
                RunnerManager::run_umu_winetricks(&umu_run, &proton_root, &prefix, &verb, emit_line)
            }
            None => RunnerManager::run_winetricks(
                &runner,
                is_proton,
                &effective_prefix,
                &verb,
                emit_line,
            ),
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub(super) async fn install_webview2(
    product_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let (runner, prefix, use_umu) = prefix_tool_targets(product_id.as_deref(), state.inner()).await;
    let runner = RunnerManager::resolve_proton_runner(&runner)?;
    let init_runner = runner.clone();
    let init_prefix = prefix.clone();
    tokio::task::spawn_blocking(move || {
        RunnerManager::ensure_proton_prefix_initialized(&init_runner, &init_prefix, use_umu)
    })
    .await
    .map_err(|e| e.to_string())??;
    let is_proton = true;
    // The installer runs inside the same runtime a launch uses, so it has to see the configured
    // prefix rather than a resolved tree: Proton and UMU lay `pfx/` out themselves.
    tokio::task::spawn_blocking(move || {
        RunnerManager::install_webview2(&runner, is_proton, &prefix, use_umu)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub(super) async fn open_prefix_folder(
    product_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let (runner, prefix, _) = prefix_tool_targets(product_id.as_deref(), state.inner()).await;
    let effective_prefix = RunnerManager::effective_prefix(&runner, &prefix);
    fs::create_dir_all(&effective_prefix).map_err(|e| e.to_string())?;
    open_directory(effective_prefix)
}

#[tauri::command]
pub(super) fn get_default_game_prefix(product_id: String, state: State<'_, AppState>) -> String {
    state
        .paths
        .prefixes_root()
        .join(&product_id)
        .to_string_lossy()
        .to_string()
}

const MAX_SAVEDATA_BACKUPS: usize = 10;

#[derive(Debug, Clone, serde::Serialize)]
pub(super) struct SavedataBackupInfo {
    filename: String,
    path: String,
    size_bytes: u64,
    created_at: u64,
}

fn prune_old_backups(backup_dir: &Path, keep: usize) {
    let Ok(entries) = fs::read_dir(backup_dir) else {
        return;
    };
    let mut archives: Vec<(u64, PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            if !(name.starts_with("savedata-") && name.ends_with(".tar.gz")) {
                return None;
            }
            let modified = entry
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            Some((modified, entry.path()))
        })
        .collect();
    archives.sort_by_key(|a| std::cmp::Reverse(a.0));
    for (_, path) in archives.into_iter().skip(keep.max(1)) {
        let _ = fs::remove_file(path);
    }
}

#[tauri::command]
pub(super) async fn backup_prefix_savedata(
    product_id: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let (runner, prefix, _) = prefix_tool_targets(Some(&product_id), state.inner()).await;
    let effective_prefix = RunnerManager::effective_prefix(&runner, &prefix);
    let users_dir = effective_prefix.join("drive_c").join("users");
    if !users_dir.exists() {
        return Err("save_data_not_found_drive_c_users_does_not_exist".to_string());
    }
    let backup_dir = state.paths.data.join("savedata-backups").join(&product_id);
    fs::create_dir_all(&backup_dir).map_err(|e| e.to_string())?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let archive_path = backup_dir.join(format!("savedata-{stamp}.tar.gz"));
    let output = std::process::Command::new("tar")
        .arg("-czf")
        .arg(&archive_path)
        .arg("-C")
        .arg(&effective_prefix)
        .arg("drive_c/users")
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    prune_old_backups(&backup_dir, MAX_SAVEDATA_BACKUPS);
    Ok(archive_path.to_string_lossy().to_string())
}

#[tauri::command]
pub(super) fn list_savedata_backups(
    product_id: String,
    state: State<'_, AppState>,
) -> Vec<SavedataBackupInfo> {
    let backup_dir = state.paths.data.join("savedata-backups").join(&product_id);
    let Ok(entries) = fs::read_dir(backup_dir) else {
        return Vec::new();
    };
    let mut list: Vec<SavedataBackupInfo> = entries
        .flatten()
        .filter_map(|entry| {
            let filename = entry.file_name().to_string_lossy().to_string();
            if !(filename.starts_with("savedata-") && filename.ends_with(".tar.gz")) {
                return None;
            }
            let meta = entry.metadata().ok()?;
            let created_at = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            Some(SavedataBackupInfo {
                filename,
                path: entry.path().to_string_lossy().to_string(),
                size_bytes: meta.len(),
                created_at,
            })
        })
        .collect();
    list.sort_by_key(|a| std::cmp::Reverse(a.created_at));
    list
}

#[tauri::command]
pub(super) async fn restore_prefix_savedata(
    product_id: String,
    filename: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    if filename.contains('/')
        || filename.contains('\\')
        || filename.contains("..")
        || !filename.starts_with("savedata-")
        || !filename.ends_with(".tar.gz")
    {
        return Err("Invalid backup filename".to_string());
    }
    let (runner, prefix, _) = prefix_tool_targets(Some(&product_id), state.inner()).await;
    let effective_prefix = RunnerManager::effective_prefix(&runner, &prefix);
    let archive_path = state
        .paths
        .data
        .join("savedata-backups")
        .join(&product_id)
        .join(&filename);
    if !archive_path.is_file() {
        return Err("Backup archive not found".to_string());
    }
    fs::create_dir_all(&effective_prefix).map_err(|e| e.to_string())?;
    let output = std::process::Command::new("tar")
        .arg("-xzf")
        .arg(&archive_path)
        .arg("-C")
        .arg(&effective_prefix)
        .arg("--no-same-owner")
        .arg("drive_c/users")
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(())
}

/// Run an arbitrary `.exe`, `.bat`, `.cmd`, `.msi`, or `.reg` file inside a game's Proton prefix.
#[tauri::command]
pub(super) async fn run_file_in_prefix(
    product_id: String,
    file_path: String,
    state: State<'_, AppState>,
) -> Result<u32, String> {
    let target = PathBuf::from(&file_path);
    if !target.is_file() {
        return Err(format!("File not found: {}", target.display()));
    }
    let ext = target
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    if !matches!(ext.as_str(), "exe" | "bat" | "cmd" | "msi" | "reg") {
        return Err("Unsupported file type (expected .exe, .bat, .cmd, .msi, or .reg)".to_string());
    }

    let (runner, prefix, use_umu) = prefix_tool_targets(Some(&product_id), state.inner()).await;
    let runner = RunnerManager::resolve_proton_runner(&runner)?;
    let init_runner = runner.clone();
    let init_prefix = prefix.clone();
    tokio::task::spawn_blocking(move || {
        RunnerManager::ensure_proton_prefix_initialized(&init_runner, &init_prefix, use_umu)
    })
    .await
    .map_err(|e| e.to_string())??;

    let mut cmd = if use_umu && let Some(umu_bin) = RunnerManager::find_umu_run() {
        let mut c = std::process::Command::new(umu_bin);
        c.env("PROTONPATH", RunnerManager::proton_root(&runner));
        c.env("WINEPREFIX", proton_data_path(&prefix));
        c.env("GAMEID", "umu-default");
        c.env("STORE", "none");
        c.env("UMU_USE_STEAM", "0");
        c
    } else {
        let mut c = std::process::Command::new(&runner);
        c.arg("run");
        if let Some(steam_root) = crate::runner::steam_install_path_for_runner(Path::new(&runner)) {
            c.env("STEAM_COMPAT_CLIENT_INSTALL_PATH", steam_root);
        }
        c.env("STEAM_COMPAT_DATA_PATH", proton_data_path(&prefix));
        c.env(
            "WINEPREFIX",
            RunnerManager::effective_prefix(&runner, &prefix),
        );
        c
    };

    if ext == "reg" {
        cmd.arg("regedit").arg(&target);
    } else if ext == "msi" {
        cmd.arg("msiexec").arg("/i").arg(&target);
    } else {
        cmd.arg(&target);
    }
    if let Some(parent) = target.parent() {
        cmd.current_dir(parent);
    }
    let child = cmd.spawn().map_err(|e| e.to_string())?;
    Ok(child.id())
}

#[tauri::command]
pub(super) fn stop_game(product_id: String) -> Result<usize, String> {
    #[cfg(target_os = "linux")]
    {
        crate::runner::stop_game_by_id(&product_id)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = product_id;
        Ok(0)
    }
}

#[tauri::command]
pub(super) async fn pick_prefix_file(state: State<'_, AppState>) -> Result<Option<String>, String> {
    let accept = state.portal_labels.lock().await.accept.clone();
    Ok(portal::pick_prefix_file("Select executable or registry file", &accept).await)
}

#[tauri::command]
pub(super) fn export_steam_shortcut(
    product_id: String,
    title: String,
    cover_url: Option<String>,
) -> Result<Vec<String>, String> {
    crate::steam_shortcut::export_game_shortcut(&product_id, &title, cover_url.as_deref())
}

#[tauri::command]
pub(super) fn open_savedata_backups_folder(
    product_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let backup_dir = state.paths.data.join("savedata-backups").join(&product_id);
    fs::create_dir_all(&backup_dir).map_err(|e| e.to_string())?;
    open_directory(backup_dir)
}
