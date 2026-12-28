//! Native, user-initiated folder import.
//!
//! The folder is selected by a native OS dialog inside Rust. No path is accepted
//! from the webview. Only direct child text files are read, in memory, with strict
//! batch limits. No directory grant is persisted and no recursive traversal occurs.

use serde::Serialize;
use std::{
    io::Read,
    path::Path,
    time::Duration,
};
use tauri_plugin_dialog::DialogExt;
use tokio_util::sync::CancellationToken;

const MAX_FILES: usize = 10;
const MAX_DIRECTORY_ENTRIES: usize = 5_000;
const MAX_FILE_BYTES: usize = 256 * 1024;
const MAX_TOTAL_BYTES: usize = 1024 * 1024;
const MAX_FOLDER_SCAN_DURATION: Duration = Duration::from_secs(15);
const MAX_REPORTED_SKIPPED_FILE_NAMES: usize = 10;
const SUPPORTED_EXTENSIONS: &[&str] = &[
    "txt", "md", "csv", "json", "rs", "py", "js", "ts", "html", "xml", "log",
];

/// Run the first selected-folder read only after a fresh capability snapshot has passed.
/// The callback is lazy so a cancelled task or lost capability cannot start filesystem I/O.
fn run_folder_read_preflight<T>(
    token: &CancellationToken,
    snapshot: Result<&crate::CapabilitySnapshot, String>,
    mode: &str,
    ollama_available: bool,
    start_read: impl FnOnce() -> T,
) -> Result<T, String> {
    crate::ensure_task_not_cancelled(token)?;
    let snapshot = snapshot?;
    crate::ensure_task_not_cancelled(token)?;
    crate::require_local_operation(snapshot, "file.import.selected", mode)?;
    crate::require_local_operation(snapshot, "file.analyze_text", mode)?;
    if ollama_available {
        crate::require_local_operation(snapshot, "document.summarize", mode)?;
    }
    crate::ensure_task_not_cancelled(token)?;
    Ok(start_read())
}

fn folder_import_needs_model_runtime(model: &str) -> bool {
    !model.trim().is_empty()
}

/// Read Ollama availability from the already validated capability snapshot.
/// Missing, duplicate or non-Available evidence never enables summarization.
fn local_ollama_available(snapshot: &crate::CapabilitySnapshot) -> bool {
    let mut matching = snapshot
        .capabilities
        .iter()
        .filter(|capability| capability.id == "ollama.local");
    matches!(
        (matching.next(), matching.next()),
        (Some(capability), None)
            if capability.state == ujani_core::capability::CapabilityState::Available
    )
}

/// Analysis-only folder imports use the OS-only capability probe. A model-backed
/// request uses the bounded full snapshot, avoiding a second Ollama health request.
async fn folder_import_capability_snapshot(
    token: &CancellationToken,
    model: &str,
) -> Result<crate::CapabilitySnapshot, String> {
    if folder_import_needs_model_runtime(model) {
        crate::get_capability_snapshot_for_task(token).await
    } else {
        crate::get_selected_folder_capability_snapshot_for_task(token).await
    }
}

/// Returns whether a direct-child path has an extension accepted by folder import.
fn is_supported_text_file(path: &Path) -> bool {
    let extension = path.extension().and_then(|value| value.to_str())
        .unwrap_or_default().to_ascii_lowercase();
    SUPPORTED_EXTENSIONS.contains(&extension.as_str())
}

fn safe_skipped_file_name(name: &str) -> String {
    name.chars()
        .take(255)
        .map(|character| {
            if character.is_control() {
                char::REPLACEMENT_CHARACTER
            } else {
                character
            }
        })
        .collect()
}

#[derive(Debug)]
struct SelectedTextFile {
    name: String,
    content: String,
    size_bytes: usize,
}

#[derive(Debug)]
struct CollectedFolder {
    files: Vec<SelectedTextFile>,
    skipped_file_count: usize,
    skipped_file_names: Vec<String>,
}

