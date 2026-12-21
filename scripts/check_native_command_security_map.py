#!/usr/bin/env python3
"""Check native IPC inventory completeness and selected security-wiring invariants.

These static checks catch regressions in known command paths. They do not prove
runtime enforcement, durable receipt integrity, sandbox effectiveness or absence
of alternate call paths; those still require code review and platform testing.
"""
from __future__ import annotations

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "apps/desktop/src-tauri/src/lib.rs"
MANIFEST = ROOT / "docs/native-command-security-map.json"
CORE_CAPABILITY = ROOT / "crates/ujani-core/src/capability.rs"
CORE_POLICY_GATE = ROOT / "crates/ujani-core/src/policy_gate.rs"
CORE_TASK_GRAPH = ROOT / "crates/ujani-core/src/task_graph.rs"
APP_SOURCE = ROOT / "apps/desktop/src/App.tsx"
UPDATE_NOTICE_SOURCE = ROOT / "apps/desktop/src/UpdateNotice.tsx"
FOLDER_IMPORT = ROOT / "apps/desktop/src-tauri/src/folder_import.rs"
LOCAL_SEARCH_SOURCE = ROOT / "apps/desktop/src-tauri/src/local_search.rs"
REMINDER_STORE = ROOT / "apps/desktop/src-tauri/src/reminder_store.rs"
HISTORY_SOURCE = ROOT / "apps/desktop/src-tauri/src/history.rs"
CACHE_SOURCE = ROOT / "apps/desktop/src-tauri/src/search_cache.rs"
SECURITY_STORE_SOURCE = ROOT / "apps/desktop/src-tauri/src/security_store.rs"
SECURITY_PROVIDERS_SOURCE = ROOT / "apps/desktop/src-tauri/src/security_providers.rs"
CORE_FILE_PROCESSOR = ROOT / "crates/ujani-core/src/file_processor.rs"
CORE_LIB = ROOT / "crates/ujani-core/src/lib.rs"
CORE_IMAGE_PROCESSOR = ROOT / "crates/ujani-core/src/image_processor.rs"
TASK_ENGINE = ROOT / "apps/desktop/src-tauri/src/task_engine.rs"


def find_matching_delimiter(source: str, opening_index: int, opening: str, closing: str) -> int:
    """Find a matching delimiter while ignoring Rust comments and string literals."""
    if opening_index >= len(source) or source[opening_index] != opening:
        raise ValueError(f"expected {opening!r} at delimiter start")
    depth = 0
    index = opening_index
    while index < len(source):
        if source.startswith("//", index):
            newline = source.find("\n", index + 2)
            index = len(source) if newline < 0 else newline + 1
            continue
        if source.startswith("/*", index):
            index += 2
            comment_depth = 1
            while index < len(source) and comment_depth:
                if source.startswith("/*", index):
                    comment_depth += 1
                    index += 2
                elif source.startswith("*/", index):
                    comment_depth -= 1
                    index += 2
                else:
                    index += 1
            if comment_depth:
                raise ValueError("unterminated Rust block comment")
            continue

        # Rust raw strings: r"...", r#"..."#, r##"..."##, etc.
        raw = re.match(r'r(#+)?"', source[index:])
        if raw:
            hashes = raw.group(1) or ""
            terminator = '"' + hashes
            index += raw.end()
            end = source.find(terminator, index)
            if end < 0:
                raise ValueError("unterminated Rust raw string")
            index = end + len(terminator)
            continue

        char = source[index]
        if char == '"':
            index += 1
            while index < len(source):
                if source[index] == "\\":
                    index += 2
                elif source[index] == '"':
                    index += 1
                    break
                else:
                    index += 1
            else:
                raise ValueError("unterminated Rust string literal")
            continue

        if char == opening:
            depth += 1
        elif char == closing:
            depth -= 1
            if depth == 0:
                return index
        index += 1
    raise ValueError(f"could not find matching {closing!r} delimiter")


def strip_rust_noncode(text: str) -> str:
    """Blank Rust comments and string literals without exposing their tokens."""
    output: list[str] = []
    index = 0

    def blank(segment: str) -> str:
        return "".join("\n" if char == "\n" else " " for char in segment)

    while index < len(text):
        if text.startswith("//", index):
            newline = text.find("\n", index + 2)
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
            output.append(blank(text[start:index]))
            continue

        # Rust character literals must be masked before string handling: a
        # literal such as '"' must not open a string that consumes later code.
        # The closing quote is required, so lifetimes like &'a str do not match.
        char_literal = re.match(
            r"'(?:\\(?:u\{[0-9A-Fa-f_]+\}|x[0-9A-Fa-f]{2}|.)|[^\\'\n])'",
            text[index:],
        )
        if char_literal:
            output.append(blank(char_literal.group(0)))
            index += char_literal.end()
            continue

        if text[index] == '"':
            start = index
            index += 1
            while index < len(text):
                if text[index] == "\\":
                    index += 2
                elif text[index] == '"':
                    index += 1
                    break
                else:
                    index += 1
            else:
                raise ValueError("unterminated Rust string literal")
            output.append(blank(text[start:index]))
            continue

        output.append(text[index])
        index += 1

    return "".join(output)


def command_tokens(text: str) -> list[str]:
    cleaned = strip_rust_noncode(text)
    return re.findall(r"(?<![\w$])(?:[A-Za-z_]\w*::)*[A-Za-z_]\w*", cleaned)


def rust_function_body(source: str, function_name: str) -> str:
    """Return the actual Rust function body, locating syntax only in masked code."""
    # Preserve offsets/newlines while blanking comments and strings first. This
    # prevents a commented-out fake fn declaration from shadowing the real item.
    masked = strip_rust_noncode(source)
    match = re.search(
        rf"\bfn\s+{re.escape(function_name)}\s*(?:<[^()]*>)?\s*\(",
        masked,
    )
    if not match:
        raise ValueError(f"could not locate Rust function {function_name}")
    opening_paren = masked.find("(", match.start())
    closing_paren = find_matching_delimiter(masked, opening_paren, "(", ")")
    opening_brace = masked.find("{", closing_paren + 1)
    if opening_brace < 0:
        raise ValueError(f"could not locate body for Rust function {function_name}")
    closing_brace = find_matching_delimiter(masked, opening_brace, "{", "}")
    return source[opening_brace + 1:closing_brace]


def missing_demo_command_guards(source: str) -> list[str]:
    """Identify demo commands whose own bodies lack the build-profile guard."""
    expected = ("list_local_models", "run_local_model_task", "run_local_task")
    missing = []
    for name in expected:
        try:
            body = rust_function_body(source, name)
        except ValueError:
            missing.append(name)
            continue
        if "debug_demo_commands_enabled" not in command_tokens(body):
            missing.append(name)
    return missing


def missing_file_metadata_guards(source: str) -> list[str]:
    """Ensure selected-file metadata IPC commands delegate to bounded core parsers."""
    expected = {
        "analyze_text_file": "LocalTaskEngine::analyze_text",
        "inspect_image_file": "LocalTaskEngine::inspect_image",
    }
    missing = []
    for command, validator in expected.items():
        try:
            body = rust_function_body(source, command)
        except ValueError:
            missing.append(command)
            continue
        if validator not in command_tokens(body):
            missing.append(command)
    return missing


