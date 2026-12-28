use serde::Serialize;
use std::process::Stdio;
use std::time::Duration;

static VULKAN_PROBE_STATUS: tokio::sync::OnceCell<VulkanProbeStatus> =
    tokio::sync::OnceCell::const_new();

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VulkanProbeStatus {
    Available,
    Unavailable,
    ToolMissing,
    TimedOut,
    ProbeFailed,
}

#[derive(Debug, Clone, Serialize)]
pub struct LinuxRuntimeDiagnostics {
    pub session_type: String,
    pub desktop_environment: String,
    pub display_server: String,
    pub x11_display_configured: bool,
    pub wayland_display_configured: bool,
    pub gpu_vendors: Vec<String>,
    pub vulkan: VulkanProbeStatus,
    pub notification_portal: bool,
    pub game_mode_portal: bool,
    pub gamemode_available: bool,
    pub mangohud_available: bool,
    pub gamescope_available: bool,
    pub winetricks_available: bool,
    pub loader_32bit_available: bool,
}

#[derive(Debug, PartialEq, Eq)]
struct DisplayAvailability {
    x11: bool,
    wayland: bool,
}

pub async fn collect() -> LinuxRuntimeDiagnostics {
    let (vulkan, notification_portal, game_mode_portal) = tokio::join!(
        cached_vulkan_probe(),
        crate::portal::notification_portal_available(),
        crate::portal::game_mode_portal_available()
    );
    let wayland_display = std::env::var("WAYLAND_DISPLAY").ok();
    let wayland_socket = std::env::var("WAYLAND_SOCKET").ok();
    let x11_display = std::env::var("DISPLAY").ok();
    let display_availability = display_availability(
        wayland_display.as_deref(),
        wayland_socket.as_deref(),
        x11_display.as_deref(),
    );

    LinuxRuntimeDiagnostics {
        session_type: environment_value(&["XDG_SESSION_TYPE"]),
        desktop_environment: environment_value(&["XDG_CURRENT_DESKTOP", "DESKTOP_SESSION"]),
        display_server: display_server(
            std::env::var("XDG_SESSION_TYPE").ok().as_deref(),
            wayland_display.as_deref(),
            wayland_socket.as_deref(),
            x11_display.as_deref(),
        )
        .to_string(),
        x11_display_configured: display_availability.x11,
        wayland_display_configured: display_availability.wayland,
        gpu_vendors: crate::gpu::detect()
            .into_iter()
            .map(|vendor| match vendor {
                crate::gpu::GpuVendor::Nvidia => "NVIDIA",
                crate::gpu::GpuVendor::Amd => "AMD",
                crate::gpu::GpuVendor::Intel => "Intel",
            })
            .map(str::to_string)
            .collect(),
        vulkan,
        notification_portal,
        game_mode_portal,
        gamemode_available: command_exists("gamemoderun"),
        mangohud_available: command_exists("mangohud"),
        gamescope_available: command_exists("gamescope"),
        winetricks_available: command_exists("winetricks"),
        loader_32bit_available: loader_32bit_exists(),
    }
}

fn command_exists(name: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path).any(|dir| dir.join(name).is_file())
}

fn loader_32bit_exists() -> bool {
    [
        "/lib/ld-linux.so.2",
        "/usr/lib/ld-linux.so.2",
        "/usr/lib32/ld-linux.so.2",
        "/lib/i386-linux-gnu/ld-linux.so.2",
        "/run/current-system/sw/lib/ld-linux.so.2",
    ]
    .iter()
    .any(|path| std::path::Path::new(path).exists())
}

fn environment_value(keys: &[&str]) -> String {
    keys.iter()
        .filter_map(|key| std::env::var(key).ok())
        .map(|value| value.trim().to_string())
        .find(|value| !value.is_empty())
        .unwrap_or_else(|| "Unknown".to_string())
}

fn display_server(
    session_type: Option<&str>,
    wayland_display: Option<&str>,
    wayland_socket: Option<&str>,
    display: Option<&str>,
) -> &'static str {
    if session_type.is_some_and(|value| value.eq_ignore_ascii_case("wayland")) {
        return "Wayland";
    }
    if session_type.is_some_and(|value| value.eq_ignore_ascii_case("x11")) {
        return "X11";
    }

    let availability = display_availability(wayland_display, wayland_socket, display);
    if availability.wayland {
        "Wayland"
    } else if availability.x11 {
        "X11"
    } else {
        "Unknown"
    }
}

fn display_availability(
    wayland_display: Option<&str>,
    wayland_socket: Option<&str>,
    display: Option<&str>,
) -> DisplayAvailability {
    DisplayAvailability {
        x11: has_value(display),
        wayland: has_value(wayland_display) || has_value(wayland_socket),
    }
}

fn has_value(value: Option<&str>) -> bool {
    value.is_some_and(|value| !value.trim().is_empty())
}

async fn cached_vulkan_probe() -> VulkanProbeStatus {
    VULKAN_PROBE_STATUS.get_or_init(probe_vulkan).await.clone()
}

async fn probe_vulkan() -> VulkanProbeStatus {
    let mut command = tokio::process::Command::new("vulkaninfo");
    command
        .arg("--summary")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);

    match tokio::time::timeout(Duration::from_secs(10), command.status()).await {
        Err(_) => {
            log::warn!("Vulkan diagnostics probe timed out");
            VulkanProbeStatus::TimedOut
        }
        Ok(Err(error)) if error.kind() == std::io::ErrorKind::NotFound => {
            VulkanProbeStatus::ToolMissing
        }
        Ok(Err(error)) => {
            log::warn!("Vulkan diagnostics probe failed: {error}");
            VulkanProbeStatus::ProbeFailed
        }
        Ok(Ok(status)) if status.success() => VulkanProbeStatus::Available,
        Ok(Ok(_)) => VulkanProbeStatus::Unavailable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wayland_is_preferred_when_both_display_variables_exist() {
        assert_eq!(
            display_server(None, Some("wayland-0"), None, Some(":0")),
            "Wayland"
        );
        assert_eq!(
            display_availability(Some("wayland-0"), None, Some(":0")),
            DisplayAvailability {
                x11: true,
                wayland: true
            }
        );
    }

    #[test]
    fn display_server_uses_available_session_markers() {
        assert_eq!(display_server(None, None, Some("7"), None), "Wayland");
        assert_eq!(display_server(None, None, None, Some(":0")), "X11");
        assert_eq!(display_server(None, None, None, None), "Unknown");
        assert_eq!(
            display_availability(Some(" "), None, Some(" ")),
            DisplayAvailability {
                x11: false,
                wayland: false
            }
        );
    }

    #[test]
    fn session_type_wins_over_the_other_available_display_socket() {
        assert_eq!(
            display_server(Some("x11"), Some("wayland-0"), None, Some(":0")),
            "X11"
        );
    }

    #[test]
    fn vulkan_status_serializes_to_the_frontend_contract() {
        assert_eq!(
            serde_json::to_value(VulkanProbeStatus::ToolMissing).unwrap(),
            serde_json::Value::String("tool_missing".to_string())
        );
    }
}
