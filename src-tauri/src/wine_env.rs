//! Launch environment for Proton runners: the `WINEFSYNC`/`WINENTSYNC` switches,
//! DXVK/VKD3D shader-cache locations, and Proton's `share/default_pfx` layout.

use std::fs;
use std::path::{Path, PathBuf};

const NTSYNC_DEVICE: &str = "/dev/ntsync";

/// DXVK and VKD3D read these to place compiled shaders; Mesa and the GL driver have their own.
const SHADER_CACHE_DIRS: [(&str, &str); 4] = [
    ("DXVK_SHADER_CACHE_PATH", "dxvk"),
    ("VKD3D_SHADER_CACHE_PATH", "vkd3d"),
    ("MESA_SHADER_CACHE_DIR", "mesa"),
    ("__GL_SHADER_DISK_CACHE_PATH", "gl"),
];

/// DLLs Proton ships in its default prefix but does not necessarily re-seed into a prefix that
/// already exists (for example one created by system Wine before the runner was switched).
const VKD3D_DLLS: [&str; 3] = [
    "libvkd3d-1.dll",
    "libvkd3d-shader-1.dll",
    "libvkd3d-utils-1.dll",
];

fn file_contains(path: &Path, needle: &[u8]) -> bool {
    fs::read(path).is_ok_and(|bytes| bytes.windows(needle.len()).any(|window| window == needle))
}

/// Synchronisation environment for a Proton runner.
///
/// Wine 10+ can use the kernel `ntsync` driver, which is driven by `WINENTSYNC`. A runner only
/// honours it when its `wineserver` was built with the interface, and the kernel only exposes it
/// when `CONFIG_NTSYNC` is enabled — so both are checked. Otherwise fall back to `WINEFSYNC` and
/// tell Proton not to prefer ntsync, which would otherwise silently win.
pub fn sync_environment(wineserver: Option<&Path>) -> Vec<(String, String)> {
    let device = Path::new(NTSYNC_DEVICE).exists();
    let runner_supports =
        device && wineserver.is_some_and(|path| file_contains(path, NTSYNC_DEVICE.as_bytes()));
    sync_environment_for(runner_supports)
}

fn sync_environment_for(ntsync: bool) -> Vec<(String, String)> {
    if ntsync {
        return vec![("WINENTSYNC".to_string(), "1".to_string())];
    }
    vec![
        ("WINEFSYNC".to_string(), "1".to_string()),
        ("PROTON_NO_NTSYNC".to_string(), "1".to_string()),
    ]
}

/// Per-prefix shader caches. Keeping them inside the prefix means a game that is reinstalled or
/// moved does not recompile everything, and removing the prefix removes its cache too.
pub fn shader_cache_environment(prefix: &Path) -> Vec<(String, String)> {
    let root = prefix.join(".dmmgp-native/shader-cache");
    let mut env = Vec::new();
    for (key, name) in SHADER_CACHE_DIRS {
        let dir = root.join(name);
        if fs::create_dir_all(&dir).is_ok() {
            env.push((key.to_string(), dir.to_string_lossy().to_string()));
        }
    }
    if !env.is_empty() {
        env.push(("__GL_SHADER_DISK_CACHE".to_string(), "1".to_string()));
    }
    env
}

/// Tops up an *already initialised* Proton prefix with the vkd3d DLLs and fonts from the tool's
/// default prefix. Proton sets both up when it creates a prefix itself; this covers prefixes that
/// predate the runner or were created by system Wine. A prefix Proton has not initialised yet is
/// left alone so Proton's own setup is not pre-empted.
pub fn seed_proton_prefix(proton_root: &Path, prefix: &Path) {
    if !prefix.join("system.reg").is_file() {
        return;
    }
    let dist = distribution_dir(proton_root);
    let default_windows = dist.join("share/default_pfx/drive_c/windows");
    if !default_windows.is_dir() {
        return;
    }

    for directory in ["system32", "syswow64"] {
        let source_dir = default_windows.join(directory);
        let destination_dir = prefix.join("drive_c/windows").join(directory);
        for dll in VKD3D_DLLS {
            copy_if_changed(&source_dir.join(dll), &destination_dir.join(dll));
        }
    }

    link_fonts(&dist.join("share/fonts"), prefix);
    link_fonts(&dist.join("share/wine/fonts"), prefix);
    link_icu(&dist.join("lib/wine/icu"), prefix);
}

/// Proton tools keep their runtime under `dist/` (Steam) or `files/` (GE-Proton); older layouts
/// put it at the root.
fn distribution_dir(root: &Path) -> PathBuf {
    for name in ["dist", "files"] {
        let candidate = root.join(name);
        if candidate.is_dir() {
            return candidate;
        }
    }
    root.to_path_buf()
}