def missing_document_ipc_preflight_guards(source: str) -> list[str]:
    """Require caller-controlled document inputs to be rejected before task/runtime work."""
    expected = {
        "execute_document_workflow": (
            "task_engine::validate_document_request",
            "register_active_task",
            "get_capability_snapshot_for_task",
            "require_document_workflow_operations",
            "dispatch_document_workflow_after_preflight",
        ),
        "process_selected_document": (
            "task_engine::validate_document_request",
            "register_active_task",
            "get_capability_snapshot_for_task",
            "require_local_operation",
            "run_managed_task_registered",
        ),
        "process_selected_pdf": (
            "task_engine::validate_pdf_metadata",
            "validate_bounded_pdf_encoded_length",
            "register_active_task",
            "get_capability_snapshot_for_task",
            "require_local_operation",
            "decode_pdf_upload_off_thread",
            "run_managed_task_registered",
        ),
        "summarize_selected_text": (
            "task_engine::validate_summarize_input",
            "register_active_task",
            "get_capability_snapshot_for_task",
            "require_local_operation",
            "run_managed_task_registered",
        ),
        "translate_text_local": (
            "task_engine::validate_translation_input",
            "register_active_task",
            "get_capability_snapshot_for_task",
            "require_local_operation",
            "run_managed_task_registered",
        ),
    }
    missing = []
    for command, ordered_tokens in expected.items():
        try:
            body = rust_function_body(source, command)
        except ValueError:
            missing.append(command)
            continue
        positions = [body.find(token) for token in ordered_tokens]
        if any(position < 0 for position in positions) or positions != sorted(positions):
            missing.append(command)
    return missing


def missing_document_workflow_stage_policy_guards(source: str) -> list[str]:
    """Require the workflow stage wrapper to delegate every stage to the shared policy gate."""
    try:
        body = rust_function_body(source, "require_document_workflow_operations")
    except ValueError:
        return ["require_document_workflow_operations:handler-not-found"]

    ordered_tokens = (
        "authorize_document_workflow_operations(",
        "require_local_operation(snapshot, operation_id, mode)",
    )
    positions = [body.find(token) for token in ordered_tokens]
    if any(position < 0 for position in positions) or positions != sorted(positions):
        return ["require_document_workflow_operations:must-authorize-each-stage-with-local-operation-policy"]
    return []


def missing_selected_document_operation_policy_guards(source: str) -> list[str]:
    """Require a separate local capability decision for every selected-document stage."""
    try:
        body = rust_function_body(source, "process_selected_document")
    except ValueError:
        return ["process_selected_document:handler-not-found"]

    ordered_tokens = (
        'require_local_operation(&snapshot, "file.analyze_text", &mode)?;',
        'require_local_operation(&snapshot, "document.summarize", &mode)?;',
        "if translation_language.is_some()",
        'require_local_operation(&snapshot, "translate.text", &mode)?;',
        "local_document_receipt_context(",
        "run_managed_task_registered(",
    )
    positions = [body.find(token) for token in ordered_tokens]
    if any(position < 0 for position in positions) or positions != sorted(positions):
        return ["process_selected_document:each-requested-stage-must-be-authorized-before-receipt-and-dispatch"]
    return []


def missing_defender_status_guards(source: str, adapter_source: str) -> list[str]:
    """Require native consent to fail closed before either bounded OS provider query."""
    missing = []
    guarded_commands = (
        ("get_security_provider_status", "security_providers::read_only_status"),
        ("get_defender_status", "security_providers::read_defender_status"),
    )
    for command, query_token in guarded_commands:
        try:
            body = rust_function_body(source, command)
        except ValueError:
            missing.append(command)
            continue
        ordered = (
            "confirm_native",
            "Duration::from_secs(120)",
            "run_after_native_confirmation",
            query_token,
        )
        positions = [body.find(token) for token in ordered]
        if any(position < 0 for position in positions) or positions != sorted(positions):
            missing.append(command + " consent/order")

    # The helper must receive a lazy closure and must return on denial before
    # invoking it. This keeps the static guard aligned with the runtime test.
    try:
        gate = rust_function_body(source, "run_after_native_confirmation")
    except ValueError:
        missing.append("native confirmation helper missing")
    else:
        gate_ordered = (
            "if !approved",
            "return Err(denied_message.to_string())",
            "operation().await",
        )
        gate_positions = [gate.find(token) for token in gate_ordered]
        if any(position < 0 for position in gate_positions) or gate_positions != sorted(gate_positions):
            missing.append("native confirmation helper must fail closed before invoking the query closure")

    for token in (
        "MAX_OUTPUT_BYTES: usize = 16 * 1024",
        "QUERY_TIMEOUT: Duration = Duration::from_secs(8)",
        ".kill_on_drop(true)",
        "GetSystemDirectoryW",
        "Get-MpComputerStatus -ErrorAction Stop",
    ):
        if token not in adapter_source:
            missing.append("Defender adapter " + token)
    if 'std::env::var_os("SystemRoot")' in adapter_source:
        missing.append("Defender adapter must not trust SystemRoot environment override")
    return missing


def missing_chat_ipc_preflight_guards(source: str) -> list[str]:
    """Reject invalid chat input before registration, then audit every registered preflight outcome."""
    try:
        body = rust_function_body(source, "execute_local_ai_task")
    except ValueError:
        return ["execute_local_ai_task"]

    # Input validation must happen before task ownership and receipt reservation.
    # Once registered, reserve a metadata-only receipt slot before capability/model
    # discovery and resource queueing so pre-dispatch failures can be recorded.
    ordered = (
        "ollama::validate_chat_input",
        "let started_at_unix_ms = SystemTime::now()",
        "register_active_task",
        "reserve_execution_receipt_slot",
        "get_capability_snapshot_for_task",
        "ollama::list_models",
        "MemoryReservation::acquire_queued",
        "record_local_preflight_outcome",
        "LocalTaskEngine::execute_stream",
    )
    executable_body = strip_rust_noncode(body)
    positions = [executable_body.find(token) for token in ordered]
    if any(position < 0 for position in positions) or positions != sorted(positions):
        return ["execute_local_ai_task"]
    return []



def missing_async_os_probe_offload_guards(native_source: str, task_engine_source: str) -> list[str]:
    """Keep synchronous OS resource probes off async command executors."""
    missing: list[str] = []
    try:
        resource_probe = rust_function_body(task_engine_source, "read_local_resource_snapshot")
        model_admission = rust_function_body(task_engine_source, "ensure_local_model_ready")
        capability_probe = rust_function_body(native_source, "get_capability_snapshot")
        device_info_command = rust_function_body(native_source, "get_device_info")
        device_info_collector = rust_function_body(native_source, "collect_device_info")
    except ValueError as error:
        return [str(error)]

    def has_suffix(tokens: list[str], suffix: str) -> bool:
        return any(token == suffix or token.endswith("." + suffix) or token.endswith("::" + suffix) for token in tokens)

    resource_tokens = command_tokens(resource_probe)
    if not all(has_suffix(resource_tokens, token) for token in ("spawn_blocking", "System::new", "refresh_memory", "available_memory")):
        missing.append("read_local_resource_snapshot must offload sysinfo memory probes")

    model_tokens = command_tokens(model_admission)
    if model_tokens.count("read_local_resource_snapshot") != 1:
        missing.append("ensure_local_model_ready must reuse exactly one resource snapshot")
    if any(has_suffix(model_tokens, token) for token in ("System::new", "refresh_memory", "available_memory")):
        missing.append("ensure_local_model_ready must not perform synchronous OS probes")

    capability_tokens = command_tokens(capability_probe)
    if not all(has_suffix(capability_tokens, token) for token in ("spawn_blocking", "System::new", "refresh_memory", "available_memory")):
        missing.append("get_capability_snapshot must offload sysinfo probes")

    device_command_tokens = command_tokens(device_info_command)
    collector_tokens = command_tokens(device_info_collector)
    if not has_suffix(device_command_tokens, "spawn_blocking") or not has_suffix(device_command_tokens, "collect_device_info"):
        missing.append("get_device_info must call its collector through spawn_blocking")
    if not all(has_suffix(collector_tokens, token) for token in ("System::new", "refresh_cpu_list", "refresh_memory")):
        missing.append("collect_device_info must keep OS reads in the blocking collector")
    return missing


