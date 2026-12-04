#!/usr/bin/env python3
"""Guard reviewed ordering at high-risk Public AI native IPC boundaries.

This source-order check is deliberately conservative: it detects accidental
removal/reordering of known preflight gates. It is not a Rust parser, runtime
authorization proof, or substitute for handler-level negative tests.
"""
from __future__ import annotations

from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "apps/desktop/src-tauri/src/lib.rs"
FOLDER_SOURCE = ROOT / "apps/desktop/src-tauri/src/folder_import.rs"
HISTORY_SOURCE = ROOT / "apps/desktop/src-tauri/src/history.rs"
EVERYDAY_SOURCE = ROOT / "apps/desktop/src-tauri/src/everyday_tools.rs"
INSIGHTS_SOURCE = ROOT / "apps/desktop/src-tauri/src/file_insights.rs"
RECENT_SOURCE = ROOT / "apps/desktop/src-tauri/src/recent_files.rs"
SEARCH_SOURCE = ROOT / "apps/desktop/src-tauri/src/local_search.rs"
REMINDER_SOURCE = ROOT / "apps/desktop/src-tauri/src/reminder_store.rs"
CACHE_SOURCE = ROOT / "apps/desktop/src-tauri/src/search_cache.rs"


def command_body(source: str, name: str) -> str:
    marker = f"async fn {name}("
    start = source.find(marker)
    if start < 0:
        raise ValueError(f"native command {name} is missing")
    end = source.find("\n#[tauri::command]", start)
    if end < 0:
        end = len(source)
    return source[start:end]


def module_command_body(source: str, name: str) -> str:
    """Extract a command body from a secondary native module for source-order checks."""
    markers = (f"async fn {name}(", f"fn {name}(")
    starts = [position for marker in markers if (position := source.find(marker)) >= 0]
    if not starts:
        raise ValueError(f"native command {name} is missing from its module")
    start = min(starts)
    end = source.find("\n#[tauri::command]", start)
    if end < 0:
        end = source.find("\n#[cfg(test)]", start)
    if end < 0:
        end = len(source)
    return source[start:end]


def require_order(name: str, body: str, markers: tuple[str, ...]) -> None:
    positions = []
    for marker in markers:
        position = body.find(marker)
        if position < 0:
            raise ValueError(f"{name}: required security gate is missing: {marker}")
        positions.append(position)
    if positions != sorted(positions) or len(set(positions)) != len(positions):
        raise ValueError(f"{name}: security gates are not in the required order: {markers}")


