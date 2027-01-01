#!/usr/bin/env python3
"""Guard reviewed ordering at high-risk Public AI native IPC boundaries.

This source-order check is deliberately conservative: it detects accidental
removal/reordering of known preflight gates. It is not a Rust parser, runtime
authorization proof, or substitute for handler-level negative tests.
"""
from __future__ import annotations

from pathlib import Path
import re

from check_native_command_security_map import (
    find_matching_delimiter,
    rust_function_body,
    strip_rust_noncode,
)

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "apps/desktop/src-tauri/src/lib.rs"
FOLDER_SOURCE = ROOT / "apps/desktop/src-tauri/src/folder_import.rs"
HISTORY_SOURCE = ROOT / "apps/desktop/src-tauri/src/history.rs"
LOCAL_SEARCH_SOURCE = ROOT / "apps/desktop/src-tauri/src/local_search.rs"
EVERYDAY_TOOLS_SOURCE = ROOT / "apps/desktop/src-tauri/src/everyday_tools.rs"
FILE_INSIGHTS_SOURCE = ROOT / "apps/desktop/src-tauri/src/file_insights.rs"
RECENT_FILES_SOURCE = ROOT / "apps/desktop/src-tauri/src/recent_files.rs"


def function_signature(source: str, name: str) -> str:
    """Return a Rust function signature, using masked syntax to locate its body."""
    masked = strip_rust_noncode(source)
    match = re.search(
        rf"\bfn\s+{re.escape(name)}\s*(?:<[^()]*>)?\s*\(",
        masked,
    )
    if not match:
        raise ValueError(f"native function {name} is missing")
    opening_paren = masked.find("(", match.start())
    closing_paren = find_matching_delimiter(masked, opening_paren, "(", ")")
    opening_brace = masked.find("{", closing_paren + 1)
    if opening_brace < 0:
        raise ValueError(f"native function {name} has no body")
    return source[match.start():opening_brace]


def command_body(source: str, name: str) -> str:
    """Extract the actual body of a native async command, ignoring comments and strings."""
    return rust_function_body(source, name)


def sync_command_body(source: str, name: str) -> str:
    """Extract the actual body of a synchronous native command."""
    return rust_function_body(source, name)


def module_command_body(source: str, name: str) -> str:
    """Extract a command body from a secondary native module."""
    return rust_function_body(source, name)


def async_function_body(source: str, name: str) -> str:
    """Extract an async helper's balanced Rust body, not its first nested block."""
    return rust_function_body(source, name)


def generic_function_body(source: str, name: str) -> str:
    """Extract a generic Rust helper using balanced syntax-aware delimiters."""
    return rust_function_body(source, name)


def require_order(name: str, body: str, markers: tuple[str, ...]) -> None:
    # Search from the previous match so repeated preflight operations (before
    # and after the user-visible picker) must use distinct sequential occurrences.
    cursor = 0
    for marker in markers:
        position = body.find(marker, cursor)
        if position < 0:
            raise ValueError(
                f"{name}: required security gate is missing or out of order after offset {cursor}: {marker}"
            )
        cursor = position + len(marker)


def check_document_workflow_policy(source: str) -> None:
    workflow_authorizer = generic_function_body(source, "authorize_document_workflow_operations")
    require_order(
        "authorize_document_workflow_operations",
        workflow_authorizer,
        (
            'authorize("file.analyze_text")?',
            'authorize("document.summarize")?',
            "if translation_requested",
            'authorize("translate.text")?',
        ),
    )

    workflow_graph = generic_function_body(source, "document_workflow_task_graph")
    require_order(
        "document_workflow_task_graph",
        workflow_graph,
        (
            '"file.analyze_text"',
            '"document.summarize"',
            "if translation_requested",
            '"translate.text"',
        ),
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
            "require_document_workflow_operations(&snapshot, &mode, translation_language.is_some())?",
            "document_workflow_task_graph(translation_language.is_some())",
            "plan_task_graph(",
            "local_document_receipt_context(",
            "run_managed_task_registered(",
            "LocalTaskEngine::process_document(",
        ),
    )
    
    