def token_index(tokens: list[str], suffix: str) -> int:
    """Find a Rust identifier by its final path component."""
    return next(
        (index for index, token in enumerate(tokens)
         if token == suffix or token.endswith("." + suffix) or token.endswith("::" + suffix)),
        -1,
    )

def missing_model_recommendation_probe_offload_guards(source: str) -> list[str]:
    """Keep synchronous host memory discovery off the async model-recommendation command."""
    try:
        body = rust_function_body(source, "get_model_recommendation")
    except ValueError:
        return ["get_model_recommendation"]

    tokens = command_tokens(body)
    positions = [
        token_index(tokens, "spawn_blocking"),
        token_index(tokens, "System::new"),
        token_index(tokens, "refresh_memory"),
        token_index(tokens, "total_memory"),
        token_index(tokens, "available_memory"),
        token_index(tokens, "await"),
    ]
    if any(position < 0 for position in positions):
        return ["get_model_recommendation must offload bounded memory probes"]
    if positions != sorted(positions):
        return ["get_model_recommendation must run all sysinfo memory probes inside spawn_blocking"]
    return []


def missing_ollama_status_probe_offload_guards(source: str) -> list[str]:
    """Require all synchronous host inventory probes to execute inside one blocking worker."""
    try:
        body = rust_function_body(source, "get_ollama_status")
    except ValueError:
        return ["get_ollama_status"]

    masked = strip_rust_noncode(body)
    blocking_call = re.search(
        r"spawn_blocking\s*\(\s*(?:move\s*)?\|\|\s*\{", masked
    )
    if not blocking_call:
        return ["get_ollama_status must offload all host inventory probes inside spawn_blocking"]

    opening = masked.find("{", blocking_call.start())
    closing = find_matching_delimiter(masked, opening, "{", "}")
    worker_tokens = command_tokens(body[opening + 1:closing])
    outside_tokens = command_tokens(body[:opening] + body[closing + 1:])
    required = (
        "System::new",
        "refresh_cpu_list",
        "refresh_memory",
        "available_parallelism",
        "total_memory",
        "available_memory",
        "System::name",
        "System::os_version",
    )
    positions = [token_index(worker_tokens, token) for token in required]
    if any(position < 0 for position in positions) or positions != sorted(positions):
        return ["get_ollama_status must offload all host inventory probes inside spawn_blocking"]

    if any(token_index(outside_tokens, token) >= 0 for token in required):
        return ["get_ollama_status must not perform synchronous host inventory probes outside spawn_blocking"]
    if token_index(command_tokens(body[closing + 1:]), "await") < 0:
        return ["get_ollama_status must await the blocking worker"]
    return []

def missing_cloud_transfer_preflight_guards(source: str) -> list[str]:
    """Reserve audit capacity first, but keep budget and network dispatch behind native approval."""
    try:
        body = rust_function_body(source, "execute_cloud_ai_task")
    except ValueError:
        return ["execute_cloud_ai_task"]

    ordered = (
        "reserve_execution_receipt_slot",
        "policy_gate::parse_data_class",
        "record_cloud_preflight_outcome",
        "evaluate_registered_external_transfer",
        "record_cloud_preflight_outcome",
        "cloud_gateway::validate_request",
        "record_cloud_preflight_outcome",
        "cloud_gateway::endpoint_host",
        "record_cloud_preflight_outcome",
        "validate_model_identifier",
        "record_cloud_preflight_outcome",
        "native_consent::confirm_native",
        "record_cloud_preflight_outcome",
        "reserve_cloud_tokens",
        "record_cloud_preflight_outcome",
        "cloud_gateway::execute",
        "if dispatch_started",
        "record_cloud_preflight_outcome",
    )
    cursor = 0
    for token in ordered:
        position = body.find(token, cursor)
        if position < 0:
            return ["execute_cloud_ai_task"]
        cursor = position + len(token)

    consent_position = body.find("native_consent::confirm_native")
    budget_position = body.find("reserve_cloud_tokens")
    dispatch_position = body.find("cloud_gateway::execute")
    if (
        consent_position < 0
        or budget_position < consent_position
        or dispatch_position < consent_position
    ):
        return ["execute_cloud_ai_task"]
    return []


def folder_import_snapshot_branch_errors(source: str) -> list[str]:
    """Keep analysis-only imports on the OS-only snapshot branch."""
    try:
        helper = strip_rust_noncode(
            rust_function_body(source, "folder_import_capability_snapshot")
        )
    except ValueError:
        return ["folder_import_capability_snapshot:not-found"]

    condition = "if folder_import_needs_model_runtime"
    condition_at = helper.find(condition)
    opening = helper.find("{", condition_at) if condition_at >= 0 else -1
    if opening < 0:
        return ["folder_import_capability_snapshot:conditional-missing"]
    try:
        closing = find_matching_delimiter(helper, opening, "{", "}")
    except ValueError:
        return ["folder_import_capability_snapshot:conditional-invalid"]

    else_at = helper.find("else", closing + 1)
    else_opening = helper.find("{", else_at) if else_at >= 0 else -1
    if else_opening < 0:
        return ["folder_import_capability_snapshot:else-branch-missing"]
    try:
        else_closing = find_matching_delimiter(helper, else_opening, "{", "}")
    except ValueError:
        return ["folder_import_capability_snapshot:else-branch-invalid"]

    model_branch = helper[opening + 1:closing]
    analysis_branch = helper[else_opening + 1:else_closing]
    if (
        "get_capability_snapshot_for_task" not in model_branch
        or "get_selected_folder_capability_snapshot_for_task" in model_branch
        or "get_selected_folder_capability_snapshot_for_task" not in analysis_branch
        or "get_capability_snapshot_for_task" in analysis_branch
    ):
        return ["folder_import_capability_snapshot:branch-mapping"]
    return []


def capability_check_call_position(masked_body: str, source_body: str, capability: str) -> int:
    """Return a capability's position only when it is an argument to live code."""
    for match in re.finditer(r"\brequire_local_operation\s*\(", masked_body):
        opening = masked_body.find("(", match.start())
        try:
            closing = find_matching_delimiter(masked_body, opening, "(", ")")
        except ValueError:
            continue
        arguments = source_body[opening + 1:closing]
        if re.search(r'"' + re.escape(capability) + r'"', arguments):
            return match.start()
    return -1


