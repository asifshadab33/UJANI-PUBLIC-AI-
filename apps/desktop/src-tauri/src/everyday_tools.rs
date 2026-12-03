//! Read-only everyday desktop utilities: local clock and duplicate-file preview.
//! All filesystem access is scoped to a folder chosen through the native OS picker.
use serde::Serialize;
use std::{
    collections::{HashMap, HashSet},
    io::Read,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;
use tokio_util::sync::CancellationToken;

const MAX_DEPTH: usize = 6;
const MAX_ENTRIES: usize = 5_000;
const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_TOTAL_HASH_BYTES: u64 = 512 * 1024 * 1024;
const MAX_DUPLICATE_GROUPS: usize = 100;
const SCAN_TIMEOUT_SECS: u64 = 60;

#[derive(Debug, Serialize)]
pub struct DuplicateFile {
    pub file_name: String,
    pub path: String,
    pub size_bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct DuplicateGroup {
    pub sha256: String,
    pub size_bytes: u64,
    pub files: Vec<DuplicateFile>,
}

#[derive(Debug, Serialize)]
pub struct DuplicateScanResult {
    pub root_name: String,
    pub scanned_files: usize,
    pub hashed_files: usize,
    /// Additional paths to the same filesystem object, not independent duplicate files.
    pub hard_link_aliases: usize,
    pub duplicate_groups: Vec<DuplicateGroup>,
    pub truncated: bool,
    pub note: String,
}

struct Candidate {
    path: PathBuf,
    file_name: String,
    size_bytes: u64,
    identity: String,
}

fn unix_epoch_millis_from_duration(duration: std::time::Duration) -> Result<u64, String> {
    u64::try_from(duration.as_millis())
        .map_err(|_| "System clock exceeds the supported local-clock timestamp range.".to_string())
}

fn unix_epoch_millis_at(time: SystemTime) -> Result<u64, String> {
    let duration = time
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("System clock is before the Unix epoch: {error}"))?;
    unix_epoch_millis_from_duration(duration)
}

#[tauri::command]
/// Returns the current local device clock as milliseconds since the Unix epoch.
pub fn get_local_clock() -> Result<u64, String> {
    unix_epoch_millis_at(SystemTime::now())
}

/// Opens a native folder picker and previews duplicate files; it never deletes or changes files.
#[cfg(not(target_os = "android"))]
#[tauri::command]
pub async fn find_duplicate_files(
    app: AppHandle,
    control: State<'_, super::TaskControlState>,
    task_id: String,
) -> Result<DuplicateScanResult, String> {
    let registration = super::register_active_task(&control, &task_id)?;
    let token = registration.token.clone();
    super::ensure_task_not_cancelled(&token)?;
    let snapshot = super::get_selected_folder_capability_snapshot_for_task(&token).await;
    super::emit_task_progress(&app, &task_id, "starting", "Checking local permissions and choosing a folder for duplicate preview.", 1);
    let picker_app = app.clone();
    let selected = super::run_selected_folder_preflight(
        &token,
        snapshot.as_ref().map_err(Clone::clone),
        &["file.duplicates.preview"],
        move || tauri::async_runtime::spawn_blocking(move || {
            let Some(folder) = picker_app.dialog().file().set_title("Choose a folder to find duplicates").blocking_pick_folder() else {
                return Ok(None);
            };
            folder.into_path()
                .map(Some)
                .map_err(|_| "The selected folder is not a local filesystem path.".to_string())
        }),
    )?;
    let selected = super::await_selected_folder_picker(
        &token,
        selected,
        "Duplicate scan cancelled by user.",
        "Folder picker failed",
    )
    .await?;
    let folder = super::require_selected_folder(selected, "Folder selection cancelled. Nothing was scanned.")?;
    if token.is_cancelled() {
        return Err("Duplicate scan cancelled by user.".into());
    }
    super::emit_task_progress(&app, &task_id, "scanning", "Scanning the selected folder for duplicates.", 10);

    // The user may leave the picker open while device resources change. Re-read
    // capabilities after selection and before the first directory traversal.
    let fresh_snapshot = super::get_selected_folder_capability_snapshot_for_task(&token).await;
    let scan_token = token.clone();
    let worker = super::run_selected_folder_preflight(
        &token,
        fresh_snapshot.as_ref().map_err(Clone::clone),
        &["file.duplicates.preview"],
        move || {
            tauri::async_runtime::spawn_blocking(move || scan_duplicates(&folder, &scan_token))
        },
    )?;
    let result = tokio::select! {
        _ = token.cancelled() => Err("Duplicate scan cancelled by user.".to_string()),
        outcome = tokio::time::timeout(std::time::Duration::from_secs(SCAN_TIMEOUT_SECS), worker) => {
            match outcome {
                Ok(Ok(value)) => value,
                Ok(Err(error)) => Err(format!("Duplicate scan worker failed: {error}")),
                Err(_) => {
                    token.cancel();
                    Err("Duplicate scan exceeded its 60-second time budget. Choose a smaller folder.".into())
                }
            }
        }
    };

    match &result {
        Ok(_) => super::emit_task_progress(&app, &task_id, "completed", "Duplicate scan finished. Review the preview; no files were changed.", 100),
        Err(error) if error.contains("cancelled") => super::emit_task_progress(&app, &task_id, "cancelled", "Duplicate scan cancelled.", 0),
        Err(error) => super::emit_task_progress(&app, &task_id, "failed", error, 0),
    }
    result
}

/// Scans a selected folder for duplicate files using bounded, no-follow traversal.
///
/// The operation is read-only and observes cancellation between directory entries.
fn scan_duplicates(folder: &Path, token: &CancellationToken) -> Result<DuplicateScanResult, String> {
    scan_duplicates_with_budget(folder, token, MAX_TOTAL_HASH_BYTES)
}

/// Scans a selected folder under a caller-supplied total hashing budget.
///
/// Smaller size buckets and path-sorted candidates make the same folder produce
/// deterministic results when the same budget is applied.
fn scan_duplicates_with_budget(
    folder: &Path,
    token: &CancellationToken,
    total_hash_budget: u64,
) -> Result<DuplicateScanResult, String> {
    let walked = crate::safe_fs::walk_directory(
        folder,
        crate::safe_fs::WalkOptions {
            max_depth: MAX_DEPTH,
            max_entries: MAX_ENTRIES,
            recursive: true,
            links: crate::safe_fs::LinkPolicy::Skip,
            errors: crate::safe_fs::WalkErrorPolicy::SkipAndMarkTruncated,
            file_filter: None,
        max_duration: None,
},
        token,
    ).map_err(|error| {
        if error.contains("cancelled") {
            "Duplicate scan cancelled by user.".to_string()
        } else {
            format!("Cannot scan selected folder: {error}")
        }
    })?;
    let selected_root = walked.root.clone();
    let root_name = walked.root.file_name().map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Selected folder".into());
    let mut by_size: HashMap<u64, Vec<Candidate>> = HashMap::new();
    let mut seen_file_identities = HashSet::new();
    let mut hard_link_aliases = 0usize;
    let mut scanned_files = 0usize;
    let mut truncated = walked.truncated;

    for entry in walked.files {
        if token.is_cancelled() {
            return Err("Duplicate scan cancelled by user.".into());
        }
        scanned_files += 1;
        if entry.size_bytes > MAX_FILE_BYTES {
            truncated = true;
            continue;
        }
        let file = match crate::safe_fs::open_regular_file_under_root(&selected_root, &entry.path) {
            Ok(file) => file,
            Err(_) => { truncated = true; continue; }
        };
        let metadata = match file.metadata() {
            Ok(metadata) if metadata.is_file() => metadata,
            _ => { truncated = true; continue; }
        };
        if metadata.len() > MAX_FILE_BYTES {
            truncated = true;
            continue;
        }
        // The walker records identity from its opened handle. Re-open beneath the
        // selected root and compare before using the path, so a replaced entry is
        // never treated as the object that was originally enumerated.
        let Some(identity) = crate::safe_fs::file_identity(&file) else {
            truncated = true;
            continue;
        };
        if entry.identity.as_deref() != Some(identity.as_str()) {
            truncated = true;
            continue;
        }
        // Multiple names for one filesystem object are hard-link aliases, not
        // independent copies. Hash that object once and keep the preview honest.
        if !seen_file_identities.insert(identity.clone()) {
            hard_link_aliases += 1;
            continue;
        }
        by_size.entry(metadata.len()).or_default().push(Candidate {
            path: entry.path,
            file_name: entry.name.to_string_lossy().into_owned(),
            size_bytes: metadata.len(),
            identity,
        });
    }

    let mut total_hash_bytes = 0u64;
    let mut hashed_files = 0usize;
    let mut by_digest: HashMap<(u64, String), Vec<DuplicateFile>> = HashMap::new();
    let mut sized_buckets: Vec<(u64, Vec<Candidate>)> = by_size.into_iter().collect();
    // The shared byte budget must produce the same result for the same folder.
    // Hash smaller files first and sort each bucket by path before consuming it.
    sized_buckets.sort_by_key(|(size, _)| *size);
    for (size, mut candidates) in sized_buckets {
        if candidates.len() < 2 { continue; }
        candidates.sort_by(|left, right| left.path.cmp(&right.path));
        for candidate in candidates {
            if token.is_cancelled() { return Err("Duplicate scan cancelled by user.".into()); }
            let remaining_budget = total_hash_budget.saturating_sub(total_hash_bytes);
            if size > remaining_budget {
                truncated = true;
                continue;
            }
            let (digest, bytes_read) = match hash_file(
                &selected_root,
                &candidate.path,
                candidate.size_bytes,
                &candidate.identity,
                remaining_budget,
            ) {
                Ok(result) => result,
                Err((_, bytes_read)) => {
                    total_hash_bytes = total_hash_bytes.saturating_add(bytes_read);
                    truncated = true;
                    continue;
                }
            };
            total_hash_bytes = total_hash_bytes.saturating_add(bytes_read);
            hashed_files += 1;
            by_digest.entry((size, digest.clone())).or_default().push(DuplicateFile {
                file_name: candidate.file_name,
                path: candidate.path.display().to_string(),
                size_bytes: candidate.size_bytes,
            });
        }
    }

    let mut duplicate_groups: Vec<DuplicateGroup> = by_digest.into_iter()
        .filter_map(|((size_bytes, sha256), mut files)| {
            if files.len() < 2 { return None; }
            files.sort_by(|a, b| a.path.cmp(&b.path));
            Some(DuplicateGroup { sha256, size_bytes, files })
        })
        .collect();
    duplicate_groups.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes).then_with(|| a.sha256.cmp(&b.sha256)));
    if duplicate_groups.len() > MAX_DUPLICATE_GROUPS {
        duplicate_groups.truncate(MAX_DUPLICATE_GROUPS);
        truncated = true;
    }

    let note = if hard_link_aliases == 0 {
        "Read-only duplicate preview. Files are grouped by matching size and SHA-256 content hash. Nothing is deleted, moved, renamed or overwritten.".to_string()
    } else {
        format!("Read-only duplicate preview. Files are grouped by matching size and SHA-256 content hash. {hard_link_aliases} hard-link path alias(es) to an already-counted file were omitted because they do not represent additional file content. Nothing is deleted, moved, renamed or overwritten.")
    };
    Ok(DuplicateScanResult {
        root_name,
        scanned_files,
        hashed_files,
        hard_link_aliases,
        duplicate_groups,
        truncated,
        note,
    })
}

