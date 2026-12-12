//! Bounded, user-initiated local file finder.
//! Folder selection is performed by the native OS dialog; no path is accepted from the webview.
//! Search is read-only. PDF text is extracted only in the existing resource-limited worker.

use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;
use tokio_util::sync::CancellationToken;
use tokio_util::sync::CancellationToken;

const MAX_DEPTH: usize = 6;
const MAX_ENTRIES: usize = 5_000;
const MAX_MATCHES: usize = 250;
const MAX_TEXT_FILE_BYTES: u64 = 2 * 1024 * 1024;
const MAX_TEXT_TOTAL_BYTES: u64 = 256 * 1024 * 1024;
const MAX_PDF_BYTES: u64 = 10 * 1024 * 1024;
const MAX_PDF_FILES: usize = 20;
const MAX_PDF_TOTAL_BYTES: u64 = 128 * 1024 * 1024;

/// Records a PDF text-search outcome without treating an extraction error as a negative match.
fn record_pdf_search_result(
    extraction: Result<String, String>,
    query: &str,
    matched_in: &mut Vec<String>,
    match_preview: &mut Option<String>,
    incomplete: &mut bool,
) {
    match extraction {
        Ok(text) => {
            if let Some(preview) = match_preview_for(&text, query) {
                matched_in.push("PDF text (isolated worker)".to_string());
                *match_preview = Some(preview);
            }
        }
        Err(_) => *incomplete = true,
    }
}

/// Returns a bounded, lowercase excerpt around the first exact phrase match.
/// Lowercasing both values keeps matching consistent with the search operation.
fn match_preview_for(content: &str, query: &str) -> Option<String> {
    let query = query.to_lowercase();
    if query.is_empty() { return None; }
    // Unicode lowercase conversion can expand one source character into multiple
    // normalized characters. Map normalized characters back to original offsets.
    // Use whole-string lowercasing so context-sensitive mappings (such as Greek
    // final sigma) match the query normalization. Per-character lowercase output
    // still supplies the expansion-aware map back to original character offsets.
    let normalized = content.to_lowercase();
    let mut normalized_to_original = Vec::with_capacity(normalized.chars().count());
    for (original_index, character) in content.chars().enumerate() {
        for _ in character.to_lowercase() {
            normalized_to_original.push(original_index);
        }
    }
    // Fail closed if a future Unicode mapping changes expansion length by context.
    if normalized_to_original.len() != normalized.chars().count() {
        return None;
    }
    let start_byte = normalized.find(&query)?;
    let start_normalized_char = normalized[..start_byte].chars().count();
    let query_chars = query.chars().count();
    let end_normalized_char = start_normalized_char.checked_add(query_chars)?;
    let start_char = *normalized_to_original.get(start_normalized_char)?;
    let end_char = normalized_to_original.get(end_normalized_char.saturating_sub(1)).copied()?.saturating_add(1);
    let total_chars = content.chars().count();
    let excerpt_start = start_char.saturating_sub(100);
    let excerpt_end = end_char.saturating_add(180).min(total_chars);
    let prefix = if excerpt_start > 0 { "…" } else { "" };
    let suffix = if excerpt_end < total_chars { "…" } else { "" };
    let excerpt: String = content.chars().skip(excerpt_start).take(excerpt_end.saturating_sub(excerpt_start)).collect();
    Some(format!("{prefix}{}{suffix}", excerpt.trim()))
}

/// Partial or truncated scans must never be persisted as complete search results.
fn search_result_is_cacheable(truncated: bool, incomplete: bool) -> bool {
    !truncated && !incomplete
}

/// Keeps large-corpus PDF inspection bounded by per-file, count, and aggregate input limits.
/// Keeps text inspection bounded by per-file and aggregate bytes before opening a candidate.
fn text_candidate_within_limits(size: u64, total_bytes: u64) -> bool {
    size <= MAX_TEXT_FILE_BYTES
        && total_bytes.saturating_add(size) <= MAX_TEXT_TOTAL_BYTES
}

fn pdf_candidate_within_limits(size: u64, count: usize, total_bytes: u64) -> bool {
    size <= MAX_PDF_BYTES
        && count < MAX_PDF_FILES
        && total_bytes.saturating_add(size) <= MAX_PDF_TOTAL_BYTES
}

