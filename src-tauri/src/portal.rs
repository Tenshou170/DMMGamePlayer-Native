//! XDG Desktop Portal integration (`org.freedesktop.portal.*`).
//!
//! Two desktop capabilities only the portal exposes correctly on Wayland and
//! inside a sandbox (Flatpak/Snap), where a process cannot just open a GTK dialog
//! or a raw D-Bus notification on its own:
//!
//! * **FileChooser** — picking an install folder / Wine prefix. The portal also
//!   hands back a `/run/user/…/doc` path plus a document portal mount for paths
//!   outside the sandbox, which is exactly what a sandboxed build needs.
//! * **Notification** — download-finished / update toasts. Unlike the plain
//!   `org.freedesktop.Notifications` service, portal notifications outlive the
//!   application, and their activation comes back through `ActionInvoked`.
//!
//! Every call falls back to the previous behaviour (zenity/kdialog for picking)
//! or a no-op error (notifications) when no portal frontend is running, so plain
//! X11 sessions keep working.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use crate::api_error::local_error;

use ashpd::desktop::Icon;
use ashpd::desktop::file_chooser::{FileFilter, OpenFileRequest, SelectedFiles};
use ashpd::desktop::game_mode::GameMode;
use ashpd::desktop::inhibit::{InhibitFlags, InhibitOptions, InhibitProxy};
use ashpd::desktop::notification::{Notification, NotificationProxy, Priority};
use ashpd::desktop::open_uri::OpenURIProxy;

/// `file://` URI → filesystem path. Non-`file` URIs (e.g. `smb://`) are rejected
/// rather than silently mangled.
fn uri_to_path(uri: &str) -> Option<PathBuf> {
    let url = reqwest::Url::parse(uri).ok()?;
    if url.scheme() != "file" {
        return None;
    }
    url.to_file_path().ok()
}

fn directory_request(title: &str, accept_label: &str) -> OpenFileRequest {
    SelectedFiles::open_file()
        .title(title)
        .accept_label(accept_label)
        .modal(true)
        .directory(true)
}

/// Ask the portal for a directory. `Ok(None)` means the user cancelled; `Err`
/// means the portal itself is unreachable, which is when the CLI fallback runs.
async fn portal_pick_directory(
    title: &str,
    accept_label: &str,
    current: Option<&str>,
) -> Result<Option<String>, ashpd::Error> {
    let request = directory_request(title, accept_label);
    let request = match current.map(str::trim).filter(|p| !p.is_empty()) {
        Some(path) => request
            .current_folder(Path::new(path))
            .unwrap_or_else(|_| directory_request(title, accept_label)),
        None => request,
    };

    let files = match request.send().await?.response() {
        Ok(files) => files,
        Err(ashpd::Error::Response(ashpd::desktop::ResponseError::Cancelled)) => return Ok(None),
        Err(error) => return Err(error),
    };

    Ok(files
        .uris()
        .first()
        .and_then(|uri| uri_to_path(uri.as_str()))
        .map(|path| path.to_string_lossy().to_string()))
}

/// zenity/kdialog fallback for sessions without a portal frontend.
fn pick_directory_cli(title: &str, current: Option<&str>) -> Option<String> {
    let mut zenity = Command::new("zenity");
    zenity
        .arg("--file-selection")
        .arg("--directory")
        .arg(format!("--title={title}"));
    if let Some(path) = current.filter(|p| !p.trim().is_empty()) {
        zenity.arg(format!("--filename={}/", path.trim().trim_end_matches('/')));
    }
    if let Ok(output) = zenity.output()
        && output.status.success()
    {
        let chosen = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !chosen.is_empty() {
            return Some(chosen);
        }
    }

    let mut kdialog = Command::new("kdialog");
    kdialog.arg("--getexistingdirectory");
    if let Some(path) = current {
        kdialog.arg(path);
    }
    if let Ok(output) = kdialog.output()
        && output.status.success()
    {
        let chosen = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !chosen.is_empty() {
            return Some(chosen);
        }
    }
    None
}

