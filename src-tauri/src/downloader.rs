use crate::dmm_api::{ManifestData, ManifestFile};
use futures_util::StreamExt;
use md5::{Digest, Md5};
use std::collections::VecDeque;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use tauri::{AppHandle, Emitter};

/// Suffix used while a file is being written. A finished file only appears under its real name
/// after the size (and, where the manifest has one, the hash) checked out, so an interrupted run
/// can never leave a truncated file that a later install would trust.
pub const PART_SUFFIX: &str = ".dmm-part";

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct DownloadProgress {
    pub product_id: String,
    pub title: String,
    pub current_file: String,
    pub current_file_index: usize,
    pub total_files: usize,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percentage: f64,
    pub speed_mbps: f64,
    pub is_paused: bool,
    pub is_finished: bool,
    pub error: Option<String>,
    /// `downloading` | `paused` | `finished` | `cancelled` | `failed`. The status text shown in
    /// the docked bar is translated by the UI, so the backend never ships Japanese display
    /// strings; a `failed` event carries the technical reason in `error`.
    #[serde(default)]
    pub status: String,
}

impl DownloadProgress {
    #[allow(clippy::too_many_arguments)]
    fn new(
        product_id: &str,
        title: &str,
        current_file: &str,
        current_file_index: usize,
        total_files: usize,
        downloaded_bytes: u64,
        total_bytes: u64,
        speed_mbps: f64,
        is_paused: bool,
        is_finished: bool,
        status: &str,
        error: Option<String>,
    ) -> Self {
        let percentage = if total_bytes > 0 {
            (downloaded_bytes as f64 / total_bytes as f64) * 100.0
        } else {
            0.0
        };
        DownloadProgress {
            product_id: product_id.to_string(),
            title: title.to_string(),
            current_file: current_file.to_string(),
            current_file_index,
            total_files,
            downloaded_bytes,
            total_bytes,
            percentage: percentage.min(100.0),
            speed_mbps,
            is_paused,
            is_finished,
            error,
            status: status.to_string(),
        }
    }
}

/// Terminal state of an install run; cancellation is a normal outcome, not an error.
pub enum DownloadOutcome {
    Finished,
    Cancelled,
}

/// The event a cancelled run leaves behind, shared by the queued-cancel path in `lib.rs`.
pub fn cancelled_progress(
    product_id: &str,
    title: &str,
    total_bytes: u64,
    total_files: usize,
) -> DownloadProgress {
    DownloadProgress::new(
        product_id,
        title,
        "",
        total_files,
        total_files,
        0,
        total_bytes,
        0.0,
        false,
        true,
        "cancelled",
        None,
    )
}

/// The event a failed run leaves behind: the dock keeps the row, shows the reason and offers
/// 再試行 instead of silently dropping an install that never arrived.
pub fn failed_progress(
    product_id: &str,
    title: &str,
    total_bytes: u64,
    total_files: usize,
    error: String,
) -> DownloadProgress {
    DownloadProgress::new(
        product_id,
        title,
        "",
        total_files,
        total_files,
        0,
        total_bytes,
        0.0,
        false,
        true,
        "failed",
        Some(error),
    )
}

fn part_path(dest: &Path) -> PathBuf {
    PathBuf::from(format!("{}{}", dest.to_string_lossy(), PART_SUFFIX))
}

pub(crate) fn normalize_local_path(local_path: &str) -> Result<(PathBuf, String), String> {
    let normalized = local_path.replace('\\', "/");
    let relative = normalized.trim_start_matches('/');
    let bytes = relative.as_bytes();
    if relative.is_empty()
        || bytes.contains(&0)
        || (bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':')
    {
        return Err(format!("Invalid manifest local path: {local_path}"));
    }

    let path = Path::new(relative);
    if path
        .components()
        .any(|component| !matches!(component, std::path::Component::Normal(_)))
    {
        return Err(format!("Invalid manifest local path: {local_path}"));
    }
    Ok((path.to_path_buf(), relative.to_string()))
}

