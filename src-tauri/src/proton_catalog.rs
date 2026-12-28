//! Online Proton release listing borrowed from LeyLine's `src/runners/online.rs`.
//!
//! Exposes a read-only catalog of known x86_64 Proton sources (GE-Proton, DWProton,
//! Proton-CachyOS, Proton-Wineland) and fetches releases from their GitHub/Gitea APIs.

use serde::{Deserialize, Serialize};
use std::time::Duration;

const USER_AGENT: &str = concat!("dmmgp-native/", env!("CARGO_PKG_VERSION"));
const MAX_PAGES: usize = 5;

/// Identifies a known online Proton source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProtonSourceId {
    ProtonGe,
    DwProton,
    ProtonCachyos,
    ProtonCachyosV3,
    ProtonWineland,
    ProtonWinelandV3,
    ProtonWinelandWow64,
}

impl ProtonSourceId {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::ProtonGe => "GE-Proton",
            Self::DwProton => "DWProton",
            Self::ProtonCachyos => "Proton-CachyOS",
            Self::ProtonCachyosV3 => "Proton-CachyOS (v3)",
            Self::ProtonWineland => "Proton-Wineland",
            Self::ProtonWinelandV3 => "Proton-Wineland (v3)",
            Self::ProtonWinelandWow64 => "Proton-Wineland (WoW64)",
        }
    }

    pub fn supports_preview_channel(self) -> bool {
        matches!(self, Self::ProtonCachyos | Self::ProtonCachyosV3)
    }

    fn api_url(self) -> &'static str {
        match self {
            Self::ProtonGe => {
                "https://api.github.com/repos/GloriousEggroll/proton-ge-custom/releases"
            }
            Self::DwProton => "https://dawn.wine/api/v1/repos/dawn-winery/dwproton/releases",
            Self::ProtonCachyos | Self::ProtonCachyosV3 => {
                "https://api.github.com/repos/CachyOS/proton-cachyos/releases"
            }
            Self::ProtonWineland | Self::ProtonWinelandV3 | Self::ProtonWinelandWow64 => {
                "https://api.github.com/repos/nanomatters/proton-salkim/releases"
            }
        }
    }

    fn matches_asset(self, name: &str) -> bool {
        match self {
            Self::ProtonGe => is_ge_proton_asset(name),
            Self::DwProton => is_dw_proton_asset(name),
            Self::ProtonCachyos => is_proton_cachyos_asset(name, "x86_64"),
            Self::ProtonCachyosV3 => is_proton_cachyos_asset(name, "x86_64_v3"),
            Self::ProtonWineland => is_proton_wineland_asset(name, "-x86_64.tar.xz"),
            Self::ProtonWinelandV3 => is_proton_wineland_asset(name, "-x86_64_v3.tar.xz"),
            Self::ProtonWinelandWow64 => is_proton_wineland_asset(name, "-x86_64_wow64.tar.xz"),
        }
    }

    pub fn all() -> &'static [ProtonSourceId] {
        &[
            Self::ProtonGe,
            Self::DwProton,
            Self::ProtonCachyos,
            Self::ProtonCachyosV3,
            Self::ProtonWineland,
            Self::ProtonWinelandV3,
            Self::ProtonWinelandWow64,
        ]
    }

    /// Relative directory under `<data>/runners/` (matching LeyLine's layout).
    pub fn subdir(self) -> &'static str {
        match self {
            Self::ProtonGe => "proton/ge",
            Self::DwProton => "proton/dwproton",
            Self::ProtonCachyos => "proton/cachyos",
            Self::ProtonCachyosV3 => "proton/cachyos-v3",
            Self::ProtonWineland => "proton/wineland",
            Self::ProtonWinelandV3 => "proton/wineland-v3",
            Self::ProtonWinelandWow64 => "proton/wineland-wow64",
        }
    }
}

