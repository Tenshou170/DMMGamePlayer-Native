use super::*;
use crate::downloader::{DownloadOutcome, Downloader};

#[tauri::command]
pub(super) async fn uninstall_game(
    product_id: String,
    game_type: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let active_downloads = state.active_downloads.lock().await;
    if active_downloads.contains_key(&product_id) {
        return Err("cannot_uninstall_while_a_download_is_active".to_string());
    }

    let install_path = {
        let configs = state.game_configs.lock().await;
        let cfg = configs
            .get(&product_id)
            .ok_or("install_information_not_found")?;
        cfg.install_path
            .clone()
            .ok_or("no_install_location_is_recorded")?
    };

    if let Some(gt) = game_type.as_deref() {
        let client = state.client.read().await;
        if let Err(err) = client.get_uninstall_info(&product_id, gt).await {
            log::warn!(
                "Uninstall info lookup for {} failed (continuing): {}",
                product_id,
                err
            );
        }
    }

    if let Some(target) = resolve_uninstall_target(Path::new(&install_path), &state.paths)? {
        fs::remove_dir_all(&target).map_err(|e| {
            api_error::local_error(
                "could_not_delete_the_game_folder",
                &[("detail", e.to_string())],
            )
        })?;
    }

    // Take the shortcut out of the menu and off the desktop as well.
    desktop_entry::remove_game_entry(&product_id);

    let mut configs = state.game_configs.lock().await;
    let mut next_configs = configs.clone();
    next_configs.remove(&product_id);
    persist_game_configs(state.inner(), &next_configs)?;
    *configs = next_configs;
    drop(active_downloads);
    Ok(())
}

pub(crate) fn resolve_uninstall_target(
    path: &Path,
    paths: &paths::AppPaths,
) -> Result<Option<PathBuf>, String> {
    if !path.is_absolute() {
        return Err("this_folder_is_not_deleted_for_safety".to_string());
    }

    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err("this_folder_is_not_deleted_for_safety".to_string());
    }

    let canonical = fs::canonicalize(path).map_err(|error| error.to_string())?;
    if is_protected_uninstall_path(&canonical, paths) {
        return Err("this_folder_is_not_deleted_for_safety".to_string());
    }
    if is_mount_point(&canonical)? {
        return Err("this_folder_is_not_deleted_for_safety".to_string());
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;

        let parent = canonical
            .parent()
            .ok_or_else(|| "this_folder_is_not_deleted_for_safety".to_string())?;
        let target_device = fs::metadata(&canonical)
            .map_err(|error| error.to_string())?
            .dev();
        let parent_device = fs::metadata(parent)
            .map_err(|error| error.to_string())?
            .dev();
        if target_device != parent_device {
            return Err("this_folder_is_not_deleted_for_safety".to_string());
        }
    }

    Ok(Some(canonical))
}

#[cfg(target_os = "linux")]
fn is_mount_point(path: &Path) -> Result<bool, String> {
    let mountinfo = fs::read_to_string("/proc/self/mountinfo").map_err(|error| {
        api_error::local_error(
            "could_not_check_mount_points",
            &[("detail", error.to_string())],
        )
    })?;
    Ok(mountinfo.lines().any(|line| {
        line.split_whitespace()
            .nth(4)
            .is_some_and(|mount_point| decode_mount_path(mount_point) == path)
    }))
}

#[cfg(not(target_os = "linux"))]
fn is_mount_point(_path: &Path) -> Result<bool, String> {
    Ok(false)
}

#[cfg(target_os = "linux")]
fn decode_mount_path(mount_point: &str) -> PathBuf {
    PathBuf::from(
        mount_point
            .replace("\\040", " ")
            .replace("\\011", "\t")
            .replace("\\012", "\n")
            .replace("\\134", "\\"),
    )
}

fn is_protected_uninstall_path(canonical: &Path, paths: &paths::AppPaths) -> bool {
    if canonical.components().count() < 3 {
        return true;
    }

    let roots = [
        PathBuf::from("/"),
        dirs::home_dir().unwrap_or_default(),
        paths.config.clone(),
        paths.state.clone(),
        paths.cache.clone(),
        paths.data.clone(),
        paths.games_root(),
        paths.prefixes_root(),
    ];
    roots.iter().any(|root| {
        if root.as_os_str().is_empty() {
            return false;
        }
        let root = fs::canonicalize(root).unwrap_or_else(|_| root.clone());
        canonical == root || root.starts_with(canonical)
    })
}