fn safe_destination(root: &Path, relative_path: &Path) -> Result<PathBuf, String> {
    let mut destination = root.to_path_buf();
    let components: Vec<_> = relative_path.components().collect();
    for (index, component) in components.iter().enumerate() {
        let std::path::Component::Normal(name) = component else {
            return Err(format!(
                "Invalid manifest local path: {}",
                relative_path.display()
            ));
        };
        destination.push(name);
        let is_file = index + 1 == components.len();
        match fs::symlink_metadata(&destination) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(format!(
                    "Manifest path contains a symbolic link: {}",
                    destination.display()
                ));
            }
            Ok(metadata) if !is_file && !metadata.is_dir() => {
                return Err(format!(
                    "Manifest path parent is not a directory: {}",
                    destination.display()
                ));
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound && !is_file => {
                fs::create_dir(&destination).map_err(|error| {
                    format!(
                        "Could not create manifest path directory {}: {error}",
                        destination.display()
                    )
                })?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(format!(
                    "Could not inspect manifest path {}: {error}",
                    destination.display()
                ));
            }
        }
    }
    Ok(destination)
}

fn reject_symlink(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => Err(format!(
            "Download path is a symbolic link: {}",
            path.display()
        )),
        Ok(_) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("Could not inspect {}: {error}", path.display())),
    }
}

fn open_part(path: &Path, append: bool) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true);
    if append {
        options.append(true);
    } else {
        options.create(true).truncate(true);
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW);
    }
    options.open(path)
}

/// Every file below `root`, used by the cancellation cleanup.
fn collect_files(root: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            collect_files(&path, out);
        } else {
            out.push(path);
        }
    }
}

fn remove_empty_dirs(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            remove_empty_dirs(&path);
            // Fails (and is skipped) when the folder still holds files, which is what we want.
            let _ = fs::remove_dir(&path);
        }
    }
}

/// Cancel cleanup: partial downloads always go. A run that started in an empty folder also takes
/// the files it already wrote with it, so cancelling a fresh install does not leave a half-game
/// behind; an update or repair keeps the installed files and only loses its `.dmm-part` files.
fn cleanup_after_cancel(target_dir: &Path, written: &[PathBuf], started_empty: bool) {
    let mut files = Vec::new();
    collect_files(target_dir, &mut files);
    for file in &files {
        if file.to_string_lossy().ends_with(PART_SUFFIX) {
            let _ = fs::remove_file(file);
        }
    }
    if started_empty {
        for file in written {
            let _ = fs::remove_file(file);
        }
        remove_empty_dirs(target_dir);
        // The game folder itself existed only for this install; once its subtree is gone, take
        // it too so cancelling a fresh download leaves nothing behind. `remove_dir` refuses a
        // folder that still holds anything, which is the guard we want.
        let _ = fs::remove_dir(target_dir);
    }
}

fn hash_file(path: &Path) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let mut hasher = Md5::new();
    std::io::copy(&mut file, &mut hasher).ok()?;
    Some(format!("{:x}", hasher.finalize()))
}

pub struct Downloader;

/// Interleave small files with large ones so completed-file count stays roughly aligned with
/// byte progress, without changing the manifest's download concurrency.
fn smooth_file_order(files: &[ManifestFile]) -> Vec<usize> {
    let mut largest_first: VecDeque<usize> = (0..files.len()).collect();
    largest_first
        .make_contiguous()
        .sort_by_key(|&index| (std::cmp::Reverse(files[index].size), index));

    let total_bytes = files.iter().fold(0u128, |total, file| {
        total.saturating_add(u128::from(file.size))
    });
    let file_count = files.len() as u128;
    let mut ordered = Vec::with_capacity(files.len());
    let mut downloaded_bytes = 0u128;

    while !largest_first.is_empty() {
        let next_file_count = ordered.len() as u128;
        let bytes_are_behind = downloaded_bytes.saturating_mul(file_count)
            <= next_file_count.saturating_mul(total_bytes);
        let index = if bytes_are_behind {
            largest_first.pop_front().expect("the list is not empty")
        } else {
            largest_first.pop_back().expect("the list is not empty")
        };
        downloaded_bytes = downloaded_bytes.saturating_add(u128::from(files[index].size));
        ordered.push(index);
    }

    ordered
}