/// Local source directories under `<data>/runners/` scanned alongside Steam Proton builds.
pub fn local_proton_scan_dirs(runners_root: &std::path::Path) -> Vec<std::path::PathBuf> {
    ProtonSourceId::all()
        .iter()
        .map(|id| runners_root.join(id.subdir()))
        .chain(std::iter::once(runners_root.join("proton/custom")))
        .collect()
}

fn is_safe_segment(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains('\0')
}

/// Download progress payload emitted while installing a Proton release.
#[derive(Debug, Clone, Serialize)]
pub struct ProtonInstallProgress {
    pub version: String,
    pub phase: String,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
}

/// Download, optionally verify SHA-256, and extract a Proton release archive into
/// `<runners_root>/<source_subdir>/<version>/` (never touching Steam's `compatibilitytools.d`).
pub async fn install_release_with_progress<F>(
    release: &ProtonRelease,
    runners_root: &std::path::Path,
    cancel: &std::sync::atomic::AtomicBool,
    mut on_progress: F,
) -> Result<std::path::PathBuf, String>
where
    F: FnMut(ProtonInstallProgress),
{
    use futures_util::StreamExt;
    use std::io::Write;
    use std::sync::atomic::Ordering;

    if !is_safe_segment(&release.version) {
        return Err(format!("Invalid release version name: {}", release.version));
    }
    if !is_safe_segment(&release.asset_name) {
        return Err(format!(
            "Invalid release asset name: {}",
            release.asset_name
        ));
    }

    let source_dir = runners_root.join(release.source.subdir());
    std::fs::create_dir_all(&source_dir).map_err(|e| e.to_string())?;
    let dest_dir = source_dir.join(&release.version);
    if dest_dir.exists() {
        return Ok(dest_dir);
    }

    let staging_root = runners_root.join(".staging");
    std::fs::create_dir_all(&staging_root).map_err(|e| e.to_string())?;
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let archive_path = staging_root.join(format!("{}-{nonce}.part", release.asset_name));
    let extract_dir = staging_root.join(format!("extract-{nonce}"));

    let cleanup = |archive: &std::path::Path, extract: &std::path::Path| {
        let _ = std::fs::remove_file(archive);
        let _ = std::fs::remove_dir_all(extract);
    };

    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .connect_timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {e}"))?;

    let mut req = client.get(&release.asset_url);
    if let Some(tok) = github_token_for(&release.asset_url) {
        req = req.bearer_auth(tok);
    }
    let resp = req
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Download request failed: {e}"))?;

    let total_bytes = resp.content_length();
    let mut downloaded_bytes = 0u64;
    let mut last_emit = std::time::Instant::now();
    on_progress(ProtonInstallProgress {
        version: release.version.clone(),
        phase: "downloading".to_string(),
        downloaded_bytes: 0,
        total_bytes,
    });

    let mut file = std::fs::File::create(&archive_path).map_err(|e| e.to_string())?;
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        if cancel.load(Ordering::Relaxed) {
            drop(file);
            cleanup(&archive_path, &extract_dir);
            return Err("Download cancelled".to_string());
        }
        let chunk = match chunk {
            Ok(bytes) => bytes,
            Err(e) => {
                cleanup(&archive_path, &extract_dir);
                return Err(format!("Download interrupted: {e}"));
            }
        };
        if let Err(e) = file.write_all(&chunk) {
            cleanup(&archive_path, &extract_dir);
            return Err(format!("Failed to write archive: {e}"));
        }
        downloaded_bytes = downloaded_bytes.saturating_add(chunk.len() as u64);
        if last_emit.elapsed() >= Duration::from_millis(120) {
            on_progress(ProtonInstallProgress {
                version: release.version.clone(),
                phase: "downloading".to_string(),
                downloaded_bytes,
                total_bytes,
            });
            last_emit = std::time::Instant::now();
        }
    }
    if let Err(e) = file.flush() {
        cleanup(&archive_path, &extract_dir);
        return Err(format!("Failed to flush archive: {e}"));
    }
    drop(file);

    if let Some(expected) = release.sha256.as_deref() {
        on_progress(ProtonInstallProgress {
            version: release.version.clone(),
            phase: "verifying".to_string(),
            downloaded_bytes,
            total_bytes,
        });
        if let Err(e) = verify_sha256_file(&archive_path, expected) {
            cleanup(&archive_path, &extract_dir);
            return Err(e);
        }
    }

    on_progress(ProtonInstallProgress {
        version: release.version.clone(),
        phase: "extracting".to_string(),
        downloaded_bytes,
        total_bytes,
    });

    let extract_res = tokio::task::spawn_blocking({
        let archive_path = archive_path.clone();
        let extract_dir = extract_dir.clone();
        let dest_dir = dest_dir.clone();
        move || -> Result<(), String> {
            std::fs::create_dir_all(&extract_dir).map_err(|e| e.to_string())?;
            let output = std::process::Command::new("tar")
                .arg("-xf")
                .arg(&archive_path)
                .arg("-C")
                .arg(&extract_dir)
                .output()
                .map_err(|e| format!("Failed to invoke tar: {e}"))?;
            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
                let detail = if stderr.is_empty() {
                    format!("exit status {}", output.status)
                } else {
                    stderr
                };
                return Err(format!("Failed to extract Proton archive: {detail}"));
            }
            let payload_dir = single_subdir_or_self(&extract_dir)?;
            if dest_dir.exists() {
                std::fs::remove_dir_all(&dest_dir).map_err(|e| e.to_string())?;
            }
            std::fs::rename(&payload_dir, &dest_dir)
                .map_err(|e| format!("Failed to move extracted Proton runner: {e}"))?;
            Ok(())
        }
    })
    .await
    .map_err(|e| e.to_string())?;

    cleanup(&archive_path, &extract_dir);
    extract_res?;
    Ok(dest_dir)
}