/// Build privacy-minimised receipt inputs for a selected-folder import.
///
/// Deliberately excludes filenames, paths and document bytes (including their
/// content hashes). File count, byte lengths and the selected local mode/model
/// are sufficient operational metadata; the task ID separately identifies the
/// managed operation. Equal-sized documents therefore do not become linkable
/// through a stable content-derived receipt digest.
fn folder_import_receipt_fields(
    mode: &str,
    model: &str,
    files: &[SelectedTextFile],
    skipped_file_count: usize,
) -> Vec<Vec<u8>> {
    let mut fields = vec![
        mode.as_bytes().to_vec(),
        model.as_bytes().to_vec(),
        (files.len() as u64).to_be_bytes().to_vec(),
        (skipped_file_count as u64).to_be_bytes().to_vec(),
    ];
    fields.extend(
        files
            .iter()
            .map(|file| (file.size_bytes as u64).to_be_bytes().to_vec()),
    );
    fields
}

#[derive(Serialize)]
pub struct FolderFileResult {
    file_name: String,
    size_bytes: usize,
    word_count: usize,
    line_count: usize,
    top_keywords: Vec<String>,
    summary: Option<String>,
    note: String,
}

#[derive(Serialize)]
pub struct FolderImportResult {
    cancelled: bool,
    files: Vec<FolderFileResult>,
    total_bytes: usize,
    skipped_file_count: usize,
    skipped_file_names: Vec<String>,
}

/// Opens a native OS folder picker and processes only its immediate text-file children.
/// The command deliberately accepts no filesystem path from the webview.
fn validate_optional_model_identifier(model: &str) -> Result<(), String> {
    if model.trim().is_empty() || ujani_core::validate_model_identifier(model) {
        Ok(())
    } else {
        Err("Invalid local model identifier.".into())
    }
}

