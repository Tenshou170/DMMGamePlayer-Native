//! Game shortcuts as freedesktop entries.
//!
//! The Windows client drops a `.lnk` on the desktop that points at
//! `DMMGamePlayer.exe --game-id …`. There is no Linux equivalent of that object, so
//! the native translation is split into the two things a Linux desktop actually has:
//!
//! * an entry in `$XDG_DATA_HOME/applications` — this *is* the application-menu
//!   entry every launcher reads, and
//! * a copy in the XDG desktop directory when the desktop shows one
//!   (`~/デスクトップ`, `~/Desktop`, … — `dirs::desktop_dir` reads `user-dirs.dirs`).
//!
//! Both launch this binary in its headless bootstrap mode, so a shortcut does not
//! need to open the full webview before the game can start.

#[cfg(target_os = "linux")]
use md5::{Digest, Md5};
#[cfg(target_os = "linux")]
use pelite::{pe32::Pe as _, pe64::Pe as _};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
#[cfg(target_os = "linux")]
use std::{collections::HashMap, io::Cursor};

use crate::api_error::local_error;

const ICON_NAME: &str = "dmmgp-native";
/// Embedded so a shortcut never points at an icon that is not on disk.
const ICON_PNG: &[u8] = include_bytes!("../icons/128x128.png");

/// Where a game's shortcuts currently exist.
#[derive(Debug, Clone, Serialize)]
pub struct ShortcutState {
    pub in_menu: bool,
    pub on_desktop: bool,
    /// `$XDG_DATA_HOME/applications/dmm-<id>.desktop`, if it is there.
    pub menu_path: Option<String>,
    /// The desktop copy, if it is there.
    pub desktop_path: Option<String>,
    /// `None` when the session has no desktop folder at all.
    pub desktop_dir: Option<String>,
}

fn data_home() -> PathBuf {
    dirs::data_dir().unwrap_or_else(|| PathBuf::from("."))
}

fn menu_path(product_id: &str) -> PathBuf {
    entry_path(&data_home().join("applications"), product_id)
}

fn desktop_path(product_id: &str) -> Option<PathBuf> {
    dirs::desktop_dir().map(|dir| entry_path(&dir, product_id))
}

fn entry_path(dir: &Path, product_id: &str) -> PathBuf {
    dir.join(format!("dmm-{}.desktop", product_id))
}

/// Install the launcher icon into the hicolor theme and return the `Icon=` value.
///
/// An absolute path is used rather than the bare theme name: it works without an
/// icon-cache refresh, and the file is only written when missing.
fn ensure_icon() -> String {
    let path = data_home()
        .join("icons/hicolor/128x128/apps")
        .join(format!("{ICON_NAME}.png"));
    if path.exists() {
        return path.to_string_lossy().to_string();
    }
    match path.parent() {
        Some(parent)
            if fs::create_dir_all(parent).is_ok() && fs::write(&path, ICON_PNG).is_ok() =>
        {
            path.to_string_lossy().to_string()
        }
        // No writable data dir: fall back to the theme name and let the desktop
        // resolve it if it exists.
        _ => ICON_NAME.to_string(),
    }
}

#[cfg(target_os = "linux")]
fn game_icon_name(product_id: &str) -> String {
    let digest = format!("{:x}", Md5::digest(product_id.as_bytes()));
    format!("dmm-game-{digest}")
}

#[cfg(target_os = "linux")]
pub(crate) fn game_icon_path(product_id: &str) -> PathBuf {
    data_home()
        .join("icons/hicolor/256x256/apps")
        .join(format!("{}.png", game_icon_name(product_id)))
}