def missing_folder_import_preflight_guards(source: str) -> list[str]:
    """Require a dedicated import gate and receipt reservation before picker/read."""
    try:
        body = strip_rust_noncode(rust_function_body(source, "process_selected_folder"))
    except ValueError:
        return ["process_selected_folder:not-found"]

    source_body = rust_function_body(source, "process_selected_folder")
    picker_at = body.find("blocking_pick_folder")
    registration_at = body.find("register_active_task")
    initial_snapshot_at = body.find("get_selected_folder_capability_snapshot_for_task")
    initial_import_gate_at = capability_check_call_position(
        body, source_body, "file.import.selected"
    )
    initial_analysis_gate_at = capability_check_call_position(
        body, source_body, "file.analyze_text"
    )
    receipt_context_at = body.find("local_receipt_context")
    managed_runner_at = body.find("run_managed_task_registered")
    if not (
        0 <= registration_at < initial_snapshot_at
        < initial_import_gate_at < initial_analysis_gate_at
        < receipt_context_at < managed_runner_at < picker_at
    ):
        return ["process_selected_folder:pre-picker-policy-or-receipt-order"]

    runtime_snapshot_at = body.find("folder_import_capability_snapshot", managed_runner_at)
    if not (managed_runner_at < runtime_snapshot_at < picker_at):
        return ["process_selected_folder:post-receipt-runtime-preflight-order"]

    fresh_snapshot_at = body.find("folder_import_capability_snapshot", picker_at + 1)
    read_gate_at = body.find("run_folder_read_preflight", picker_at + 1)
    traversal_at = body.find("collect_selected_folder", read_gate_at + 1)
    if not (picker_at < fresh_snapshot_at < read_gate_at < traversal_at):
        return ["process_selected_folder:post-picker-order"]

    branch_errors = folder_import_snapshot_branch_errors(source)
    if branch_errors:
        return branch_errors

    try:
        read_gate = rust_function_body(source, "run_folder_read_preflight")
    except ValueError:
        return ["run_folder_read_preflight:not-found"]
    gate_positions = [
        read_gate.find("ensure_task_not_cancelled"),
        read_gate.find('"file.import.selected"'),
        read_gate.find('"file.analyze_text"'),
        read_gate.find("start_read()"),
    ]
    if not (
        0 <= gate_positions[0] < gate_positions[1]
        < gate_positions[2] < gate_positions[3]
    ):
        return ["run_folder_read_preflight:dedicated-lazy-import-gate"]

    try:
        masked = strip_rust_noncode(source)
        signature_start = re.search(r"\bfn\s+process_selected_folder\s*\(", masked)
        if not signature_start:
            return ["process_selected_folder:signature-not-found"]
        opening_paren = masked.find("(", signature_start.start())
        closing_paren = find_matching_delimiter(masked, opening_paren, "(", ")")
        signature = source[opening_paren + 1:closing_paren]
    except ValueError:
        return ["process_selected_folder:signature-not-found"]
    if "PathBuf" in signature or "selected_path" in signature:
        return ["process_selected_folder:webview-path-parameter"]
    return []


def missing_history_receipt_guards(source: str) -> list[str]:
    """Require bounded history IPC validation before receipt reservation and metadata-only receipts."""
    missing = []
    try:
        command = rust_function_body(source, "save_task_history")
        metadata = rust_function_body(source, "history_receipt_metadata")
    except ValueError:
        return ["save_task_history"]

    validation_at = command.find("validate_history_values")
    metadata_at = command.find("history_receipt_metadata")
    receipt_at = command.find("with_local_state_receipt")
    if not (0 <= validation_at < metadata_at < receipt_at):
        missing.append("save_task_history")
    if "sha256_hex" in command_tokens(command):
        missing.append("save_task_history")

    metadata_tokens = command_tokens(metadata)
    required = ("mode", "model", "kind", "prompt_bytes", "output_bytes")
    if any(token not in metadata_tokens for token in required):
        missing.append("history_receipt_metadata")
    if "prompt" in metadata_tokens or "output" in metadata_tokens:
        missing.append("history_receipt_metadata")
    return sorted(set(missing))


def missing_history_delete_input_guards(source: str) -> list[str]:
    """Require invalid entry IDs to be rejected before receipt reservation or deletion."""
    try:
        command = rust_function_body(source, "delete_task_history")
    except ValueError:
        return ["delete_task_history"]
    validation_at = command.find("if entry_id <= 0")
    rejection_at = command.find("return Err", validation_at)
    receipt_at = command.find("with_local_state_receipt")
    if not (0 <= validation_at < rejection_at < receipt_at):
        return ["delete_task_history"]
    if "Invalid history entry identifier" not in command[rejection_at:receipt_at]:
        return ["delete_task_history"]
    return []


def missing_history_destructive_confirmation_guards(source: str) -> list[str]:
    """Require native approval and denial-before-receipt/SQLite mutation for destructive history commands."""
    missing: list[str] = []
    for name in ("delete_task_history", "clear_task_history"):
        try:
            body = strip_rust_noncode(rust_function_body(source, name))
        except ValueError:
            missing.append(name)
            continue

        approval_at = body.find("confirm_native(")
        declined_at = body.find("if !approved", approval_at)
        decline_return_at = body.find("return Err", declined_at)
        # Inspect the first receipt reservation, not only the first one after
        # the decline branch. Otherwise an early receipt can be hidden by a
        # second, correctly ordered receipt and the guard produces a false pass.
        receipt_at = body.find("with_local_state_receipt")
        open_at = body.find("let db = open(&app)?", receipt_at)
        mutation_at = body.find("db.execute(", open_at)
        positions = (approval_at, declined_at, decline_return_at, receipt_at, open_at, mutation_at)
        if any(position < 0 for position in positions) or positions != tuple(sorted(positions)):
            missing.append(name)
            continue

        if name == "delete_task_history":
            validation_at = body.find("if entry_id <= 0")
            validation_return_at = body.find("return Err", validation_at)
            if not (0 <= validation_at < validation_return_at < approval_at):
                missing.append(name)

    return sorted(set(missing))


def missing_history_listing_receipt_guards(source: str) -> list[str]:
    """Require the async command to delegate to a worker retaining its metadata-only receipt."""
    try:
        command = rust_function_body(source, "list_task_history")
        worker = rust_function_body(source, "list_task_history_blocking")
    except ValueError:
        return ["list_task_history"]

    # The command must remain a thin async boundary. Inspect the worker separately
    # so moving SQLite/keyring work off the runtime cannot hide receipt invariants.
    if not (
        "spawn_blocking" in command
        and "list_task_history_blocking" in command
        and ".await" in command
    ):
        return ["list_task_history"]

    receipt_at = worker.find("with_local_state_receipt")
    migration_at = worker.find("migrate_plaintext_rows")
    cleanup_at = worker.find("DELETE FROM task_history")
    read_at = worker.find("list_secure")
    if not (0 <= receipt_at < migration_at < read_at and receipt_at < cleanup_at < read_at):
        return ["list_task_history"]
    if '"history.entry.list"' not in worker or "history.entry.list-maintenance.v1" not in worker:
        return ["list_task_history"]
    if "serde_json::to_vec(&entries.len())" not in worker:
        return ["list_task_history"]
    return []


def missing_history_key_recovery_guards(source: str) -> list[str]:
    """Prevent silently replacing a lost OS-vault key when encrypted history may exist."""
    required = (
        "fn history_has_rows(",
        "fn history_key_was_initialized(",
        "fn mark_history_key_initialized(",
        "fn history_has_encrypted_rows(",
        "fn missing_history_key_error(",
        "let has_rows = history_has_rows(db)?;",
        "let key_was_initialized = history_key_was_initialized(db)?;",
        "let has_encrypted_rows = history_has_encrypted_rows(db)?;",
        "history_key(&db)?",
        "mark_history_key_initialized(db)?",
    )
    if any(token not in source for token in required):
        return ["history_key"]
    policy_at = source.find(
        "if let Some(message) = missing_history_key_error(has_rows, key_was_initialized, has_encrypted_rows)"
    )
    create_at = source.find("entry.set_password(encoded.as_str())")
    marker_after_create_at = source.find("mark_history_key_initialized(db)?", create_at)
    if (
        policy_at < 0
        or create_at < 0
        or policy_at > create_at
        or marker_after_create_at < create_at
    ):
        return ["history_key"]
    if source.count("history_key(&db)?") != 3:
        return ["history_key"]
    return []



