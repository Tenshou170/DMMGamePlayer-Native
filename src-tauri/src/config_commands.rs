use super::*;

#[tauri::command]
pub(super) fn open_log_folder(state: State<'_, AppState>) -> Result<(), String> {
    open_directory(state.paths.logs_dir())
}

#[tauri::command]
pub(super) async fn get_settings(state: State<'_, AppState>) -> Result<RunnerSettings, String> {
    let settings = state.settings.lock().await;
    Ok(settings.clone())
}

#[tauri::command]
pub(super) async fn save_settings(
    new_settings: RunnerSettings,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut settings = state.settings.lock().await;
    let old_autostart_enabled = settings.autostart_enabled;
    // The autostart entry is the OS-visible half of the setting; apply it first so a failure
    // leaves the previous value in place instead of reporting a save that did nothing.
    let autostart_changed = new_settings.autostart_enabled != old_autostart_enabled;
    if autostart_changed && let Err(error) = autostart::set_enabled(new_settings.autostart_enabled)
    {
        return Err(error);
    }

    if let Err(error) = persist_settings(state.inner(), &new_settings) {
        if autostart_changed
            && let Err(rollback_error) = autostart::set_enabled(old_autostart_enabled)
        {
            return Err(format!(
                "{error}; additionally failed to restore autostart: {rollback_error}"
            ));
        }
        return Err(error);
    }

    CLOSE_TO_TRAY.store(new_settings.close_to_tray, Ordering::Relaxed);
    *settings = new_settings;
    Ok(())
}

/// The autostart entry can be removed outside the app, so the UI asks instead of trusting the
/// stored flag.
#[tauri::command]
pub(super) fn get_autostart_state() -> bool {
    autostart::is_enabled()
}

#[tauri::command]
pub(super) async fn get_game_config(
    product_id: String,
    state: State<'_, AppState>,
) -> Result<GameCustomConfig, String> {
    let configs = state.game_configs.lock().await;
    if let Some(cfg) = configs.get(&product_id) {
        Ok(cfg.clone())
    } else {
        Ok(GameCustomConfig {
            product_id,
            ..Default::default()
        })
    }
}

#[tauri::command]
pub(super) async fn save_game_config(
    mut config: GameCustomConfig,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut configs = state.game_configs.lock().await;
    // Preserve install bookkeeping when only runner or environment settings change.
    if let Some(existing) = configs.get(&config.product_id) {
        match &config.install_path {
            Some(path) if *path == existing.install_path.clone().unwrap_or_default() => {
                config.installed_version = existing.installed_version.clone();
                config.launch_executable_path = existing.launch_executable_path.clone();
            }
            Some(_) => {
                config.installed_version = None;
                config.launch_executable_path = None;
            }
            None => {
                config.installed_version = None;
                config.launch_executable_path = None;
            }
        }
    }
    let mut next_configs = configs.clone();
    next_configs.insert(config.product_id.clone(), config);
    persist_game_configs(state.inner(), &next_configs)?;
    *configs = next_configs;
    Ok(())
}

#[tauri::command]
pub(super) async fn link_existing_game_install(
    product_id: String,
    path: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let target_path = PathBuf::from(&path);
    let metadata = fs::symlink_metadata(&target_path)
        .map_err(|_| "the_specified_path_does_not_exist".to_string())?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err("the_specified_path_is_not_a_directory".to_string());
    }

    let mut configs = state.game_configs.lock().await;
    let mut next_configs = configs.clone();
    let entry = next_configs
        .entry(product_id.clone())
        .or_insert_with(|| GameCustomConfig {
            product_id: product_id.clone(),
            ..Default::default()
        });
    entry.install_path = Some(path);
    entry.launch_executable_path = None;
    entry.installed_version = None;

    persist_game_configs(state.inner(), &next_configs)?;
    *configs = next_configs;
    Ok(true)
}

#[tauri::command]
pub(super) async fn get_game_configs(
    state: State<'_, AppState>,
) -> Result<Vec<GameCustomConfig>, String> {
    let configs = state.game_configs.lock().await;
    Ok(configs.values().cloned().collect())
}

/// Warnings collected while loading config files: a quarantined corrupt file or one written by
/// a newer build. Drained once so the UI cannot repeat them on every call.
#[tauri::command]
pub(super) fn take_config_warnings() -> Vec<storage::ConfigWarning> {
    storage::take_warnings()
}

/// Last-good shelf snapshots (`newReleases`, `paidRanking`, …) kept in the XDG cache dir, so a
/// flaky connection can still show something and `rm -rf ~/.cache/dmmgp-native` stays harmless.
#[tauri::command]
pub(super) fn load_ui_cache(state: State<'_, AppState>) -> serde_json::Value {
    let path = state.paths.cache_file("ui-cache.json");
    let mut value = match storage::read_json::<serde_json::Value>(&path) {
        storage::Loaded::Present(value) if value.is_object() => value,
        _ => return serde_json::json!({}),
    };
    if let Some(object) = value.as_object_mut() {
        object.remove("schema");
    }
    value
}

#[tauri::command]
pub(super) fn save_ui_cache(
    cache: serde_json::Value,
    state: State<'_, AppState>,
) -> Result<(), String> {
    if !cache.is_object() {
        return Ok(());
    }
    storage::write_json_raw(&state.paths.cache_file("ui-cache.json"), &cache, false)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub(super) fn clear_ui_cache(state: State<'_, AppState>) -> Result<(), String> {
    let path = state.paths.cache_file("ui-cache.json");
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}

#[tauri::command]
pub(super) fn open_config_folder(state: State<'_, AppState>) -> Result<(), String> {
    open_directory(state.paths.config.clone())
}

#[tauri::command]
pub(super) fn open_data_folder(state: State<'_, AppState>) -> Result<(), String> {
    open_directory(state.paths.data.clone())
}