fn single_subdir_or_self(dir: &std::path::Path) -> Result<std::path::PathBuf, String> {
    let entries: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .collect();
    if entries.len() == 1 && entries[0].path().is_dir() {
        Ok(entries[0].path())
    } else {
        Ok(dir.to_path_buf())
    }
}

fn verify_sha256_file(path: &std::path::Path, expected_hex: &str) -> Result<(), String> {
    let output = std::process::Command::new("sha256sum")
        .arg(path)
        .output()
        .map_err(|e| format!("Failed to run sha256sum: {e}"))?;
    if !output.status.success() {
        return Err("sha256sum failed to hash the downloaded archive".to_string());
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let actual = stdout.split_whitespace().next().unwrap_or("");
    if !actual.eq_ignore_ascii_case(expected_hex) {
        return Err(format!(
            "SHA-256 mismatch: expected {expected_hex}, got {actual}"
        ));
    }
    Ok(())
}

/// Remove a locally managed Proton runner under `<runners_root>/<source_subdir>/<version>`.
pub fn remove_installed_release(
    source: ProtonSourceId,
    version: &str,
    runners_root: &std::path::Path,
) -> Result<(), String> {
    if !is_safe_segment(version) {
        return Err(format!("Refusing to remove invalid runner name: {version}"));
    }
    let target = runners_root.join(source.subdir()).join(version);
    if !target.exists() && target.symlink_metadata().is_err() {
        return Ok(());
    }
    let meta = target.symlink_metadata().map_err(|e| e.to_string())?;
    if meta.file_type().is_symlink() {
        std::fs::remove_file(&target).map_err(|e| e.to_string())
    } else {
        std::fs::remove_dir_all(&target).map_err(|e| e.to_string())
    }
}

/// Release stability channel for sources that publish both Stable and Preview builds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProtonReleaseChannel {
    #[default]
    Stable,
    Preview,
}