#[cfg(target_os = "linux")]
fn cached_executable_path(product_id: &str) -> Option<PathBuf> {
    let paths = crate::paths::AppPaths::from_xdg();
    let path = paths.config_file("game_configs.json");
    let configs = match crate::storage::read_json::<HashMap<String, crate::GameCustomConfig>>(&path)
    {
        crate::storage::Loaded::Present(configs) => configs,
        crate::storage::Loaded::Missing => HashMap::new(),
        crate::storage::Loaded::Corrupt | crate::storage::Loaded::Newer => {
            log::warn!("Could not read game configuration to resolve shortcut icon");
            HashMap::new()
        }
    };
    let config = configs.get(product_id);
    if let Some(executable) = config
        .and_then(|config| config.launch_executable_path.as_deref())
        .map(PathBuf::from)
        .filter(|executable| executable.is_file())
    {
        return Some(executable);
    }

    let game_dir = config
        .and_then(|config| config.install_path.as_deref())
        .map(PathBuf::from)
        .filter(|path| path.is_dir())
        .unwrap_or_else(|| paths.games_root().join(product_id));
    if !game_dir.is_dir() {
        return None;
    }
    match discover_game_executable(&game_dir, product_id) {
        Ok(Some(executable)) => Some(executable),
        Ok(None) => {
            log::warn!(
                "Could not determine the main executable for {product_id}; shortcut will use the launcher icon"
            );
            None
        }
        Err(error) => {
            log::warn!("Could not scan the install folder for {product_id}: {error}");
            None
        }
    }
}

#[cfg(target_os = "linux")]
fn discover_game_executable(game_dir: &Path, product_id: &str) -> Result<Option<PathBuf>, String> {
    fn collect_executables(
        directory: &Path,
        depth: usize,
        candidates: &mut Vec<PathBuf>,
    ) -> std::io::Result<()> {
        if candidates.len() >= 512 {
            return Ok(());
        }
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            let file_type = entry.file_type()?;
            let path = entry.path();
            if file_type.is_file()
                && path
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("exe"))
            {
                candidates.push(path);
                if candidates.len() >= 512 {
                    break;
                }
            } else if file_type.is_dir() && depth < 3 {
                collect_executables(&path, depth + 1, candidates)?;
                if candidates.len() >= 512 {
                    break;
                }
            }
        }
        Ok(())
    }

    let mut candidates = Vec::new();
    collect_executables(game_dir, 0, &mut candidates).map_err(|error| error.to_string())?;
    let folder_name = game_dir.file_name().and_then(|name| name.to_str());
    let named_matches = candidates
        .iter()
        .filter(|candidate| {
            candidate
                .file_stem()
                .and_then(|stem| stem.to_str())
                .is_some_and(|stem| {
                    stem.eq_ignore_ascii_case(product_id)
                        || folder_name.is_some_and(|folder| stem.eq_ignore_ascii_case(folder))
                })
        })
        .collect::<Vec<_>>();
    if named_matches.len() == 1 {
        return Ok(Some(named_matches[0].clone()));
    }

    let non_helpers = candidates
        .iter()
        .filter(|candidate| !is_helper_executable(candidate))
        .collect::<Vec<_>>();
    if non_helpers.len() == 1 {
        return Ok(Some(non_helpers[0].clone()));
    }
    if candidates.len() == 1 {
        return Ok(Some(candidates.remove(0)));
    }
    Ok(None)
}

#[cfg(target_os = "linux")]
fn is_helper_executable(path: &Path) -> bool {
    let stem = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    [
        "unitycrashhandler",
        "unrealcrashreporter",
        "crashreportclient",
        "ueprereqsetup",
        "vcredist",
        "vc_redist",
        "directxsetup",
        "dxsetup",
        "unins",
    ]
    .iter()
    .any(|helper| stem.starts_with(helper))
}