/// Computes a bounded content hash for a regular file without following a final-component link.
fn hash_file(
    root: &Path,
    path: &Path,
    expected_size: u64,
    expected_identity: &str,
    limit: u64,
) -> Result<(String, u64), (String, u64)> {
    let mut file = crate::safe_fs::open_regular_file_under_root(root, path)
        .map_err(|error| (error.to_string(), 0))?;
    let metadata = file.metadata().map_err(|error| (error.to_string(), 0))?;
    if crate::safe_fs::file_identity(&file).as_deref() != Some(expected_identity)
        || !metadata.is_file() || metadata.len() != expected_size || expected_size > limit {
        return Err(("File changed or is not eligible for bounded hashing.".into(), 0));
    }

    let capacity = usize::try_from(expected_size).unwrap_or(0);
    let mut bytes = Vec::with_capacity(capacity);
    if let Err(error) = file.by_ref().take(expected_size).read_to_end(&mut bytes) {
        return Err((error.to_string(), bytes.len() as u64));
    }
    let bytes_read = bytes.len() as u64;
    if bytes_read != expected_size {
        return Err(("File changed while it was being hashed.".into(), bytes_read));
    }
    let final_metadata = file.metadata().map_err(|error| (error.to_string(), bytes_read))?;
    if final_metadata.len() != expected_size
        || crate::safe_fs::file_identity(&file).as_deref() != Some(expected_identity) {
        return Err(("File identity or size changed while it was being hashed.".into(), bytes_read));
    }
    Ok((super::sha256_hex(&bytes), bytes_read))
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(label: &str) -> PathBuf {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        std::env::temp_dir().join(format!("ujani-{label}-{unique}"))
    }

    #[test]
    fn detects_empty_files_as_duplicates() {
        let root = temp_dir("empty-duplicates");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("empty-a.txt"), b"").unwrap();
        fs::write(root.join("empty-b.txt"), b"").unwrap();
        let result = scan_duplicates(&root, &CancellationToken::new()).unwrap();
        assert_eq!(result.duplicate_groups.len(), 1);
        assert_eq!(result.duplicate_groups[0].size_bytes, 0);
        assert_eq!(result.duplicate_groups[0].files.len(), 2);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn shared_hash_budget_processes_size_buckets_deterministically() {
        let root = temp_dir("duplicate-budget-order");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("small-a.txt"), b"aa").unwrap();
        fs::write(root.join("small-b.txt"), b"aa").unwrap();
        fs::write(root.join("large-a.txt"), b"bbbb").unwrap();
        fs::write(root.join("large-b.txt"), b"bbbb").unwrap();

        let first = scan_duplicates_with_budget(&root, &CancellationToken::new(), 4).unwrap();
        let second = scan_duplicates_with_budget(&root, &CancellationToken::new(), 4).unwrap();

        assert_eq!(first.hashed_files, 2);
        assert!(first.truncated);
        assert_eq!(first.duplicate_groups.len(), 1);
        assert_eq!(first.duplicate_groups[0].size_bytes, 2);
        assert_eq!(first.duplicate_groups[0].files[0].path, second.duplicate_groups[0].files[0].path);
        assert_eq!(first.duplicate_groups[0].sha256, second.duplicate_groups[0].sha256);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn exhausted_hash_budget_does_not_hide_empty_file_duplicates() {
        let root = temp_dir("empty-duplicates-budget");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("empty-a.txt"), b"").unwrap();
        fs::write(root.join("empty-b.txt"), b"").unwrap();
        fs::write(root.join("nonempty-a.txt"), b"data").unwrap();
        fs::write(root.join("nonempty-b.txt"), b"data").unwrap();

        let result = scan_duplicates_with_budget(&root, &CancellationToken::new(), 0).unwrap();

        assert!(result.truncated);
        assert_eq!(result.hashed_files, 2);
        assert_eq!(result.duplicate_groups.len(), 1);
        assert_eq!(result.duplicate_groups[0].size_bytes, 0);
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn counts_hard_link_aliases_once_but_keeps_independent_identical_copies() {
        let root = temp_dir("hard-link-duplicates");
        fs::create_dir_all(&root).unwrap();
        let original = root.join("original.bin");
        fs::write(&original, b"same bytes").unwrap();
        fs::hard_link(&original, root.join("alias.bin")).unwrap();
        fs::write(root.join("independent-copy.bin"), b"same bytes").unwrap();

        let result = scan_duplicates(&root, &CancellationToken::new()).unwrap();

        assert_eq!(result.hard_link_aliases, 1);
        assert_eq!(result.hashed_files, 2);
        assert_eq!(result.duplicate_groups.len(), 1);
        assert_eq!(result.duplicate_groups[0].files.len(), 2);
        assert!(result.note.contains("1 hard-link path alias"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn detects_duplicates_by_content_not_name() {
        let root = temp_dir("duplicates");
        fs::create_dir_all(root.join("nested")).unwrap();
        fs::write(root.join("one.txt"), "same content").unwrap();
        fs::write(root.join("nested").join("renamed.bin"), "same content").unwrap();
        fs::write(root.join("different.txt"), "other content").unwrap();
        let result = scan_duplicates(&root, &CancellationToken::new()).unwrap();
        assert_eq!(result.scanned_files, 3);
        assert_eq!(result.duplicate_groups.len(), 1);
        assert_eq!(result.duplicate_groups[0].files.len(), 2);
        assert_eq!(result.duplicate_groups[0].files[0].size_bytes, 12);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn does_not_follow_symlinks() {
        let root = temp_dir("symlinks");
        let outside = temp_dir("outside");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("secret.txt"), "same content").unwrap();
        #[cfg(unix)] std::os::unix::fs::symlink(outside.join("secret.txt"), root.join("linked.txt")).unwrap();
        let result = scan_duplicates(&root, &CancellationToken::new()).unwrap();
        assert_eq!(result.scanned_files, 0);
        fs::remove_dir_all(root).unwrap();
        fs::remove_dir_all(outside).unwrap();
    }

    #[test]
    fn enforces_directory_depth_limit() {
        let root = temp_dir("depth");
        let mut deep = root.clone();
        for level in 0..=MAX_DEPTH { deep.push(format!("d{level}")); }
        fs::create_dir_all(&deep).unwrap();
        let result = scan_duplicates(&root, &CancellationToken::new()).unwrap();
        assert!(result.truncated);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cancellation_stops_traversal() {
        let root = temp_dir("cancel");
        fs::create_dir_all(&root).unwrap();
        let token = CancellationToken::new();
        token.cancel();
        assert!(scan_duplicates(&root, &token).unwrap_err().contains("cancelled"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rejects_a_symlink_as_the_selected_root() {
        let root = temp_dir("root");
        fs::create_dir_all(&root).unwrap();
        let _link = root.with_extension("link");
        #[cfg(unix)] {
            std::os::unix::fs::symlink(&root, &_link).unwrap();
            assert!(scan_duplicates(&_link, &CancellationToken::new()).is_err());
            fs::remove_file(_link).unwrap();
        }
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn local_clock_uses_unix_epoch_milliseconds_and_rejects_pre_epoch_time() {
        assert_eq!(unix_epoch_millis_at(UNIX_EPOCH).unwrap(), 0);
        assert_eq!(
            unix_epoch_millis_at(UNIX_EPOCH + std::time::Duration::from_millis(1_234)).unwrap(),
            1_234
        );
        assert!(unix_epoch_millis_at(UNIX_EPOCH - std::time::Duration::from_millis(1)).is_err());
        let out_of_range = std::time::Duration::from_millis(u64::MAX)
            .checked_add(std::time::Duration::from_millis(1))
            .unwrap();
        assert!(unix_epoch_millis_from_duration(out_of_range).is_err());
    }
}


#[cfg(target_os = "android")]
#[tauri::command]
pub async fn find_duplicate_files(
    _app: AppHandle,
    _control: State<'_, super::TaskControlState>,
    _task_id: String,
) -> Result<DuplicateScanResult, String> {
    Err("Folder-based duplicate scanning is not available in the Android preview; Android Storage Access Framework support is not implemented yet.".into())
}