#[derive(Clone, Serialize, Deserialize)]
pub struct LocalSearchMatch {
    path: String,
    file_name: String,
    extension: String,
    size_bytes: u64,
    modified_unix_ms: Option<u64>,
    matched_in: Vec<String>,
    #[serde(default)]
    match_preview: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct LocalSearchResult {
    cancelled: bool,
    root_name: Option<String>,
    scanned_files: usize,
    matches: Vec<LocalSearchMatch>,
    truncated: bool,
    note: String,
    cache_hit: bool,
}

#[derive(Clone, Serialize, Deserialize)]
struct Candidate {
    path: PathBuf,
    name: String,
    extension: String,
    size: u64,
    modified_unix_ms: Option<u64>,
    modified_unix_ns: Option<i64>,
    identity: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct CachedSearchPayload {
    result: LocalSearchResult,
    file_identities: Vec<Option<String>>,
}

/// Persist only validated metadata; bounded excerpts from document contents are display-only.
fn cache_payload_without_previews(
    result: &LocalSearchResult,
    file_identities: Vec<Option<String>>,
) -> CachedSearchPayload {
    let mut cached_result = result.clone();
    for matched in &mut cached_result.matches {
        matched.match_preview = None;
    }
    CachedSearchPayload {
        result: cached_result,
        file_identities,
    }
}

/// Searches a folder chosen by the user; never accepts a filesystem path from the webview.
#[cfg(not(target_os = "android"))]
#[tauri::command]
pub async fn find_local_files(
    app: AppHandle,
    control: State<'_, super::TaskControlState>,
    task_id: String,
    query: String,
    search_pdf_text: bool,
    force_refresh: bool,
) -> Result<LocalSearchResult, String> {
    let query = query.trim().to_lowercase();
    if query.is_empty() || query.encode_utf16().count() > 160 || query.chars().any(char::is_control) {
        return Err("Enter a search phrase between 1 and 160 characters.".into());
    }

    let registration = super::register_active_task(&control, &task_id)?;
    let token = registration.token.clone();
    super::ensure_task_not_cancelled(&token)?;
    let snapshot = super::get_selected_folder_capability_snapshot_for_task(&token).await;
    super::emit_task_progress(&app, &task_id, "starting", "Checking local permissions and choosing a folder.", 1);
    let picker_app = app.clone();
    let required_operations: &[&str] = if search_pdf_text {
        &["file.search.local", "file.search.pdf_text"]
    } else {
        &["file.search.local"]
    };
    let selected = super::run_selected_folder_preflight(
        &token,
        snapshot.as_ref().map_err(Clone::clone),
        required_operations,
        move || tauri::async_runtime::spawn_blocking(move || -> Result<Option<PathBuf>, String> {
            let Some(folder) = picker_app.dialog().file().set_title("Choose a folder to search").blocking_pick_folder() else {
                return Ok(None);
            };
            let path = folder.into_path()
                .map_err(|_| "The selected folder is not a local filesystem path.".to_string())?;
            Ok(Some(path))
        }),
    )?;
    let selected = super::await_selected_folder_picker(
        &token,
        selected,
        "File search cancelled by user.",
        "Folder picker failed",
    )
    .await??;

    if token.is_cancelled() {
        return Err("File search cancelled by user.".into());
    }
    let Some(folder) = selected else {
        return Ok(LocalSearchResult {
            cancelled: true, root_name: None, scanned_files: 0, matches: Vec::new(),
            truncated: false, note: "Folder selection cancelled. Nothing was searched.".into(), cache_hit: false,
        });
    };

    // The user may leave the native picker open while device capabilities change.
    // Refresh the local capability view after selection and before the first directory read.
    let fresh_snapshot = super::get_selected_folder_capability_snapshot_for_task(&token).await;
    let collect_token = token.clone();
    let selected_folder_read = super::run_selected_folder_preflight(
        &token,
        fresh_snapshot.as_ref().map_err(Clone::clone),
        required_operations,
        move || {
            tauri::async_runtime::spawn_blocking(move || {
                collect_candidates(&folder, &collect_token)
            })
        },
    )?;
    super::emit_task_progress(&app, &task_id, "scanning", "Scanning the selected folder.", 10);
    let (root, candidates, scanned_files, mut truncated) = selected_folder_read
        .await
        .map_err(|e| format!("File search worker failed: {e}"))??;

    let root_name = root.file_name().map(|v| v.to_string_lossy().into_owned())
        .unwrap_or_else(|| root.display().to_string());
    // Non-Unicode paths may not serialize losslessly; in that case, run fresh without caching.
    let inventory_json = serde_json::to_string(&candidates).ok();
    if !force_refresh && !truncated {
        if let Some(inventory_json) = inventory_json.as_deref() {
            let load_app = app.clone();
            let load_root = root.clone();
            let load_query = query.clone();
            let load_inventory = inventory_json.to_owned();
            // Credential-vault and SQLite work must not block an async runtime worker.
            let cached = tauri::async_runtime::spawn_blocking(move || {
                crate::search_cache::load(&load_app, &load_root, &load_query, search_pdf_text, &load_inventory)
            }).await.ok().and_then(Result::ok).flatten();
            if let Some(cached_json) = cached {
                if let Ok(cached) = serde_json::from_str::<CachedSearchPayload>(&cached_json) {
                    // Reopening cached result paths and validating up to 250 matches
                    // against a 5,000-entry inventory performs filesystem I/O and can
                    // be CPU-heavy. Keep it off the async executor so the UI/task
                    // runtime remains responsive while cache provenance is checked.
                    let validation_root = root.clone();
                    let validation_candidates = candidates.clone();
                    let validation_result = cached.result;
                    let validation_identities = cached.file_identities;
                    let validation = tauri::async_runtime::spawn_blocking(move || {
                        let valid = validate_cached_matches(
                            &validation_root,
                            &validation_candidates,
                            &validation_result,
                            &validation_identities,
                        );
                        (valid, validation_result)
                    })
                    .await;
                    if token.is_cancelled() {
                        return Err("File search cancelled by user.".into());
                    }
                    if let Ok((true, mut cached_result)) = validation {
                        cached_result.scanned_files = scanned_files;
                        cached_result.cache_hit = true;
                        cached_result.note = format!("{} Cached metadata was revalidated against the selected folder just now; no document contents were retained.", cached_result.note);
                        super::emit_task_progress(&app, &task_id, "completed", "Validated recent local search results.", 100);
                        return Ok(cached_result);
                    }
                }
            }
        }
    }
    let mut matches = Vec::new();
    let mut cached_file_identities = Vec::new();
    let mut text_bytes = 0u64;
    let mut pdf_count = 0usize;
    let mut pdf_bytes = 0u64;
    let mut incomplete = false;
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(600);

    let candidate_total = candidates.len().max(1);
    for (candidate_index, candidate) in candidates.into_iter().enumerate() {
        if token.is_cancelled() { return Err("File search cancelled by user.".into()); }
        if candidate_index % 25 == 0 {
            let completed = candidate_index + 1;
            let progress = 10 + (completed.saturating_mul(85) / candidate_total).min(85) as u8;
            super::emit_task_progress(
                &app,
                &task_id,
                "searching",
                &format!("Searching local files ({completed}/{candidate_total})."),
                progress,
            );
        }
        if tokio::time::Instant::now() >= deadline { truncated = true; break; }
        if matches.len() >= MAX_MATCHES { truncated = true; break; }
        let mut matched_in = Vec::new();
        let mut match_preview = None;
        if candidate.name.to_lowercase().contains(&query) {
            matched_in.push("filename".to_string());
        }

        let is_text = matches!(candidate.extension.as_str(),
            "txt" | "md" | "csv" | "log" | "json" | "xml" | "html" | "htm" | "rtf");
        if matched_in.is_empty() && is_text {
            if !text_candidate_within_limits(candidate.size, text_bytes) {
                incomplete = true;
            } else {
                let read_path = candidate.path.clone();
                let read_root = root.clone();
                let expected_identity = candidate.identity.clone();
                let read_token = token.clone();
                match tauri::async_runtime::spawn_blocking(move || {
                    read_bounded_with_cancellation(
                        &read_root,
                        &read_path,
                        MAX_TEXT_FILE_BYTES,
                        expected_identity.as_deref(),
                        &read_token,
                    )
                }).await {
                    Ok(Ok(bytes)) => {
                        let actual_bytes = bytes.len() as u64;
                        if text_bytes.saturating_add(actual_bytes) > MAX_TEXT_TOTAL_BYTES {
                            incomplete = true;
                        } else {
                            text_bytes = text_bytes.saturating_add(actual_bytes);
                            match String::from_utf8(bytes) {
                                Ok(content) => {
                                    if let Some(preview) = match_preview_for(&content, &query) {
                                        matched_in.push("text content".to_string());
                                        match_preview = Some(preview);
                                    }
                                },
                                Err(_) => incomplete = true,
                            }
                        }
                    }
                    _ => incomplete = true,
                }
            }
        }

        if matched_in.is_empty() && candidate.extension == "pdf" && search_pdf_text {
            if !pdf_candidate_within_limits(candidate.size, pdf_count, pdf_bytes) {
                incomplete = true;
                continue;
            }
            if tokio::time::Instant::now() >= deadline { truncated = true; break; }
            pdf_count += 1;
            let read_path = candidate.path.clone();
            let read_root = root.clone();
            let expected_identity = candidate.identity.clone();
            let read_token = token.clone();
            match tauri::async_runtime::spawn_blocking(move || {
                read_bounded_with_cancellation(
                    &read_root,
                    &read_path,
                    MAX_PDF_BYTES,
                    expected_identity.as_deref(),
                    &read_token,
                )
            }).await {
                Ok(Ok(bytes)) if bytes.starts_with(b"%PDF-") => {
                    let actual_bytes = bytes.len() as u64;
                    if pdf_bytes.saturating_add(actual_bytes) > MAX_PDF_TOTAL_BYTES {
                        incomplete = true;
                        continue;
                    }
                    pdf_bytes = pdf_bytes.saturating_add(actual_bytes);
                    let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
                    if remaining.is_zero() {
                        incomplete = true;
                    } else {
                        let extraction = tokio::time::timeout(
                            remaining.min(std::time::Duration::from_secs(45)),
                            crate::task_engine::extract_pdf_isolated(bytes)
                        );
                        let extraction_result = tokio::select! {
                            _ = token.cancelled() => return Err("File search cancelled by user.".into()),
                            result = extraction => result,
                        };
                        match extraction_result {
                            Ok(result) => record_pdf_search_result(result, &query, &mut matched_in, &mut match_preview, &mut incomplete),
                            Err(_) => incomplete = true,
                        }
                    }
                }
                _ => incomplete = true,
            }
        }

        if !matched_in.is_empty() {
            matches.push(LocalSearchMatch {
                path: candidate.path.display().to_string(),
                file_name: candidate.name,
                extension: candidate.extension,
                size_bytes: candidate.size,
                modified_unix_ms: candidate.modified_unix_ms,
                matched_in,
                match_preview,
            });
            cached_file_identities.push(candidate.identity.clone());
        }
    }

    // A cancellation that arrives after the final candidate was inspected must
    // still prevent optional cache persistence and report a cancelled task.
    if token.is_cancelled() {
        return Err("File search cancelled by user.".into());
    }
    super::emit_task_progress(&app, &task_id, "completed", "File search completed.", 100);
    let result = LocalSearchResult {
        cancelled: false,
        root_name: Some(root_name),
        scanned_files,
        matches,
        truncated,
        cache_hit: false,
        note: {
            let base = if search_pdf_text {
                "Read-only search. Text files are limited to 2 MiB each and 256 MiB total; directory traversal is limited to 5,000 entries and depth 6. Text PDFs are inspected in the existing resource-limited worker; scanned-image OCR is not included. PDF inspection is limited to 20 files, 128 MiB aggregate input (10 MiB per PDF), and a 10-minute search deadline."
            } else {
                "Read-only search. PDF contents were not inspected; enable PDF text search to look inside text-based PDFs. Scanned-image OCR is not included."
            };
            if incomplete {
                format!("{base} Some eligible files could not be inspected within the supported limits; this partial result was not cached.")
            } else {
                base.into()
            }
        },
    };
    if search_result_is_cacheable(result.truncated, incomplete) {
        let cached_payload = cache_payload_without_previews(&result, cached_file_identities);
        if let (Some(inventory_json), Ok(payload)) = (inventory_json.as_deref(), serde_json::to_string(&cached_payload)) {
            let store_app = app.clone();
            let store_root = root.clone();
            let store_query = query.clone();
            let store_inventory = inventory_json.to_owned();
            let store_payload = payload;
            let negative = result.matches.is_empty();
            // Do not enqueue a persistent cache write after the user has cancelled.
            if token.is_cancelled() {
                return Err("File search cancelled by user.".into());
            }
            let store_token = token.clone();
            let cache_write = tauri::async_runtime::spawn_blocking(move || {
                crate::search_cache::store(
                    &store_app,
                    crate::search_cache::CacheStoreRequest {
                        root: &store_root,
                        query: &store_query,
                        search_pdf_text,
                        inventory_json: &store_inventory,
                        payload_json: &store_payload,
                        is_negative: negative,
                        cancellation: &store_token,
                    },
                )
            }).await;
            if token.is_cancelled() {
                return Err("File search cancelled by user.".into());
            }
            if !matches!(cache_write, Ok(Ok(()))) {
                super::emit_task_progress(
                    &app,
                    &task_id,
                    "receipt_warning",
                    "The search result is available, but the optional encrypted cache update or its provenance receipt needs attention.",
                    100,
                );
            }
        }
    }
    Ok(result)
}


/// Stable filesystem identity where the platform exposes it. Unsupported platforms
/// deliberately return None; size, high-resolution mtime and canonical path remain required.
/// Returns a signed nanosecond modification timestamp, including pre-epoch files.
fn modified_unix_ns(metadata: &fs::Metadata) -> Option<i64> {
    let time = metadata.modified().ok()?;
    let nanos = match time.duration_since(UNIX_EPOCH) {
        Ok(after) => after.as_nanos().min(i64::MAX as u128) as i64,
        Err(before) => -(before.duration().as_nanos().min(i64::MAX as u128) as i64),
    };
    Some(nanos)
}

/// A cache hit is accepted only when the entire current inventory matched and each
/// cached result can be re-opened without following a symlink/reparse point.
/// Rejects a cached result unless every match still resolves inside the selected scope.
fn validate_cached_matches(root: &Path, candidates: &[Candidate], cached: &LocalSearchResult, cached_identities: &[Option<String>]) -> bool {
    if cached.matches.len() != cached_identities.len() { return false; }
    for (item, cached_identity) in cached.matches.iter().zip(cached_identities) {
        let path = PathBuf::from(&item.path);
        if !path.starts_with(root) { return false; }
        // The lexical path is only a display/cache key. Reopen it beneath the
        // selected root using the platform's handle-relative no-follow primitive;
        // canonicalize(path) here would follow links and reintroduce a path race.
        let Some(candidate) = candidates.iter().find(|candidate| candidate.path == path) else { return false; };
        if candidate.size != item.size_bytes || candidate.modified_unix_ms != item.modified_unix_ms
            || candidate.identity.as_ref() != cached_identity.as_ref() {
            return false;
        }
        let Ok(file) = crate::safe_fs::open_regular_file_under_root(root, &path) else { return false; };
        let Ok(metadata) = file.metadata() else { return false; };
        if !metadata.is_file() || metadata.len() != candidate.size
            || modified_unix_ns(&metadata) != candidate.modified_unix_ns
            || crate::safe_fs::file_identity(&file) != candidate.identity {
            return false;
        }
        #[cfg(windows)] {
            use std::os::windows::fs::MetadataExt;
            const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
            if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 { return false; }
        }
    }
    true
}

/// Collects bounded file metadata beneath the folder selected through the native picker.
/// Walks a user-selected directory with depth and entry-count limits.
fn collect_candidates(folder: &Path, token: &CancellationToken) -> Result<(PathBuf, Vec<Candidate>, usize, bool), String> {
    let walked = crate::safe_fs::walk_directory(
        folder,
        crate::safe_fs::WalkOptions {
            max_depth: MAX_DEPTH,
            max_entries: MAX_ENTRIES,
            recursive: true,
            links: crate::safe_fs::LinkPolicy::Skip,
            errors: crate::safe_fs::WalkErrorPolicy::SkipAndMarkTruncated,
            file_filter: None,
            max_duration: Some(std::time::Duration::from_secs(30)),
        },
        token,
    ).map_err(|error| {
        if error.contains("cancelled") {
            "File search cancelled by user.".to_string()
        } else {
            format!("Cannot scan selected folder: {error}")
        }
    })?;

    let selected_root = walked.root.clone();
    let mut candidates = Vec::with_capacity(walked.files.len());
    let mut scanned_files = 0usize;
    let mut truncated = walked.truncated;
    for entry in walked.files {
        if token.is_cancelled() {
            return Err("File search cancelled by user.".into());
        }
        scanned_files += 1;
        let file = match crate::safe_fs::open_regular_file_under_root(&selected_root, &entry.path) {
            Ok(file) => file,
            Err(_) => { truncated = true; continue; }
        };
        let metadata = match file.metadata() {
            Ok(metadata) if metadata.is_file() => metadata,
            _ => { truncated = true; continue; }
        };
        let extension = entry.path.extension().and_then(|value| value.to_str())
            .unwrap_or("").to_ascii_lowercase();
        let modified_unix_ms = metadata.modified().ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_millis().min(u64::MAX as u128) as u64);
        let modified_unix_ns = modified_unix_ns(&metadata);
        let identity = crate::safe_fs::file_identity(&file);
        if identity.is_none() || identity != entry.identity {
            truncated = true;
            continue;
        }
        candidates.push(Candidate {
            path: entry.path,
            name: entry.name.to_string_lossy().into_owned(),
            extension,
            size: metadata.len(),
            modified_unix_ms,
            modified_unix_ns,
            identity,
        });
    }
    candidates.sort_by_key(|candidate| candidate.name.to_lowercase());
    Ok((walked.root, candidates, scanned_files, truncated))
}