def strip_rust_comments(text: str) -> str:
    """Blank Rust comments while preserving string literals used as policy values."""
    output: list[str] = []
    index = 0

    def blank(segment: str) -> str:
        return "".join("\\n" if char == "\\n" else " " for char in segment)

    while index < len(text):
        if text.startswith("//", index):
            newline = text.find("\\n", index + 2)
            end = len(text) if newline < 0 else newline
            output.append(blank(text[index:end]))
            index = end
            continue
        if text.startswith("/*", index):
            start = index
            index += 2
            depth = 1
            while index < len(text) and depth:
                if text.startswith("/*", index):
                    depth += 1
                    index += 2
                elif text.startswith("*/", index):
                    depth -= 1
                    index += 2
                else:
                    index += 1
            if depth:
                raise ValueError("unterminated Rust block comment")
            output.append(blank(text[start:index]))
            continue
        raw = re.match(r'r(#+)?"', text[index:])
        if raw:
            hashes = raw.group(1) or ""
            terminator = '"' + hashes
            start = index
            index += raw.end()
            end = text.find(terminator, index)
            if end < 0:
                raise ValueError("unterminated Rust raw string")
            index = end + len(terminator)
            output.append(text[start:index])
            continue
        if text[index] == '"':
            start = index
            index += 1
            while index < len(text):
                if text[index] == "\\\\":
                    index += 2
                elif text[index] == '"':
                    index += 1
                    break
                else:
                    index += 1
            else:
                raise ValueError("unterminated Rust string literal")
            output.append(text[start:index])
            continue
        char_literal = re.match(
            r"'(?:\\\\(?:u\\{[0-9A-Fa-f_]+\\}|x[0-9A-Fa-f]{2}|.)|[^\\\\'\\n])'",
            text[index:],
        )
        if char_literal:
            output.append(char_literal.group(0))
            index += char_literal.end()
            continue
        output.append(text[index])
        index += 1
    return "".join(output)


def selected_folder_preflight_arguments(body: str, command: str) -> list[str]:
    """Return the raw arguments of each selected-folder preflight call."""
    masked = strip_rust_noncode(body)
    marker = "run_selected_folder_preflight("
    arguments = []
    cursor = 0
    while True:
        position = masked.find(marker, cursor)
        if position < 0:
            break
        opening_paren = position + len(marker) - 1
        closing_paren = find_matching_delimiter(masked, opening_paren, "(", ")")
        arguments.append(body[opening_paren + 1:closing_paren])
        cursor = closing_paren + 1
    if len(arguments) != 2:
        raise ValueError(
            f"{command}: expected exactly two selected-folder preflight calls, found {len(arguments)}"
        )
    return arguments


def check_selected_folder_preflight_capabilities(
    body: str, command: str, capability: str,
) -> None:
    """Bind the operation-specific capability to both picker and scan preflights."""
    calls = selected_folder_preflight_arguments(body, command)
    for index, arguments in enumerate(calls):
        comment_free = strip_rust_comments(arguments)
        if capability not in comment_free:
            phase = "before picker" if index == 0 else "after picker"
            raise ValueError(
                f"{command}: {phase} preflight does not request {capability}"
            )
    post_picker_code = strip_rust_noncode(calls[1])
    if not re.search(r"\\bfresh_snapshot\\b", post_picker_code):
        raise ValueError(
            f"{command}: post-picker preflight must use the fresh capability snapshot"
        )


def check_selected_folder_preview_boundary(
    source: str, command: str, capability: str, picker_wait: str, scanner: str,
    validation: str | None = None,
) -> None:
    """Require fresh selected-folder authorization before and after the native picker."""
    signature = function_signature(source, command)
    if re.search(r"\b(?:path|folder_path|root_path)\s*:", signature):
        raise ValueError(f"{command}: webview-supplied filesystem paths are forbidden")
    body = module_command_body(source, command)
    markers = []
    if validation is not None:
        markers.append(validation)
    markers.extend((
        "register_active_task(",
        "ensure_task_not_cancelled(&token)?",
        "get_selected_folder_capability_snapshot_for_task(&token).await",
        "run_selected_folder_preflight(",
        capability,
        "blocking_pick_folder()",
        picker_wait,
        "require_selected_folder(",
        "if token.is_cancelled()",
        "get_selected_folder_capability_snapshot_for_task(&token).await",
        "run_selected_folder_preflight(",
        f"{scanner}(&folder",
    ))
    require_order(command, body, tuple(markers))
    check_selected_folder_preflight_capabilities(body, command, capability)