#[tauri::command]
pub(super) async fn open_game_folder(
    product_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let path = {
        let configs = state.game_configs.lock().await;
        if let Some(cfg) = configs.get(&product_id) {
            if let Some(ref p) = cfg.install_path {
                if Path::new(p).exists() {
                    Some(PathBuf::from(p))
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        }
    };

    let target_dir = path.unwrap_or_else(|| {
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("dmmgp-native")
            .join("games")
            .join(&product_id)
    });

    if !target_dir.exists() {
        let _ = fs::create_dir_all(&target_dir);
    }

    let _ = std::process::Command::new("xdg-open")
        .arg(&target_dir)
        .spawn()
        .map_err(|e| {
            api_error::local_error("could_not_open_the_folder", &[("detail", e.to_string())])
        })?;

    Ok(())
}

#[tauri::command]
pub(super) async fn pause_download(
    product_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let downloads = state.active_downloads.lock().await;
    if let Some(ctrl) = downloads.get(&product_id) {
        ctrl.is_paused.store(true, Ordering::Relaxed);
        Ok(())
    } else {
        Err("no_active_download_found".to_string())
    }
}

#[tauri::command]
pub(super) async fn resume_download(
    product_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let downloads = state.active_downloads.lock().await;
    if let Some(ctrl) = downloads.get(&product_id) {
        ctrl.is_paused.store(false, Ordering::Relaxed);
        Ok(())
    } else {
        Err("no_active_download_found".to_string())
    }
}

#[tauri::command]
pub(super) async fn save_download_queue(
    tasks: Vec<SavedDownload>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    if tasks.is_empty() {
        return match fs::remove_file(&state.download_queue_file) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.to_string()),
        };
    }
    storage::write_json_raw(&state.download_queue_file, &tasks, true).map_err(|e| e.to_string())
}

/// Read the queue without clearing it; the next queue save replaces it after replay is underway.
#[tauri::command]
pub(super) async fn load_download_queue(
    state: State<'_, AppState>,
) -> Result<Vec<SavedDownload>, String> {
    match storage::read_json::<Vec<SavedDownload>>(&state.download_queue_file) {
        storage::Loaded::Present(tasks) => Ok(tasks),
        storage::Loaded::Missing => Ok(Vec::new()),
        storage::Loaded::Corrupt => Err("Could not read the saved download queue".to_string()),
        storage::Loaded::Newer => Err("The saved download queue uses a newer format".to_string()),
    }
}

#[tauri::command]
pub(super) async fn cancel_download(
    product_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let known = {
        let downloads = state.active_downloads.lock().await;
        match downloads.get(&product_id) {
            Some(ctrl) => {
                ctrl.is_cancelled.store(true, Ordering::Relaxed);
                ctrl.is_paused.store(false, Ordering::Relaxed);
                true
            }
            None => false,
        }
    };
    if !known {
        return Err("no_active_download_found".to_string());
    }
    // A task that has not reached the slot yet must not keep holding a turn in the queue.
    state
        .download_order
        .lock()
        .await
        .retain(|id| id != &product_id);
    Ok(())
}

/// 優先: move a waiting install to the front of the slot queue. It cannot preempt the running
/// install — the permit is exclusive — so it takes effect as soon as that one finishes.
#[tauri::command]
pub(super) async fn promote_download(
    product_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut order = state.download_order.lock().await;
    if let Some(moved) = order
        .iter()
        .position(|id| id == &product_id)
        .and_then(|index| order.remove(index))
    {
        order.push_front(moved);
    }
    Ok(())
}