#[cfg(not(target_os = "android"))]
#[tauri::command]
pub async fn process_selected_folder(
    app: tauri::AppHandle,
    control: tauri::State<'_, crate::TaskControlState>,
    task_id: String,
    mode: String,
    model: String,
) -> Result<FolderImportResult, String> {
    if mode != "fortress" && mode != "smart" {
        return Err("Folder processing is local-only. Select Fortress or Smart.".into());
    }
    validate_optional_model_identifier(&model)?;

    let registration = crate::register_active_task(&control, &task_id)?;
    let task_token = registration.token.clone();
    crate::ensure_task_not_cancelled(&task_token)?;

    // Check the dedicated folder-import and analysis capabilities using the
    // bounded OS-only snapshot. This keeps analysis-only use independent of Ollama.
    let capability_snapshot =
        crate::get_selected_folder_capability_snapshot_for_task(&task_token).await?;
    crate::ensure_task_not_cancelled(&task_token)?;
    crate::require_local_operation(&capability_snapshot, "file.import.selected", &mode)?;
    crate::require_local_operation(&capability_snapshot, "file.analyze_text", &mode)?;

    // Construct metadata-only receipt intent now; the managed runner reserves
    // durable receipt capacity before any model-runtime probe, picker or file read.
    let receipt_model = if model.trim().is_empty() {
        "analysis-only"
    } else {
        model.as_str()
    };
    let receipt = crate::local_receipt_context(
        "folder.import",
        receipt_model,
        &[mode.as_bytes()],
    )?;
    let task_receipt_context = receipt.clone();

    let picker_app = app.clone();
    let operation_token = task_token.clone();
    let operation_mode = mode.clone();
    let operation_model = model.clone();

    crate::run_managed_task_registered(
        app,
        task_id,
        "Folder import",
        receipt,
        ujani_core::NetworkActivity::unknown(),
        async move {
            // The runner has now admitted capacity and reserved the receipt slot.
            // Only a requested model triggers the bounded full runtime snapshot.
            let capability_snapshot =
                folder_import_capability_snapshot(&operation_token, &operation_model).await?;
            crate::ensure_task_not_cancelled(&operation_token)?;
            crate::require_local_operation(
                &capability_snapshot,
                "file.import.selected",
                &operation_mode,
            )?;
            crate::require_local_operation(
                &capability_snapshot,
                "file.analyze_text",
                &operation_mode,
            )?;
            let ollama_available = local_ollama_available(&capability_snapshot);
            if ollama_available {
                crate::require_local_operation(
                    &capability_snapshot,
                    "document.summarize",
                    &operation_mode,
                )?;
            }
            crate::ensure_task_not_cancelled(&operation_token)?;

            // Native picker only after receipt reservation and all requested
            // local-operation checks. No webview-supplied path is accepted.
            let picker_token = operation_token.clone();
            let picker = tauri::async_runtime::spawn_blocking(move || -> Result<Option<std::path::PathBuf>, String> {
                crate::ensure_task_not_cancelled(&picker_token)?;
                let Some(folder) = picker_app.dialog().file().blocking_pick_folder() else {
                    return Ok(None);
                };
                let path = folder
                    .into_path()
                    .map_err(|_| "The selected folder path is not a local filesystem path.".to_string())?;
                Ok(Some(path))
            });
            let selected = crate::await_selected_folder_picker(
                &operation_token,
                picker,
                "Folder import cancelled by user.",
                "Folder selection worker failed",
            )
            .await??;

            let Some(folder) = selected else {
                return Ok(FolderImportResult {
                    cancelled: true,
                    files: Vec::new(),
                    total_bytes: 0,
                    skipped_file_count: 0,
                    skipped_file_names: Vec::new(),
                });
            };

            // Refresh the same model-aware capability view after the user selects
            // a folder. A stale or revoked capability must stop before traversal.
            let fresh_capability_snapshot =
                folder_import_capability_snapshot(&operation_token, &operation_model).await?;
            crate::ensure_task_not_cancelled(&operation_token)?;
            let fresh_ollama_available = local_ollama_available(&fresh_capability_snapshot);
            let collect_token = operation_token.clone();
            let selected_folder_read = run_folder_read_preflight(
                &operation_token,
                Ok(&fresh_capability_snapshot),
                &operation_mode,
                fresh_ollama_available,
                move || {
                    tauri::async_runtime::spawn_blocking(move || {
                        collect_selected_folder(&folder, &collect_token)
                    })
                },
            )?;
            let collected = selected_folder_read
                .await
                .map_err(|error| format!("Selected-folder read worker failed: {error}"))??;
            let files = collected.files;
            let skipped_file_count = collected.skipped_file_count;
            let skipped_file_names = collected.skipped_file_names;
            let total_bytes = files.iter().map(|file| file.size_bytes).sum();
            let receipt_model = if operation_model.trim().is_empty() {
                "analysis-only"
            } else {
                operation_model.as_str()
            };
            let receipt_fields = folder_import_receipt_fields(
                &operation_mode,
                receipt_model,
                &files,
                skipped_file_count,
            );
            task_receipt_context.append_input_fields(&receipt_fields);
            let mut results = Vec::with_capacity(files.len());

            for file in files {
                crate::ensure_task_not_cancelled(&operation_token)?;
                let analysis =
                    crate::task_engine::LocalTaskEngine::analyze_text(&file.name, &file.content)?;
                let (summary, note) = if fresh_ollama_available {
                    match crate::task_engine::LocalTaskEngine::process_document(
                        file.name.clone(),
                        file.content,
                        operation_mode.clone(),
                        operation_model.clone(),
                        None,
                        |_, _| {},
                    )
                    .await
                    {
                        Ok(document) => (
                            Some(document.summary),
                            "Analysed and summarised by local Ollama. No cloud transfer."
                                .to_string(),
                        ),
                        Err(error) => (
                            None,
                            format!("Analysis completed; local summary failed: {error}"),
                        ),
                    }
                } else {
                    (
                        None,
                        "Analysis only. Ollama is not available; no cloud service was contacted."
                            .to_string(),
                    )
                };

                results.push(FolderFileResult {
                    file_name: analysis.file_name,
                    size_bytes: analysis.size_bytes,
                    word_count: analysis.word_count,
                    line_count: analysis.line_count,
                    top_keywords: analysis.top_keywords,
                    summary,
                    note,
                });
            }

            Ok(FolderImportResult {
                cancelled: false,
                files: results,
                total_bytes,
                skipped_file_count,
                skipped_file_names,
            })
        },
        registration,
    )
    .await
}