def missing_history_enable_confirmation_guards(source: str) -> list[str]:
    """Require native approval only inside the history opt-in branch and before writes."""
    try:
        body = rust_function_body(source, "set_task_history_enabled")
    except ValueError:
        return ["set_task_history_enabled"]

    executable = strip_rust_noncode(body)
    enable_match = re.search(r"\bif\s+enabled_value\s*\{", executable)
    if not enable_match:
        return ["set_task_history_enabled"]

    opening = executable.find("{", enable_match.start())
    closing = find_matching_delimiter(executable, opening, "{", "}")
    enable_branch = executable[opening + 1:closing]
    # Accept the crate-qualified production call and the unqualified test
    # fixture alias, while requiring an actual function invocation.
    approval = re.search(r"(?:[A-Za-z_]\w*::)*confirm_native\s*\(", enable_branch)
    ordered = (
        "if !approved",
        "return",
    )
    positions = [enable_branch.find(token) for token in ordered]
    if approval is None or any(position < 0 for position in positions):
        return ["set_task_history_enabled"]
    if [approval.start(), *positions] != sorted([approval.start(), *positions]):
        return ["set_task_history_enabled"]

    receipt_at = executable.find("with_local_state_receipt")
    if receipt_at < 0 or receipt_at <= closing:
        return ["set_task_history_enabled"]
    return []


def missing_local_state_mutation_receipt_guards(cache_source: str, history_source: str, security_source: str) -> list[str]:
    """Require provenance reservation before cache/history/budget state mutations."""
    missing: list[str] = []

    cache_expectations = {
        "set_local_search_cache_settings": ("with_local_state_receipt", "transaction_with_behavior", "UPDATE cache_settings"),
        "clear_local_search_cache": ("confirm_native", "if !approved", "with_local_state_receipt", "transaction_with_behavior", "DELETE FROM search_cache"),
    }
    for name, ordered in cache_expectations.items():
        try:
            body = rust_function_body(cache_source, name)
        except ValueError:
            missing.append(name)
            continue
        positions = [body.find(token) for token in ordered]
        if any(position < 0 for position in positions) or positions != sorted(positions):
            missing.append(name)
        if name == "set_local_search_cache_settings":
            for table in ("search_cache", "recent_searches", "approved_scopes"):
                if f"DELETE FROM {table}" not in body:
                    missing.append(name)
                    break
        if name == "clear_local_search_cache":
            for table in ("search_cache", "recent_searches", "approved_scopes"):
                if f"DELETE FROM {table}" not in body:
                    missing.append(name)
                    break

    history_expectations = {
        "set_task_history_enabled": ("confirm_native", "if !approved", "with_local_state_receipt", "migrate_plaintext_rows", "UPDATE history_settings"),
        "delete_task_history": ("confirm_native", "if !approved", "with_local_state_receipt", "DELETE FROM task_history"),
        "clear_task_history": ("confirm_native", "if !approved", "with_local_state_receipt", "DELETE FROM task_history"),
    }
    for name, ordered in history_expectations.items():
        try:
            body = rust_function_body(history_source, name)
        except ValueError:
            missing.append(name)
            continue
        positions = [body.find(token) for token in ordered]
        if any(position < 0 for position in positions) or positions != sorted(positions):
            missing.append(name)

    missing.extend(missing_history_enable_confirmation_guards(history_source))

    try:
        budget = rust_function_body(security_source, "set_cloud_budget_limit")
    except ValueError:
        missing.append("set_cloud_budget_limit")
    else:
        ordered = ("confirm_native", "with_local_state_receipt", "set_cloud_budget_limit_db")
        positions = [budget.find(token) for token in ordered]
        declined = budget.find("if !approved")
        receipt = positions[1]
        if any(position < 0 for position in positions) or positions != sorted(positions) or declined < 0 or declined > receipt:
            missing.append("set_cloud_budget_limit")

    return sorted(set(missing))

def missing_reminder_destructive_confirmation_guards(source: str) -> list[str]:
    """Require native confirmation and a lazy worker gate for reminder storage."""
    missing: list[str] = []
    try:
        helper = strip_rust_noncode(rust_function_body(source, "native_confirmation"))
        handler = strip_rust_noncode(rust_function_body(source, "manage_local_reminders"))
        worker_gate = strip_rust_noncode(
            rust_function_body(source, "start_storage_worker_after_native_approval")
        )
    except ValueError:
        return ["enable", "delete", "clear_all", "approval_gate"]

    if "ReminderRequest::SetEnabled { enabled: true }" not in helper:
        missing.append("enable")
    if "ReminderRequest::Delete" not in helper or "valid_id(id)?" not in helper:
        missing.append("delete")
    if "ReminderRequest::ClearAll" not in helper:
        missing.append("clear_all")

    ordered = (
        "native_confirmation(&request)?",
        "native_consent::confirm_native",
        "CancellationToken::new()",
        "Duration::from_secs(120)",
        "start_storage_worker_after_native_approval(",
        "spawn_blocking",
    )
    positions = [handler.find(token) for token in ordered]
    if any(position < 0 for position in positions) or positions != sorted(positions):
        missing.extend(("enable", "delete", "clear_all"))

    gate_order = ("if !approved", "return Err", "Ok(start())")
    gate_positions = [worker_gate.find(token) for token in gate_order]
    if any(position < 0 for position in gate_positions) or gate_positions != sorted(gate_positions):
        missing.append("approval_gate")
    return sorted(set(missing))


def registered_commands(source: str) -> tuple[list[str], list[str]]:
    marker = "tauri::generate_handler!["
    start = source.find(marker)
    if start < 0:
        raise ValueError("could not locate tauri::generate_handler! in lib.rs")
    opening = start + len(marker) - 1
    body_end = find_matching_delimiter(source, opening, "[", "]")
    default = [item for item in command_tokens(source[opening + 1:body_end]) if item != "peer_command"]

    peer = re.search(
        r'#\[cfg\(feature = "peer-preview"\)\]\s*'
        r'let builder = builder\.invoke_handler\(ujani_invoke_handler!\(',
        source,
    )
    if not peer:
        raise ValueError("could not locate peer-preview handler expansion")
    peer_opening = peer.end() - 1
    peer_end = find_matching_delimiter(source, peer_opening, "(", ")")
    return default, command_tokens(source[peer_opening + 1:peer_end])


def ipc_policy_commands(source: str) -> list[str]:
    """Extract the explicit command names classified by the native IPC policy."""
    body = rust_function_body(source, "ipc_command_policy")
    return re.findall(r'"([A-Za-z_]\w*)"\s*(?=\||=>)', body)


def require_tokens(path: Path, tokens: tuple[str, ...], errors: list[str], label: str) -> str:
    try:
        source = path.read_text(encoding="utf-8")
    except OSError as error:
        errors.append(f"{label}: could not read {path}: {error}")
        return ""
    for token in tokens:
        if token not in source:
            errors.append(f"{label}: missing source invariant {token!r}")
    return source