/// Shared install/update pipeline. `verify` re-checks existing files by size and hash so an
/// update replaces only what actually changed; the relaxed path keeps user mods intact.
#[allow(clippy::too_many_arguments)]
async fn perform_download(
    app: AppHandle,
    product_id: String,
    game_type: String,
    install_path_override: Option<String>,
    create_shortcut: Option<bool>,
    add_to_menu: Option<bool>,
    launch_after: Option<bool>,
    verify: bool,
    state: &AppState,
) -> Result<Option<String>, String> {
    let (install_info, file_list_info, manifest) = {
        let client = state.client.read().await;
        let info = client.get_install_info(&product_id, &game_type).await?;
        let file_list = if verify {
            client.get_file_list_info(&product_id, &game_type).await?
        } else {
            dmm_api::FileListInfo {
                file_list_url: info.file_list_url.clone(),
                sign: info.sign.clone(),
            }
        };
        let manifest = client.get_manifest(&file_list.file_list_url).await?;
        (info, file_list, manifest)
    };

    let games_root = state.paths.games_root();

    // Existing installs are stored as the resolved game folder. A legacy parent path is detected
    // by checking whether it already contains files from the manifest.
    let config_path = {
        let configs = state.game_configs.lock().await;
        configs
            .get(&product_id)
            .and_then(|cfg| cfg.install_path.as_ref().map(PathBuf::from))
    };

    // Remembered install location from a previous download, if the user set one.
    let remembered_root = {
        let settings = state.settings.lock().await;
        settings.default_install_root.trim().to_string()
    };

    let target_dir = match install_path_override
        .as_ref()
        .filter(|s| !s.trim().is_empty())
    {
        Some(custom) => resolve_game_dir(Path::new(custom.trim()), &install_info.install_dir),
        None => match config_path {
            Some(path) if holds_installed_game(&path, &manifest) => path,
            Some(path) => resolve_game_dir(&path, &install_info.install_dir),
            None if !remembered_root.is_empty() => {
                resolve_game_dir(Path::new(&remembered_root), &install_info.install_dir)
            }
            None => games_root.join(&install_info.install_dir),
        },
    };

    // Persist the resolved game folder so later runs, updates and the runner all point at
    // the real install — including a download that used the remembered/default root.
    {
        let mut configs = state.game_configs.lock().await;
        let entry = configs
            .entry(product_id.clone())
            .or_insert_with(|| GameCustomConfig {
                product_id: product_id.clone(),
                ..Default::default()
            });
        entry.install_path = Some(target_dir.to_string_lossy().to_string());
        persist_game_configs_best_effort(state, &configs, "installed game configuration");
    }

    // Remember the folder the user picked, so the next download starts there.
    if install_path_override
        .as_ref()
        .is_some_and(|s| !s.trim().is_empty())
    {
        let remembered = target_dir
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| target_dir.clone());
        let mut settings = state.settings.lock().await;
        let next = remembered.to_string_lossy().to_string();
        if settings.default_install_root != next {
            settings.default_install_root = next;
            persist_settings_best_effort(state, &settings, "default install location");
        }
    }

    let is_paused = Arc::new(AtomicBool::new(false));
    let is_cancelled = Arc::new(AtomicBool::new(false));

    // Free-space preflight: a manifest that cannot fit is refused before the first byte.
    let required: u64 = manifest.file_list.iter().map(|file| file.size).sum();
    if let Some(available) = available_bytes(&target_dir)
        && available < required + 64 * 1024 * 1024
    {
        return Err(api_error::local_error(
            "not_enough_free_space_needed_available",
            &[
                ("need", format_bytes(required)),
                ("free", format_bytes(available)),
            ],
        ));
    }

    // Registered before queueing so 「キャンセル」 works on a task that is still waiting.
    {
        let mut downloads = state.active_downloads.lock().await;
        downloads.insert(
            product_id.clone(),
            ActiveDownload {
                is_paused: is_paused.clone(),
                is_cancelled: is_cancelled.clone(),
            },
        );
    }

    // Wait for a place in line before touching the single slot. The queue only decides who
    // reaches the semaphore first, so the permit still guarantees one install at a time.
    {
        let mut order = state.download_order.lock().await;
        if !order.iter().any(|id| id == &product_id) {
            order.push_back(product_id.clone());
        }
    }

    let _ = app.emit(
        "download-queued",
        serde_json::json!({ "product_id": product_id, "title": install_info.title }),
    );

    loop {
        {
            let mut order = state.download_order.lock().await;
            if order.front().map(String::as_str) == Some(product_id.as_str()) {
                order.pop_front();
                break;
            }
        }
        // Short poll: the queue holds a handful of installs, and this keeps 優先 immediate
        // without a second notification channel to keep in sync.
        tokio::time::sleep(std::time::Duration::from_millis(40)).await;
    }

    let _permit = state
        .download_slot
        .acquire()
        .await
        .expect("the download semaphore is never closed");

    if is_cancelled.load(Ordering::Relaxed) {
        let mut downloads = state.active_downloads.lock().await;
        downloads.remove(&product_id);
        let _ = app.emit(
            "download-progress",
            downloader::cancelled_progress(
                &product_id,
                &install_info.title,
                required,
                manifest.file_list.len(),
            ),
        );
        return Ok(None);
    }

    // Stop the session from suspending or idling out mid-install. The reason is shown by
    // the desktop (and `systemd-inhibit --list`), so it follows the UI language.
    let inhibit_reason = state.portal_labels.lock().await.download_reason.clone();
    let _inhibitor = portal::inhibit_while(&inhibit_reason);

    // Kept for the failure event below: the manifest is handed to the downloader by value.
    let manifest_files = manifest.file_list.len();
    let speed_limit_kbps = state.settings.lock().await.download_speed_limit_kbps;

    let res = Downloader::download_game(
        Some(app.clone()),
        product_id.clone(),
        install_info.title.clone(),
        target_dir,
        manifest,
        file_list_info.sign,
        !verify, // relaxed verification skips unchanged-looking files (mods); update mode verifies
        speed_limit_kbps,
        is_paused,
        is_cancelled,
    )
    .await;

    {
        let mut downloads = state.active_downloads.lock().await;
        downloads.remove(&product_id);
    }

    let outcome = match res {
        Ok(outcome) => outcome,
        Err(error) => {
            // Tell the dock why it failed; the row then offers 再試行 instead of vanishing.
            let _ = app.emit(
                "download-progress",
                downloader::failed_progress(
                    &product_id,
                    &install_info.title,
                    required,
                    manifest_files,
                    error.clone(),
                ),
            );
            return Err(error);
        }
    };

    if let DownloadOutcome::Cancelled = outcome {
        return Ok(None);
    }

    // Remember what we installed so the update checker can compare it with the API.
    {
        let mut configs = state.game_configs.lock().await;
        if let Some(entry) = configs.get_mut(&product_id) {
            entry.installed_version = Some(install_info.latest_version.clone());
        }
        persist_game_configs_best_effort(state, &configs, "installed game version");
    }

    // Shortcut = freedesktop entry, in the application menu and/or on the desktop,
    // launching the same `dmmgameplayer://play/…` URI that browser links and the
    // scheme handler use.
    let shortcut_menu = add_to_menu.unwrap_or(false);
    let shortcut_desktop = create_shortcut.unwrap_or(false);
    if shortcut_menu || shortcut_desktop {
        match desktop_entry::create_game_entry(
            &product_id,
            &install_info.title,
            &game_type,
            shortcut_menu,
            shortcut_desktop,
        ) {
            Ok(paths) => {
                let _ = app.emit(
                    "shortcut-created",
                    paths
                        .iter()
                        .map(|p| p.to_string_lossy().to_string())
                        .collect::<Vec<_>>(),
                );
            }
            Err(e) => {
                // The install itself succeeded; report the shortcut separately.
                let _ = app.emit("shortcut-error", e);
            }
        }
    }

    // Wine/Proton launch, not a Windows CreateProcess: a missing runner is a real
    // failure the user has to hear about, so it is not swallowed.
    if launch_after.unwrap_or(false)
        && let Err(e) = crate::runner_commands::perform_launch(
            product_id.clone(),
            game_type.clone(),
            None,
            &app,
            state,
        )
        .await
    {
        let _ = app.emit("launch-error", e);
    }

    Ok(Some(install_info.latest_version))
}