fn copy_if_changed(source: &Path, destination: &Path) {
    let Ok(source_meta) = fs::metadata(source) else {
        return;
    };
    if !source_meta.is_file() {
        return;
    }
    if let Ok(destination_meta) = fs::metadata(destination)
        && destination_meta.len() == source_meta.len()
        && destination_meta.modified().ok() == source_meta.modified().ok()
    {
        return;
    }
    if let Some(parent) = destination.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::copy(source, destination);
}

fn link_fonts(source_dir: &Path, prefix: &Path) {
    let Ok(entries) = fs::read_dir(source_dir) else {
        return;
    };
    let destination_dir = prefix.join("drive_c/windows/Fonts");
    for entry in entries.flatten() {
        let source = entry.path();
        let name = entry.file_name();
        let lowered = name.to_string_lossy().to_lowercase();
        if !(lowered.ends_with(".ttf") || lowered.ends_with(".ttc")) || !source.is_file() {
            continue;
        }
        let destination = destination_dir.join(&name);
        // Never replace a real font file a user or an installer put there.
        if fs::symlink_metadata(&destination).is_ok() {
            continue;
        }
        if fs::create_dir_all(&destination_dir).is_err() {
            return;
        }
        #[cfg(unix)]
        let _ = std::os::unix::fs::symlink(&source, &destination);
    }
}

fn link_icu(source_dir: &Path, prefix: &Path) {
    let Ok(entries) = fs::read_dir(source_dir) else {
        return;
    };
    let destination_dir = prefix.join("drive_c/windows/system32");
    for entry in entries.flatten() {
        let source = entry.path();
        let name = entry.file_name();
        if !source.is_file() {
            continue;
        }
        let destination = destination_dir.join(&name);
        if fs::symlink_metadata(&destination).is_ok() {
            continue;
        }
        if fs::create_dir_all(&destination_dir).is_err() {
            return;
        }
        #[cfg(unix)]
        let _ = std::os::unix::fs::symlink(&source, &destination);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ntsync_is_preferred_when_the_runner_supports_it() {
        assert_eq!(
            sync_environment_for(true),
            vec![("WINENTSYNC".to_string(), "1".to_string())]
        );
    }

    #[test]
    fn proton_is_told_not_to_prefer_ntsync_without_support() {
        let env: std::collections::HashMap<_, _> =
            sync_environment_for(false).into_iter().collect();
        assert_eq!(env.get("WINEFSYNC").map(String::as_str), Some("1"));
        assert_eq!(env.get("PROTON_NO_NTSYNC").map(String::as_str), Some("1"));
        assert!(!env.contains_key("WINEESYNC"));
        assert!(!env.contains_key("WINENTSYNC"));
    }

    #[test]
    fn shader_caches_are_created_inside_the_prefix() {
        let prefix = std::env::temp_dir().join("dmmgp-native-wine-env-cache");
        let _ = fs::remove_dir_all(&prefix);
        fs::create_dir_all(&prefix).unwrap();

        let env: std::collections::HashMap<_, _> =
            shader_cache_environment(&prefix).into_iter().collect();
        let dxvk = PathBuf::from(env.get("DXVK_SHADER_CACHE_PATH").unwrap());
        assert!(dxvk.is_dir());
        assert!(dxvk.starts_with(&prefix));
        assert_eq!(
            env.get("__GL_SHADER_DISK_CACHE").map(String::as_str),
            Some("1")
        );

        let _ = fs::remove_dir_all(&prefix);
    }

    #[test]
    fn proton_prefix_seeding_waits_for_an_initialised_prefix() {
        let root = std::env::temp_dir().join("dmmgp-native-wine-env-seed");
        let _ = fs::remove_dir_all(&root);
        let dist = root.join("files");
        fs::create_dir_all(dist.join("share/default_pfx/drive_c/windows/system32")).unwrap();
        fs::write(
            dist.join("share/default_pfx/drive_c/windows/system32/libvkd3d-1.dll"),
            b"vkd3d",
        )
        .unwrap();
        fs::create_dir_all(dist.join("lib/wine/icu")).unwrap();
        fs::write(dist.join("lib/wine/icu/icudt74l.dat"), b"icu").unwrap();
        let prefix = root.join("pfx");

        seed_proton_prefix(&root, &prefix);
        assert!(
            !prefix
                .join("drive_c/windows/system32/libvkd3d-1.dll")
                .exists(),
            "an uninitialised prefix must be left to Proton"
        );

        fs::create_dir_all(&prefix).unwrap();
        fs::write(prefix.join("system.reg"), b"").unwrap();
        seed_proton_prefix(&root, &prefix);
        assert_eq!(
            fs::read(prefix.join("drive_c/windows/system32/libvkd3d-1.dll")).unwrap(),
            b"vkd3d"
        );
        assert_eq!(
            fs::read(prefix.join("drive_c/windows/system32/icudt74l.dat")).unwrap(),
            b"icu"
        );

        let _ = fs::remove_dir_all(&root);
    }
}