/// Reads a bounded, sorted set of supported direct-child text files without following links.
fn collect_selected_folder(folder: &Path, token: &CancellationToken) -> Result<CollectedFolder, String> {
    collect_selected_folder_with_budget(folder, token, MAX_FOLDER_SCAN_DURATION)
}

fn collect_selected_folder_with_budget(
    folder: &Path,
    token: &CancellationToken,
    max_duration: Duration,
) -> Result<CollectedFolder, String> {
    crate::ensure_task_not_cancelled(token)?;
    let walked = crate::safe_fs::walk_directory(
        folder,
        crate::safe_fs::WalkOptions {
            max_depth: 0,
            max_entries: MAX_DIRECTORY_ENTRIES,
            recursive: false,
            links: crate::safe_fs::LinkPolicy::Reject,
            errors: crate::safe_fs::WalkErrorPolicy::Reject,
            file_filter: Some(is_supported_text_file),
            max_duration: Some(max_duration),
        },
        token,
    )?;
    if walked.truncated {
        return Err(format!(
            "The selected folder exceeds the {MAX_DIRECTORY_ENTRIES}-entry or scan-time limit; choose a smaller folder or retry."
        ));
    }

    let selected_root = walked.root.clone();
    let mut files = Vec::new();
    let mut total_bytes = 0usize;
    let mut skipped_file_count = 0usize;
    let mut skipped_file_names = Vec::new();
    for entry in walked.files {
        crate::ensure_task_not_cancelled(token)?;
        // The walker returns lexical display paths and a stable identity captured
        // from an opened handle. Require a direct child, reopen under the selected
        // root, and compare identity before reading so a replaced path is rejected.
        if entry.path.parent() != Some(selected_root.as_path()) {
            return Err("A selected file no longer belongs directly to the chosen folder.".into());
        }
        let display_name = entry.name.to_string_lossy();
        if !ujani_core::valid_display_file_name(&display_name) {
            skipped_file_count += 1;
            if skipped_file_names.len() < MAX_REPORTED_SKIPPED_FILE_NAMES {
                skipped_file_names.push(safe_skipped_file_name(&display_name));
            }
            continue;
        }

        let handle = crate::safe_fs::open_regular_file_under_root(&selected_root, &entry.path)
            .map_err(|error| format!("Cannot safely open selected file: {error}"))?;
        if crate::safe_fs::file_identity(&handle) != entry.identity {
            return Err("A selected file changed identity after the directory scan; retry the import.".into());
        }
        let metadata = handle.metadata()
            .map_err(|error| format!("Cannot inspect selected file handle: {error}"))?;
        if metadata.len() > MAX_FILE_BYTES as u64 {
            return Err(format!("{} exceeds the 256 KiB per-file limit.", entry.name.to_string_lossy()));
        }

        let mut bytes = Vec::with_capacity(metadata.len() as usize);
        handle.take((MAX_FILE_BYTES + 1) as u64).read_to_end(&mut bytes)
            .map_err(|error| format!("Cannot read selected file: {error}"))?;
        if bytes.len() > MAX_FILE_BYTES {
            return Err("A selected file grew beyond the 256 KiB limit while being read.".into());
        }

        total_bytes = total_bytes.checked_add(bytes.len())
            .ok_or_else(|| "Folder size overflow.".to_string())?;
        if total_bytes > MAX_TOTAL_BYTES {
            return Err("The selected folder exceeds the 1 MiB total import limit.".into());
        }
        let content = String::from_utf8(bytes)
            .map_err(|_| format!("{} is not valid UTF-8 text.", entry.name.to_string_lossy()))?;

        files.push(SelectedTextFile {
            name: display_name.into_owned(),
            size_bytes: content.len(),
            content,
        });
        if files.len() > MAX_FILES {
            return Err("The selected folder contains more than 10 supported text files.".into());
        }
    }

    files.sort_by_cached_key(|file| file.name.to_lowercase());
    Ok(CollectedFolder {
        files,
        skipped_file_count,
        skipped_file_names,
    })
}

