//! GPU selection for hybrid (Optimus / PRIME) systems.
//!
//! Detection reads DRM sysfs rather than `lspci`, which is not installed everywhere. The launch
//! environment only forces a GPU when the user asks for the discrete one; single-GPU systems and
//! the default path are left untouched, since Mesa and the NVIDIA driver already pick sensibly.

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
}

/// PCI vendor IDs as exposed by `/sys/class/drm/card*/device/vendor`.
fn vendor_from_id(id: &str) -> Option<GpuVendor> {
    match id.trim().to_ascii_lowercase().as_str() {
        "0x10de" => Some(GpuVendor::Nvidia),
        "0x1002" => Some(GpuVendor::Amd),
        "0x8086" => Some(GpuVendor::Intel),
        _ => None,
    }
}

/// Vendors with a DRM card node, in sysfs order (card0 is usually the boot GPU).
pub fn detect() -> Vec<GpuVendor> {
    let mut vendors = Vec::new();
    let Ok(entries) = fs::read_dir("/sys/class/drm") else {
        return vendors;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        // Connectors are `card0-DP-1`; only the card node itself carries the device link.
        if !name.starts_with("card") || name.contains('-') {
            continue;
        }
        let Ok(id) = fs::read_to_string(entry.path().join("device/vendor")) else {
            continue;
        };
        if let Some(vendor) = vendor_from_id(&id)
            && !vendors.contains(&vendor)
        {
            vendors.push(vendor);
        }
    }
    vendors
}

fn icd_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![
        PathBuf::from("/usr/share/vulkan/icd.d"),
        PathBuf::from("/etc/vulkan/icd.d"),
        PathBuf::from("/usr/local/share/vulkan/icd.d"),
        PathBuf::from("/run/opengl-driver/share/vulkan/icd.d"),
        PathBuf::from("/run/opengl-driver-32/share/vulkan/icd.d"),
        PathBuf::from("/run/current-system/sw/share/vulkan/icd.d"),
    ];
    if let Ok(data_dirs) = std::env::var("XDG_DATA_DIRS") {
        for dir in data_dirs.split(':').filter(|dir| !dir.is_empty()) {
            dirs.push(Path::new(dir).join("vulkan/icd.d"));
        }
    }
    dirs
}

fn icd_matches(name: &str, vendor: GpuVendor) -> bool {
    let lowered = name.to_lowercase();
    match vendor {
        GpuVendor::Nvidia => lowered.contains("nvidia"),
        GpuVendor::Amd => lowered.contains("amd") || lowered.contains("radeon"),
        GpuVendor::Intel => lowered.contains("intel"),
    }
}

fn find_icd(vendor: GpuVendor) -> Option<PathBuf> {
    find_icd_in(&icd_dirs(), vendor)
}

fn find_icd_in(dirs: &[PathBuf], vendor: GpuVendor) -> Option<PathBuf> {
    for dir in dirs {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        let mut matches: Vec<PathBuf> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension == "json")
                    && path
                        .file_name()
                        .is_some_and(|name| icd_matches(&name.to_string_lossy(), vendor))
            })
            .collect();
        matches.sort();
        if let Some(found) = matches.into_iter().next() {
            return Some(found);
        }
    }
    None
}

/// Launch environment for `prefer_discrete`. Empty when the flag is off, when only one vendor is
/// present, or when the "discrete" choice cannot be determined.
pub fn environment(prefer_discrete: bool) -> Vec<(String, String)> {
    if !prefer_discrete {
        return Vec::new();
    }
    environment_for(&detect())
}

fn environment_for(vendors: &[GpuVendor]) -> Vec<(String, String)> {
    let has = |vendor| vendors.contains(&vendor);
    // NVIDIA is always the discrete choice in a hybrid pair; AMD is discrete only next to Intel.
    if has(GpuVendor::Nvidia) && (has(GpuVendor::Amd) || has(GpuVendor::Intel)) {
        let mut env = vec![
            ("__NV_PRIME_RENDER_OFFLOAD".to_string(), "1".to_string()),
            (
                "__GLX_VENDOR_LIBRARY_NAME".to_string(),
                "nvidia".to_string(),
            ),
            (
                "__VK_LAYER_NV_optimus".to_string(),
                "NVIDIA_only".to_string(),
            ),
        ];
        if let Some(icd) = find_icd(GpuVendor::Nvidia) {
            env.push((
                "VK_ICD_FILENAMES".to_string(),
                icd.to_string_lossy().to_string(),
            ));
        }
        return env;
    }
    if has(GpuVendor::Amd) && has(GpuVendor::Intel) {
        let mut env = vec![("DRI_PRIME".to_string(), "1".to_string())];
        if let Some(icd) = find_icd(GpuVendor::Amd) {
            env.push((
                "VK_ICD_FILENAMES".to_string(),
                icd.to_string_lossy().to_string(),
            ));
        }
        return env;
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pci_ids_map_to_vendors() {
        assert_eq!(vendor_from_id("0x10de\n"), Some(GpuVendor::Nvidia));
        assert_eq!(vendor_from_id("0x1002"), Some(GpuVendor::Amd));
        assert_eq!(vendor_from_id("0x8086"), Some(GpuVendor::Intel));
        assert_eq!(vendor_from_id("0x1234"), None);
    }

    #[test]
    fn nvidia_in_a_hybrid_pair_uses_prime_offload() {
        let env: std::collections::HashMap<_, _> =
            environment_for(&[GpuVendor::Intel, GpuVendor::Nvidia])
                .into_iter()
                .collect();
        assert_eq!(
            env.get("__NV_PRIME_RENDER_OFFLOAD").map(String::as_str),
            Some("1")
        );
        assert_eq!(
            env.get("__GLX_VENDOR_LIBRARY_NAME").map(String::as_str),
            Some("nvidia")
        );
        assert!(!env.contains_key("DRI_PRIME"));
    }

    #[test]
    fn amd_next_to_intel_uses_dri_prime() {
        let env: std::collections::HashMap<_, _> =
            environment_for(&[GpuVendor::Intel, GpuVendor::Amd])
                .into_iter()
                .collect();
        assert_eq!(env.get("DRI_PRIME").map(String::as_str), Some("1"));
        assert!(!env.contains_key("__NV_PRIME_RENDER_OFFLOAD"));
    }

    #[test]
    fn single_vendor_systems_are_left_to_the_driver() {
        assert!(environment_for(&[GpuVendor::Amd]).is_empty());
        assert!(environment_for(&[GpuVendor::Nvidia]).is_empty());
        assert!(environment_for(&[GpuVendor::Intel]).is_empty());
        assert!(environment_for(&[]).is_empty());
    }

    #[test]
    fn icd_names_are_matched_per_vendor() {
        assert!(icd_matches("nvidia_icd.json", GpuVendor::Nvidia));
        assert!(icd_matches("radeon_icd.x86_64.json", GpuVendor::Amd));
        assert!(icd_matches("intel_icd.x86_64.json", GpuVendor::Intel));
        assert!(!icd_matches("intel_icd.json", GpuVendor::Nvidia));
    }
}