/// Pick a directory through the portal, falling back to zenity/kdialog.
///
/// `title` and `accept_label` are native chrome, so the caller passes the active
/// locale's copy (`set_portal_labels`); this module never ships UI text itself.
pub async fn pick_directory(
    title: &str,
    accept_label: &str,
    current: Option<&str>,
) -> Option<String> {
    match portal_pick_directory(title, accept_label, current).await {
        Ok(picked) => picked,
        Err(_) => tokio::task::spawn_blocking({
            let title = title.to_string();
            let current = current.map(str::to_string);
            move || pick_directory_cli(&title, current.as_deref())
        })
        .await
        .ok()
        .flatten(),
    }
}

fn prefix_exec_filter() -> FileFilter {
    FileFilter::new("Windows executables & registry files")
        .glob("*.exe")
        .glob("*.bat")
        .glob("*.cmd")
        .glob("*.msi")
        .glob("*.reg")
}

async fn portal_pick_prefix_file(
    title: &str,
    accept_label: &str,
) -> Result<Option<String>, ashpd::Error> {
    let request = SelectedFiles::open_file()
        .title(title)
        .accept_label(accept_label)
        .modal(true)
        .filter(prefix_exec_filter());
    let files = match request.send().await?.response() {
        Ok(files) => files,
        Err(ashpd::Error::Response(ashpd::desktop::ResponseError::Cancelled)) => return Ok(None),
        Err(error) => return Err(error),
    };
    Ok(files
        .uris()
        .first()
        .and_then(|uri| uri_to_path(uri.as_str()))
        .map(|path| path.to_string_lossy().to_string()))
}

fn pick_prefix_file_cli(title: &str) -> Option<String> {
    let output = Command::new("zenity")
        .arg("--file-selection")
        .arg(format!("--title={title}"))
        .arg("--file-filter=Executables | *.exe *.bat *.cmd *.msi *.reg")
        .output()
        .ok()?;
    if output.status.success() {
        let chosen = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !chosen.is_empty() {
            return Some(chosen);
        }
    }
    let output = Command::new("kdialog")
        .arg("--getopenfilename")
        .arg(".")
        .arg("Windows files (*.exe *.bat *.cmd *.msi *.reg)")
        .output()
        .ok()?;
    if output.status.success() {
        let chosen = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !chosen.is_empty() {
            return Some(chosen);
        }
    }
    None
}

/// Pick an executable/installer/registry file to run inside a game's Proton prefix.
pub async fn pick_prefix_file(title: &str, accept_label: &str) -> Option<String> {
    match portal_pick_prefix_file(title, accept_label).await {
        Ok(picked) => picked,
        Err(_) => tokio::task::spawn_blocking({
            let title = title.to_string();
            move || pick_prefix_file_cli(&title)
        })
        .await
        .ok()
        .flatten(),
    }
}

fn json_filter() -> FileFilter {
    FileFilter::new("JSON")
        .mimetype("application/json")
        .glob("*.json")
}

async fn portal_save_file(
    title: &str,
    accept_label: &str,
    suggested_name: &str,
) -> Result<Option<String>, ashpd::Error> {
    let request = SelectedFiles::save_file()
        .title(title)
        .accept_label(accept_label)
        .current_name(suggested_name)
        .modal(true)
        .filter(json_filter());
    let files = match request.send().await?.response() {
        Ok(files) => files,
        Err(ashpd::Error::Response(ashpd::desktop::ResponseError::Cancelled)) => return Ok(None),
        Err(error) => return Err(error),
    };
    Ok(files
        .uris()
        .first()
        .and_then(|uri| uri_to_path(uri.as_str()))
        .map(|path| path.to_string_lossy().to_string()))
}