#[cfg(target_os = "linux")]
fn game_icon_for_product(product_id: &str) -> Option<String> {
    let icon_path = game_icon_path(product_id);
    if icon_path.is_file() {
        return Some(icon_path.to_string_lossy().into_owned());
    }

    let executable = cached_executable_path(product_id)?;
    match refresh_game_icon(product_id, &executable) {
        Ok(path) => Some(path.to_string_lossy().into_owned()),
        Err(error) => {
            log::warn!("Could not extract game icon for {product_id}: {error}");
            None
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn game_icon_for_product(_product_id: &str) -> Option<String> {
    None
}

#[cfg(target_os = "linux")]
pub fn refresh_game_icon(product_id: &str, executable: &Path) -> Result<PathBuf, String> {
    let icon = extract_executable_icon(executable)?;
    let path = game_icon_path(product_id);
    let parent = path
        .parent()
        .ok_or_else(|| "Could not resolve the game icon directory".to_string())?;
    fs::create_dir_all(parent).map_err(|error| error.to_string())?;

    let icon_changed = match fs::read(&path) {
        Ok(current) => current != icon,
        Err(_) => true,
    };
    if icon_changed {
        let file_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| "Could not resolve the game icon filename".to_string())?;
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |time| time.as_nanos());
        let temporary_path =
            parent.join(format!(".{file_name}.{}-{nonce}.tmp", std::process::id()));
        if let Err(error) = fs::write(&temporary_path, icon) {
            let _ = fs::remove_file(&temporary_path);
            return Err(error.to_string());
        }
        fs::rename(&temporary_path, &path).map_err(|error| {
            let _ = fs::remove_file(&temporary_path);
            error.to_string()
        })?;
    }

    let icon_value = path.to_string_lossy();
    let mut entry_changed = false;
    for entry in [
        menu_path(product_id),
        desktop_path(product_id).unwrap_or_default(),
    ] {
        match update_shortcut_icon_entry(&entry, &icon_value) {
            Ok(changed) => entry_changed |= changed,
            Err(error) => log::warn!(
                "Could not update shortcut icon in {}: {error}",
                entry.display()
            ),
        }
    }
    if icon_changed || entry_changed {
        refresh_desktop_menu_cache();
    }
    Ok(path)
}

#[cfg(target_os = "linux")]
fn update_shortcut_icon_entry(path: &Path, icon: &str) -> Result<bool, String> {
    if path.is_file() {
        replace_entry_icon(path, icon)
    } else {
        Ok(false)
    }
}

#[cfg(target_os = "linux")]
fn replace_entry_icon(path: &Path, icon: &str) -> Result<bool, String> {
    let content = fs::read_to_string(path).map_err(|error| error.to_string())?;
    let updated = replace_icon_value(&content, icon);
    if updated == content {
        return Ok(false);
    }
    fs::write(path, updated).map_err(|error| error.to_string())?;
    Ok(true)
}

#[cfg(target_os = "linux")]
fn replace_icon_value(content: &str, icon: &str) -> String {
    let icon_line = format!("Icon={}\n", escape_value(icon));
    let mut found = false;
    let mut updated = String::with_capacity(content.len() + icon_line.len());
    for line in content.split_inclusive('\n') {
        if line.starts_with("Icon=") {
            updated.push_str(&icon_line);
            found = true;
        } else {
            updated.push_str(line);
        }
    }
    if !found {
        if !updated.is_empty() && !updated.ends_with('\n') {
            updated.push('\n');
        }
        updated.push_str(&icon_line);
    }
    updated
}

#[cfg(target_os = "linux")]
fn desktop_menu_cache_command() -> Command {
    let mut command = Command::new("xdg-desktop-menu");
    command.args(["forceupdate", "--mode", "user"]);
    command
}

#[cfg(target_os = "linux")]
fn refresh_desktop_menu_cache() {
    match desktop_menu_cache_command().output() {
        Ok(output) if output.status.success() => {}
        Ok(output) => log::warn!(
            "Could not refresh the desktop menu cache: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ),
        Err(error) => log::warn!("Could not run xdg-desktop-menu: {error}"),
    }
}

#[cfg(target_os = "linux")]
fn extract_executable_icon(executable: &Path) -> Result<Vec<u8>, String> {
    let bytes = pelite::FileMap::open(executable).map_err(|error| error.to_string())?;
    if let Ok(pe) = pelite::pe64::PeFile::from_bytes(&bytes) {
        return executable_icon_png(pe.resources().map_err(|error| error.to_string())?);
    }
    let pe = pelite::pe32::PeFile::from_bytes(&bytes)
        .map_err(|error| format!("Not a supported Windows executable: {error}"))?;
    executable_icon_png(pe.resources().map_err(|error| error.to_string())?)
}

#[cfg(target_os = "linux")]
fn executable_icon_png(resources: pelite::resources::Resources<'_>) -> Result<Vec<u8>, String> {
    let mut selected = None;
    for result in resources.icons() {
        let (_, group) = result.map_err(|error| error.to_string())?;
        if let Some(entry) = group.entries().iter().max_by_key(|entry| {
            let width = if entry.bWidth == 0 {
                256
            } else {
                u32::from(entry.bWidth)
            };
            let height = if entry.bHeight == 0 {
                256
            } else {
                u32::from(entry.bHeight)
            };
            width * height
        }) {
            selected = Some((group, *entry));
            break;
        }
    }
    let (group, entry) =
        selected.ok_or_else(|| "The executable does not contain an icon resource".to_string())?;
    let image = group.image(entry.nId).map_err(|error| error.to_string())?;
    let image_size = u32::try_from(image.len())
        .map_err(|_| "The executable icon resource is too large".to_string())?;
    let mut ico = Vec::with_capacity(22 + image.len());
    ico.extend_from_slice(&0u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&[entry.bWidth, entry.bHeight, entry.bColorCount, 0]);
    ico.extend_from_slice(&entry.wPlanes.to_le_bytes());
    ico.extend_from_slice(&entry.wBitCount.to_le_bytes());
    ico.extend_from_slice(&image_size.to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes());
    ico.extend_from_slice(image);

    let image = image::load_from_memory_with_format(&ico, image::ImageFormat::Ico)
        .map_err(|error| error.to_string())?
        .thumbnail(256, 256);
    let mut png = Cursor::new(Vec::new());
    image
        .write_to(&mut png, image::ImageFormat::Png)
        .map_err(|error| error.to_string())?;
    Ok(png.into_inner())
}

/// Escape a `Key=Value` value (backslash escapes, per the Desktop Entry spec).
fn escape_value(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\t', "\\t")
        .replace('\r', "")
}

/// Quote one `Exec` argument; inside double quotes only ``"``, ``\``, `` ` `` and
/// `$` are escapable, which keeps titles and paths with spaces intact.
pub(crate) fn quote_arg(value: &str) -> String {
    let escaped = value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('`', "\\`")
        .replace('$', "\\$");
    format!("\"{escaped}\"")
}

fn entry_content(
    product_id: &str,
    title: &str,
    game_type: &str,
    icon: &str,
) -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| {
        local_error(
            "could_not_resolve_the_executable_path",
            &[("detail", e.to_string())],
        )
    })?;

    // GCL/ACL identifies the DMM platform used by the launch authorization endpoint.
    let platform = if game_type.eq_ignore_ascii_case("ACL") {
        "ACL"
    } else {
        "GCL"
    };
    #[cfg(target_os = "linux")]
    let startup_wm_class = crate::window_identity::game_window_class(product_id);
    #[cfg(not(target_os = "linux"))]
    let startup_wm_class = ICON_NAME.to_string();

    Ok(format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Version=1.5\n\
         Name={name}\n\
         Comment={comment}\n\
         Exec={exec} launch {product_id_arg} --notify\n\
         Icon={icon}\n\
         Terminal=false\n\
         Categories=Game;\n\
         StartupNotify=true\n\
         StartupWMClass={startup_wm_class}\n\
         X-DMM-Product-Id={product_id}\n\
         X-DMM-Game-Type={platform}\n",
        name = escape_value(title),
        comment = escape_value(&format!("{} — DMM GAME PLAYER", title)),
        exec = quote_arg(&exe.to_string_lossy()),
        product_id_arg = quote_arg(product_id),
        icon = escape_value(icon),
        startup_wm_class = escape_value(&startup_wm_class),
        product_id = escape_value(product_id),
        platform = platform,
    ))
}