/// Each argument is one field of the `download_game` IPC payload that `api.ts` sends; folding them
/// into a struct would change that wire format, not the code behind it.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub(super) async fn download_game(
    app: AppHandle,
    product_id: String,
    game_type: String,
    install_path_override: Option<String>,
    create_shortcut: Option<bool>,
    add_to_menu: Option<bool>,
    launch_after: Option<bool>,
    state: State<'_, AppState>,
) -> Result<Option<String>, String> {
    perform_download(
        app,
        product_id,
        game_type,
        install_path_override,
        create_shortcut,
        add_to_menu,
        launch_after,
        false,
        &state,
    )
    .await
}

/// 更新 / ファイルを検査: re-run the install with content verification. Returns the installed
/// version, or `None` when the run was cancelled.
#[tauri::command]
pub(super) async fn update_game(
    app: AppHandle,
    product_id: String,
    game_type: String,
    state: State<'_, AppState>,
) -> Result<Option<String>, String> {
    perform_download(
        app,
        product_id,
        game_type,
        None,
        Some(false),
        Some(false),
        Some(false),
        true,
        &state,
    )
    .await
}

/// Every game whose advertised latest version differs from the locally recorded one.
/// `/v5/mygame/updateinfos` lists *all* owned games, so it can't drive an update
/// badge by itself — that made every installed game look outdated.
#[tauri::command]
pub(super) async fn get_pending_updates(
    state: State<'_, AppState>,
) -> Result<Vec<dmm_api::UpdateInfo>, String> {
    let installed: std::collections::HashMap<String, String> = {
        let configs = state.game_configs.lock().await;
        configs
            .iter()
            .filter_map(|(id, c)| c.installed_version.clone().map(|v| (id.clone(), v)))
            .collect()
    };

    let infos = {
        let client = state.client.read().await;
        client.get_mygame_update_infos().await?
    };

    Ok(infos
        .into_iter()
        .filter(|info| {
            installed
                .get(&info.product_id)
                .is_some_and(|version| version != &info.latest_version)
        })
        .collect())
}