fn save_file_cli(title: &str, suggested_name: &str) -> Option<String> {
    let output = Command::new("zenity")
        .arg("--file-selection")
        .arg("--save")
        .arg("--confirm-overwrite")
        .arg(format!("--title={title}"))
        .arg(format!("--filename={suggested_name}"))
        .output()
        .ok()?;
    if output.status.success() {
        let chosen = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !chosen.is_empty() {
            return Some(chosen);
        }
    }
    let output = Command::new("kdialog")
        .arg("--getsavefilename")
        .arg(suggested_name)
        .arg("JSON (*.json)")
        .output()
        .ok()?;
    if output.status.success() {
        let chosen = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !chosen.is_empty() {
            return Some(chosen);
        }
    }
    None
}

/// Ask for a destination file path through the portal, falling back to zenity/kdialog.
pub async fn save_file(title: &str, accept_label: &str, suggested_name: &str) -> Option<String> {
    match portal_save_file(title, accept_label, suggested_name).await {
        Ok(picked) => picked,
        Err(_) => tokio::task::spawn_blocking({
            let title = title.to_string();
            let suggested_name = suggested_name.to_string();
            move || save_file_cli(&title, &suggested_name)
        })
        .await
        .ok()
        .flatten(),
    }
}

async fn portal_pick_file(title: &str, accept_label: &str) -> Result<Option<String>, ashpd::Error> {
    let request = SelectedFiles::open_file()
        .title(title)
        .accept_label(accept_label)
        .modal(true)
        .filter(json_filter());
    let files = match request.send().await?.response() {
        Ok(files) => files,
        Err(ashpd::Error::Response(ashpd::desktop::ResponseError::Cancelled)) => return Ok(None),
        Err(error) => return Err(error),
    };
    Ok(files
        .uris()
        .first()
        .and_then(|uri| uri_to_path(uri.as_str()))
        .map(|path| path.to_string_lossy().to_string()))
}

fn pick_file_cli(title: &str) -> Option<String> {
    let output = Command::new("zenity")
        .arg("--file-selection")
        .arg(format!("--title={title}"))
        .arg("--file-filter=JSON | *.json")
        .output()
        .ok()?;
    if output.status.success() {
        let chosen = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !chosen.is_empty() {
            return Some(chosen);
        }
    }
    let output = Command::new("kdialog")
        .arg("--getopenfilename")
        .arg(".")
        .arg("JSON (*.json)")
        .output()
        .ok()?;
    if output.status.success() {
        let chosen = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !chosen.is_empty() {
            return Some(chosen);
        }
    }
    None
}

/// Pick an existing file through the portal, falling back to zenity/kdialog.
pub async fn pick_file(title: &str, accept_label: &str) -> Option<String> {
    match portal_pick_file(title, accept_label).await {
        Ok(picked) => picked,
        Err(_) => tokio::task::spawn_blocking({
            let title = title.to_string();
            move || pick_file_cli(&title)
        })
        .await
        .ok()
        .flatten(),
    }
}

