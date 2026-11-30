//! Login autostart through the XDG autostart directory.
//!
//! The entry is an ordinary `.desktop` file next to the session's other autostart entries, so it
//! works on every desktop that implements the spec, can be inspected or removed by the user, and
//! needs no privileged helper. The entry passes `--hidden`, which makes the launcher come up in
//! the tray only (see `run()` in `lib.rs`).

use std::path::PathBuf;

use crate::api_error::local_error;
use crate::desktop_entry::quote_arg;

const ENTRY_NAME: &str = "io.github.tenshou170.dmmgp-native.desktop";

/// The argument the autostart entry adds; also accepted when the launcher is started by hand.
pub const HIDDEN_ARG: &str = "--hidden";

fn entry_path() -> Result<PathBuf, String> {
    let dir = dirs::config_dir()
        .ok_or_else(|| local_error("could_not_find_the_settings_directory", &[]))?;
    Ok(dir.join("autostart").join(ENTRY_NAME))
}

/// Whether the autostart entry is currently installed (it can be removed outside the app).
pub fn is_enabled() -> bool {
    entry_path().map(|path| path.exists()).unwrap_or(false)
}

/// Install or remove the autostart entry. Idempotent: enabling rewrites the entry, so a moved
/// binary is picked up the next time settings are saved.
pub fn set_enabled(enabled: bool) -> Result<(), String> {
    let path = entry_path()?;

    if !enabled {
        if path.exists() {
            std::fs::remove_file(&path).map_err(|e| {
                local_error(
                    "could_not_delete",
                    &[
                        ("path", path.display().to_string()),
                        ("detail", e.to_string()),
                    ],
                )
            })?;
        }
        return Ok(());
    }

    // Inside an AppImage the running binary is a temporary mount, so the entry has to point at
    // the .AppImage file itself (which AppRun launches again).
    let exe = match std::env::var("APPIMAGE") {
        Ok(appimage) if !appimage.is_empty() => appimage,
        _ => std::env::current_exe()
            .map_err(|e| {
                local_error(
                    "could_not_resolve_the_executable_path",
                    &[("detail", e.to_string())],
                )
            })?
            .to_string_lossy()
            .to_string(),
    };

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| {
            local_error(
                "could_not_create",
                &[
                    ("path", parent.display().to_string()),
                    ("detail", e.to_string()),
                ],
            )
        })?;
    }

    let content = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Version=1.5\n\
         Name=DMM Game Player (Native)\n\
         Comment=Independent Linux-native reimplementation of DMM Game Player\n\
         Exec={exec} {HIDDEN_ARG}\n\
         TryExec={try_exec}\n\
         Icon=dmmgp-native\n\
         Terminal=false\n\
         StartupNotify=false\n\
         X-AppStream-Id=io.github.tenshou170.dmmgp-native\n\
         X-GNOME-Autostart-enabled=true\n",
        exec = quote_arg(&exe),
        try_exec = quote_arg(&exe),
    );

    std::fs::write(&path, content).map_err(|e| {
        local_error(
            "could_not_write_to",
            &[
                ("path", path.display().to_string()),
                ("detail", e.to_string()),
            ],
        )
    })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_lives_in_the_xdg_autostart_directory() {
        let path = entry_path().expect("a config dir in the test environment");
        assert!(path.ends_with("autostart/io.github.tenshou170.dmmgp-native.desktop"));
    }

    #[test]
    fn hidden_argument_is_a_single_token() {
        assert_eq!(HIDDEN_ARG, "--hidden");
    }
}