fn write_entry(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            local_error(
                "could_not_create",
                &[
                    ("path", parent.display().to_string()),
                    ("detail", e.to_string()),
                ],
            )
        })?;
    }
    fs::write(path, content).map_err(|e| {
        local_error(
            "could_not_write_to",
            &[
                ("path", path.display().to_string()),
                ("detail", e.to_string()),
            ],
        )
    })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Desktop environments expect entries to be executable when they are also
        // dropped on the desktop; harmless for the menu copy.
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o755));
    }
    Ok(())
}

/// Create (or overwrite) the shortcut in the requested places. Returns every file written.
pub fn create_game_entry(
    product_id: &str,
    title: &str,
    game_type: &str,
    to_menu: bool,
    to_desktop: bool,
) -> Result<Vec<PathBuf>, String> {
    let icon = game_icon_for_product(product_id).unwrap_or_else(ensure_icon);
    let content = entry_content(product_id, title, game_type, &icon)?;
    let mut written = Vec::new();

    let result = (|| {
        if to_menu {
            let path = menu_path(product_id);
            write_entry(&path, &content)?;
            written.push(path);
        }

        if to_desktop {
            // Here a missing desktop folder *is* an error: the user explicitly asked for
            // a desktop shortcut and there is nowhere to put it.
            let path = desktop_path(product_id).ok_or("no_desktop_folder_was_found".to_string())?;
            write_entry(&path, &content)?;
            // GNOME/Nautilus refuses to start untrusted desktop files.
            let _ = Command::new("gio")
                .args(["set", "-t", "string"])
                .arg(&path)
                .args(["metadata::trusted", "true"])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            written.push(path);
        }
        Ok::<(), String>(())
    })();

    #[cfg(target_os = "linux")]
    if !written.is_empty() {
        refresh_desktop_menu_cache();
    }
    result?;
    Ok(written)
}