/// Open an external URL through `org.freedesktop.portal.OpenURI`.
///
/// A sandboxed build cannot spawn a browser itself, and on Wayland the portal is
/// also what supplies the focus token. Falls back to `xdg-open` when the portal
/// is unavailable.
pub async fn open_external_url(url: &str) -> Result<(), String> {
    if let Ok(uri) = ashpd::Uri::parse(url)
        && let Ok(proxy) = OpenURIProxy::new().await
        && proxy.open_uri(None, &uri, Default::default()).await.is_ok()
    {
        return Ok(());
    }

    Command::new("xdg-open")
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Holds an `org.freedesktop.portal.Inhibit` request open for as long as it lives.
///
/// The portal keeps the inhibit until the request is closed or the application
/// exits, so a download keeps the machine from suspending while this value is in
/// scope and releases it on drop.
pub struct SessionInhibitor {
    release: Option<tokio::sync::oneshot::Sender<()>>,
}

impl Drop for SessionInhibitor {
    fn drop(&mut self) {
        if let Some(release) = self.release.take() {
            let _ = release.send(());
        }
    }
}

/// Inhibit suspend/idle for the lifetime of the returned handle. Never fails
/// loudly: a session without a portal simply gets `None`-equivalent behaviour.
pub fn inhibit_while(reason: &str) -> SessionInhibitor {
    let (release, wait) = tokio::sync::oneshot::channel::<()>();
    let reason = reason.to_string();
    tauri::async_runtime::spawn(async move {
        let Ok(proxy) = InhibitProxy::new().await else {
            return;
        };
        let options = InhibitOptions::default().set_reason(reason.as_str());
        let Ok(request) = proxy
            .inhibit(None, InhibitFlags::SUSPEND | InhibitFlags::IDLE, options)
            .await
        else {
            return;
        };
        // Wait for the caller to drop its handle, then close the request.
        let _ = wait.await;
        drop(request);
    });
    SessionInhibitor {
        release: Some(release),
    }
}

/// Tell the GameMode portal a game process is running, so the session can switch
/// to its performance profile. Best effort: the portal is often absent.
pub async fn register_game_mode(pid: u32) {
    if let Ok(proxy) = GameMode::new().await {
        let _ = proxy.register(pid).await;
    }
}

pub async fn notification_portal_available() -> bool {
    matches!(
        tokio::time::timeout(Duration::from_secs(2), NotificationProxy::new()).await,
        Ok(Ok(_))
    )
}

pub async fn game_mode_portal_available() -> bool {
    matches!(
        tokio::time::timeout(Duration::from_secs(2), GameMode::new()).await,
        Ok(Ok(_))
    )
}

/// Priority for a portal notification, matching freedesktop urgency levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationPriority {
    Low,
    Normal,
    Urgent,
}

impl NotificationPriority {
    fn into_portal(self) -> Priority {
        match self {
            Self::Low => Priority::Low,
            Self::Normal => Priority::Normal,
            Self::Urgent => Priority::Urgent,
        }
    }
}

/// Post a desktop notification through `org.freedesktop.portal.Notification`.
///
/// `id` identifies the notification so a later call replaces it (e.g. a running
/// download) and [`withdraw_notification`] can retract it.
pub async fn notify(id: &str, title: &str, body: &str) -> Result<(), String> {
    notify_with_icon(id, title, body, None, None).await
}

/// Post a portal notification with an optional icon file and priority.
pub async fn notify_with_icon(
    id: &str,
    title: &str,
    body: &str,
    icon_path: Option<&Path>,
    priority: Option<NotificationPriority>,
) -> Result<(), String> {
    let proxy = NotificationProxy::new().await.map_err(|e| {
        local_error(
            "could_not_connect_to_the_notification_portal",
            &[("detail", e.to_string())],
        )
    })?;
    let mut notification = Notification::new(title).body(body);
    if let Some(path) = icon_path
        && let Ok(url) = reqwest::Url::from_file_path(path)
        && let Ok(uri) = url.as_str().parse::<ashpd::Uri>()
    {
        notification = notification.icon(Some(Icon::Uri(uri)));
    }
    if let Some(priority) = priority {
        notification = notification.priority(Some(priority.into_portal()));
    }
    proxy
        .add_notification(id, notification)
        .await
        .map_err(|e| e.to_string())
}

/// Retract a notification previously posted with [`notify`].
pub async fn withdraw_notification(id: &str) -> Result<(), String> {
    let proxy = NotificationProxy::new().await.map_err(|e| {
        local_error(
            "could_not_connect_to_the_notification_portal",
            &[("detail", e.to_string())],
        )
    })?;
    proxy
        .remove_notification(id)
        .await
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::uri_to_path;

    #[test]
    fn file_uris_become_paths() {
        assert_eq!(
            uri_to_path("file:///home/user/Games").unwrap(),
            std::path::PathBuf::from("/home/user/Games")
        );
        assert_eq!(
            uri_to_path("file:///home/user/My%20Games").unwrap(),
            std::path::PathBuf::from("/home/user/My Games")
        );
    }

    #[test]
    fn non_file_uris_are_rejected() {
        assert!(uri_to_path("smb://server/share").is_none());
        assert!(uri_to_path("not a uri").is_none());
    }
}