/// Public metadata for a known online Proton source.
#[derive(Debug, Clone, Serialize)]
pub struct ProtonSourceInfo {
    pub id: ProtonSourceId,
    pub display_name: String,
    pub supports_preview_channel: bool,
}

/// A downloadable release entry from a Proton source.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtonRelease {
    pub source: ProtonSourceId,
    pub version: String,
    pub asset_url: String,
    pub asset_name: String,
    pub sha256: Option<String>,
    pub published_at: Option<String>,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub html_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    html_url: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    digest: Option<String>,
}

fn is_ge_proton_asset(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.starts_with("ge-proton") && lower.ends_with("-x86_64.tar.gz")
}

fn is_dw_proton_asset(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    (lower.ends_with(".tar.xz") || lower.ends_with(".tar.zst") || lower.ends_with(".tar.gz"))
        && !lower.ends_with(".sig")
        && !lower.contains("checksum")
        && !lower.contains("sha256")
}

fn is_proton_wineland_asset(name: &str, arch_suffix: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.starts_with("proton-wineland-") && lower.ends_with(arch_suffix)
}

fn is_proton_cachyos_asset(name: &str, arch_tag: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.contains("proton")
        && (lower.ends_with(&format!("-{arch_tag}.tar.xz"))
            || lower.ends_with(&format!("-{arch_tag}.tar.zst")))
}

fn parse_github_sha256(digest: &str) -> Option<String> {
    let (algorithm, value) = digest.split_once(':')?;
    if algorithm != "sha256" {
        return None;
    }
    let normalized = value.trim().to_ascii_lowercase();
    (normalized.len() == 64 && normalized.bytes().all(|b| b.is_ascii_hexdigit()))
        .then_some(normalized)
}