def manifest_entry_errors(group_name: str, name: str, entry: dict) -> list[str]:
    """Reject unknown classifications/receipt states and unsafe cross-group labels."""
    errors: list[str] = []
    classifications = {
        "read_only_local", "read_only_os_info", "read_only_persistent_state",
        "read_only_security_state", "local_model_execution", "local_tool_execution",
        "local_document_execution", "local_image_execution", "selected_folder_metadata_read",
        "selected_folder_read", "selected_folder_read_and_local_execution",
        "external_data_transfer", "disabled_external_mutation", "task_control",
        "encrypted_local_state_mutation", "persistent_local_maintenance",
        "persistent_local_mutation", "persistent_security_mutation",
        "device_identity_mutation", "peer_authenticated_state_mutation",
        "peer_cryptographic_action", "peer_trust_mutation",
    }
    receipts = {
        "none-read-only", "none-debug-only", "none-control-event",
        "none-or-managed-receipt", "required-local-state",
        "metadata-outcome-receipt", "required-but-disabled",
        "receipt-coverage-review-required",
    }
    classification = entry.get("classification")
    receipt = entry.get("receipt")
    status = entry.get("status", "")
    if classification not in classifications:
        errors.append(f"{group_name}:{name}: unknown classification {classification!r}")
    if receipt not in receipts:
        errors.append(f"{group_name}:{name}: unknown receipt state {receipt!r}")
    if group_name == "default_commands" and "peer-preview only" in status:
        errors.append(f"{group_name}:{name}: default command cannot be labelled peer-preview only")
    if group_name == "peer_preview_commands" and "peer-preview only" not in status:
        errors.append(f"{group_name}:{name}: peer command must retain peer-preview-only status")
    if classification == "external_data_transfer":
        consent = entry.get("consent")
        boundary = entry.get("boundary")
        if (
            not isinstance(consent, str)
            or not isinstance(boundary, str)
            or "native" not in consent.lower()
            or "approval" not in boundary.lower()
            or "dispatch" not in boundary.lower()
        ):
            errors.append(
                f"{group_name}:{name}: external transfer must document native consent and approval before dispatch"
            )
    if classification in {
        "encrypted_local_state_mutation", "persistent_local_maintenance",
        "persistent_local_mutation", "persistent_security_mutation",
        "device_identity_mutation", "peer_authenticated_state_mutation",
        "peer_cryptographic_action", "peer_trust_mutation",
        "external_data_transfer", "task_control",
        "local_model_execution", "local_tool_execution",
        "local_document_execution", "local_image_execution",
        "selected_folder_read_and_local_execution",
    } and receipt == "none-read-only":
        errors.append(f"{group_name}:{name}: mutating command cannot be classified as read-only/no-receipt (including external-transfer and execution commands)")
    return errors


def manifest_mapping_errors(groups: dict, required: tuple[str, ...]) -> list[str]:
    """Validate registered IPC commands against their source-reviewed manifest entries."""
    errors: list[str] = []
    for group_name, (registered, mapped) in groups.items():
        if len(registered) != len(set(registered)):
            errors.append(f"{group_name}: duplicate command in native handler")
        if not isinstance(mapped, dict):
            errors.append(f"{group_name}: manifest entries must be an object")
            continue
        missing = sorted(set(registered) - set(mapped))
        stale = sorted(set(mapped) - set(registered))
        if missing:
            errors.append(f"{group_name}: commands missing audit mapping: {', '.join(missing)}")
        if stale:
            errors.append(f"{group_name}: mappings no longer registered: {', '.join(stale)}")
        for name, entry in mapped.items():
            if not isinstance(entry, dict):
                errors.append(f"{group_name}:{name}: mapping must be an object")
                continue
            for field in required:
                value = entry.get(field)
                if not isinstance(value, str) or not value.strip():
                    errors.append(f"{group_name}:{name}: missing non-empty {field}")
            errors.extend(manifest_entry_errors(group_name, name, entry))
            if entry.get("receipt") == "required-but-disabled" and "disabled" not in entry.get("status", ""):
                errors.append(f"{group_name}:{name}: disabled mutation must say so in status")
    return errors


def manifest_specificity_errors(groups: dict[str, tuple[list[str], dict]]) -> list[str]:
    """Reject generic consent/resource prose on commands with persistent or external effects."""
    generic_markers = {
        "consent": (
            "any required native confirmation is described in boundary",
            "command-specific elevation/confirmation and revocation semantics still require review",
        ),
        "resource_limits": (
            "command-specific numeric limits require review",
            "validate identifiers, schema and storage bounds before mutation",
        ),
    }
    errors: list[str] = []
    for group_name, (_registered, mappings) in groups.items():
        if not isinstance(mappings, dict):
            continue
        for command, entry in mappings.items():
            if not isinstance(entry, dict):
                continue
            classification = entry.get("classification", "")
            if classification.startswith("read_only") or "debug-only" in classification:
                continue
            for field, markers in generic_markers.items():
                value = entry.get(field)
                if not isinstance(value, str) or not value.strip():
                    continue
                if any(marker in value.lower() for marker in markers):
                    errors.append(
                        f"{group_name}:{command}: {field} must describe this command's actual boundary, not generic review boilerplate"
                    )
    return errors



def missing_update_network_consent_guards(source: str, app_source: str) -> list[str]:
    """Require updater network checks to be reachable only through an explicit user action."""
    errors: list[str] = []
    if source.count("return check({ timeout: 8_000 });") != 1 or source.count("await checkWithTimeout();") != 1:
        errors.append("update metadata network access must have one bounded check call site inside the manual check handler")
    if "const onManualCheck = () => { void checkForUpdates(); };" not in source:
        errors.append("update metadata check must be initiated by the explicit Updates & releases action")
    if 'window.addEventListener("ujani-check-updates", onManualCheck);' not in source:
        errors.append("update metadata check must subscribe to the explicit user-action event")
    if 'window.removeEventListener("ujani-check-updates", onManualCheck);' not in source:
        errors.append("update event listener must be removed on component cleanup")
    if "runInitialCheck" in source or "Automatic update check" in source:
        errors.append("automatic startup update checks are not permitted")
    manual_trigger = 'onClick={() => window.dispatchEvent(new Event("ujani-check-updates"))}'
    if app_source.count('window.dispatchEvent(new Event("ujani-check-updates"))') != 1 or manual_trigger not in app_source:
        errors.append("the updater event must be dispatched exactly once from the explicit Updates & releases click")
    if source.count("await available.downloadAndInstall(") != 1 or source.count("await relaunch()") != 1:
        errors.append("update download/install and relaunch must have a single audited call site")
    if "onClick={installUpdate}" not in source:
        errors.append("signed update installation must remain a separate explicit user action")
    return errors


def plugin_surface_mapping_errors(manifest: dict) -> list[str]:
    """Keep Tauri plugin APIs visible alongside, but distinct from, app IPC commands."""
    errors: list[str] = []
    surfaces = manifest.get("plugin_surfaces")
    if not isinstance(surfaces, dict):
        return ["manifest: missing plugin_surfaces inventory"]
    required = {
        "updater": ("permission", "permission_file", "caller", "network_effect", "network_consent",
                    "install_effect", "install_consent", "receipt", "status"),
        "process": ("permission", "permission_file", "caller", "effects", "receipt", "status"),
    }
    for name, fields in required.items():
        entry = surfaces.get(name)
        if not isinstance(entry, dict):
            errors.append(f"plugin_surfaces:{name}: missing mapping")
            continue
        for field in fields:
            value = entry.get(field)
            if not isinstance(value, str) or not value.strip():
                errors.append(f"plugin_surfaces:{name}: missing non-empty {field}")
        permission_file = entry.get("permission_file")
        permission = entry.get("permission")
        if isinstance(permission_file, str) and isinstance(permission, str):
            path = ROOT / permission_file
            if not path.is_file() or permission not in path.read_text(encoding="utf-8"):
                errors.append(f"plugin_surfaces:{name}: permission mapping does not match its capability file")
    updater = surfaces.get("updater")
    if isinstance(updater, dict) and updater.get("startup_network_check") is not False:
        errors.append("plugin_surfaces:updater: startup network checks must remain disabled")
    return errors



def missing_pdf_decode_cancellation_guards(source: str) -> list[str]:
    """Require bounded, cancellation-aware waiting around the off-thread PDF decoder."""
    try:
        body = rust_function_body(source, "process_selected_pdf")
    except ValueError:
        return ["process_selected_pdf"]
    token_registration = body.find("let token = registration.token.clone()")
    timeout_start = body.find("await_task_with_limits")
    if token_registration < 0:
        return ["process_selected_pdf task token registration is missing"]
    if timeout_start < 0:
        return ["process_selected_pdf decode must use the bounded cancellation/deadline wrapper"]
    if token_registration > timeout_start:
        return ["process_selected_pdf task token must be registered before decoder wait"]
    # The command also uses &token for earlier capability probes. Check the
    # cancellation token specifically inside the bounded decoder wrapper.
    deadline = body.find("Duration::from_secs(30)", timeout_start)
    decoder_token = body.find("&token", timeout_start)
    decoder = body.find("decode_pdf_upload_off_thread", timeout_start)
    if min(deadline, decoder_token, decoder) < 0 or not (
        timeout_start < decoder_token < deadline < decoder
    ):
        return ["process_selected_pdf decode cancellation/timeout order"]
    return []