def check_source(source: str, folder_source: str, history_source: str, everyday_source: str, insights_source: str, recent_source: str, search_source: str, reminder_source: str, cache_source: str) -> None:
    cloud = command_body(source, "execute_cloud_ai_task")
    require_order(
        "execute_cloud_ai_task",
        cloud,
        (
            "reserve_execution_receipt_slot(",
            "evaluate_registered_external_transfer(",
            "cloud_gateway::validate_request(",
            "native_consent::confirm_native(",
            "reserve_cloud_tokens(",
            "cloud_gateway::execute(",
            "dispatch_started = true",
        ),
    )

    model_pull = command_body(source, "pull_ollama_model")
    require_order(
        "pull_ollama_model",
        model_pull,
        (
            "with_verified_model_download_preflight(|| ())?",
            "native_consent::confirm_native(",
            "reserve_execution_receipt_slot(",
            "ollama::pull_model(",
        ),
    )
    model_preflight = source.find("fn with_verified_model_download_preflight")
    model_preflight_end = source.find("\n#[cfg(test)]", model_preflight)
    if model_preflight < 0 or model_preflight_end < 0:
        raise ValueError("pull_ollama_model: shared model-download preflight helper is missing")
    model_preflight_body = source[model_preflight:model_preflight_end]
    if "if !model_download_preflight_ready()" not in model_preflight_body or "return Err(" not in model_preflight_body:
        raise ValueError("pull_ollama_model: shared model-download preflight must fail closed before invoking its callback")
    if "fn model_download_preflight_ready() -> bool {\n    false\n}" not in source:
        raise ValueError(
            "pull_ollama_model: managed downloads must remain disabled until "
            "artifact provenance and daemon storage verification are implemented"
        )

    document = command_body(source, "execute_document_workflow")
    require_order(
        "execute_document_workflow",
        document,
        (
            "require_local_document_workflow_mode(&mode)?",
            "task_engine::validate_document_request(",
            "validate_document_workflow_content(",
            "register_active_task(",
            "get_capability_snapshot_for_task(",
            "require_local_operation(&snapshot, \"document.summarize\", &mode)?",
            "plan_task_graph(",
            "local_receipt_context(",
            "run_managed_task_registered(",
            "LocalTaskEngine::process_document(",
        ),
    )

    folder = command_body(folder_source, "process_selected_folder")
    signature = folder.split(") ->", 1)[0]
    if "path:" in signature or "folder_path" in signature:
        raise ValueError(
            "process_selected_folder: webview-supplied filesystem paths are forbidden"
        )
    require_order(
        "process_selected_folder",
        folder,
        (
            "validate_optional_model_identifier(",
            "register_active_task(",
            "get_capability_snapshot_for_task(",
            "require_local_operation(",
            "blocking_pick_folder(",
            "fresh_capability_snapshot",
            "run_folder_read_preflight(",
            "collect_selected_folder(",
            "local_receipt_context(",
            "run_managed_task_registered(",
        ),
    )

    document_task = command_body(source, "process_selected_document")
    require_order(
        "process_selected_document",
        document_task,
        (
            "validate_model_identifier(",
            "task_engine::validate_document_request(",
            "register_active_task(&control, &task_id)?;\n    let token = registration.token.clone();\n    ensure_task_not_cancelled(&token)?;",
            "let snapshot = get_capability_snapshot_for_task(&token).await?;\n    ensure_task_not_cancelled(&token)?;",
            'require_local_operation(&snapshot, "document.summarize", &mode)?',
            "local_receipt_context(",
            "run_managed_task_registered(",
        ),
    )

    summary = command_body(source, "summarize_selected_text")
    require_order(
        "summarize_selected_text",
        summary,
        (
            "validate_model_identifier(",
            "task_engine::validate_summarize_input(",
            "register_active_task(&control, &task_id)?;\n    let token = registration.token.clone();\n    ensure_task_not_cancelled(&token)?;",
            "let snapshot = get_capability_snapshot_for_task(&token).await?;\n    ensure_task_not_cancelled(&token)?;",
            'require_local_operation(&snapshot, "document.summarize", &mode)?',
            "local_receipt_context(",
            "run_managed_task_registered(",
        ),
    )

    translation = command_body(source, "translate_text_local")
    require_order(
        "translate_text_local",
        translation,
        (
            "validate_model_identifier(",
            "task_engine::validate_translation_input(",
            "register_active_task(&control, &task_id)?;\n    let token = registration.token.clone();\n    ensure_task_not_cancelled(&token)?;",
            "let snapshot = get_capability_snapshot_for_task(&token).await?;\n    ensure_task_not_cancelled(&token)?;",
            'require_local_operation(&snapshot, "translate.text", &mode)?',
            "local_receipt_context(",
            "run_managed_task_registered(",
        ),
    )

    local_chat = command_body(source, "execute_local_ai_task")
    require_order(
        "execute_local_ai_task",
        local_chat,
        (
            "ollama::validate_chat_input(",
            "register_active_task(&control, &task_id)?;\n    let token = registration.token.clone();\n    ensure_task_not_cancelled(&token)?;",
            "let capability_snapshot = get_capability_snapshot_for_task(&token).await?;\n    ensure_task_not_cancelled(&token)?;",
            "plan_local_task(",
            "ollama::list_models()",
            "if !installed_models.iter().any(|installed| installed.name == model)",
            "MemoryReservation::acquire_queued(",
            "reserve_execution_receipt_slot(",
            "LocalTaskEngine::execute_stream(",
            "_ = token.cancelled()",
        ),
    )

    pdf = command_body(source, "process_selected_pdf")
    require_order(
        "process_selected_pdf",
        pdf,
        (
            "validate_model_identifier(",
            "task_engine::validate_pdf_metadata(",
            "validate_bounded_pdf_encoded_length(",
            "register_active_task(",
            "get_capability_snapshot_for_task(",
            "require_local_operation(",
            "decode_pdf_upload_off_thread(",
            "local_receipt_context(",
            "run_managed_task_registered(",
        ),
    )

    # History listing can create the database, migrate legacy rows and prune
    # expired entries. Probe settings read-only first, then reserve the receipt
    # before the first mutating open().
    history_list = module_command_body(history_source, "list_task_history")
    require_order(
        "list_task_history",
        history_list,
        (
            "settings_read_only(&app)?",
            "if !settings.enabled",
            "crate::with_local_state_receipt(",
            "let db = open(&app)?;",
            "if !is_enabled(&db)?",
            "let key = history_key(&db)?;",
            "migrate_plaintext_rows(&db, &key)?;",
            "DELETE FROM task_history",
            "let entries = list_secure(&db, &key)?;",
        ),
    )

    history_enable = module_command_body(history_source, "set_task_history_enabled")
    require_order(
        "set_task_history_enabled",
        history_enable,
        (
            "native_consent::confirm_native(",
            "if !approved",
            "crate::with_local_state_receipt(",
            "let db = open(&app)?;",
            "history_key(&db)?",
            "migrate_plaintext_rows(&db, &key)?;",
            "UPDATE history_settings",
        ),
    )

    history_save = module_command_body(history_source, "save_task_history")
    require_order(
        "save_task_history",
        history_save,
        (
            "validate_history_values(",
            "history_receipt_metadata(",
            "crate::with_local_state_receipt(",
            "let mut db = open(&app)?;",
            "if !is_enabled(&db)?",
            "history_key(&db)?",
            "migrate_plaintext_rows(&db, &key)?;",
            "save_secure(",
        ),
    )

    history_delete = module_command_body(history_source, "delete_task_history")
    require_order(
        "delete_task_history",
        history_delete,
        (
            "if entry_id <= 0",
            "crate::native_consent::confirm_native(",
            "if !approved",
            "crate::with_local_state_receipt(",
            "let db = open(&app)?;",
            "DELETE FROM task_history",
        ),
    )

    history_clear = module_command_body(history_source, "clear_task_history")
    require_order(
        "clear_task_history",
        history_clear,
        (
            "crate::native_consent::confirm_native(",
            "if !approved",
            "crate::with_local_state_receipt(",
            "let db = open(&app)?;",
            "DELETE FROM task_history",
        ),
    )


    # Scoped filesystem preview commands must obtain an explicit native folder
    # selection, re-check the capability snapshot after the picker returns, and
    # only then begin bounded traversal. UI visibility is not the permission.
    duplicate_scan = module_command_body(everyday_source, "find_duplicate_files")
    require_order(
        "find_duplicate_files",
        duplicate_scan,
        (
            "register_active_task(",
            "ensure_task_not_cancelled(",
            "get_selected_folder_capability_snapshot_for_task(",
            "let selected = super::run_selected_folder_preflight(",
            "await_selected_folder_picker(",
            "require_selected_folder(",
            "let fresh_snapshot =",
            "let worker = super::run_selected_folder_preflight(",
            "scan_duplicates(",
        ),
    )

    large_scan = module_command_body(insights_source, "find_large_files")
    require_order(
        "find_large_files",
        large_scan,
        (
            "MIN_THRESHOLD_BYTES",
            "register_active_task(",
            "get_selected_folder_capability_snapshot_for_task(",
            "let selected = super::run_selected_folder_preflight(",
            "await_selected_folder_picker(",
            "require_selected_folder(",
            "let fresh_snapshot =",
            "let worker = super::run_selected_folder_preflight(",
            "scan_large_files(",
        ),
    )

    recent_scan = module_command_body(recent_source, "find_recent_files")
    require_order(
        "find_recent_files",
        recent_scan,
        (
            "validate_recent_file_window(",
            "register_active_task(",
            "get_selected_folder_capability_snapshot_for_task(",
            "let selected = super::run_selected_folder_preflight(",
            "let selected = tokio::select!",
            "require_selected_folder(",
            "let fresh_snapshot =",
            "let worker = super::run_selected_folder_preflight(",
            "scan_recent_files(",
        ),
    )

    local_search = module_command_body(search_source, "find_local_files")
    require_order(
        "find_local_files",
        local_search,
        (
            "query = query.trim().to_lowercase()",
            "register_active_task(",
            "get_selected_folder_capability_snapshot_for_task(",
            "let selected = super::run_selected_folder_preflight(",
            "let selected = selected.await",
            "if token.is_cancelled()",
            "let fresh_snapshot =",
            "let selected_folder_read = super::run_selected_folder_preflight(",
            "collect_candidates(",
        ),
    )

    reminder = module_command_body(reminder_source, "manage_local_reminders")
    require_order(
        "manage_local_reminders",
        reminder,
        (
            "native_confirmation(&request)?",
            "crate::native_consent::confirm_native(",
            "start_storage_worker_after_native_approval(",
            "spawn_blocking(",
        ),
    )

    cache_settings = module_command_body(cache_source, "set_local_search_cache_settings")
    require_order(
        "set_local_search_cache_settings",
        cache_settings,
        (
            "ALLOWED_RETENTION_DAYS.contains(",
            "cache_enabled_without_mutation(",
            "cache_enable_confirmation_required(",
            "crate::native_consent::confirm_native(",
            "if !approved",
            "crate::with_local_state_receipt(",
            "let mut db = open(&app)?;",
            "transaction_with_behavior(TransactionBehavior::Immediate)",
        ),
    )

def main() -> int:

    try:
        check_source(
            SOURCE.read_text(encoding="utf-8"),
            FOLDER_SOURCE.read_text(encoding="utf-8"),
            HISTORY_SOURCE.read_text(encoding="utf-8"),
            EVERYDAY_SOURCE.read_text(encoding="utf-8"),
            INSIGHTS_SOURCE.read_text(encoding="utf-8"),
            RECENT_SOURCE.read_text(encoding="utf-8"),
            SEARCH_SOURCE.read_text(encoding="utf-8"),
            REMINDER_SOURCE.read_text(encoding="utf-8"),
            CACHE_SOURCE.read_text(encoding="utf-8"),
        )
    except (OSError, ValueError) as error:
        print(f"Native IPC sensitive-boundary guard failed: {error}")
        return 1
    print(
        "Native IPC sensitive-boundary ordering passed for cloud transfer, "
        "managed model pull, document workflows, local summaries, translation, "
        "local chat, PDF processing, history, scoped file previews, reminders and cache settings. This is a source-order guard "
        "only; runtime denial-before-side-effect tests and OS/device evidence "
        "remain separate requirements."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