/// Read a stream in bounded chunks, checking cancellation between blocking reads.
/// A single OS read cannot be interrupted portably, but cancellation stops subsequent
/// reads promptly instead of allowing a large/network-mounted file to drain unchecked.
fn read_bounded_stream<R: Read>(
    reader: R,
    limit: u64,
    cancellation: &CancellationToken,
) -> Result<Vec<u8>, String> {
    let mut reader = reader.take(limit.saturating_add(1));
    let capacity = usize::try_from(limit.min(64 * 1024)).unwrap_or(0);
    let mut bytes = Vec::with_capacity(capacity);
    let mut chunk = [0u8; 64 * 1024];
    loop {
        if cancellation.is_cancelled() {
            return Err("File search cancelled by user.".into());
        }
        let count = reader.read(&mut chunk).map_err(|error| error.to_string())?;
        if count == 0 {
            break;
        }
        bytes.extend_from_slice(&chunk[..count]);
        if bytes.len() as u64 > limit {
            return Err("File grew beyond the search limit.".into());
        }
    }
    Ok(bytes)
}

/// Opens and reads one regular file with a hard byte cap; validation uses the opened handle.
/// Reads at most `limit` bytes from a regular file without following its final link.
fn read_bounded_with_cancellation(
    root: &Path,
    path: &Path,
    limit: u64,
    expected_identity: Option<&str>,
    cancellation: &CancellationToken,
) -> Result<Vec<u8>, String> {
    if cancellation.is_cancelled() {
        return Err("File search cancelled by user.".into());
    }
    let file = crate::safe_fs::open_regular_file_under_root(root, path).map_err(|e| e.to_string())?;
    let metadata = file.metadata().map_err(|e| e.to_string())?;
    if !metadata.is_file() || metadata.len() > limit
        || expected_identity.is_none()
        || crate::safe_fs::file_identity(&file).as_deref() != expected_identity
    {
        return Err("File identity changed or the file is not eligible for bounded reading.".into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err("Reparse-point files are not eligible for bounded reading.".into());
        }
    }
    read_bounded_stream(file, limit, cancellation)
}