/// What already exists for one game, so the settings flyout can show it.
pub fn shortcut_state(product_id: &str) -> ShortcutState {
    let menu = menu_path(product_id);
    let desktop = desktop_path(product_id);
    ShortcutState {
        in_menu: menu.exists(),
        on_desktop: desktop.as_ref().is_some_and(|p| p.exists()),
        menu_path: menu.exists().then(|| menu.to_string_lossy().to_string()),
        desktop_path: desktop
            .as_ref()
            .filter(|p| p.exists())
            .map(|p| p.to_string_lossy().to_string()),
        desktop_dir: dirs::desktop_dir().map(|p| p.to_string_lossy().to_string()),
    }
}

/// Remove the shortcut from the menu and from the desktop, if present.
pub fn remove_game_entry(product_id: &str) {
    let _ = fs::remove_file(menu_path(product_id));
    if let Some(path) = desktop_path(product_id) {
        let _ = fs::remove_file(path);
    }
    #[cfg(target_os = "linux")]
    let _ = fs::remove_file(game_icon_path(product_id));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    fn unique_test_path(name: &str) -> PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("dmmgp-{name}-{}-{nonce}", std::process::id()))
    }

    #[test]
    fn escapes_newlines_and_backslashes() {
        assert_eq!(escape_value("a\\b\nc"), "a\\\\b\\nc");
    }

    #[test]
    fn quotes_exec_arguments() {
        assert_eq!(quote_arg("/opt/My App/dmm"), "\"/opt/My App/dmm\"");
        assert_eq!(quote_arg("a$b`c\"d"), "\"a\\$b\\`c\\\"d\"");
    }

    #[test]
    fn entry_name_is_stable() {
        assert_eq!(
            entry_path(Path::new("/tmp"), "gakumas").to_string_lossy(),
            "/tmp/dmm-gakumas.desktop"
        );
    }

    #[test]
    fn content_launches_through_the_headless_bootstrapper() {
        let content = entry_content("gakumas", "学園アイドルマスター", "GCL", "/tmp/gakumas.png")
            .expect("content");
        assert!(content.contains("launch \"gakumas\" --notify"));
        assert!(!content.contains("--type"));
        assert!(content.contains("Name=学園アイドルマスター"));
        assert!(content.contains("Categories=Game;"));
        assert!(content.contains("Icon=/tmp/gakumas.png"));
        #[cfg(target_os = "linux")]
        assert!(content.contains(&format!(
            "StartupWMClass={}",
            crate::window_identity::game_window_class("gakumas")
        )));
    }

    #[test]
    fn adult_titles_use_the_acl_platform() {
        let content = entry_content(
            "girlscreation_r",
            "GIRLS CREATION",
            "ACL",
            "/tmp/girlscreation.png",
        )
        .expect("content");
        assert!(content.contains("launch \"girlscreation_r\" --notify"));
        assert!(content.contains("X-DMM-Game-Type=ACL"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn replacing_an_icon_preserves_the_rest_of_the_desktop_entry() {
        let content = "[Desktop Entry]\nName=Game\nIcon=old.png\nExec=dmmgp-native\n";
        assert_eq!(
            replace_icon_value(content, "/tmp/new icon.png"),
            "[Desktop Entry]\nName=Game\nIcon=/tmp/new icon.png\nExec=dmmgp-native\n"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn refreshing_shortcut_icon_writes_absolute_path_and_preserves_entry() {
        let directory = std::env::temp_dir().join(format!(
            "dmmgp-shortcut-icon-refresh-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&directory).unwrap();
        let entry = directory.join("game.desktop");
        let icon = directory.join("icons/game.png");
        fs::create_dir_all(icon.parent().unwrap()).unwrap();
        fs::write(&icon, b"icon fixture").unwrap();
        fs::write(
            &entry,
            "[Desktop Entry]\nName=Game\nIcon=dmm-game-old\nExec=dmmgp-native\n",
        )
        .unwrap();
        assert!(icon.is_absolute());
        let icon_value = icon.to_string_lossy();

        assert!(update_shortcut_icon_entry(&entry, &icon_value).unwrap());
        assert_eq!(
            fs::read_to_string(&entry).unwrap(),
            format!("[Desktop Entry]\nName=Game\nIcon={icon_value}\nExec=dmmgp-native\n")
        );
        assert!(!update_shortcut_icon_entry(&entry, &icon_value).unwrap());
        fs::remove_dir_all(directory).unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn menu_refresh_uses_the_xdg_helper_without_desktop_detection() {
        let command = desktop_menu_cache_command();
        assert_eq!(command.get_program(), "xdg-desktop-menu");
        assert_eq!(
            command
                .get_args()
                .map(|arg| arg.to_string_lossy().into_owned())
                .collect::<Vec<_>>(),
            vec![
                "forceupdate".to_string(),
                "--mode".to_string(),
                "user".to_string()
            ]
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn icon_cache_name_does_not_use_the_product_id_as_a_path() {
        let path = game_icon_path("../../outside");
        let expected_parent = data_home().join("icons/hicolor/256x256/apps");
        assert_eq!(path.parent(), Some(expected_parent.as_path()));
        assert!(
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("dmm-game-")
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn game_icon_filename_is_stable() {
        assert_eq!(
            game_icon_name("priconner"),
            "dmm-game-1debd4c4625a903bf22ddabb98b93e7e"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn icon_source_discovery_uses_the_only_installed_executable() {
        let directory = unique_test_path("icon-source-unique");
        fs::create_dir_all(&directory).unwrap();
        let executable = directory.join("Dolphin.exe");
        fs::write(&executable, b"PE fixture").unwrap();
        fs::write(directory.join("helper.dll"), b"not an executable").unwrap();

        assert_eq!(
            discover_game_executable(&directory, "Dolphin").unwrap(),
            Some(executable)
        );
        fs::remove_dir_all(directory).unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn icon_source_discovery_prefers_executable_named_for_the_game() {
        let directory = unique_test_path("icon-source-named");
        fs::create_dir_all(&directory).unwrap();
        let main_executable = directory.join("muv_luv_girlsgardenx_cl.exe");
        fs::write(&main_executable, b"PE fixture").unwrap();
        fs::write(directory.join("UnityCrashHandler64.exe"), b"PE fixture").unwrap();

        assert_eq!(
            discover_game_executable(&directory, "muv_luv_girlsgardenx_cl").unwrap(),
            Some(main_executable)
        );
        fs::remove_dir_all(directory).unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn icon_source_discovery_ignores_known_crash_helpers() {
        let directory = unique_test_path("icon-source-helper");
        fs::create_dir_all(&directory).unwrap();
        let main_executable = directory.join("GameClient.exe");
        fs::write(&main_executable, b"PE fixture").unwrap();
        fs::write(directory.join("UnityCrashHandler64.exe"), b"PE fixture").unwrap();

        assert_eq!(
            discover_game_executable(&directory, "product_id").unwrap(),
            Some(main_executable)
        );
        fs::remove_dir_all(directory).unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn icon_source_discovery_does_not_guess_between_unrelated_executables() {
        let directory = unique_test_path("icon-source-ambiguous");
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("game.exe"), b"PE fixture").unwrap();
        fs::write(directory.join("launcher.exe"), b"PE fixture").unwrap();

        assert_eq!(
            discover_game_executable(&directory, "product_id").unwrap(),
            None
        );
        fs::remove_dir_all(directory).unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn non_pe_files_are_rejected_as_icon_sources() {
        let path = unique_test_path("invalid-icon").with_extension("exe");
        fs::write(&path, b"not a Windows executable").unwrap();
        let result = extract_executable_icon(&path);
        let _ = fs::remove_file(path);
        assert!(result.is_err());
    }
}