fn parse_next_link(headers: &reqwest::header::HeaderMap) -> Option<String> {
    let link = headers.get(reqwest::header::LINK)?.to_str().ok()?;
    for part in link.split(',') {
        let mut segments = part.split(';');
        let url_part = segments.next()?.trim();
        let is_next = segments.any(|s| s.trim() == r#"rel="next""#);
        if is_next && url_part.starts_with('<') && url_part.ends_with('>') {
            return Some(url_part[1..url_part.len() - 1].to_owned());
        }
    }
    None
}

fn github_token_for(url: &str) -> Option<String> {
    if url.contains("api.github.com") {
        std::env::var("GITHUB_TOKEN")
            .ok()
            .filter(|t| !t.trim().is_empty())
    } else {
        None
    }
}

pub fn known_sources() -> Vec<ProtonSourceInfo> {
    ProtonSourceId::all()
        .iter()
        .copied()
        .map(|id| ProtonSourceInfo {
            id,
            display_name: id.display_name().to_string(),
            supports_preview_channel: id.supports_preview_channel(),
        })
        .collect()
}

pub async fn list_releases(
    source: ProtonSourceId,
    channel: ProtonReleaseChannel,
) -> Result<Vec<ProtonRelease>, String> {
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {e}"))?;

    let api_url = source.api_url();
    let token = github_token_for(api_url);
    let mut next_url = Some(format!("{api_url}?per_page=100"));
    let mut out = Vec::new();

    for _page in 0..MAX_PAGES {
        let Some(url) = next_url.take() else {
            break;
        };
        let mut req = client.get(&url);
        if let Some(ref tok) = token {
            req = req.bearer_auth(tok);
        }
        let resp = req
            .send()
            .await
            .map_err(|e| format!("Failed to fetch {url}: {e}"))?
            .error_for_status()
            .map_err(|e| format!("Request failed for {url}: {e}"))?;
        next_url = parse_next_link(resp.headers());

        let releases: Vec<GhRelease> = resp
            .json()
            .await
            .map_err(|e| format!("Failed to decode releases JSON for {url}: {e}"))?;
        if releases.is_empty() {
            break;
        }

        for r in releases {
            if r.draft {
                continue;
            }
            if source.supports_preview_channel() {
                let want_preview = channel == ProtonReleaseChannel::Preview;
                if r.prerelease != want_preview {
                    continue;
                }
            } else if r.prerelease {
                continue;
            }
            for asset in &r.assets {
                if source.matches_asset(&asset.name) {
                    out.push(ProtonRelease {
                        source,
                        version: r.tag_name.clone(),
                        asset_url: asset.browser_download_url.clone(),
                        asset_name: asset.name.clone(),
                        sha256: asset.digest.as_deref().and_then(parse_github_sha256),
                        published_at: r.published_at.clone(),
                        body: r.body.clone().filter(|b| !b.trim().is_empty()),
                        html_url: r.html_url.clone().filter(|u| !u.trim().is_empty()),
                    });
                    break;
                }
            }
        }
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_sources_lists_all_proton_variants() {
        let sources = known_sources();
        assert_eq!(sources.len(), 7);
        assert!(sources.iter().any(|s| s.id == ProtonSourceId::ProtonGe));
        assert!(sources.iter().any(|s| s.id == ProtonSourceId::DwProton));
        assert!(
            sources
                .iter()
                .any(|s| s.id == ProtonSourceId::ProtonCachyos && s.supports_preview_channel)
        );
    }

    #[test]
    fn asset_filters_select_x86_64_archives_only() {
        assert!(is_ge_proton_asset("GE-Proton10-1-x86_64.tar.gz"));
        assert!(!is_ge_proton_asset("GE-Proton10-1-aarch64.tar.gz"));
        assert!(is_dw_proton_asset("dwproton-10.0.tar.xz"));
        assert!(!is_dw_proton_asset("dwproton-10.0.tar.xz.sha256"));
        assert!(is_proton_cachyos_asset(
            "proton-cachyos-10.0-slr-x86_64.tar.xz",
            "x86_64"
        ));
        assert!(is_proton_cachyos_asset(
            "proton-cachyos-10.0-slr-x86_64_v3.tar.zst",
            "x86_64_v3"
        ));
        assert!(!is_proton_cachyos_asset(
            "proton-cachyos-10.0-slr-aarch64.tar.xz",
            "x86_64"
        ));
        assert!(is_proton_wineland_asset(
            "proton-wineland-10.0-x86_64.tar.xz",
            "-x86_64.tar.xz"
        ));
        assert!(is_proton_wineland_asset(
            "proton-wineland-10.0-x86_64_wow64.tar.xz",
            "-x86_64_wow64.tar.xz"
        ));
    }

    #[test]
    fn github_sha256_digest_parser_validates_format() {
        let valid = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        assert_eq!(
            parse_github_sha256(valid),
            Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string())
        );
        assert_eq!(parse_github_sha256("sha512:abcd"), None);
        assert_eq!(parse_github_sha256("sha256:short"), None);
    }

    #[test]
    fn next_link_parser_extracts_pagination_url() {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            reqwest::header::LINK,
            reqwest::header::HeaderValue::from_static(
                r#"<https://api.github.com/repos/a/b/releases?page=2>; rel="next", <https://api.github.com/repos/a/b/releases?page=5>; rel="last""#,
            ),
        );
        assert_eq!(
            parse_next_link(&headers),
            Some("https://api.github.com/repos/a/b/releases?page=2".to_string())
        );
    }

    #[test]
    fn local_proton_scan_dirs_live_under_runners_root() {
        let root = std::path::Path::new("/data/runners");
        let dirs = local_proton_scan_dirs(root);
        assert!(dirs.contains(&root.join("proton/ge")));
        assert!(dirs.contains(&root.join("proton/dwproton")));
        assert!(dirs.contains(&root.join("proton/cachyos")));
        assert!(dirs.contains(&root.join("proton/custom")));
        assert!(is_safe_segment("GE-Proton10-1"));
        assert!(!is_safe_segment("../escape"));
        assert!(!is_safe_segment("a/b"));
    }
}