/// 更新を確認: does `/v5/mygame/updateinfos` still advertise this game, and is the
/// advertised version newer than the one recorded at install time?
#[tauri::command]
pub(super) async fn check_game_update(
    product_id: String,
    state: State<'_, AppState>,
) -> Result<GameUpdateStatus, String> {
    let installed_version = {
        let configs = state.game_configs.lock().await;
        configs
            .get(&product_id)
            .and_then(|c| c.installed_version.clone())
    };

    let infos = {
        let client = state.client.read().await;
        client.get_mygame_update_infos().await?
    };

    let entry = infos.iter().find(|i| i.product_id == product_id);
    let latest_version = entry.map(|e| e.latest_version.clone());
    let has_update = match (&latest_version, &installed_version) {
        (Some(latest), Some(installed)) => latest != installed,
        (Some(_), None) => true,
        _ => false,
    };

    Ok(GameUpdateStatus {
        product_id,
        game_type: entry.map(|e| e.game_type.clone()),
        installed_version,
        latest_version,
        has_update,
    })
}

#[tauri::command]
pub(super) async fn check_game_installed(
    product_id: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let installed =
        check_games_installed_for_ids(std::slice::from_ref(&product_id), state.inner()).await?;
    Ok(!installed.is_empty())
}

#[tauri::command]
pub(super) async fn check_games_installed(
    product_ids: Vec<String>,
    state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
    check_games_installed_for_ids(&product_ids, state.inner()).await
}

async fn check_games_installed_for_ids(
    product_ids: &[String],
    state: &AppState,
) -> Result<Vec<String>, String> {
    if product_ids.is_empty() {
        return Ok(Vec::new());
    }

    let custom_paths = {
        let configs = state.game_configs.lock().await;
        product_ids
            .iter()
            .filter_map(|product_id| {
                configs
                    .get(product_id)
                    .and_then(|config| config.install_path.as_ref())
                    .map(|path| (product_id.clone(), PathBuf::from(path)))
            })
            .collect::<HashMap<_, _>>()
    };

    let games_root = state.paths.games_root();
    let games_root_directories = fs::read_dir(&games_root)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            entry
                .path()
                .is_dir()
                .then(|| entry.file_name().to_string_lossy().into_owned())
        })
        .collect::<Vec<_>>();

    Ok(product_ids
        .iter()
        .filter(|product_id| {
            is_game_installed_on_disk(
                product_id,
                custom_paths.get(*product_id).map(PathBuf::as_path),
                &games_root,
                &games_root_directories,
            )
        })
        .cloned()
        .collect())
}

fn is_game_installed_on_disk(
    product_id: &str,
    custom_install_path: Option<&Path>,
    games_root: &Path,
    games_root_directories: &[String],
) -> bool {
    let custom_path_has_contents = custom_install_path
        .and_then(|path| fs::read_dir(path).ok())
        .is_some_and(|mut entries| entries.next().is_some());

    custom_path_has_contents
        || games_root.join(product_id).exists()
        || games_root_directories
            .iter()
            .any(|directory| directory.contains(product_id))
}

