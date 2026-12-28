//! XDG base directories for the launcher.
//!
//! One resolver, so no module has to repeat the `dmmgp-native` literal or guess whether a file is
//! settings, machine state or disposable cache. Pure XDG: no environment override beyond what
//! `dirs` already honours (`XDG_CONFIG_HOME`, `XDG_STATE_HOME`, `XDG_CACHE_HOME`, `XDG_DATA_HOME`).
//!
//! - `config` — user-edited settings and credentials (backed up, synced between machines).
//! - `state` — machine-managed data that survives restarts but is not settings (download queue,
//!   logs).
//! - `cache` — regenerable data that may be deleted at any time (last-good shelf snapshots).
//! - `data` — durable payload (installed games, Wine prefixes).

use std::path::PathBuf;

pub const APP_DIR: &str = "dmmgp-native";

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub config: PathBuf,
    pub state: PathBuf,
    pub cache: PathBuf,
    pub data: PathBuf,
}

impl AppPaths {
    /// Resolve every directory from the XDG environment, falling back to the defaults relative
    /// to `$HOME` when a base directory is unset (some minimal sessions have no state dir).
    pub fn from_xdg() -> Self {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        Self {
            config: dirs::config_dir()
                .unwrap_or_else(|| home.join(".config"))
                .join(APP_DIR),
            state: dirs::state_dir()
                .unwrap_or_else(|| home.join(".local/state"))
                .join(APP_DIR),
            cache: dirs::cache_dir()
                .unwrap_or_else(|| home.join(".cache"))
                .join(APP_DIR),
            data: dirs::data_dir()
                .unwrap_or_else(|| home.join(".local/share"))
                .join(APP_DIR),
        }
    }

    /// Create every root once at startup. Failures are non-fatal: a missing directory only
    /// means the file written there is lost, and the atomic writer creates its own parent.
    pub fn ensure_dirs(&self) -> std::io::Result<()> {
        for dir in [&self.config, &self.state, &self.cache, &self.data] {
            std::fs::create_dir_all(dir)?;
        }
        Ok(())
    }

    pub fn config_file(&self, name: &str) -> PathBuf {
        self.config.join(name)
    }

    pub fn state_file(&self, name: &str) -> PathBuf {
        self.state.join(name)
    }

    pub fn cache_file(&self, name: &str) -> PathBuf {
        self.cache.join(name)
    }

    pub fn games_root(&self) -> PathBuf {
        self.data.join("games")
    }

    pub fn prefixes_root(&self) -> PathBuf {
        self.data.join("prefixes")
    }

    pub fn runners_root(&self) -> PathBuf {
        self.data.join("runners")
    }

    pub fn logs_dir(&self) -> PathBuf {
        self.state.join("logs")
    }

    pub fn webview_data_dir(&self) -> PathBuf {
        self.data.join("webview")
    }
}

impl Default for AppPaths {
    fn default() -> Self {
        Self::from_xdg()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_helpers_stay_inside_their_root() {
        let paths = AppPaths {
            config: PathBuf::from("/cfg"),
            state: PathBuf::from("/state"),
            cache: PathBuf::from("/cache"),
            data: PathBuf::from("/data"),
        };
        assert_eq!(
            paths.config_file("settings.json"),
            PathBuf::from("/cfg/settings.json")
        );
        assert_eq!(
            paths.state_file("download-queue.json"),
            PathBuf::from("/state/download-queue.json")
        );
        assert_eq!(
            paths.cache_file("ui-cache.json"),
            PathBuf::from("/cache/ui-cache.json")
        );
        assert_eq!(paths.games_root(), PathBuf::from("/data/games"));
        assert_eq!(paths.prefixes_root(), PathBuf::from("/data/prefixes"));
        assert_eq!(paths.runners_root(), PathBuf::from("/data/runners"));
    }
}
