//! Direct3D translation layers (DXVK / VKD3D-Proton) for a Wine prefix.
//!
//! Proton deploys its bundled DXVK and VKD3D-Proton into the prefix during `proton run` and writes
//! the DLL overrides itself, so a Proton launch never needs anything here. A system Wine prefix
//! only gets them when something installs them — the winetricks `dxvk` and `vkd3d` verbs copy the
//! DLLs and register native overrides under `Software\Wine\DllOverrides`.
//!
//! Detection reads those overrides instead of looking at the DLL files: Wine ships its own
//! `d3d11.dll` / `dxgi.dll`, so a DLL that merely exists says nothing about which implementation
//! the prefix loads.

use serde::Serialize;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct D3dStatus {
    /// The prefix these answers were read from (Proton keeps its tree in `<prefix>/pfx`), so the
    /// settings page can show what the buttons will actually touch.
    pub prefix: String,
    /// The runner in use is Proton, which provides both layers on every launch.
    pub proton_managed: bool,
    /// A native `d3d11` and `dxgi` are registered, i.e. DXVK handles D3D9/10/11.
    pub dxvk: bool,
    /// A native `d3d12` or `d3d12core` is registered, i.e. VKD3D-Proton handles D3D12.
    pub vkd3d: bool,
}

/// The overrides winetricks' `dxvk` verb and Proton's setup both write.
const DXVK_DLLS: [&str; 2] = ["d3d11", "dxgi"];
const VKD3D_DLLS: [&str; 2] = ["d3d12", "d3d12core"];

pub fn status(prefix: &Path, proton_managed: bool) -> D3dStatus {
    let overrides = fs::read_to_string(prefix.join("user.reg"))
        .map(|text| native_overrides(&text))
        .unwrap_or_default();
    let has = |dll: &str| overrides.iter().any(|name| name == dll);
    D3dStatus {
        prefix: prefix.to_string_lossy().to_string(),
        proton_managed,
        dxvk: DXVK_DLLS.iter().all(|dll| has(dll)),
        vkd3d: VKD3D_DLLS.iter().any(|dll| has(dll)),
    }
}

/// DLL names whose `DllOverrides` value asks for the native implementation, so
/// `"d3d11"="native"` and `"d3d11"="native,builtin"` both count while `"builtin"` does not.
fn native_overrides(registry: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut in_overrides = false;
    for line in registry.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_overrides = line.to_ascii_lowercase().contains("dlloverrides]");
            continue;
        }
        if !in_overrides {
            continue;
        }
        let Some((dll, value)) = override_entry(line) else {
            continue;
        };
        if value
            .split(',')
            .any(|part| part.trim().eq_ignore_ascii_case("native"))
        {
            names.push(dll.to_ascii_lowercase());
        }
    }
    names
}

/// One `"name"="value"` line of a `.reg` file. Comments (`;`, `#time=`) and malformed lines are
/// skipped rather than guessed at.
fn override_entry(line: &str) -> Option<(&str, &str)> {
    let rest = line.strip_prefix('"')?;
    let (name, rest) = rest.split_once('"')?;
    let value = rest.strip_prefix('=')?;
    let value = value.strip_prefix('"')?.strip_suffix('"')?;
    Some((name, value))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prefix_with(registry: &str, tag: &str) -> std::path::PathBuf {
        let prefix = std::env::temp_dir().join(format!("dmmgp-native-d3d-{tag}"));
        let _ = fs::remove_dir_all(&prefix);
        fs::create_dir_all(&prefix).unwrap();
        if !registry.is_empty() {
            fs::write(prefix.join("user.reg"), registry).unwrap();
        }
        prefix
    }

    #[test]
    fn native_overrides_are_read_from_the_dll_overrides_section() {
        let registry = "\u{feff}WINE REGISTRY Version 2\n\
            #time=1d9a0000\n\
            \n\
            [Software\\\\Wine\\\\DllOverrides] 1700000000\n\
            #time=1d9a0000\n\
            \"d3d11\"=\"native\"\n\
            \"dxgi\"=\"native,builtin\"\n\
            \"d3d12\"=\"native\"\n\
            \"d3d9\"=\"builtin\"\n\
            \n\
            [Software\\\\Wine\\\\Direct3D] 1700000000\n\
            \"d3d10core\"=\"native\"\n";
        let names = native_overrides(registry);
        assert!(names.contains(&"d3d11".to_string()));
        assert!(names.contains(&"dxgi".to_string()));
        assert!(names.contains(&"d3d12".to_string()));
        assert!(!names.contains(&"d3d9".to_string()));
        assert!(
            !names.contains(&"d3d10core".to_string()),
            "entries outside DllOverrides must be ignored"
        );
    }

    #[test]
    fn a_prefix_without_overrides_has_no_layers() {
        let prefix = prefix_with("", "empty");
        let status = status(&prefix, false);
        assert!(!status.dxvk);
        assert!(!status.vkd3d);
        let _ = fs::remove_dir_all(&prefix);
    }

    #[test]
    fn builtin_only_overrides_do_not_count_as_installed() {
        let prefix = prefix_with(
            "[Software\\\\Wine\\\\DllOverrides] 1\n\"d3d11\"=\"builtin\"\n\"dxgi\"=\"builtin\"\n",
            "builtin",
        );
        let status = status(&prefix, false);
        assert!(!status.dxvk);
        assert!(!status.vkd3d);
        let _ = fs::remove_dir_all(&prefix);
    }

    #[test]
    fn both_layers_are_reported_independently() {
        let dxvk_only = prefix_with(
            "[Software\\\\Wine\\\\DllOverrides] 1\n\"d3d11\"=\"native\"\n\"dxgi\"=\"native\"\n",
            "dxvk",
        );
        let dxvk_status = status(&dxvk_only, false);
        assert!(dxvk_status.dxvk);
        assert!(!dxvk_status.vkd3d);
        let _ = fs::remove_dir_all(&dxvk_only);

        let both = prefix_with(
            "[Software\\\\Wine\\\\DllOverrides] 1\n\"d3d11\"=\"native\"\n\"dxgi\"=\"native\"\n\"d3d12\"=\"native\"\n\"d3d12core\"=\"native\"\n",
            "both",
        );
        let both_status = status(&both, true);
        assert!(both_status.dxvk);
        assert!(both_status.vkd3d);
        assert!(both_status.proton_managed);
        let _ = fs::remove_dir_all(&both);
    }

    #[test]
    fn malformed_lines_are_skipped() {
        let prefix = prefix_with(
            "[Software\\\\Wine\\\\DllOverrides] 1\ngarbage\n\"unterminated=\"native\"\n\"d3d11\"=\"native\"\n",
            "malformed",
        );
        let status = status(&prefix, false);
        assert!(!status.dxvk);
        let _ = fs::remove_dir_all(&prefix);
    }
}