#[cfg(test)]
mod installed_check_tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn checks_custom_direct_and_matching_install_paths() {
        let root = std::env::temp_dir().join(format!(
            "dmmgp-native-installed-check-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let games_root = root.join("games");
        let custom_empty = root.join("custom-empty");
        let custom_with_contents = root.join("custom-with-contents");
        fs::create_dir_all(games_root.join("123")).unwrap();
        fs::create_dir_all(games_root.join("vendor-456-extra")).unwrap();
        fs::create_dir_all(&custom_empty).unwrap();
        fs::create_dir_all(&custom_with_contents).unwrap();
        fs::write(custom_with_contents.join("game.exe"), b"").unwrap();

        let directories = vec!["123".to_string(), "vendor-456-extra".to_string()];
        let results = [
            is_game_installed_on_disk("123", None, &games_root, &directories),
            is_game_installed_on_disk("456", None, &games_root, &directories),
            is_game_installed_on_disk(
                "custom",
                Some(&custom_with_contents),
                &games_root,
                &directories,
            ),
            is_game_installed_on_disk("empty", Some(&custom_empty), &games_root, &directories),
            is_game_installed_on_disk("missing", None, &games_root, &directories),
        ];
        fs::remove_dir_all(root).unwrap();

        assert_eq!(results, [true, true, true, false, false]);
    }
}

#[tauri::command]
pub(super) async fn get_default_install_path(
    product_id: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let configs = state.game_configs.lock().await;
    if let Some(cfg) = configs.get(&product_id)
        && let Some(ref p) = cfg.install_path
    {
        return Ok(p.clone());
    }

    // The dialog chooses a parent directory; `download_game` appends the game's folder to it.
    let remembered = {
        let settings = state.settings.lock().await;
        settings.default_install_root.trim().to_string()
    };
    if !remembered.is_empty() {
        return Ok(remembered);
    }

    Ok(state.paths.games_root().to_string_lossy().to_string())
}

/// One unfinished install as stored between launches. Only the fields `download_game` needs are
/// kept, so a restored task starts exactly like the one that was queued.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct SavedDownload {
    product_id: String,
    title: String,
    game_type: String,
    install_path_override: Option<String>,
    #[serde(default)]
    create_shortcut: bool,
    #[serde(default)]
    add_to_menu: bool,
    #[serde(default)]
    launch_after: bool,
}

#[cfg(test)]
mod uninstall_path_tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn test_paths(root: &Path) -> paths::AppPaths {
        paths::AppPaths {
            config: root.join("xdg/config/dmmgp-native"),
            state: root.join("xdg/state/dmmgp-native"),
            cache: root.join("xdg/cache/dmmgp-native"),
            data: root.join("xdg/data/dmmgp-native"),
        }
    }

    fn unique_test_root() -> PathBuf {
        std::env::temp_dir().join(format!(
            "dmmgp-native-uninstall-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }

    #[test]
    fn allows_an_external_game_directory() {
        let root = unique_test_root();
        let game_dir = root.join("external/game");
        fs::create_dir_all(&game_dir).unwrap();
        let paths = test_paths(&root);

        assert_eq!(
            resolve_uninstall_target(&game_dir, &paths).unwrap(),
            Some(fs::canonicalize(&game_dir).unwrap())
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rejects_roots_and_xdg_data_directories() {
        let root = unique_test_root();
        let paths = test_paths(&root);
        fs::create_dir_all(&paths.data).unwrap();

        assert!(resolve_uninstall_target(Path::new("/"), &paths).is_err());
        assert!(resolve_uninstall_target(&paths.data, &paths).is_err());
        if let Some(home) = dirs::home_dir().filter(|home| home.is_dir()) {
            assert!(resolve_uninstall_target(&home, &paths).is_err());
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn identifies_mount_roots() {
        assert!(is_mount_point(Path::new("/")).unwrap());
    }

    #[test]
    fn rejects_file_and_symlink_targets() {
        let root = unique_test_root();
        let game_dir = root.join("game");
        let file = root.join("not-a-directory");
        let link = root.join("game-link");
        fs::create_dir_all(&game_dir).unwrap();
        fs::write(&file, b"").unwrap();
        std::os::unix::fs::symlink(&game_dir, &link).unwrap();
        let paths = test_paths(&root);

        assert!(resolve_uninstall_target(&file, &paths).is_err());
        assert!(resolve_uninstall_target(&link, &paths).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