/// Test/helper compatibility wrapper for synchronous callers that do not cancel.
fn read_bounded(
    root: &Path,
    path: &Path,
    limit: u64,
    expected_identity: Option<&str>,
) -> Result<Vec<u8>, String> {
    read_bounded_with_cancellation(root, path, limit, expected_identity, &CancellationToken::new())
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, time::{SystemTime, UNIX_EPOCH}};

    #[test]
    fn bounded_stream_stops_reading_after_cancellation_between_chunks() {
        struct CancellingReader {
            inner: std::io::Cursor<Vec<u8>>,
            token: CancellationToken,
            cancelled_after_first_read: bool,
        }
        impl Read for CancellingReader {
            fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
                let count = self.inner.read(buffer)?;
                if count > 0 && !self.cancelled_after_first_read {
                    self.cancelled_after_first_read = true;
                    self.token.cancel();
                }
                Ok(count)
            }
        }

        let token = CancellationToken::new();
        let reader = CancellingReader {
            inner: std::io::Cursor::new(vec![7u8; 128 * 1024]),
            token: token.clone(),
            cancelled_after_first_read: false,
        };
        let result = read_bounded_stream(reader, 256 * 1024, &token);
        assert_eq!(result.unwrap_err(), "File search cancelled by user.");
    }

    #[test]
    fn bounded_stream_rejects_pre_cancelled_reads_and_oversized_streams() {
        let token = CancellationToken::new();
        token.cancel();
        assert!(read_bounded_stream(std::io::Cursor::new(b"data"), 16, &token).is_err());

        let active = CancellationToken::new();
        assert!(read_bounded_stream(std::io::Cursor::new(vec![0u8; 17]), 16, &active).is_err());
    }

    #[test]
    fn match_preview_returns_a_bounded_excerpt_for_rare_exact_terms() {
        let content = format!("{} ACME-HOLDINGS-XYZ {}",
            "background ".repeat(30), "closing ".repeat(30));
        let preview = match_preview_for(&content, "acme-holdings-xyz").unwrap();
        assert!(preview.to_lowercase().contains("acme-holdings-xyz"));
        assert!(preview.starts_with("…"));
        assert!(preview.ends_with("…"));
        assert!(preview.len() < 400);
        assert!(match_preview_for("nothing relevant here", "acme-holdings-xyz").is_none());
    }

    #[test]
    fn match_preview_maps_unicode_case_expansion_to_original_character_offsets() {
        let content = format!("{}İSTANBUL{}", "prefix ".repeat(20), " suffix".repeat(20));
        let query = format!("i{}stanbul", '\u{307}');
        let preview = match_preview_for(&content, &query).unwrap();
        assert!(preview.contains("İSTANBUL"));
        assert!(preview.len() < 500);
    }
    #[test]
    fn match_preview_uses_contextual_lowercase_for_final_sigma() {
        assert_eq!(match_preview_for("ΟΣ", "ΟΣ"), Some("ΟΣ".to_string()));
    }

    #[test]
    fn cached_search_payload_never_persists_document_match_excerpts() {
        let result = LocalSearchResult {
            cancelled: false,
            root_name: Some("selected-folder".into()),
            scanned_files: 1,
            matches: vec![LocalSearchMatch {
                path: "/private/contracts/invoice.txt".into(),
                file_name: "invoice.txt".into(),
                extension: "txt".into(),
                size_bytes: 64,
                modified_unix_ms: Some(1),
                matched_in: vec!["text content".into()],
                match_preview: Some("CONFIDENTIAL-CUSTOMER-EXCERPT".into()),
            }],
            truncated: false,
            note: "complete".into(),
            cache_hit: false,
        };
        let cached = cache_payload_without_previews(&result, vec![Some("file-id".into())]);
        assert!(cached.result.matches[0].match_preview.is_none());
        let serialized = serde_json::to_string(&cached).unwrap();
        assert!(!serialized.contains("CONFIDENTIAL-CUSTOMER-EXCERPT"));
        assert!(serialized.contains("invoice.txt"));
    }

    #[test]
    fn large_corpus_text_limits_match_documented_budget() {
        assert_eq!(MAX_TEXT_FILE_BYTES, 2 * 1024 * 1024);
        assert_eq!(MAX_TEXT_TOTAL_BYTES, 256 * 1024 * 1024);
        assert!(text_candidate_within_limits(MAX_TEXT_FILE_BYTES, 0));
        assert!(!text_candidate_within_limits(MAX_TEXT_FILE_BYTES + 1, 0));
        assert!(text_candidate_within_limits(1, MAX_TEXT_TOTAL_BYTES - 1));
        assert!(!text_candidate_within_limits(1, MAX_TEXT_TOTAL_BYTES));
    }

    #[test]
    fn large_corpus_pdf_limits_allow_only_twenty_bounded_documents() {
        assert!(pdf_candidate_within_limits(MAX_PDF_BYTES, 0, 0));
        assert!(pdf_candidate_within_limits(1, MAX_PDF_FILES - 1, 0));
        assert!(!pdf_candidate_within_limits(1, MAX_PDF_FILES, 0));
        assert!(!pdf_candidate_within_limits(MAX_PDF_BYTES + 1, 0, 0));
        assert!(!pdf_candidate_within_limits(1, 0, MAX_PDF_TOTAL_BYTES));
        assert_eq!(MAX_PDF_FILES, 20);
        assert_eq!(MAX_PDF_TOTAL_BYTES, 128 * 1024 * 1024);
    }

    #[test]
    fn truncated_pdf_extraction_is_incomplete_and_never_cacheable() {
        let mut matches = Vec::new();
        let mut preview = None;
        let mut incomplete = false;
        record_pdf_search_result(
            Err("PDF text extraction exceeded the 1 MiB worker output limit.".into()),
            "needle",
            &mut matches,
            &mut preview,
            &mut incomplete,
        );
        assert!(matches.is_empty());
        assert!(incomplete);
        assert!(!search_result_is_cacheable(false, incomplete));
    }

    #[test]
    fn worker_truncation_marker_reaches_search_and_prevents_negative_cache() {
        let marker = b"UJANI_PDF_OUTPUT_TRUNCATED_V1\n";
        let extraction = match crate::task_engine::pdf_worker_output_was_truncated(marker) {
            Ok(true) => Err("PDF text extraction exceeded the 1 MiB worker output limit.".into()),
            Ok(false) => Ok(String::new()),
            Err(error) => Err(error),
        };
        let mut matches = Vec::new();
        let mut preview = None;
        let mut incomplete = false;
        record_pdf_search_result(extraction, "needle", &mut matches, &mut preview, &mut incomplete);
        assert!(matches.is_empty());
        assert!(incomplete);
        assert!(!search_result_is_cacheable(false, incomplete));
    }

    #[test]
    fn complete_pdf_non_match_remains_a_cacheable_negative_result() {
        let mut matches = Vec::new();
        let mut preview = None;
        let mut incomplete = false;
        record_pdf_search_result(Ok("complete text without target".into()), "needle", &mut matches, &mut preview, &mut incomplete);
        assert!(matches.is_empty());
        assert!(!incomplete);
        assert!(search_result_is_cacheable(false, incomplete));
    }

    #[test]
    fn complete_pdf_match_is_recorded_without_marking_search_incomplete() {
        let mut matches = Vec::new();
        let mut preview = None;
        let mut incomplete = false;
        record_pdf_search_result(Ok("prefix needle suffix".into()), "needle", &mut matches, &mut preview, &mut incomplete);
        assert_eq!(matches, vec!["PDF text (isolated worker)"]);
        assert!(!incomplete);
    }

    #[test]
    fn finds_a_unique_company_name_in_the_last_of_one_thousand_documents() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("ujani-search-thousand-{unique}"));
        fs::create_dir_all(&root).unwrap();
        for index in 0..999 {
            fs::write(root.join(format!("document-{index:04}.txt")), format!("Ordinary agreement number {index}")).unwrap();
        }
        fs::write(root.join("document-0999.txt"), "A supplier contract with ACME-RARE-ENTITY-9917 mentioned once.").unwrap();

        let (canonical_root, candidates, scanned, truncated) =
            collect_candidates(&root, &CancellationToken::new()).unwrap();
        assert_eq!(scanned, 1_000);
        assert_eq!(candidates.len(), 1_000);
        assert!(!truncated);

        let mut found = Vec::new();
        for candidate in candidates {
            if candidate.extension != "txt" { continue; }
            let bytes = read_bounded(&canonical_root, &candidate.path, MAX_TEXT_FILE_BYTES, candidate.identity.as_deref()).unwrap();
            let content = String::from_utf8(bytes).unwrap();
            if let Some(preview) = match_preview_for(&content, "acme-rare-entity-9917") {
                found.push((candidate.name, preview));
            }
        }
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0, "document-0999.txt");
        assert!(found[0].1.to_lowercase().contains("acme-rare-entity-9917"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn skips_symlinks_and_limits_directory_depth() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("ujani-search-{unique}"));
        let outside = std::env::temp_dir().join(format!("ujani-search-outside-{unique}"));
        fs::create_dir_all(root.join("sub")).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(root.join("sub").join("contract.txt"), "supplier agreement").unwrap();
        fs::write(outside.join("secret.txt"), "outside secret").unwrap();
        #[cfg(unix)] {
            std::os::unix::fs::symlink(outside.join("secret.txt"), root.join("linked-file.txt")).unwrap();
            std::os::unix::fs::symlink(&outside, root.join("linked-dir")).unwrap();
        }
        let (canonical, files, count, truncated) = collect_candidates(&root, &CancellationToken::new()).unwrap();
        assert_eq!(canonical, root);
        assert_eq!(count, 1);
        assert_eq!(files.len(), 1);
        assert!(!truncated);
        assert!(files.iter().all(|file| !file.path.starts_with(&outside)));
        let mut deep = root.clone();
        for level in 0..=MAX_DEPTH { deep.push(format!("d{level}")); }
        fs::create_dir_all(&deep).unwrap();
        let (_, _, _, deep_truncated) = collect_candidates(&root, &CancellationToken::new()).unwrap();
        assert!(deep_truncated);
        fs::remove_dir_all(root).unwrap();
        fs::remove_dir_all(outside).unwrap();
    }

    #[test]
    fn rejects_a_regular_file_as_the_selected_root() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let file = std::env::temp_dir().join(format!("ujani-search-root-file-{unique}"));
        fs::write(&file, "not a folder").unwrap();
        assert!(collect_candidates(&file, &CancellationToken::new()).is_err());
        fs::remove_file(file).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn rejects_a_symlink_as_the_selected_root() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("ujani-search-root-{unique}"));
        fs::create_dir_all(&root).unwrap();
        let link = root.with_extension("link");
        std::os::unix::fs::symlink(&root, &link).unwrap();
        assert!(collect_candidates(&link, &CancellationToken::new()).is_err());
        fs::remove_file(link).unwrap();
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn rejects_a_symlink_as_the_selected_root_when_runner_allows_creation() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("ujani-search-root-{unique}"));
        fs::create_dir_all(&root).unwrap();
        let link = root.with_extension("link");
        match std::os::windows::fs::symlink_dir(&root, &link) {
            Ok(()) => {
                assert!(collect_candidates(&link, &CancellationToken::new()).is_err());
                fs::remove_dir(&link).unwrap();
            }
            // Standard hosted Windows runners may not grant symlink-creation privilege.
            // The cross-platform regular-file rejection test still runs in that environment.
            Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => {}
            Err(error) => panic!("Could not create test symlink: {error}"),
        }
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn inventory_snapshot_changes_when_files_are_added_moved_modified_or_deleted() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("ujani-cache-inventory-{unique}"));
        fs::create_dir_all(&root).unwrap();
        let first = root.join("one.txt");
        let second = root.join("two.txt");
        let moved = root.join("renamed.txt");
        fs::write(&first, "needle").unwrap();
        let snapshot = |folder: &Path| {
            let (_, candidates, _, truncated) = collect_candidates(folder, &CancellationToken::new()).unwrap();
            assert!(!truncated);
            serde_json::to_string(&candidates).unwrap()
        };
        let initial = snapshot(&root);
        fs::write(&second, "another file").unwrap();
        let with_new_file = snapshot(&root);
        assert_ne!(initial, with_new_file);
        fs::rename(&second, &moved).unwrap();
        let after_move = snapshot(&root);
        assert_ne!(with_new_file, after_move);
        fs::write(&first, "needle with changed bytes").unwrap();
        let after_mutation = snapshot(&root);
        assert_ne!(after_move, after_mutation);
        fs::remove_file(&moved).unwrap();
        let after_delete = snapshot(&root);
        assert_ne!(after_mutation, after_delete);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cached_result_requires_current_file_identity_and_handle_validation() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("ujani-cache-validate-{unique}"));
        fs::create_dir_all(&root).unwrap();
        let path = root.join("invoice.txt");
        fs::write(&path, "invoice 2026").unwrap();
        let (canonical, candidates, _, _) = collect_candidates(&root, &CancellationToken::new()).unwrap();
        let candidate = &candidates[0];
        let cached = LocalSearchResult {
            cancelled: false,
            root_name: Some("cache-validate".into()),
            scanned_files: 1,
            matches: vec![LocalSearchMatch {
                path: candidate.path.display().to_string(),
                file_name: candidate.name.clone(),
                extension: candidate.extension.clone(),
                size_bytes: candidate.size,
                modified_unix_ms: candidate.modified_unix_ms,
                matched_in: vec!["text content".into()],
                match_preview: None,
            }],
            truncated: false,
            note: "cached".into(),
            cache_hit: false,
        };
        assert!(validate_cached_matches(&canonical, &candidates, &cached, std::slice::from_ref(&candidate.identity)));
        fs::write(&path, "invoice changed to a longer value").unwrap();
        let (_, changed_candidates, _, _) = collect_candidates(&root, &CancellationToken::new()).unwrap();
        assert!(!validate_cached_matches(&canonical, &changed_candidates, &cached, std::slice::from_ref(&candidate.identity)));
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn cached_result_is_rejected_after_symlink_replacement() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("ujani-cache-link-{unique}"));
        let outside = std::env::temp_dir().join(format!("ujani-cache-link-outside-{unique}"));
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&outside).unwrap();
        let path = root.join("result.txt");
        let outside_file = outside.join("secret.txt");
        fs::write(&path, "public result").unwrap();
        fs::write(&outside_file, "outside secret").unwrap();
        let (canonical, candidates, _, _) = collect_candidates(&root, &CancellationToken::new()).unwrap();
        let candidate = &candidates[0];
        let cached = LocalSearchResult {
            cancelled: false,
            root_name: Some("cache-link".into()),
            scanned_files: 1,
            matches: vec![LocalSearchMatch {
                path: candidate.path.display().to_string(),
                file_name: candidate.name.clone(),
                extension: candidate.extension.clone(),
                size_bytes: candidate.size,
                modified_unix_ms: candidate.modified_unix_ms,
                matched_in: vec!["filename".into()],
                match_preview: None,
            }],
            truncated: false,
            note: "cached".into(),
            cache_hit: false,
        };
        assert!(validate_cached_matches(&canonical, &candidates, &cached, std::slice::from_ref(&candidate.identity)));
        fs::remove_file(&path).unwrap();
        std::os::unix::fs::symlink(&outside_file, &path).unwrap();
        let (_, replaced_candidates, _, _) = collect_candidates(&root, &CancellationToken::new()).unwrap();
        assert!(!validate_cached_matches(&canonical, &replaced_candidates, &cached, std::slice::from_ref(&candidate.identity)));
        fs::remove_dir_all(root).unwrap();
        fs::remove_dir_all(outside).unwrap();
    }

}


#[cfg(target_os = "android")]
#[tauri::command]
pub async fn find_local_files(
    _app: AppHandle,
    _control: State<'_, super::TaskControlState>,
    _task_id: String,
    _query: String,
    _search_pdf_text: bool,
    _force_refresh: bool,
) -> Result<LocalSearchResult, String> {
    Err("Folder-based local search is not available in the Android preview; Android Storage Access Framework support is not implemented yet.".into())
}