def check_source(source: str, folder_source: str, history_source: str, local_search_source: str, everyday_tools_source: str, file_insights_source: str, recent_files_source: str) -> None:
    check_document_workflow_policy(source)

    # Read-only previews still disclose selected-folder metadata. Revalidate the
    # operation-specific capability after the picker returns and before traversal.
    check_selected_folder_preview_boundary(everyday_tools_source, "find_duplicate_files",
        '"file.duplicates.preview"', "await_selected_folder_picker(", "scan_duplicates")
    check_selected_folder_preview_boundary(file_insights_source, "find_large_files",
        '"file.large_files.preview"', "await_selected_folder_picker(", "scan_large_files",
        "if !(MIN_THRESHOLD_BYTES..=MAX_THRESHOLD_BYTES).contains(&min_size_bytes)")
    check_selected_folder_preview_boundary(recent_files_source, "find_recent_files",
        '"file.recent.preview"', "_ = token.cancelled() => return Err", "scan_recent_files",
        "validate_recent_file_window(days)?")

    picker = async_function_body(source, "await_selected_folder_picker")
    require_order(
        "await_selected_folder_picker",
        picker,
        ("tokio::select! {", "biased;", "_ = token.cancelled()", "result = picker"),
    )

    # Local search must not leave the IPC task waiting on a blocking native
    # picker after cancellation. Revalidate the selected-folder scope before
    # the first directory traversal as well.
    local_search = command_body(local_search_source, "find_local_files")
    require_order(
        "find_local_files",
        local_search,
        (
            "register_active_task(",
            "get_selected_folder_capability_snapshot_for_task(&token).await",
            "run_selected_folder_preflight(",
            "blocking_pick_folder()",
            "super::await_selected_folder_picker(",
            "if token.is_cancelled()",
            "get_selected_folder_capability_snapshot_for_task(&token).await",
            "run_selected_folder_preflight(",
            "collect_candidates(",
        ),
    )

    task_limiter = async_function_body(source, "await_task_with_limits")
    require_order(
        "await_task_with_limits",
        task_limiter,
        ("tokio::select! {", "biased;", "_ = token.cancelled()", "outcome = tokio::time::timeout"),
    )
    cloud = async_function_body(source, "execute_cloud_ai_task")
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
            "tokio::select! {",
            "biased;",
            "_ = token.cancelled()",
            "outcome = tokio::time::timeout",
        ),
    )

    reservation = cloud.find("let receipt_slot = security_store::reserve_execution_receipt_slot(")
    if reservation < 0:
        raise ValueError("execute_cloud_ai_task: receipt reservation is missing")
    cloud_after_reservation = cloud[reservation:]
    for match in re.finditer(r"return Err\(", cloud_after_reservation):
        if "record_cloud_preflight_outcome(" not in cloud_after_reservation[match.start() : match.start() + 128]:
            raise ValueError(
                "execute_cloud_ai_task: every early return after receipt reservation "
                "must consume the reservation with a metadata-only outcome receipt"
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
            "tokio::select! {",
            "biased;",
            "_ = registration.token.cancelled()",
            "completed = tokio::time::timeout",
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

    text_analysis = command_body(source, "analyze_text_file")
    require_order(
        "analyze_text_file",
        text_analysis,
        ("validate_text_analysis_ipc(", "spawn_blocking("),
    )

    image_inspection = sync_command_body(source, "inspect_image_file")
    require_order(
        "inspect_image_file",
        image_inspection,
        ("validate_image_inspection_ipc(", "LocalTaskEngine::inspect_image("),
    )

    document_receipt = source.find("fn local_document_receipt_context(")
    document_receipt_end = source.find("\n}\n", document_receipt)
    if document_receipt < 0 or document_receipt_end < 0:
        raise ValueError("document receipt: metadata-only helper is missing or unbounded")
    document_receipt_body = source[document_receipt:document_receipt_end]
    if "(content_bytes as u64).to_be_bytes()" not in document_receipt_body:
        raise ValueError("document receipt: content length must be recorded as bounded metadata")
    if any(marker in document_receipt_body for marker in ("file_name", "content.as_bytes()", "data.as_slice()")):
        raise ValueError("document receipt: raw document identifiers or content must not enter the digest")

    folder = command_body(folder_source, "process_selected_folder")
    signature = function_signature(folder_source, "process_selected_folder")
    if "path:" in signature or "folder_path" in signature:
        raise ValueError(
            "process_selected_folder: webview-supplied filesystem paths are forbidden"
        )
    if "ollama::is_available(" in folder:
        raise ValueError(
            "process_selected_folder: use the bounded capability snapshot, not a second Ollama health probe"
        )
    helper_call = "folder_import_capability_snapshot(&operation_token, &operation_model).await?;"
    if folder.count(helper_call) != 2:
        raise ValueError(
            "process_selected_folder: initial managed and post-picker snapshots must use the model-aware helper"
        )

    helper_marker = "async fn folder_import_capability_snapshot("
    helper_start = folder_source.find(helper_marker)
    if helper_start < 0:
        raise ValueError("folder_import_capability_snapshot helper is missing")
    helper_end = folder_source.find("\n}\n", helper_start)
    if helper_end < 0:
        raise ValueError("could not bound folder_import_capability_snapshot helper")
    helper = folder_source[helper_start : helper_end + 3]
    require_order(
        "folder_import_capability_snapshot",
        helper,
        (
            "folder_import_needs_model_runtime(model)",
            "get_capability_snapshot_for_task(token).await",
            "get_selected_folder_capability_snapshot_for_task(token).await",
        ),
    )

    require_order(
        "process_selected_folder",
        folder,
        (
            "validate_optional_model_identifier(",
            "register_active_task(",
            "get_selected_folder_capability_snapshot_for_task(&task_token).await?;",
            'require_local_operation(&capability_snapshot, "file.import.selected", &mode)?;',
            'require_local_operation(&capability_snapshot, "file.analyze_text", &mode)?;',
            "local_receipt_context(",
            "run_managed_task_registered(",
            helper_call,
            "blocking_pick_folder(",
            helper_call,
            "run_folder_read_preflight(",
            "collect_selected_folder(",
        ),
    )

    folder_read_gate = generic_function_body(folder_source, "run_folder_read_preflight")
    require_order(
        "run_folder_read_preflight",
        folder_read_gate,
        (
            '"file.import.selected"',
            '"file.analyze_text"',
            "start_read()",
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
            "local_document_receipt_context(",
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
            "local_document_receipt_context(",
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
            "local_document_receipt_context(",
            "run_managed_task_registered(",
        ),
    )

    local_chat = command_body(source, "execute_local_ai_task")
    require_order(
        "execute_local_ai_task",
        local_chat,
        (
            "ollama::validate_chat_input(",
            "let started_at_unix_ms = SystemTime::now()",
            "register_active_task(&control, &task_id)?;\n    let token = registration.token.clone();",
            "reserve_execution_receipt_slot(",
            "let preflight = async",
            "ensure_task_not_cancelled(&token)?;",
            "let capability_snapshot = get_capability_snapshot_for_task(&token).await?;",
            "plan_local_task(",
            "ollama::list_models()",
            "if !installed_models.iter().any(|installed| installed.name == model)",
            "let reservation = resource_runtime::MemoryReservation::acquire_queued(",
            "ensure_task_not_cancelled(&token)?;\n        Ok(reservation)",
            "record_local_preflight_outcome(",
            "LocalTaskEngine::execute_stream(",
            "tokio::select! {",
            "biased;",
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
            "local_document_receipt_context(",
            "run_managed_task_registered(",
        ),
    )

    # The async IPC command is deliberately thin. SQLite/keyring access,
    # bounded legacy migration and retention cleanup run in a blocking worker.
    # The receipt remains inside that worker before the first mutating open().
    history_list = module_command_body(history_source, "list_task_history")
    require_order(
        "list_task_history",
        history_list,
        (
            "tauri::async_runtime::spawn_blocking(move || list_task_history_blocking(&app))",
            ".await",
            ".map_err(",
        ),
    )
    history_worker = module_command_body(history_source, "list_task_history_blocking")
    require_order(
        "list_task_history_blocking",
        history_worker,
        (
            "settings_read_only(app)?",
            "if !settings.enabled",
            "crate::with_local_state_receipt(",
            "let db = open(app)?;",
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


def main() -> int:

    try:
        check_source(
            SOURCE.read_text(encoding="utf-8"),
            FOLDER_SOURCE.read_text(encoding="utf-8"),
            HISTORY_SOURCE.read_text(encoding="utf-8"),
            LOCAL_SEARCH_SOURCE.read_text(encoding="utf-8"),
            EVERYDAY_TOOLS_SOURCE.read_text(encoding="utf-8"),
            FILE_INSIGHTS_SOURCE.read_text(encoding="utf-8"),
            RECENT_FILES_SOURCE.read_text(encoding="utf-8"),
        )
    except (OSError, ValueError) as error:
        print(f"Native IPC sensitive-boundary guard failed: {error}")
        return 1
    print(
        "Native IPC sensitive-boundary ordering passed for cloud transfer, "
        "managed model pull, metadata-only document workflows, local summaries, translation, "
        "local chat, PDF processing, history operations and all three selected-folder preview workflows. This is a source-order guard "
        "only; runtime denial-before-side-effect tests and OS/device evidence "
        "remain separate requirements."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