#[cfg(test)]
mod tests {
    use super::{
        collect_selected_folder, collect_selected_folder_with_budget,
        folder_import_needs_model_runtime, validate_optional_model_identifier, MAX_FILE_BYTES,
        MAX_TOTAL_BYTES,
    };
    #[cfg(unix)]
    use super::MAX_REPORTED_SKIPPED_FILE_NAMES;
    use tokio_util::sync::CancellationToken;
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    static NEXT_DIR: AtomicUsize = AtomicUsize::new(0);

    struct TestFolder(PathBuf);

    impl TestFolder {
        fn new() -> Self {
            let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "ujani-folder-import-test-{}-{id}",
                std::process::id()
            ));
            fs::create_dir_all(&path).expect("create test folder");
            Self(path)
        }
    }

    impl Drop for TestFolder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn folder_import_receipt_fields_exclude_names_and_document_content() {
        let first = super::SelectedTextFile {
            name: "private-invoice-001.txt".into(),
            content: "secret-a".into(),
            size_bytes: 8,
        };
        let second = super::SelectedTextFile {
            name: "confidential-notes.txt".into(),
            content: "secret-b".into(),
            size_bytes: 8,
        };
        let fields = super::folder_import_receipt_fields(
            "smart",
            "analysis-only",
            &[first],
            2,
        );
        let changed_private_content = super::folder_import_receipt_fields(
            "smart",
            "analysis-only",
            &[second],
            2,
        );

        // Same operational shape yields the same receipt inputs regardless of
        // private filename/content, preventing content-derived equality leakage.
        assert_eq!(fields, changed_private_content);
        assert_eq!(fields.len(), 5);
        assert_eq!(fields[0].as_slice(), b"smart");
        assert_eq!(fields[1].as_slice(), b"analysis-only");
        assert_eq!(fields[2], 1_u64.to_be_bytes().to_vec());
        assert_eq!(fields[3], 2_u64.to_be_bytes().to_vec());
        assert_eq!(fields[4], 8_u64.to_be_bytes().to_vec());
        assert!(!fields.iter().any(|field| field.as_slice() == b"private-invoice-001.txt"));
        assert!(!fields.iter().any(|field| field.as_slice() == b"secret-a"));
        assert!(!fields.iter().any(|field| field.as_slice() == b"confidential-notes.txt"));
        assert!(!fields.iter().any(|field| field.as_slice() == b"secret-b"));
    }

    #[test]
    fn folder_import_receipt_fields_bind_only_operational_shape() {
        let make_file = || super::SelectedTextFile {
            name: "private.txt".into(),
            content: "private content".into(),
            size_bytes: 8,
        };
        let baseline =
            super::folder_import_receipt_fields("smart", "model-a", &[make_file()], 1);

        let larger_file = super::SelectedTextFile {
            name: "private.txt".into(),
            content: "private content".into(),
            size_bytes: 9,
        };
        let larger =
            super::folder_import_receipt_fields("smart", "model-a", &[larger_file], 1);
        assert_ne!(baseline, larger, "file byte length must bind the receipt shape");

        let additional_file = super::folder_import_receipt_fields(
            "smart",
            "model-a",
            &[make_file(), make_file()],
            1,
        );
        assert_ne!(baseline, additional_file, "file count must bind the receipt shape");

        let different_skipped_count =
            super::folder_import_receipt_fields("smart", "model-a", &[make_file()], 2);
        assert_ne!(
            baseline, different_skipped_count,
            "skipped-file count must bind the receipt shape"
        );
    }
    #[test]
    fn folder_import_final_receipt_binds_operational_shape_without_private_content() {
        let digest = |files: Vec<super::SelectedTextFile>, skipped: usize| {
            let context =
                crate::local_receipt_context("folder.import", "analysis-only", &[b"smart"])
                    .expect("valid receipt context");
            let fields =
                super::folder_import_receipt_fields("smart", "analysis-only", &files, skipped);
            context.append_input_fields(&fields);
            context.finalized_input_sha256()
        };
        let file = |name: &str, content: &str, size_bytes| super::SelectedTextFile {
            name: name.into(),
            content: content.into(),
            size_bytes,
        };

        let first = digest(vec![file("private-a.txt", "secret-a", 8)], 2);
        let same_shape_private_data = digest(vec![file("private-b.txt", "secret-b", 8)], 2);
        assert_eq!(first, same_shape_private_data);

        let different_size = digest(vec![file("private-a.txt", "secret-a", 9)], 2);
        let different_count = digest(
            vec![file("private-a.txt", "secret-a", 8), file("private-c.txt", "secret-c", 8)],
            2,
        );
        let different_skipped_count = digest(vec![file("private-a.txt", "secret-a", 8)], 3);
        assert_ne!(first, different_size);
        assert_ne!(first, different_count);
        assert_ne!(first, different_skipped_count);
    }

    #[test]
    fn production_folder_import_appends_shape_metadata_after_collection_before_processing() {
        let source = include_str!("folder_import.rs");
        let collected = source
            .find("let files = collected.files")
            .expect("folder import must collect selected files");
        let append = source
            .find("task_receipt_context.append_input_fields(&receipt_fields)")
            .expect("folder import must append late-bound receipt metadata");
        let processing = source
            .find("for file in files")
            .expect("folder import must process the collected files");
        assert!(collected < append && append < processing);
    }

    #[test]
    fn analysis_only_folder_import_does_not_require_model_runtime() {
        assert!(!folder_import_needs_model_runtime(""));
        assert!(!folder_import_needs_model_runtime("   "));
        assert!(folder_import_needs_model_runtime("qwen2.5:1.5b"));
    }

    #[test]
    fn folder_import_uses_only_an_available_ollama_capability_from_its_snapshot() {
        let mut snapshot = crate::selected_folder_capability_snapshot(4096, true, false);
        assert!(!super::local_ollama_available(&snapshot));

        snapshot.capabilities.push(ujani_core::capability::CapabilityRecord {
            id: "ollama.local".into(),
            category: "model_runtime".into(),
            state: ujani_core::capability::CapabilityState::Unavailable,
            source: "test loopback health check".into(),
            detail: "Ollama is not detected".into(),
        });
        assert!(!super::local_ollama_available(&snapshot));

        snapshot.capabilities.last_mut().unwrap().state =
            ujani_core::capability::CapabilityState::Available;
        assert!(super::local_ollama_available(&snapshot));

        snapshot.capabilities.push(ujani_core::capability::CapabilityRecord {
            id: "ollama.local".into(),
            category: "model_runtime".into(),
            state: ujani_core::capability::CapabilityState::Available,
            source: "duplicate test capability".into(),
            detail: "Conflicting duplicate must fail closed".into(),
        });
        assert!(!super::local_ollama_available(&snapshot));
    }

    #[test]
    fn optional_model_identifier_allows_analysis_only_and_valid_models() {
        assert!(validate_optional_model_identifier("").is_ok());
        assert!(validate_optional_model_identifier("   ").is_ok());
        assert!(validate_optional_model_identifier("qwen2.5:7b").is_ok());
        assert!(validate_optional_model_identifier("team/model").is_ok());
    }

    #[test]
    fn optional_model_identifier_rejects_path_like_and_malformed_values() {
        for model in ["../model", "team/../model", "/model", "model/", "ollama://host/model", "bad model"] {
            assert!(validate_optional_model_identifier(model).is_err(), "accepted {model:?}");
        }
        let oversized = "x".repeat(129);
        assert!(validate_optional_model_identifier(&oversized).is_err());
    }

    #[test]
    fn capability_loss_after_picker_selection_prevents_folder_read_start() {
        let token = CancellationToken::new();
        let snapshot = crate::selected_folder_capability_snapshot(4096, false, false);
        let read_started = std::cell::Cell::new(false);
        let result = super::run_folder_read_preflight(
            &token,
            Ok(&snapshot),
            "smart",
            false,
            || read_started.set(true),
        );
        assert!(result.is_err());
        assert!(!read_started.get());
    }

    #[test]
    fn fresh_capability_allows_bounded_folder_read_start() {
        let token = CancellationToken::new();
        let snapshot = crate::selected_folder_capability_snapshot(4096, true, false);
        let result = super::run_folder_read_preflight(
            &token,
            Ok(&snapshot),
            "smart",
            false,
            || 7_u8,
        )
        .unwrap();
        assert_eq!(result, 7);
    }

    #[test]
    fn cancelled_task_after_capability_preflight_prevents_folder_read_start() {
        let token = CancellationToken::new();
        let snapshot = crate::selected_folder_capability_snapshot(4096, true, false);
        token.cancel();
        let read_started = std::cell::Cell::new(false);

        let result = super::run_folder_read_preflight(
            &token,
            Ok(&snapshot),
            "smart",
            false,
            || read_started.set(true),
        );

        assert!(result.is_err());
        assert!(!read_started.get());
    }

    #[test]
    fn failed_fresh_capability_lookup_prevents_folder_read_start() {
        let token = CancellationToken::new();
        let read_started = std::cell::Cell::new(false);

        let result = super::run_folder_read_preflight(
            &token,
            Err("capability store unavailable".into()),
            "smart",
            false,
            || read_started.set(true),
        );

        assert!(result.is_err());
        assert!(!read_started.get());
    }

    #[test]
    fn cancelled_task_is_rejected_before_folder_traversal() {
        let folder = TestFolder::new();
        fs::write(folder.0.join("safe.txt"), "content").unwrap();
        let token = CancellationToken::new();
        token.cancel();
        assert!(collect_selected_folder(&folder.0, &token).is_err());
    }

    #[test]
    fn rejects_folder_scan_when_time_budget_expires() {
        let folder = TestFolder::new();
        fs::write(folder.0.join("safe.txt"), "content").unwrap();
        let error = collect_selected_folder_with_budget(
            &folder.0,
            &CancellationToken::new(),
            std::time::Duration::from_millis(0),
        )
        .unwrap_err();
        assert!(error.contains("scan-time limit"));
    }

    #[test]
    fn reads_only_supported_immediate_text_files_in_sorted_order() {
        let folder = TestFolder::new();
        fs::write(folder.0.join("zeta.txt"), "last file").unwrap();
        fs::write(folder.0.join("alpha.md"), "first file").unwrap();
        fs::write(folder.0.join("ignored.exe"), "not imported").unwrap();
        fs::create_dir(folder.0.join("nested")).unwrap();
        fs::write(folder.0.join("nested").join("hidden.txt"), "not recursive").unwrap();

        let collected = collect_selected_folder(&folder.0, &CancellationToken::new()).unwrap();
        assert_eq!(collected.skipped_file_count, 0);
        assert_eq!(collected.files.len(), 2);
        assert_eq!(collected.files[0].name, "alpha.md");
        assert_eq!(collected.files[1].name, "zeta.txt");
    }

    #[cfg(unix)]
    #[test]
    fn skips_nonportable_display_names_without_aborting_valid_folder_files() {
        let folder = TestFolder::new();
        fs::write(folder.0.join("safe.txt"), "safe content").unwrap();
        fs::write(folder.0.join(r"team\notes.txt"), "path-like name").unwrap();
        fs::write(folder.0.join("notes:stream.txt"), "alternate stream name").unwrap();
        fs::write(folder.0.join("notes\n.txt"), "control character name").unwrap();

        let collected = collect_selected_folder(&folder.0, &CancellationToken::new()).unwrap();
        assert_eq!(collected.skipped_file_count, 3);
        assert!(collected.skipped_file_names.contains(&r"team\notes.txt".to_string()));
        assert!(collected.skipped_file_names.contains(&"notes:stream.txt".to_string()));
        assert!(collected.skipped_file_names.iter().any(|name| {
            name.starts_with("notes") && name.ends_with(".txt") && !name.chars().any(char::is_control)
        }));
        assert_eq!(collected.files.len(), 1);
        assert_eq!(collected.files[0].name, "safe.txt");
    }

    #[cfg(unix)]
    #[test]
    fn bounds_skipped_file_name_report() {
        let folder = TestFolder::new();
        for index in 0..12 {
            fs::write(folder.0.join(format!("invalid-{index}:name.txt")), "skipped").unwrap();
        }

        let collected = collect_selected_folder(&folder.0, &CancellationToken::new()).unwrap();
        assert_eq!(collected.skipped_file_count, 12);
        assert_eq!(collected.skipped_file_names.len(), MAX_REPORTED_SKIPPED_FILE_NAMES);
    }

    #[test]
    fn enforces_ten_file_batch_limit() {
        let folder = TestFolder::new();
        for index in 0..11 {
            fs::write(folder.0.join(format!("file-{index}.txt")), "hello").unwrap();
        }
        assert!(collect_selected_folder(&folder.0, &CancellationToken::new()).unwrap_err().contains("more than 10"));
    }

    #[test]
    fn rejects_oversized_file() {
        let folder = TestFolder::new();
        fs::write(folder.0.join("large.txt"), vec![b'x'; MAX_FILE_BYTES + 1]).unwrap();
        assert!(collect_selected_folder(&folder.0, &CancellationToken::new()).unwrap_err().contains("256 KiB"));
    }

    #[test]
    fn enforces_total_batch_size_limit() {
        let folder = TestFolder::new();
        let payload = vec![b'x'; MAX_FILE_BYTES];
        for index in 0..5 {
            fs::write(folder.0.join(format!("file-{index}.txt")), &payload).unwrap();
        }
        assert!(MAX_TOTAL_BYTES < payload.len() * 5);
        assert!(collect_selected_folder(&folder.0, &CancellationToken::new()).unwrap_err().contains("1 MiB"));
    }

    #[test]
    fn rejects_non_utf8_text() {
        let folder = TestFolder::new();
        fs::write(folder.0.join("invalid.txt"), [0xff, 0xfe, 0xfd]).unwrap();
        assert!(collect_selected_folder(&folder.0, &CancellationToken::new()).unwrap_err().contains("UTF-8"));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_a_symlinked_selected_root() {
        let folder = TestFolder::new();
        let link = folder.0.with_extension("link");
        std::os::unix::fs::symlink(&folder.0, &link).unwrap();

        let error = collect_selected_folder(&link, &CancellationToken::new()).unwrap_err();
        assert!(error.contains("symbolic link") || error.contains("reparse point"));
        let _ = fs::remove_file(link);
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_entries_in_selected_folder() {
        let folder = TestFolder::new();
        let outside = folder.0.with_extension("outside.txt");
        fs::write(&outside, "outside").unwrap();
        std::os::unix::fs::symlink(&outside, folder.0.join("escape.txt")).unwrap();
        assert!(collect_selected_folder(&folder.0, &CancellationToken::new()).unwrap_err().contains("symbolic link"));
        let _ = fs::remove_file(outside);
    }
}


#[cfg(target_os = "android")]
#[tauri::command]
pub async fn process_selected_folder(
    _app: tauri::AppHandle,
    _control: tauri::State<'_, crate::TaskControlState>,
    _task_id: String,
    _mode: String,
    _model: String,
) -> Result<FolderImportResult, String> {
    Err("Folder import is not available in the Android preview; Android Storage Access Framework support is not implemented yet.".into())
}