fn emit_progress(app: Option<&AppHandle>, event: &str, progress: DownloadProgress) {
    if let Some(app) = app {
        let _ = app.emit(event, progress);
    }
}

impl Downloader {
    // Positional launch/download arguments mirror the Tauri command surface; grouping them
    // into a struct would just move the same parameters one level down.
    #[allow(clippy::too_many_arguments)]
    pub async fn download_game(
        app: Option<AppHandle>,
        product_id: String,
        title: String,
        target_dir: PathBuf,
        manifest: ManifestData,
        sign: String,
        relaxed_verification: bool,
        speed_limit_kbps: u64,
        is_paused: Arc<AtomicBool>,
        is_cancelled: Arc<AtomicBool>,
    ) -> Result<DownloadOutcome, String> {
        let _parts_guard = crate::storage::lock_download_parts().await;
        // Whether this folder was empty before the run decides what cancellation may delete.
        let started_empty = match fs::read_dir(&target_dir) {
            Ok(mut entries) => entries
                .next()
                .transpose()
                .map_err(|error| format!("Could not inspect install directory: {error}"))?
                .is_none(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => true,
            Err(error) => return Err(format!("Could not inspect install directory: {error}")),
        };
        fs::create_dir_all(&target_dir)
            .map_err(|error| format!("Could not create install directory: {error}"))?;
        let install_root = fs::canonicalize(&target_dir)
            .map_err(|error| format!("Could not resolve install directory: {error}"))?;

        // Parse sign cookies / parameters
        let mut sign_params = Vec::new();
        for part in sign.split(';') {
            let trimmed = part.trim();
            if let Some((k, v)) = trimmed.split_once('=') {
                let clean_key = match k {
                    "CloudFront-Policy" => "Policy",
                    "CloudFront-Signature" => "Signature",
                    "CloudFront-Key-Pair-Id" => "Key-Pair-Id",
                    other => other,
                };
                sign_params.push((clean_key.to_string(), v.to_string()));
            }
        }

        let total_bytes: u64 = manifest.file_list.iter().map(|f| f.size).sum();
        let total_files = manifest.file_list.len();
        let mut downloaded_bytes: u64 = 0;
        let mut written: Vec<PathBuf> = Vec::new();

        let client = reqwest::Client::new();
        let start_time = Instant::now();
        let mut last_emit = Instant::now();

        let file_order = smooth_file_order(&manifest.file_list);
        for (idx, file_index) in file_order.into_iter().enumerate() {
            let file_meta = &manifest.file_list[file_index];
            // Check cancellation before each file
            if is_cancelled.load(Ordering::Relaxed) {
                cleanup_after_cancel(&target_dir, &written, started_empty);
                emit_progress(
                    app.as_ref(),
                    "download-progress",
                    DownloadProgress::new(
                        &product_id,
                        &title,
                        "",
                        idx,
                        total_files,
                        downloaded_bytes,
                        total_bytes,
                        0.0,
                        false,
                        true,
                        "cancelled",
                        None,
                    ),
                );
                return Ok(DownloadOutcome::Cancelled);
            }

            // Local destination path
            let (relative_path, clean_local) = normalize_local_path(&file_meta.local_path)?;
            let dest_path = safe_destination(&install_root, &relative_path)?;
            reject_symlink(&dest_path)?;
            let part = part_path(&dest_path);
            reject_symlink(&part)?;

            // Handle force delete: only delete if relaxed_verification is FALSE
            if file_meta.force_delete_flg && dest_path.exists() && !relaxed_verification {
                let _ = fs::remove_file(&dest_path);
            }

            // Check if file already exists
            if dest_path.exists() {
                let local_len = dest_path.metadata().map(|m| m.len()).unwrap_or(0);

                if relaxed_verification {
                    // Relaxed verification: if file exists and has size > 0, consider it verified!
                    // This protects translations, modded unity assets, uncensor patches, custom configs
                    if local_len > 0 {
                        downloaded_bytes += file_meta.size;
                        let elapsed = start_time.elapsed().as_secs_f64().max(0.1);
                        let speed = (downloaded_bytes as f64 / 1_000_000.0) / elapsed;
                        emit_progress(
                            app.as_ref(),
                            "download-progress",
                            DownloadProgress::new(
                                &product_id,
                                &title,
                                &clean_local,
                                idx + 1,
                                total_files,
                                downloaded_bytes,
                                total_bytes,
                                speed,
                                false,
                                false,
                                "downloading",
                                None,
                            ),
                        );
                        continue;
                    }
                } else if file_meta.check_hash_flg {
                    // Strict verification (update mode)
                    if let Some(hash_str) = hash_file(&dest_path)
                        && hash_str.eq_ignore_ascii_case(&file_meta.hash)
                    {
                        downloaded_bytes += file_meta.size;
                        continue;
                    }
                } else if local_len == file_meta.size {
                    // Update mode without a hash: an unchanged size is the only cheap check,
                    // and re-downloading every large unhashed file would defeat updates.
                    downloaded_bytes += file_meta.size;
                    continue;
                }
            }

            // Resume: a `.dmm-part` left by an interrupted run is continued with a Range request
            // instead of being thrown away.
            let mut resume_from: u64 = 0;
            if let Ok(meta) = fs::symlink_metadata(&part) {
                resume_from = meta.len();
                if resume_from > file_meta.size {
                    let _ = fs::remove_file(&part);
                    resume_from = 0;
                } else if file_meta.size > 0 && resume_from == file_meta.size {
                    // The bytes were all there; only the rename was lost.
                    let _ = fs::rename(&part, &dest_path);
                    written.push(dest_path.clone());
                    downloaded_bytes += file_meta.size;
                    continue;
                }
            }

            // Construct CDN file URL
            let mut file_url = format!(
                "{}/{}",
                manifest.domain.trim_end_matches('/'),
                file_meta.path.trim_start_matches('/')
            );
            if !sign_params.is_empty() {
                let query = sign_params
                    .iter()
                    .map(|(k, v)| format!("{}={}", k, v))
                    .collect::<Vec<_>>()
                    .join("&");
                file_url = format!("{}?{}", file_url, query);
            }

            let mut request = client.get(&file_url);
            if resume_from > 0 {
                request = request.header(reqwest::header::RANGE, format!("bytes={}-", resume_from));
            }
            let mut resp = request
                .send()
                .await
                .map_err(|e| format!("Failed to download {}: {}", clean_local, e))?;

            // A range the CDN no longer serves (expired signature, changed object) means the
            // partial file cannot be trusted; start it over instead of failing the install.
            if resp.status() == reqwest::StatusCode::RANGE_NOT_SATISFIABLE {
                let _ = fs::remove_file(&part);
                resume_from = 0;
                resp = client
                    .get(&file_url)
                    .send()
                    .await
                    .map_err(|e| format!("Failed to download {}: {}", clean_local, e))?;
            }

            // A 200 answer to a Range request means the server ignored it; append would corrupt.
            let appending =
                resume_from > 0 && resp.status() == reqwest::StatusCode::PARTIAL_CONTENT;
            if resume_from > 0 && !appending {
                resume_from = 0;
            }
            downloaded_bytes += resume_from;

            let mut stream = resp.bytes_stream();
            let mut file = if appending {
                open_part(&part, true)
                    .map_err(|e| format!("Failed to create {}: {}", clean_local, e))?
            } else {
                open_part(&part, false)
                    .map_err(|e| format!("Failed to create {}: {}", clean_local, e))?
            };
            let mut hasher = Md5::new();
            let mut throttle_start = Instant::now();
            let mut throttle_bytes = 0u64;

            while let Some(chunk_res) = stream.next().await {
                if is_cancelled.load(Ordering::Relaxed) {
                    drop(file);
                    cleanup_after_cancel(&target_dir, &written, started_empty);
                    emit_progress(
                        app.as_ref(),
                        "download-progress",
                        DownloadProgress::new(
                            &product_id,
                            &title,
                            "",
                            idx,
                            total_files,
                            downloaded_bytes,
                            total_bytes,
                            0.0,
                            false,
                            true,
                            "cancelled",
                            None,
                        ),
                    );
                    return Ok(DownloadOutcome::Cancelled);
                }

                while is_paused.load(Ordering::Relaxed) {
                    emit_progress(
                        app.as_ref(),
                        "download-progress",
                        DownloadProgress::new(
                            &product_id,
                            &title,
                            &clean_local,
                            idx + 1,
                            total_files,
                            downloaded_bytes,
                            total_bytes,
                            0.0,
                            true,
                            false,
                            "paused",
                            None,
                        ),
                    );
                    tokio::time::sleep(tokio::time::Duration::from_millis(300)).await;
                    if is_cancelled.load(Ordering::Relaxed) {
                        drop(file);
                        cleanup_after_cancel(&target_dir, &written, started_empty);
                        emit_progress(
                            app.as_ref(),
                            "download-progress",
                            DownloadProgress::new(
                                &product_id,
                                &title,
                                "",
                                idx,
                                total_files,
                                downloaded_bytes,
                                total_bytes,
                                0.0,
                                false,
                                true,
                                "cancelled",
                                None,
                            ),
                        );
                        return Ok(DownloadOutcome::Cancelled);
                    }
                    throttle_start = Instant::now();
                    throttle_bytes = 0;
                }

                let chunk =
                    chunk_res.map_err(|e| format!("Chunk error for {}: {}", clean_local, e))?;
                // Only a from-scratch stream can be hashed incrementally; a resumed one is
                // hashed from disk once it is complete.
                if file_meta.check_hash_flg && !relaxed_verification && resume_from == 0 {
                    hasher.update(&chunk);
                }
                file.write_all(&chunk)
                    .map_err(|e| format!("Write error for {}: {}", clean_local, e))?;

                downloaded_bytes += chunk.len() as u64;
                if speed_limit_kbps > 0 {
                    throttle_bytes += chunk.len() as u64;
                    let max_bytes_per_sec = (speed_limit_kbps * 1024) as f64;
                    let expected_secs = throttle_bytes as f64 / max_bytes_per_sec;
                    let elapsed_secs = throttle_start.elapsed().as_secs_f64();
                    if expected_secs > elapsed_secs {
                        let wait = (expected_secs - elapsed_secs).min(2.0);
                        tokio::time::sleep(tokio::time::Duration::from_secs_f64(wait)).await;
                    }
                    if throttle_start.elapsed().as_secs() >= 5 {
                        throttle_start = Instant::now();
                        throttle_bytes = 0;
                    }
                }

                if last_emit.elapsed().as_millis() > 150 {
                    let elapsed = start_time.elapsed().as_secs_f64().max(0.1);
                    let speed = (downloaded_bytes as f64 / 1_000_000.0) / elapsed;
                    emit_progress(
                        app.as_ref(),
                        "download-progress",
                        DownloadProgress::new(
                            &product_id,
                            &title,
                            &clean_local,
                            idx + 1,
                            total_files,
                            downloaded_bytes,
                            total_bytes,
                            speed,
                            false,
                            false,
                            "downloading",
                            None,
                        ),
                    );
                    last_emit = Instant::now();
                }
            }

            drop(file);

            // Size guard: a short or long file is corrupt and must not be renamed into place.
            let written_len = part.metadata().map(|m| m.len()).unwrap_or(0);
            if file_meta.size > 0 && written_len != file_meta.size {
                let _ = fs::remove_file(&part);
                return Err(format!(
                    "Size mismatch for {}: expected {}, got {}",
                    clean_local, file_meta.size, written_len
                ));
            }

            // In strict mode only, check hash — from disk when the stream was resumed.
            if file_meta.check_hash_flg && !relaxed_verification {
                let computed_hash = if resume_from > 0 {
                    let digested = hash_file(&part).unwrap_or_default();
                    // Keep the incremental hasher consumed, without reading it twice.
                    let _ = hasher.finalize();
                    digested
                } else {
                    format!("{:x}", hasher.finalize())
                };
                if !computed_hash.eq_ignore_ascii_case(&file_meta.hash) {
                    let _ = fs::remove_file(&part);
                    return Err(format!(
                        "Hash mismatch for {}: expected {}, got {}",
                        clean_local, file_meta.hash, computed_hash
                    ));
                }
            }

            fs::rename(&part, &dest_path)
                .map_err(|e| format!("Failed to finalise {}: {}", clean_local, e))?;
            written.push(dest_path.clone());
        }

        // Completion event
        emit_progress(
            app.as_ref(),
            "download-progress",
            DownloadProgress::new(
                &product_id,
                &title,
                "",
                total_files,
                total_files,
                total_bytes,
                total_bytes,
                0.0,
                false,
                true,
                "finished",
                None,
            ),
        );

        Ok(DownloadOutcome::Finished)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::TcpListener;
    use tokio::task::JoinHandle;

    fn manifest_file(size: u64) -> ManifestFile {
        ManifestFile {
            path: String::new(),
            local_path: String::new(),
            size,
            hash: String::new(),
            check_hash_flg: true,
            force_delete_flg: false,
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "dmmgp-native-cleanup-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch dir");
        dir
    }

    async fn mock_file_server(
        body: Vec<u8>,
    ) -> (
        String,
        JoinHandle<String>,
        tokio::sync::oneshot::Receiver<()>,
    ) {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind local mock server");
        let address = listener.local_addr().expect("local server address");
        let (request_received, request_started) = tokio::sync::oneshot::channel();
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.expect("accept local request");
            let mut request = String::new();
            {
                let mut reader = BufReader::new(&mut stream);
                let mut line = String::new();
                while reader
                    .read_line(&mut line)
                    .await
                    .expect("read local request")
                    > 0
                {
                    if line == "\r\n" {
                        break;
                    }
                    request.push_str(&line);
                    line.clear();
                }
            }
            let _ = request_received.send(());

            let range = request.lines().find_map(|line| {
                let (name, value) = line.split_once(':')?;
                name.eq_ignore_ascii_case("range")
                    .then(|| value.trim().to_string())
            });
            let (status, response_body, range_header) = if let Some(range) = range {
                let start: usize = range
                    .strip_prefix("bytes=")
                    .and_then(|value| value.strip_suffix('-'))
                    .expect("well-formed Range request")
                    .parse()
                    .expect("numeric Range offset");
                (
                    "206 Partial Content",
                    body[start..].to_vec(),
                    format!(
                        "Content-Range: bytes {}-{}/{}\r\n",
                        start,
                        body.len() - 1,
                        body.len()
                    ),
                )
            } else {
                ("200 OK", body, String::new())
            };
            let headers = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\n{range_header}Connection: close\r\n\r\n",
                response_body.len()
            );
            stream
                .write_all(headers.as_bytes())
                .await
                .expect("write local response headers");
            stream
                .write_all(&response_body)
                .await
                .expect("write local response body");
            request
        });