def missing_local_search_picker_cancellation_guard(source: str) -> list[str]:
    """Require file search to stop waiting for the native picker after task cancellation."""
    try:
        body = rust_function_body(source, "find_local_files")
    except ValueError:
        return ["find_local_files:not-found"]
    picker_at = body.find("run_selected_folder_preflight")
    await_at = body.find("await_selected_folder_picker")
    if not (0 <= picker_at < await_at):
        return ["find_local_files:picker-await-must-be-cancellation-aware"]
    return []

def missing_cancel_command_ack_guards(source: str) -> list[str]:
    """Keep the native cancellation IPC handler wired to accepted-only acknowledgement."""
    try:
        body = rust_function_body(source, "cancel_active_task")
    except ValueError:
        return ["cancel_active_task:handler-not-found"]

    request = body.find("request_task_cancellation")
    acknowledge = body.find("acknowledge_accepted_cancellation")
    closure = body.find("|| {", acknowledge) if acknowledge >= 0 else -1
    emit = body.find("emit_task_progress", closure) if closure >= 0 else -1
    if request < 0 or acknowledge < 0 or closure < 0 or emit < 0:
        return ["cancel_active_task:missing-request-or-accepted-acknowledgement"]
    if not request < acknowledge < closure < emit:
        return ["cancel_active_task:request-must-precede-accepted-acknowledgement"]
    if '"cancel_requested"' not in body or '"Cancellation request accepted."' not in body:
        return ["cancel_active_task:accepted-cancellation-event-metadata-missing"]
    return []


def main() -> int:
    source = SOURCE.read_text(encoding="utf-8")
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    if manifest.get("schema_version") != 1:
        raise ValueError("unsupported native command security map schema_version")

    default, peer = registered_commands(source)
    groups = {
        "default_commands": (default, manifest.get("default_commands", {})),
        "peer_preview_commands": (peer, manifest.get("peer_preview_commands", {})),
    }
    errors: list[str] = []
    errors.extend(plugin_surface_mapping_errors(manifest))
    update_notice_source = UPDATE_NOTICE_SOURCE.read_text(encoding="utf-8")
    app_source = APP_SOURCE.read_text(encoding="utf-8")
    missing_update_guards = missing_update_network_consent_guards(update_notice_source, app_source)
    errors.extend("updater consent: " + item for item in missing_update_guards)
    policy_commands = ipc_policy_commands(source)
    registered = default + peer
    # Tauri handler registrations are module-qualified Rust paths, while
    # Invoke.message.command() exposes the command's leaf identifier. Compare
    # the actual IPC names, but reject duplicate leaves rather than silently
    # collapsing two Rust handlers onto one externally visible command name.
    registered_ipc_names = [command.rsplit("::", 1)[-1] for command in registered]
    if len(registered_ipc_names) != len(set(registered_ipc_names)):
        errors.append("duplicate externally visible Tauri IPC command name")
    if len(policy_commands) != len(set(policy_commands)):
        errors.append("duplicate command in native IPC policy registry")
    missing_policy = sorted(set(registered_ipc_names) - set(policy_commands))
    stale_policy = sorted(set(policy_commands) - set(registered_ipc_names))
    if missing_policy:
        errors.append("registered commands missing native IPC policy: " + ", ".join(missing_policy))
    if stale_policy:
        errors.append("native IPC policy entries not registered: " + ", ".join(stale_policy))
    required = ("classification", "capability", "scope", "effects", "boundary", "receipt", "tests", "status", "caller", "data_classification", "consent", "cancellation", "resource_limits", "failure_mode")
    errors.extend(manifest_mapping_errors(groups, required))
    errors.extend(manifest_specificity_errors(groups))
    task_engine_source = TASK_ENGINE.read_text(encoding="utf-8")
    missing_os_probe_guards = missing_async_os_probe_offload_guards(source, task_engine_source)
    if missing_os_probe_guards:
        errors.extend("async OS probe: " + item for item in missing_os_probe_guards)
    missing_model_probe_guards = missing_model_recommendation_probe_offload_guards(source)
    if missing_model_probe_guards:
        errors.extend("model recommendation OS probe: " + item for item in missing_model_probe_guards)
    missing_ollama_probe_guards = missing_ollama_status_probe_offload_guards(source)
    if missing_ollama_probe_guards:
        errors.extend("Ollama status OS probe: " + item for item in missing_ollama_probe_guards)
    # The shared local policy evaluator must remain on both ordinary local
    # operation planning and every node in a local task graph.
    require_tokens(
        CORE_CAPABILITY,
        ("evaluate_local_registered_operation(", "policy.decision != crate::policy_gate::GateDecision::Allow"),
        errors,
        "local capability planner",
    )
    require_tokens(
        CORE_TASK_GRAPH,
        ("evaluate_local_registered_operation(", "Shared local execution policy blocked node"),
        errors,
        "local task-graph planner",
    )
    require_tokens(
        CORE_CAPABILITY,
        (
            "pub max_runtime_seconds: u32",
            '"file.search.local"',
            '"file.search.pdf_text"',
            '"file.duplicates.preview"',
            '"file.large_files.preview"',
        ),
        errors,
        "registered local operation budgets",
    )
    require_tokens(
        CORE_POLICY_GATE,
        (
            "pub fn evaluate_local_registered_operation(",
            "let max_runtime_seconds = operation",
            ".map(|value| value.max_runtime_seconds)",
            "requested_runtime_seconds: max_runtime_seconds",
            "external_transfer: false",
        ),
        errors,
        "shared local policy gate",
    )

    missing_cancel_guards = missing_cancel_command_ack_guards(source)
    if missing_cancel_guards:
        errors.extend("cancellation IPC: " + item for item in missing_cancel_guards)

    # Mock/demo commands must remain development-only at both UI and native IPC
    # boundaries; release builds must not silently substitute word-count output.
    missing_demo_guards = missing_demo_command_guards(source)
    if missing_demo_guards:
        errors.append(
            "debug demo commands: missing build-profile guard in "
            + ", ".join(missing_demo_guards)
        )

    missing_file_metadata = missing_file_metadata_guards(source)
    if missing_file_metadata:
        errors.append(
            "selected-file metadata commands: missing bounded core parser delegation in "
            + ", ".join(missing_file_metadata)
        )
    require_tokens(
        CORE_FILE_PROCESSOR,
        (
            "pub fn valid_display_file_name(",
            "if !valid_display_file_name(file_name)",
            "character.is_control()",
            "character == '/'",
            "character == char::from(92)",
            "character == ':'",
        ),
        errors,
        "shared pathless display-name validation",
    )
    require_tokens(
        CORE_LIB,
        ("pub use file_processor::{analyze_text, valid_display_file_name, FileAnalysis};",),
        errors,
        "cross-crate display-name validator export",
    )
    require_tokens(
        CORE_IMAGE_PROCESSOR,
        (
            "use crate::file_processor::valid_display_file_name;",
            "if !valid_display_file_name(file_name)",
            "MAX_IMAGE_BYTES",
            "MAX_ORIGINAL_IMAGE_BYTES",
        ),
        errors,
        "bounded image-header IPC input",
    )
    require_tokens(
        APP_SOURCE,
        ("if (!import.meta.env.DEV)", "import.meta.env.DEV && <div className=\"controls\">", "Run word-count demo"),
        errors,
        "development-only demo UI",
    )

    # Keep the model pull fail-closed until registry artifact and daemon-store
    # evidence are available. A future enablement must replace this invariant.
    if not re.search(r"fn model_download_preflight_ready\(\)\s*->\s*bool\s*\{\s*false\s*\}", source):
        errors.append("model download: fail-closed preflight must remain false until artifact/store verification is implemented")
    if "evaluate_registered_external_transfer" not in source or '"cloud.ai.generate"' not in source:
        errors.append("cloud dispatch: registered external-transfer policy must remain on the native dispatch path")

    # Document IPC validates caller-controlled metadata and size before task/runtime work.
    missing_document_preflight = missing_document_ipc_preflight_guards(source)
    if missing_document_preflight:
        errors.append(
            "document IPC: input preflight must precede registration, capability discovery and decode in "
            + ", ".join(missing_document_preflight)
        )
    missing_operation_policy = missing_selected_document_operation_policy_guards(source)
    if missing_operation_policy:
        errors.extend("document operation policy: " + item for item in missing_operation_policy)
    missing_workflow_policy = missing_document_workflow_stage_policy_guards(source)
    if missing_workflow_policy:
        errors.extend("document workflow policy: " + item for item in missing_workflow_policy)

    require_tokens(
        TASK_ENGINE,
        (
            "pub(crate) fn validate_document_request(",
            "pub(crate) fn validate_pdf_metadata(",
            "validate_pdf_metadata(file_name, mode)?",
        ),
        errors,
        "shared document IPC preflight validators",
    )

    defender_adapter_source = SECURITY_PROVIDERS_SOURCE.read_text(encoding="utf-8")
    missing_defender_guards = missing_defender_status_guards(source, defender_adapter_source)
    if missing_defender_guards:
        errors.append(
            "Defender status: native confirmation and bounded read-only Defender cmdlet required in "
            + ", ".join(missing_defender_guards)
        )

    missing_cloud_guards = missing_cloud_transfer_preflight_guards(source)
    if missing_cloud_guards:
        errors.append(
            "cloud dispatch: reserve audit capacity before policy checks; require classification, registered transfer policy and native approval before budget/network dispatch, with local preflight receipts on non-dispatch paths in "
            + ", ".join(missing_cloud_guards)
        )

    folder_source = require_tokens(
        FOLDER_IMPORT,
        ("pub async fn process_selected_folder(", "register_active_task", "blocking_pick_folder"),
        errors,
        "selected-folder native command",
    )
    missing_folder_guards = missing_folder_import_preflight_guards(folder_source)
    if missing_folder_guards:
        errors.append(
            "selected-folder import: task and live capability preflight must precede the native picker "
            "and bounded traversal in " + ", ".join(missing_folder_guards)
        )

    missing_pdf_guards = missing_pdf_decode_cancellation_guards(source)
    if missing_pdf_guards:
        errors.append(
            "PDF decode: registered task token and bounded cancellation/deadline wrapper are required in "
            + ", ".join(missing_pdf_guards)
        )

    local_search_source = LOCAL_SEARCH_SOURCE.read_text(encoding="utf-8")
    missing_picker_cancellation = missing_local_search_picker_cancellation_guard(local_search_source)
    if missing_picker_cancellation:
        errors.append(
            "local search: native picker wait must observe task cancellation in "
            + ", ".join(missing_picker_cancellation)
        )

    missing_chat_preflight = missing_chat_ipc_preflight_guards(source)
    if missing_chat_preflight:
        errors.append(
            "local chat IPC: input validation must precede task registration, runtime discovery "
            "and resource/receipt reservations in " + ", ".join(missing_chat_preflight)
        )

    # History IPC must reject oversized caller content before reserving a receipt.
    history_source = require_tokens(
        HISTORY_SOURCE,
        (
            "fn validate_history_values(",
            "prompt.len() > MAX_PROMPT",
            "output.len() > MAX_OUTPUT",
            "fn history_receipt_metadata(",
        ),
        errors,
        "history IPC input validation",
    )
    missing_history_guards = missing_history_receipt_guards(history_source)
    if missing_history_guards:
        errors.append(
            "history persistence: missing early validation or content-free receipt metadata in "
            + ", ".join(missing_history_guards)
        )

    missing_history_delete_guards = missing_history_delete_input_guards(history_source)
    if missing_history_delete_guards:
        errors.append(
            "history deletion: invalid entry IDs must fail before receipt reservation in "
            + ", ".join(missing_history_delete_guards)
        )

    missing_history_destructive_guards = missing_history_destructive_confirmation_guards(history_source)
    if missing_history_destructive_guards:
        errors.append(
            "history deletion/clear: native approval and denial must precede receipt and SQLite mutation in "
            + ", ".join(missing_history_destructive_guards)
        )

    missing_history_list_guards = missing_history_listing_receipt_guards(history_source)
    if missing_history_list_guards:
        errors.append(
            "history listing: maintenance writes must be receipt-wrapped with count-only output metadata in "
            + ", ".join(missing_history_list_guards)
        )

    missing_history_key_guards = missing_history_key_recovery_guards(history_source)
    if missing_history_key_guards:
        errors.append(
            "history key recovery: do not create a replacement key when encrypted rows may exist in "
            + ", ".join(missing_history_key_guards)
        )

    # Folder selection must be registered/cancellable before opening the native picker.
    folder_source = require_tokens(
        FOLDER_IMPORT,
        ("register_active_task", "blocking_pick_folder", "ensure_task_not_cancelled"),
        errors,
        "folder import cancellation",
    )
    if folder_source and folder_source.find("register_active_task") > folder_source.find("blocking_pick_folder"):
        errors.append("folder import: task registration must precede the native folder picker")

    cache_source = require_tokens(
        CACHE_SOURCE,
        ("fn set_local_search_cache_settings(", "fn clear_local_search_cache("),
        errors,
        "local search-cache state mutations",
    )
    security_store_source = require_tokens(
        SECURITY_STORE_SOURCE,
        ("fn set_cloud_budget_limit(", "fn set_cloud_budget_limit_db("),
        errors,
        "cloud-budget state mutation",
    )
    missing_state_receipts = missing_local_state_mutation_receipt_guards(
        cache_source, history_source, security_store_source
    )
    if missing_state_receipts:
        errors.append(
            "local state mutation provenance: receipt/consent must precede cache, history and budget writes in "
            + ", ".join(missing_state_receipts)
        )

    # Reminder storage must stay encrypted, explicitly disabled by default and bounded.
    reminder_source = require_tokens(
        REMINDER_STORE,
        (
            "with_local_state_receipt",
            "transaction_with_behavior(TransactionBehavior::Immediate)",
            "require_enabled",
            "encrypt_record",
            "decrypt_record",
            "MAX_REMINDERS",
            "MAX_SNOOZE_MS",
            "notifications_enabled: false",
            "upcoming_reminders",
            "ReminderRequest::ClearAll",
            "DELETE FROM local_reminders",
        ),
        errors,
        "local reminder storage",
    )
    missing_reminder_guards = missing_reminder_destructive_confirmation_guards(reminder_source)
    if missing_reminder_guards:
        errors.append(
            "reminder opt-in/deletion: native confirmation must cover SetEnabled(true), Delete and ClearAll before the blocking storage worker in "
            + ", ".join(missing_reminder_guards)
        )

    if errors:
        print("Native command security-map check FAILED:")
        for error in errors:
            print(" - " + error)
        return 1
    print(
        "Native command security-map check passed: "
        f"{len(default)} default commands and {len(peer)} peer-preview commands have explicit audit mappings."
    )
    print("Selected source-wiring checks passed; this is not a security sign-off or proof of runtime enforcement.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