        (format!("http://{address}"), server, request_started)
    }

    fn download_manifest(domain: String, data: &[u8], expected_hash: String) -> ManifestData {
        ManifestData {
            domain,
            file_list: vec![ManifestFile {
                path: "game.bin".to_string(),
                local_path: "game.bin".to_string(),
                size: data.len() as u64,
                hash: expected_hash,
                check_hash_flg: true,
                force_delete_flg: false,
            }],
        }
    }

    async fn download_from_mock(
        target: PathBuf,
        manifest: ManifestData,
    ) -> Result<DownloadOutcome, String> {
        download_with_controls(
            target,
            manifest,
            Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicBool::new(false)),
        )
        .await
    }

    async fn download_with_controls(
        target: PathBuf,
        manifest: ManifestData,
        is_paused: Arc<AtomicBool>,
        is_cancelled: Arc<AtomicBool>,
    ) -> Result<DownloadOutcome, String> {
        Downloader::download_game(
            None,
            "test-game".to_string(),
            "Test Game".to_string(),
            target,
            manifest,
            String::new(),
            false,
            0,
            is_paused,
            is_cancelled,
        )
        .await
    }

    #[test]
    fn cancelling_a_fresh_install_removes_its_folder() {
        let root = scratch("fresh");
        let game = root.join("Game");
        fs::create_dir_all(game.join("data/bin")).expect("game dirs");
        let written = game.join("data/bin/game.exe");
        fs::write(&written, b"binary").expect("written file");
        let part = game.join("data/bin/pack.bin.dmm-part");
        fs::write(&part, b"partial").expect("part file");

        cleanup_after_cancel(&game, std::slice::from_ref(&written), true);

        assert!(!part.exists(), "partial download must be removed");
        assert!(
            !game.exists(),
            "the install folder itself must go once its subtree is empty"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn cancelling_an_update_keeps_the_installed_files() {
        let root = scratch("update");
        let game = root.join("Game");
        fs::create_dir_all(&game).expect("game dir");
        let installed = game.join("game.exe");
        fs::write(&installed, b"installed").expect("installed file");
        let part = game.join("pack.bin.dmm-part");
        fs::write(&part, b"partial").expect("part file");

        cleanup_after_cancel(&game, &[], false);

        assert!(installed.exists(), "an update keeps the installed build");
        assert!(!part.exists(), "but its partial files are still removed");
        assert!(game.exists(), "and its folder stays");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn smooth_file_order_interleaves_small_files_with_large_ones() {
        let files = [100, 90, 80, 1].map(manifest_file);

        assert_eq!(smooth_file_order(&files), vec![0, 3, 1, 2]);
    }

    #[test]
    fn smooth_file_order_handles_empty_and_zero_byte_manifests() {
        assert!(smooth_file_order(&[]).is_empty());

        let files = [0, 0, 0].map(manifest_file);
        assert_eq!(smooth_file_order(&files), vec![0, 1, 2]);
    }

    #[tokio::test]
    async fn downloads_and_verifies_a_file_from_a_local_server() {
        let root = scratch("http-success");
        let target = root.join("Game");
        let data = b"verified game payload".to_vec();
        let hash = format!("{:x}", Md5::digest(&data));
        let (domain, server, _request_received) = mock_file_server(data.clone()).await;

        let result =
            download_from_mock(target.clone(), download_manifest(domain, &data, hash)).await;

        assert!(matches!(result, Ok(DownloadOutcome::Finished)));
        assert_eq!(
            fs::read(target.join("game.bin")).expect("downloaded file"),
            data
        );
        assert!(!part_path(&target.join("game.bin")).exists());
        assert!(
            server
                .await
                .expect("mock server completed")
                .starts_with("GET /game.bin ")
        );
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn resumes_a_partial_file_with_a_range_request() {
        let root = scratch("http-resume");
        let target = root.join("Game");
        fs::create_dir_all(&target).expect("install directory");
        let data = b"resumable payload".to_vec();
        let partial_length = 7;
        fs::write(part_path(&target.join("game.bin")), &data[..partial_length])
            .expect("partial download");
        let hash = format!("{:x}", Md5::digest(&data));
        let (domain, server, _request_received) = mock_file_server(data.clone()).await;

        let result =
            download_from_mock(target.clone(), download_manifest(domain, &data, hash)).await;

        assert!(matches!(result, Ok(DownloadOutcome::Finished)));
        assert_eq!(
            fs::read(target.join("game.bin")).expect("resumed file"),
            data
        );
        assert!(
            server
                .await
                .expect("mock server completed")
                .lines()
                .any(|line| {
                    line.split_once(':').is_some_and(|(name, value)| {
                        name.eq_ignore_ascii_case("range")
                            && value.trim() == format!("bytes={partial_length}-")
                    })
                })
        );
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn rejects_a_download_with_the_wrong_hash() {
        let root = scratch("http-bad-hash");
        let target = root.join("Game");
        let data = b"untrusted payload".to_vec();
        let (domain, server, _request_received) = mock_file_server(data.clone()).await;

        let result = download_from_mock(
            target.clone(),
            download_manifest(domain, &data, "wrong".into()),
        )
        .await;

        assert!(result.is_err());
        assert!(!target.join("game.bin").exists());
        assert!(!part_path(&target.join("game.bin")).exists());
        server.await.expect("mock server completed");
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn rejects_a_download_with_the_wrong_size() {
        let root = scratch("http-bad-size");
        let target = root.join("Game");
        let data = b"unexpected size".to_vec();
        let hash = format!("{:x}", Md5::digest(&data));
        let (domain, server, _request_received) = mock_file_server(data.clone()).await;
        let mut manifest = download_manifest(domain, &data, hash);
        manifest.file_list[0].size += 1;

        let result = download_from_mock(target.clone(), manifest).await;

        assert!(result.is_err());
        assert!(!target.join("game.bin").exists());
        assert!(!part_path(&target.join("game.bin")).exists());
        server.await.expect("mock server completed");
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn pause_holds_a_download_until_resumed() {
        let root = scratch("http-pause");
        let target = root.join("Game");
        let data = b"paused payload".to_vec();
        let hash = format!("{:x}", Md5::digest(&data));
        let (domain, server, request_received) = mock_file_server(data.clone()).await;
        let is_paused = Arc::new(AtomicBool::new(true));
        let mut task = tokio::spawn(download_with_controls(
            target.clone(),
            download_manifest(domain, &data, hash),
            is_paused.clone(),
            Arc::new(AtomicBool::new(false)),
        ));

        request_received
            .await
            .expect("download request reached server");
        assert!(
            tokio::time::timeout(std::time::Duration::from_millis(50), &mut task)
                .await
                .is_err(),
            "paused download should remain pending"
        );
        is_paused.store(false, Ordering::Relaxed);

        assert!(matches!(
            task.await.expect("download task completed"),
            Ok(DownloadOutcome::Finished)
        ));
        assert_eq!(
            fs::read(target.join("game.bin")).expect("downloaded file"),
            data
        );
        server.await.expect("mock server completed");
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn cancelling_a_paused_download_removes_the_fresh_install() {
        let root = scratch("http-cancel");
        let target = root.join("Game");
        let data = b"cancelled payload".to_vec();
        let hash = format!("{:x}", Md5::digest(&data));
        let (domain, server, request_received) = mock_file_server(data.clone()).await;
        let is_paused = Arc::new(AtomicBool::new(true));
        let is_cancelled = Arc::new(AtomicBool::new(false));
        let task = tokio::spawn(download_with_controls(
            target.clone(),
            download_manifest(domain, &data, hash),
            is_paused,
            is_cancelled.clone(),
        ));

        request_received
            .await
            .expect("download request reached server");
        is_cancelled.store(true, Ordering::Relaxed);

        assert!(matches!(
            task.await.expect("download task completed"),
            Ok(DownloadOutcome::Cancelled)
        ));
        assert!(
            !target.exists(),
            "cancelling a fresh download removes its partial install"
        );
        server.await.expect("mock server completed");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn manifest_paths_are_relative_to_the_install_root() {
        let (path, clean) = normalize_local_path(r"\data\game.exe").expect("valid service path");
        assert_eq!(path, PathBuf::from("data/game.exe"));
        assert_eq!(clean, "data/game.exe");
        assert!(normalize_local_path("../outside").is_err());
        assert!(normalize_local_path(r"data\..\outside").is_err());
        assert!(normalize_local_path("/../outside").is_err());
        assert!(normalize_local_path(r"C:\outside").is_err());
        assert!(normalize_local_path("").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn manifest_paths_reject_symlinked_parents() {
        let root = scratch("symlink");
        let outside = root.join("outside");
        let install = root.join("install");
        fs::create_dir_all(&outside).expect("outside dir");
        fs::create_dir_all(&install).expect("install dir");

        std::os::unix::fs::symlink(&outside, install.join("linked")).expect("symlink");

        let result = safe_destination(&install, Path::new("linked/file.bin"));
        assert!(result.is_err());
        assert!(!outside.join("file.bin").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn cancellation_does_not_follow_symlinked_directories() {
        let root = scratch("cancel-symlink");
        let game = root.join("Game");
        let outside = root.join("outside");
        fs::create_dir_all(&game).expect("game dir");
        fs::create_dir_all(&outside).expect("outside dir");
        let part = outside.join("outside.dmm-part");
        fs::write(&part, b"partial").expect("outside partial");
        std::os::unix::fs::symlink(&outside, game.join("linked")).expect("symlink");

        cleanup_after_cancel(&game, &[], true);

        assert!(
            part.exists(),
            "cleanup must not traverse symlinked directories"
        );
        let _ = fs::remove_dir_all(&root);
    }
}
