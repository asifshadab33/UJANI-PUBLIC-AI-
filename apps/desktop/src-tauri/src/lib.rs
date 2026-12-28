mod cloud_gateway;
mod native_consent;
// Peer identity commands are retained for the opt-in peer-preview build only.
#[allow(dead_code)]
mod device_identity;
mod everyday_tools;
mod file_insights;
mod recent_files;
mod folder_import;
mod local_search;
mod search_cache;
mod history;
mod reminder_store;
mod model_runtime;
mod model_inventory;
mod model_inventory_v2;
mod ollama;
mod resource_runtime;
mod security_providers;
mod safe_fs;
// Peer enrollment/replay commands are not registered in the default IPC surface.
#[allow(dead_code, unused_imports)]
mod security_store;
mod task_engine;

use task_engine::LocalTaskEngine;

use model_runtime::{discover_models, run_local_model, InferenceResult, ModelInfo};
use serde::Serialize;

pub(crate) fn os_random_bytes<const N: usize>() -> Result<[u8; N], String> {
    let mut bytes = [0_u8; N];
    getrandom::fill(&mut bytes)
        .map_err(|_| "The OS random source is unavailable.".to_string())?;
    Ok(bytes)
}
use std::{collections::{BTreeSet, HashMap}, sync::{Arc, Condvar, Mutex, OnceLock}, time::{Duration, Instant}};
use tauri::{AppHandle, Emitter, State};

use tokio_util::sync::CancellationToken;
use ujani_core::router::{evaluate_mode, ExecutionMode, ModeRoutingDecision, RouteRequest};
use sysinfo::System;
use ujani_core::{FileAnalysis, ImageInfo};
use ujani_core::capability::{plan_local_task, registered_operations, CapabilityRecord, CapabilityState, OperationDescriptor, TaskPlan};
use ujani_core::task_graph::{plan_task_graph, TaskGraph, TaskGraphPlan, TaskNode};
use ujani_core::model_advisor::{recommend_local_model, InstalledModelSize, ModelRecommendation};
use ujani_core::tool_registry::{builtin_tool_manifests, ToolManifest};
use ujani_core::{sha256_hex, validate_model_identifier, ExecutionOutcome, NetworkActivity, ReceiptExecutionLocation, ExecutionReceipt};
use std::time::{SystemTime, UNIX_EPOCH};



#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IpcCommandPolicy {
    ReadOnly,
    ScopedLocalRead,
    LocalMutation,
    NativeConsent,
    ExternalTransfer,
    PeerPreview,
}

/// Every command registered below must have an explicit policy class. Unknown
/// commands fail closed, so adding a new Tauri command requires a reviewed policy entry.
fn ipc_command_policy(command: &str) -> Option<IpcCommandPolicy> {
    use IpcCommandPolicy::*;
    Some(match command {
        "get_device_info" | "get_capability_snapshot" | "get_tool_catalogue"
        | "plan_local_operation" | "plan_task_workflow" | "list_local_models"
        | "evaluate_task_route" | "get_ollama_status" | "get_model_recommendation"
        | "get_local_search_cache_settings" | "get_local_clock"
        | "get_task_history_settings" | "verify_execution_receipt_ledger"
        | "get_cloud_budget_status" => ReadOnly,
        // These commands disclose user-owned local data and require scoped-read policy.
        "list_recent_local_searches" | "list_execution_receipts" => ScopedLocalRead,
        "get_security_provider_status" | "get_defender_status" => NativeConsent,
        "find_local_files" | "find_duplicate_files" | "find_large_files"
        | "find_recent_files" => ScopedLocalRead,
        "execute_cloud_ai_task" => ExternalTransfer,
        "pull_ollama_model" => ExternalTransfer,
        "run_local_model_task" | "run_local_task" | "execute_document_workflow"
        | "execute_local_ai_task" | "cancel_active_task" | "analyze_text_file"
        | "summarize_selected_text" | "process_selected_document" | "process_selected_pdf"
        | "translate_text_local" | "inspect_image_file" | "process_selected_folder"
        | "set_local_search_cache_settings" | "clear_local_search_cache"
        | "set_task_history_enabled" | "save_task_history" | "list_task_history"
        | "delete_task_history"
        | "clear_task_history" | "manage_local_reminders" | "set_cloud_budget_limit" => LocalMutation,
        "enroll_trusted_peer" | "revoke_trusted_peer" | "list_trusted_peers"
        | "verify_and_claim_peer_envelope" | "get_or_create_device_identity"
        | "rotate_device_identity" | "sign_peer_task_envelope" => PeerPreview,
        _ => return None,
    })
}

fn ipc_policy_allowed(policy: IpcCommandPolicy, peer_feature_enabled: bool, debug_build: bool) -> bool {
    !matches!(policy, IpcCommandPolicy::PeerPreview) || (peer_feature_enabled && debug_build)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IpcDispatchDenial {
    UnknownCommand,
    UntrustedWindowOrOrigin,
    PeerPreviewDisabled,
}

/// Invoke the native handler only after all global IPC trust and feature gates pass.
fn dispatch_if_ipc_trusted<T>(
    trusted_window: bool,
    trusted_origin: bool,
    policy: IpcCommandPolicy,
    peer_feature_enabled: bool,
    debug_build: bool,
    dispatch: impl FnOnce() -> T,
) -> Result<T, IpcDispatchDenial> {
    if !trusted_window || !trusted_origin {
        return Err(IpcDispatchDenial::UntrustedWindowOrOrigin);
    }
    if !ipc_policy_allowed(policy, peer_feature_enabled, debug_build) {
        return Err(IpcDispatchDenial::PeerPreviewDisabled);
    }
    Ok(dispatch())
}

/// Resolve explicit command policy before evaluating the handler closure.
fn dispatch_registered_if_ipc_trusted<T>(
    command: &str,
    trusted_window: bool,
    trusted_origin: bool,
    peer_feature_enabled: bool,
    debug_build: bool,
    dispatch: impl FnOnce() -> T,
) -> Result<T, IpcDispatchDenial> {
    let policy = ipc_command_policy(command).ok_or(IpcDispatchDenial::UnknownCommand)?;
    dispatch_if_ipc_trusted(
        trusted_window, trusted_origin, policy, peer_feature_enabled, debug_build, dispatch,
    )
}

/// Only the packaged application origin (or the exact Vite dev origin in debug builds)
/// may invoke native commands. This is a global first-layer gate; command-specific
/// consent, path scoping and capability checks remain mandatory inside handlers.
fn configured_dev_authority(host: &str) -> Option<String> {
    use std::net::IpAddr;

    let host = host.trim();
    if host.is_empty()
        || host.chars().any(|character| {
            character.is_ascii_whitespace() || matches!(character, '/' | '?' | '#' | '@' | '%')
        })
    {
        return None;
    }

    // Accept canonical IP literals and ordinary DNS hostnames only. In
    // particular, do not reinterpret a host:port or malformed IPv6 string
    // as an IPv6 literal and accidentally construct a misleading authority.
    let unbracketed = host
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
        .unwrap_or(host);
    if let Ok(address) = unbracketed.parse::<IpAddr>() {
        return Some(match address {
            IpAddr::V4(value) => format!("{value}:1420"),
            IpAddr::V6(value) => format!("[{value}]:1420"),
        });
    }
    if host.contains(':') || host.starts_with('[') || host.ends_with(']') || host.len() > 253 {
        return None;
    }
    let valid_dns_name = host.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && label.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
            && label.as_bytes().last().is_some_and(u8::is_ascii_alphanumeric)
            && label.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    });
    valid_dns_name.then(|| format!("{}:1420", host.to_ascii_lowercase()))
}

fn is_trusted_ipc_origin(
    raw_url: &str,
    allow_dev_server: bool,
    configured_dev_host: Option<&str>,
) -> bool {
    let Some((scheme, remainder)) = raw_url.split_once("://") else {
        return false;
    };
    let authority = remainder.split(['/', '?', '#']).next().unwrap_or("");
    let packaged = matches!((scheme, authority), ("tauri", "localhost") | ("http", "tauri.localhost"));
    let local_dev = matches!(authority, "localhost:1420" | "127.0.0.1:1420");
    let configured_mobile_dev = configured_dev_host
        .and_then(configured_dev_authority)
        .is_some_and(|expected| authority == expected);
    packaged || (allow_dev_server && scheme == "http" && (local_dev || configured_mobile_dev))
}

fn guard_ipc_invoke<R: tauri::Runtime>(
    invoke: tauri::ipc::Invoke<R>,
    handler: impl Fn(tauri::ipc::Invoke<R>) -> bool,
) -> bool {
    let webview = invoke.message.webview_ref();
    let trusted_window = webview.label() == "main";
    let trusted_origin = webview
        .url()
        .ok()
        .is_some_and(|url| is_trusted_ipc_origin(url.as_str(), cfg!(debug_assertions), option_env!("TAURI_DEV_HOST")));

    let command = invoke.message.command().to_owned();
    let mut pending_invoke = Some(invoke);
    match dispatch_registered_if_ipc_trusted(
        &command,
        trusted_window,
        trusted_origin,
        cfg!(feature = "peer-preview"),
        cfg!(debug_assertions),
        || handler(pending_invoke.take().expect("permitted IPC dispatch owns its invoke")),
    ) {
        Ok(result) => result,
        Err(denial) => {
            let message = match denial {
                IpcDispatchDenial::UnknownCommand =>
                    "UJANI blocked native IPC: command has no explicit policy classification.",
                IpcDispatchDenial::UntrustedWindowOrOrigin =>
                    "UJANI blocked native IPC from an untrusted window or origin.",
                IpcDispatchDenial::PeerPreviewDisabled =>
                    "UJANI peer-preview IPC is available only in explicitly enabled debug builds.",
            };
            pending_invoke
                .expect("denied IPC must retain its invoke for rejection")
                .resolver
                .reject(message);
            true
        }
    }
}

#[cfg(test)]
mod ipc_origin_gate_tests {
    use super::{
        dispatch_registered_if_ipc_trusted, ipc_command_policy, ipc_policy_allowed,
        is_trusted_ipc_origin, IpcCommandPolicy, IpcDispatchDenial,
    };

    #[test]
    fn peer_preview_commands_require_explicit_feature_and_debug_build() {
        assert!(ipc_policy_allowed(IpcCommandPolicy::ReadOnly, false, false));
        assert!(!ipc_policy_allowed(IpcCommandPolicy::PeerPreview, false, true));
        assert!(!ipc_policy_allowed(IpcCommandPolicy::PeerPreview, true, false));
        assert!(ipc_policy_allowed(IpcCommandPolicy::PeerPreview, true, true));
    }

    #[test]
    fn unknown_command_is_denied_before_handler_side_effects() {
        let mut handler_invoked = false;
        let result = dispatch_registered_if_ipc_trusted(
            "unregistered_native_command", true, true, false, false,
            || handler_invoked = true,
        );
        assert_eq!(result, Err(IpcDispatchDenial::UnknownCommand));
        assert!(!handler_invoked);
    }

    #[test]
    fn untrusted_window_or_origin_denies_before_handler_side_effects() {
        for (trusted_window, trusted_origin) in [(false, true), (true, false), (false, false)] {
            let mut handler_invoked = false;
            let result = dispatch_registered_if_ipc_trusted(
                "execute_cloud_ai_task",
                trusted_window,
                trusted_origin,
                false,
                false,
                || handler_invoked = true,
            );
            assert_eq!(result, Err(IpcDispatchDenial::UntrustedWindowOrOrigin));
            assert!(!handler_invoked);
        }
    }

    #[test]
    fn denied_peer_preview_never_invokes_handler() {
        let mut handler_invoked = false;
        let result = super::dispatch_if_ipc_trusted(
            true, true, IpcCommandPolicy::PeerPreview, false, true,
            || handler_invoked = true,
        );
        assert_eq!(result, Err(IpcDispatchDenial::PeerPreviewDisabled));
        assert!(!handler_invoked);
    }

    #[test]
    fn trusted_registered_command_dispatches_exactly_once() {
        let mut count = 0;
        let result = dispatch_registered_if_ipc_trusted(
            "get_device_info", true, true, false, false,
            || { count += 1; "ok" },
        );
        assert_eq!(result, Ok("ok"));
        assert_eq!(count, 1);
    }

    #[test]
    fn user_owned_listing_commands_are_scoped_local_reads() {
        for command in ["list_recent_local_searches", "list_execution_receipts"] {
            assert_eq!(ipc_command_policy(command), Some(IpcCommandPolicy::ScopedLocalRead));
        }
    }

    #[test]
    fn every_registered_command_has_an_explicit_policy_class() {
        let registered = [
            "execute_cloud_ai_task", "get_device_info", "get_capability_snapshot",
            "get_tool_catalogue", "get_security_provider_status", "get_defender_status",
            "plan_local_operation", "plan_task_workflow", "list_local_models",
            "run_local_model_task", "run_local_task", "evaluate_task_route",
            "get_ollama_status", "pull_ollama_model", "get_model_recommendation",
            "execute_document_workflow", "execute_local_ai_task", "cancel_active_task",
            "analyze_text_file", "summarize_selected_text", "process_selected_document",
            "process_selected_pdf", "translate_text_local", "inspect_image_file",
            "process_selected_folder", "find_local_files", "get_local_search_cache_settings",
            "list_recent_local_searches", "set_local_search_cache_settings",
            "clear_local_search_cache", "get_local_clock", "find_duplicate_files",
            "find_large_files", "find_recent_files", "get_task_history_settings",
            "set_task_history_enabled", "save_task_history", "list_task_history",
            "delete_task_history", "clear_task_history", "manage_local_reminders",
            "verify_execution_receipt_ledger", "list_execution_receipts",
            "get_cloud_budget_status", "set_cloud_budget_limit",
            "enroll_trusted_peer", "revoke_trusted_peer", "list_trusted_peers",
            "verify_and_claim_peer_envelope", "get_or_create_device_identity",
            "rotate_device_identity", "sign_peer_task_envelope",
        ];
        for command in registered {
            assert!(ipc_command_policy(command).is_some(), "unclassified IPC command: {command}");
        }
        assert_eq!(ipc_command_policy("future_unreviewed_command"), None);
        assert_eq!(ipc_command_policy("execute_cloud_ai_task"), Some(IpcCommandPolicy::ExternalTransfer));
        assert_eq!(ipc_command_policy("get_defender_status"), Some(IpcCommandPolicy::NativeConsent));
        assert_eq!(ipc_command_policy("process_selected_pdf"), Some(IpcCommandPolicy::LocalMutation));
        assert_eq!(ipc_command_policy("list_task_history"), Some(IpcCommandPolicy::LocalMutation));
        assert_eq!(ipc_command_policy("get_task_history_settings"), Some(IpcCommandPolicy::ReadOnly));
        assert_eq!(ipc_command_policy("list_recent_local_searches"), Some(IpcCommandPolicy::ScopedLocalRead));
        assert_eq!(ipc_command_policy("list_execution_receipts"), Some(IpcCommandPolicy::ScopedLocalRead));
    }

    #[test]
    fn every_registered_command_denies_untrusted_origins_before_handler_side_effects() {
        let cases = [
            ("execute_cloud_ai_task", IpcCommandPolicy::ExternalTransfer),
            ("get_device_info", IpcCommandPolicy::ReadOnly),
            ("get_capability_snapshot", IpcCommandPolicy::ReadOnly),
            ("get_tool_catalogue", IpcCommandPolicy::ReadOnly),
            ("get_security_provider_status", IpcCommandPolicy::NativeConsent),
            ("get_defender_status", IpcCommandPolicy::NativeConsent),
            ("plan_local_operation", IpcCommandPolicy::ReadOnly),
            ("plan_task_workflow", IpcCommandPolicy::ReadOnly),
            ("list_local_models", IpcCommandPolicy::ReadOnly),
            ("run_local_model_task", IpcCommandPolicy::LocalMutation),
            ("run_local_task", IpcCommandPolicy::LocalMutation),
            ("evaluate_task_route", IpcCommandPolicy::ReadOnly),
            ("get_ollama_status", IpcCommandPolicy::ReadOnly),
            ("pull_ollama_model", IpcCommandPolicy::ExternalTransfer),
            ("get_model_recommendation", IpcCommandPolicy::ReadOnly),
            ("execute_document_workflow", IpcCommandPolicy::LocalMutation),
            ("execute_local_ai_task", IpcCommandPolicy::LocalMutation),
            ("cancel_active_task", IpcCommandPolicy::LocalMutation),
            ("analyze_text_file", IpcCommandPolicy::LocalMutation),
            ("summarize_selected_text", IpcCommandPolicy::LocalMutation),
            ("process_selected_document", IpcCommandPolicy::LocalMutation),
            ("process_selected_pdf", IpcCommandPolicy::LocalMutation),
            ("translate_text_local", IpcCommandPolicy::LocalMutation),
            ("inspect_image_file", IpcCommandPolicy::LocalMutation),
            ("process_selected_folder", IpcCommandPolicy::LocalMutation),
            ("find_local_files", IpcCommandPolicy::ScopedLocalRead),
            ("get_local_search_cache_settings", IpcCommandPolicy::ReadOnly),
            ("list_recent_local_searches", IpcCommandPolicy::ScopedLocalRead),
            ("set_local_search_cache_settings", IpcCommandPolicy::LocalMutation),
            ("clear_local_search_cache", IpcCommandPolicy::LocalMutation),
            ("get_local_clock", IpcCommandPolicy::ReadOnly),
            ("find_duplicate_files", IpcCommandPolicy::ScopedLocalRead),
            ("find_large_files", IpcCommandPolicy::ScopedLocalRead),
            ("find_recent_files", IpcCommandPolicy::ScopedLocalRead),
            ("get_task_history_settings", IpcCommandPolicy::ReadOnly),
            ("set_task_history_enabled", IpcCommandPolicy::LocalMutation),
            ("save_task_history", IpcCommandPolicy::LocalMutation),
            ("list_task_history", IpcCommandPolicy::LocalMutation),
            ("delete_task_history", IpcCommandPolicy::LocalMutation),
            ("clear_task_history", IpcCommandPolicy::LocalMutation),
            ("manage_local_reminders", IpcCommandPolicy::LocalMutation),
            ("verify_execution_receipt_ledger", IpcCommandPolicy::ReadOnly),
            ("list_execution_receipts", IpcCommandPolicy::ScopedLocalRead),
            ("get_cloud_budget_status", IpcCommandPolicy::ReadOnly),
            ("set_cloud_budget_limit", IpcCommandPolicy::LocalMutation),
            ("enroll_trusted_peer", IpcCommandPolicy::PeerPreview),
            ("revoke_trusted_peer", IpcCommandPolicy::PeerPreview),
            ("list_trusted_peers", IpcCommandPolicy::PeerPreview),
            ("verify_and_claim_peer_envelope", IpcCommandPolicy::PeerPreview),
            ("get_or_create_device_identity", IpcCommandPolicy::PeerPreview),
            ("rotate_device_identity", IpcCommandPolicy::PeerPreview),
            ("sign_peer_task_envelope", IpcCommandPolicy::PeerPreview),
        ];

        for (command, expected_policy) in cases {
            assert_eq!(
                ipc_command_policy(command),
                Some(expected_policy),
                "command policy changed unexpectedly: {command}"
            );

            for (trusted_window, trusted_origin) in [(false, true), (true, false), (false, false)] {
                let mut side_effect_count = 0;
                let result = dispatch_registered_if_ipc_trusted(
                    command,
                    trusted_window,
                    trusted_origin,
                    false,
                    false,
                    || side_effect_count += 1,
                );
                assert_eq!(
                    result,
                    Err(IpcDispatchDenial::UntrustedWindowOrOrigin),
                    "untrusted invocation was not denied for {command}"
                );
                assert_eq!(
                    side_effect_count, 0,
                    "handler side effect ran for denied command {command}"
                );
            }
        }
    }

    #[test]
    fn accepts_only_packaged_and_exact_development_origins() {
        assert!(is_trusted_ipc_origin("tauri://localhost/", false, None));
        assert!(is_trusted_ipc_origin("http://tauri.localhost/", false, None));
        assert!(is_trusted_ipc_origin("http://localhost:1420/", true, None));
        assert!(is_trusted_ipc_origin("http://127.0.0.1:1420/", true, None));
        assert!(!is_trusted_ipc_origin("http://localhost:1420/", false, None));
    }

    #[test]
    fn supports_only_the_build_configured_mobile_dev_host_in_debug() {
        assert!(is_trusted_ipc_origin(
            "http://192.168.1.42:1420/",
            true,
            Some("192.168.1.42")
        ));
        assert!(is_trusted_ipc_origin(
            "http://[fd00::42]:1420/",
            true,
            Some("fd00::42")
        ));
        assert!(!is_trusted_ipc_origin(
            "http://192.168.1.43:1420/",
            true,
            Some("192.168.1.42")
        ));
        assert!(!is_trusted_ipc_origin(
            "http://192.168.1.42:1420/",
            false,
            Some("192.168.1.42")
        ));
        assert!(!is_trusted_ipc_origin(
            "http://attacker@192.168.1.42:1420/",
            true,
            Some("192.168.1.42")
        ));
    }

    #[test]
    fn rejects_remote_similar_and_userinfo_origins() {
        for value in [
            "https://example.com/",
            "http://tauri.localhost.attacker.invalid/",
            "http://attacker@tauri.localhost/",
            "http://tauri.localhost:80/",
            "tauri://localhost.attacker.invalid/",
            "file:///tmp/index.html",
            "http://localhost:1421/",
        ] {
            assert!(!is_trusted_ipc_origin(value, true, None), "unexpectedly trusted {value}");
        }
    }
}


fn valid_command_identifier(value: &str, max_len: usize) -> bool {
    !value.trim().is_empty()
        && value.len() <= max_len
        && value.chars().all(|c| c.is_ascii_alphanumeric() || "._:-".contains(c))
}

/// Evaluates policy only; this command does not execute a task or make network calls.
#[tauri::command]
#[allow(clippy::too_many_arguments)] // Preserve the stable named Tauri IPC argument contract.
fn evaluate_task_route(
    task_id: String,
    operation: String,
    mode: String,
    required_capabilities: Vec<String>,
    available_capabilities: Vec<String>,
    local_memory_required_mb: u64,
    available_memory_mb: u64,
    external_data_approved: bool,
    requested_collaboration_rounds: u8,
) -> Result<ModeRoutingDecision, String> {
    if !valid_command_identifier(&task_id, 96)
        || !valid_command_identifier(&operation, 96)
        || required_capabilities.len() > 32
        || available_capabilities.len() > 64
        || required_capabilities.iter().chain(available_capabilities.iter())
            .any(|value| !valid_command_identifier(value, 64))
    {
        return Err("Task route contains an invalid identifier or exceeds capability limits.".into());
    }
    let mode = match mode.as_str() {
        "fortress" => ExecutionMode::Fortress,
        "worker" => ExecutionMode::Worker,
        "smart" => ExecutionMode::Smart,
        "partner" => ExecutionMode::Partner,
        _ => return Err("Unknown execution mode.".into()),
    };
    let request = RouteRequest {
        task_id, operation, mode,
        required_capabilities: required_capabilities.into_iter().collect::<BTreeSet<_>>(),
        available_capabilities: available_capabilities.into_iter().collect::<BTreeSet<_>>(),
        local_memory_required_mb, available_memory_mb,
        external_data_approved, network_capability_available: false,
        requested_collaboration_rounds,
    };
    Ok(evaluate_mode(&request))
}


#[derive(Serialize)]
pub(crate) struct CapabilitySnapshot {
    capabilities: Vec<CapabilityRecord>,
    operations: Vec<OperationDescriptor>,
    available_memory_mb: u64,
}

/// Resource limits are configured in the sidecar launcher, but this build has no
/// non-destructive device-level enforcement probe. Do not report them as available
/// until supported-platform smoke tests verify the actual process controls.
fn pdf_worker_resource_limits_state() -> CapabilityState {
    CapabilityState::Unknown
}

/// PDF extraction is not offered until worker isolation is verified on this device.
fn pdf_text_extraction_state() -> CapabilityState {
    if cfg!(target_os = "android") {
        CapabilityState::Unavailable
    } else {
        CapabilityState::Unknown
    }
}

fn pdf_worker_filesystem_isolation_state() -> CapabilityState {
    if cfg!(target_os = "linux") {
        // A post-loader seccomp boundary is configured, but this build has not
        // run a non-destructive enforcement probe on the current device.
        CapabilityState::Unknown
    } else {
        CapabilityState::Unavailable
    }
}

fn pdf_worker_network_isolation_state() -> CapabilityState {
    if cfg!(target_os = "windows") {
        CapabilityState::Unavailable
    } else {
        CapabilityState::Unknown
    }
}

/// Read-only capability inventory. Unknown GPU/NPU/isolation capability is never treated as available.
#[tauri::command]
async fn get_capability_snapshot() -> Result<CapabilitySnapshot, String> {
    // sysinfo probes are synchronous and may block on the host OS. Keep them off
    // the async executor so cancellation and the task deadline can return.
    let (logical_cpu_threads, available_memory_bytes) = tauri::async_runtime::spawn_blocking(|| {
        let mut system = System::new()
            .map_err(|error| format!("System capability probe unavailable: {error}"))?;
        system.refresh_memory();
        let logical_cpu_threads = std::thread::available_parallelism()
            .map(|count| count.get())
            .unwrap_or(0);
        Ok::<_, String>((logical_cpu_threads, system.available_memory()))
    })
    .await
    .map_err(|error| format!("System capability probe worker failed: {error}"))?
    .map_err(|error| format!("System capability probe failed: {error}"))?;
    let cpu_available = logical_cpu_threads > 0;
    let available_memory_mb = available_memory_bytes / (1024 * 1024);
    let ollama_available = ollama::is_available().await;
    let accelerator = if ollama_available { ollama::accelerator_observation().await.ok() } else { None };
    let capabilities = vec![
        CapabilityRecord {
            id: "cpu".into(), category: "compute".into(),
            state: if cpu_available { CapabilityState::Available } else { CapabilityState::Unavailable },
            source: "Rust standard library / OS".into(),
            detail: format!("{logical_cpu_threads} logical CPU threads reported by the OS"),
        },
        CapabilityRecord {
            id: "memory".into(), category: "system".into(),
            state: if available_memory_bytes > 0 { CapabilityState::Available } else { CapabilityState::Unknown },
            source: "sysinfo / OS".into(),
            detail: format!("{available_memory_mb} MiB currently available; varies with other applications"),
        },
        CapabilityRecord {
            id: "ollama.local".into(), category: "model_runtime".into(),
            state: if ollama_available { CapabilityState::Available } else { CapabilityState::Unavailable },
            source: "HTTP health check to 127.0.0.1:11434".into(),
            detail: if ollama_available { "Local Ollama service responded".into() } else { "Local Ollama service not detected".into() },
        },
        CapabilityRecord {
            id: "pdf.text_extraction".into(), category: "document".into(),
            state: pdf_text_extraction_state(),
            source: if cfg!(target_os = "android") { "Android preview capability gate".into() } else { "Bundled PDF text parser".into() },
            detail: if cfg!(target_os = "android") {
                "PDF extraction is not available in the Android preview; the desktop sidecar is not bundled".into()
            } else {
                "Bundled parser is present for text-based PDFs only; PDF operations remain blocked until worker resource limits, filesystem isolation and network isolation are verified on this platform. Scanned-page OCR is not implemented".into()
            },
        },
        CapabilityRecord {
            id: "image.header_inspection".into(), category: "image".into(),
            state: CapabilityState::Available, source: "UJANI bounded image header parser".into(),
            detail: "Metadata/header inspection only; no OCR or visual model inference".into(),
        },
        CapabilityRecord {
            id: "gpu.compute".into(), category: "accelerator".into(),
            state: if accelerator.as_ref().is_some_and(|a| a.gpu_vram_allocated_bytes > 0) { CapabilityState::Available } else { CapabilityState::Unknown },
            source: if accelerator.is_some() { "Ollama /api/ps runtime telemetry".into() } else { "Ollama runtime telemetry unavailable".into() },
            detail: accelerator.as_ref().map(|a| a.evidence.clone()).unwrap_or_else(|| "GPU presence and usable runtime/driver compatibility are not verified; start Ollama and run a model to obtain runtime telemetry".into()),
        },
        CapabilityRecord {
            id: "npu.compute".into(), category: "accelerator".into(),
            state: CapabilityState::Unknown, source: "Not probed".into(),
            detail: "NPU hardware and runtime are not probed; remains Unknown until a supported OS/runtime API confirms a usable NPU".into(),
        },
        CapabilityRecord {
            id: "local.ai.memory_reservation".into(), category: "resource_management".into(),
            state: CapabilityState::Available, source: "UJANI native process-local reservation manager".into(),
            detail: "Interactive local AI pipelines are serialized and require at least 1 GiB available RAM at admission; this is not an OS-level reservation.".into(),
        },
        CapabilityRecord {
            id: "pdf.worker.resource_limits".into(), category: "security".into(),
            state: pdf_worker_resource_limits_state(),
            source: "OS-specific PDF worker launcher; device enforcement not yet probed".into(),
            detail: "The sidecar launcher configures Unix CPU/address-space/file-descriptor/file-size/core limits; Linux additionally installs no_new_privs and a seccomp filter. macOS launches through sandbox-exec. Windows assigns a kill-on-close Job Object with process-memory and CPU limits before sending PDF bytes, but assignment occurs after the launcher process starts. These controls apply only to the PDF worker and are not a complete sandbox. This build has not verified their enforcement on the current device, so availability remains Unknown until Windows, Linux and macOS smoke tests pass.".into(),
        },
        CapabilityRecord {
            id: "pdf.worker.filesystem_isolation".into(), category: "security".into(),
            state: pdf_worker_filesystem_isolation_state(),
            source: "Current OS-specific sidecar policy".into(),
            detail: "Linux configures a post-loader seccomp filter that closes inherited non-stdio descriptors and denies path-based file-open, handle-open and io_uring operations before PDF bytes are read; enforcement remains Unknown until a device probe runs. Windows and macOS still lack a deny-by-default filesystem-read boundary: the worker may retain the current user's file-read permissions there. Do not treat resource limits or network denial as filesystem isolation.".into(),
        },
        CapabilityRecord {
            id: "pdf.worker.network_isolation".into(), category: "security".into(),
            state: pdf_worker_network_isolation_state(),
            source: "OS-specific sidecar policy; device enforcement not yet probed".into(),
            detail: "Linux configures seccomp network-syscall denial and macOS configures sandbox-exec network denial, but this build has not verified enforcement on the current device. Windows Job Objects do not restrict network access, so network isolation is unavailable there until a supported OS policy is implemented.".into(),
        },
        CapabilityRecord {
            id: "fortress.os_isolation".into(), category: "security".into(),
            state: CapabilityState::Unavailable, source: "Full application sandbox adapter not yet installed".into(),
            detail: "Fortress blocks UJANI cloud requests and the PDF worker has OS resource limits, but full application process, filesystem and network isolation is not active on this build.".into(),
        },
    ];
    Ok(CapabilitySnapshot {
        capabilities, operations: registered_operations(),
        available_memory_mb,
    })
}

/// Runs local policy/capability checks before invoking a selected-folder side effect.
/// The callback is deliberately lazy: denied, cancelled or unavailable preflight never starts the OS picker.
pub(crate) fn run_selected_folder_preflight<T>(
    token: &CancellationToken,
    snapshot: Result<&CapabilitySnapshot, String>,
    operation_ids: &[&str],
    start_picker: impl FnOnce() -> T,
) -> Result<T, String> {
    ensure_task_not_cancelled(token)?;
    let snapshot = snapshot?;
    ensure_task_not_cancelled(token)?;
    for operation_id in operation_ids {
        require_local_operation(snapshot, operation_id, "fortress")?;
    }
    ensure_task_not_cancelled(token)?;
    Ok(start_picker())
}

/// Await a selected-folder picker without leaving the IPC command blocked after task cancellation.
///
/// The native OS dialog is a blocking platform operation and may remain visible until the
/// user or OS dismisses it. Dropping its join handle cannot forcibly close that dialog, but
/// this returns cancellation promptly and discards any later selection; callers must not
/// traverse or open the selected path after this function returns an error.
pub(crate) async fn await_selected_folder_picker<T, F, E>(
    token: &CancellationToken,
    picker: F,
    cancelled_message: &str,
    failure_prefix: &str,
) -> Result<Result<Option<T>, String>, String>
where
    T: Send + 'static,
    F: std::future::Future<Output = Result<Result<Option<T>, String>, E>> + Send,
    E: std::fmt::Display + Send,
{
    tokio::select! {
        biased;
        _ = token.cancelled() => Err(cancelled_message.to_string()),
        result = picker => result.map_err(|error| format!("{failure_prefix}: {error}")),
    }
}

/// Converts a native picker result into a required selected-folder scope.
/// A missing selection and an unconvertible/non-local path both fail before traversal.
pub(crate) fn require_selected_folder<T>(
    selected: Result<Option<T>, String>,
    cancelled_message: &str,
) -> Result<T, String> {
    match selected {
        Ok(Some(folder)) => Ok(folder),
        Ok(None) => Err(cancelled_message.to_string()),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod selected_folder_picker_cancellation_tests {
    use super::*;
    use std::path::PathBuf;

    #[tokio::test]
    async fn cancellation_returns_without_waiting_for_native_picker_completion() {
        let token = CancellationToken::new();
        let picker = tokio::spawn(async {
            std::future::pending::<Result<Option<PathBuf>, String>>().await
        });
        let abort = picker.abort_handle();
        let cancel_token = token.clone();
        let canceller = tokio::spawn(async move {
            tokio::task::yield_now().await;
            cancel_token.cancel();
        });

        let result = await_selected_folder_picker(
            &token,
            picker,
            "Folder selection cancelled by user.",
            "Folder picker failed",
        )
        .await;
        canceller.await.expect("cancellation task should complete");
        abort.abort();

        assert_eq!(
            result.expect_err("cancellation must win over a still-pending picker"),
            "Folder selection cancelled by user.",
        );
    }

    #[tokio::test]
    async fn completed_native_picker_result_is_preserved() {
        let token = CancellationToken::new();
        let selected_path = PathBuf::from("selected-folder");
        let picker_path = selected_path.clone();
        let picker = tokio::spawn(async move {
            Ok::<_, String>(Some(picker_path))
        });

        let selected = await_selected_folder_picker(
            &token,
            picker,
            "Folder selection cancelled by user.",
            "Folder picker failed",
        )
        .await
        .expect("successful picker should not be cancelled")
        .expect("successful picker result should be preserved");

        assert_eq!(selected, Some(selected_path));
    }

    #[test]
    fn selected_folder_flows_observe_picker_cancellation_before_scanning() {
        let cases = [
            (
                "duplicate-file preview",
                include_str!("everyday_tools.rs"),
                "scan_duplicates",
            ),
            (
                "large-file preview",
                include_str!("file_insights.rs"),
                "scan_large_files",
            ),
        ];

        for (name, source, scan_marker) in cases {
            let picker = source
                .find("blocking_pick_folder")
                .unwrap_or_else(|| panic!("{name}: native folder picker is missing"));
            let cancellation_aware_wait = source
                .find("await_selected_folder_picker")
                .unwrap_or_else(|| panic!("{name}: cancellation-aware picker wait is missing"));
            let selected_scope = source
                .find("require_selected_folder")
                .unwrap_or_else(|| panic!("{name}: selected-folder scope check is missing"));
            let scan = source
                .find(scan_marker)
                .unwrap_or_else(|| panic!("{name}: scan entry point is missing"));

            assert!(
                picker < cancellation_aware_wait
                    && cancellation_aware_wait < selected_scope
                    && selected_scope < scan,
                "{name}: cancellation and selected-folder validation must precede scanning",
            );
        }

        let import_source = include_str!("folder_import.rs");
        let picker = import_source
            .find("blocking_pick_folder")
            .expect("folder import must use the native folder picker");
        let cancellation_aware_wait = import_source
            .find("await_selected_folder_picker")
            .expect("folder import must observe cancellation while the picker is pending");
        let selected_folder = import_source
            .find("let Some(folder) = selected else")
            .expect("folder import must handle a cancelled picker result");
        let post_picker_capability = import_source[selected_folder..]
            .find("folder_import_capability_snapshot")
            .map(|offset| selected_folder + offset)
            .expect("folder import must revalidate capabilities after selection");
        let traversal = import_source
            .find("collect_selected_folder(&folder")
            .expect("folder import traversal entry point is missing");

        assert!(
            picker < cancellation_aware_wait
                && cancellation_aware_wait < selected_folder
                && selected_folder < post_picker_capability
                && post_picker_capability < traversal,
            "folder import must observe cancellation and revalidate selected-folder capability before traversal",
        );
    }
}

/// Enforce the shared local capability plan before a sensitive local inference begins.
/// A successful plan is only a preflight; the managed-task resource reservation still follows.
pub(crate) fn require_local_operation(
    snapshot: &CapabilitySnapshot,
    operation_id: &str,
    mode: &str,
) -> Result<(), String> {
    let plan = plan_local_task(
        operation_id,
        mode,
        snapshot.available_memory_mb,
        &snapshot.capabilities,
    );
    if !plan.accepted {
        return Err(format!(
            "UJANI local-first policy blocked this operation: {}",
            plan.reason
        ));
    }
    Ok(())
}

/// Check every fixed document-workflow stage before reserving a receipt or dispatching work.
/// The injectable authorizer keeps the exact stage order directly regression-testable.
fn authorize_document_workflow_operations(
    translation_requested: bool,
    mut authorize: impl FnMut(&str) -> Result<(), String>,
) -> Result<(), String> {
    authorize("file.analyze_text")?;
    authorize("document.summarize")?;
    if translation_requested {
        authorize("translate.text")?;
    }
    Ok(())
}

fn require_document_workflow_operations(
    snapshot: &CapabilitySnapshot,
    mode: &str,
    translation_requested: bool,
) -> Result<(), String> {
    authorize_document_workflow_operations(translation_requested, |operation_id| {
        require_local_operation(snapshot, operation_id, mode)
    })
}


#[cfg(test)]
mod selected_folder_preflight_regressions {
    use super::*;
    use std::cell::Cell;

    fn snapshot(capabilities: Vec<CapabilityRecord>, available_memory_mb: u64) -> CapabilitySnapshot {
        CapabilitySnapshot { capabilities, operations: registered_operations(), available_memory_mb }
    }

    fn capability(id: &str, state: CapabilityState) -> CapabilityRecord {
        CapabilityRecord {
            id: id.into(), category: "test".into(), state,
            source: "synthetic regression fixture".into(), detail: "not device telemetry".into(),
        }
    }

    fn cpu_ready() -> Vec<CapabilityRecord> {
        vec![capability("cpu", CapabilityState::Available)]
    }

    #[test]
    fn selected_folder_tools_do_not_require_ollama() {
        let snapshot = selected_folder_capability_snapshot(4096, true, false);
        assert!(!snapshot.capabilities.iter().any(|item| item.id == "ollama.local"));
        assert!(plan_local_task("file.search.local", "smart", 4096, &snapshot.capabilities).accepted);
        assert!(plan_local_task("file.duplicates.preview", "smart", 4096, &snapshot.capabilities).accepted);
        assert!(plan_local_task("file.large_files.preview", "smart", 4096, &snapshot.capabilities).accepted);
        assert!(!plan_local_task("file.search.pdf_text", "smart", 4096, &snapshot.capabilities).accepted);

        let pdf_ready = selected_folder_capability_snapshot(4096, true, true);
        for id in ["pdf.worker.resource_limits", "pdf.worker.filesystem_isolation", "pdf.worker.network_isolation"] {
            let record = pdf_ready.capabilities.iter().find(|item| item.id == id)
                .expect("selected-folder capability view reports each PDF worker security boundary");
            assert_ne!(record.state, CapabilityState::Available,
                "unverified PDF worker boundary {id} must not be reported available");
        }
        assert!(!plan_local_task("file.search.pdf_text", "smart", 4096, &pdf_ready.capabilities).accepted);
        assert!(!plan_local_task("pdf.extract_and_summarize", "smart", 4096, &pdf_ready.capabilities).accepted);
    }

    #[test]
    fn missing_capability_denies_before_folder_picker() {
        let snapshot = snapshot(Vec::new(), 4096);
        let token = CancellationToken::new();
        let picker_started = Cell::new(false);
        let result = run_selected_folder_preflight(&token, Ok(&snapshot), &["file.search.local"], || picker_started.set(true));
        assert!(result.is_err());
        assert!(!picker_started.get());
    }

    #[test]
    fn unknown_or_stale_capability_denies_before_folder_picker() {
        let snapshot = snapshot(vec![capability("cpu", CapabilityState::Unknown)], 4096);
        let token = CancellationToken::new();
        let picker_started = Cell::new(false);
        let result = run_selected_folder_preflight(&token, Ok(&snapshot), &["file.duplicates.preview"], || picker_started.set(true));
        assert!(result.is_err());
        assert!(!picker_started.get());
    }

    #[test]
    fn stale_post_picker_snapshot_denies_every_metadata_scan_before_traversal() {
        let stale = snapshot(vec![capability("cpu", CapabilityState::Unknown)], 4096);
        for operation in [
            "file.duplicates.preview",
            "file.large_files.preview",
            "file.recent.preview",
        ] {
            let token = CancellationToken::new();
            let traversal_started = Cell::new(false);
            let result = run_selected_folder_preflight(
                &token,
                Ok(&stale),
                &[operation],
                || traversal_started.set(true),
            );
            assert!(result.is_err(), "stale capability unexpectedly allowed {operation}");
            assert!(
                !traversal_started.get(),
                "filesystem traversal started after stale capability for {operation}"
            );
        }
    }

    #[test]
    fn optional_pdf_search_requires_its_own_capability_before_picker() {
        let snapshot = snapshot(cpu_ready(), 4096);
        let token = CancellationToken::new();
        let picker_started = Cell::new(false);
        let result = run_selected_folder_preflight(
            &token, Ok(&snapshot), &["file.search.local", "file.search.pdf_text"],
            || picker_started.set(true),
        );
        assert!(result.is_err());
        assert!(!picker_started.get());
    }

    #[test]
    fn capability_discovery_failure_denies_before_folder_picker() {
        let token = CancellationToken::new();
        let picker_started = Cell::new(false);
        let result = run_selected_folder_preflight(
            &token, Err("capability discovery unavailable".into()), &["file.large_files.preview"],
            || picker_started.set(true),
        );
        assert!(result.is_err());
        assert!(!picker_started.get());
    }

    #[test]
    fn cancellation_before_picker_denies_without_side_effect() {
        let snapshot = snapshot(cpu_ready(), 4096);
        let token = CancellationToken::new();
        token.cancel();
        let picker_started = Cell::new(false);
        let result = run_selected_folder_preflight(&token, Ok(&snapshot), &["file.large_files.preview"], || picker_started.set(true));
        assert!(result.unwrap_err().contains("cancelled"));
        assert!(!picker_started.get());
    }

    #[test]
    fn registered_local_preflight_invokes_picker_only_after_all_checks() {
        let snapshot = snapshot(cpu_ready(), 4096);
        let token = CancellationToken::new();
        let picker_started = Cell::new(false);
        let result = run_selected_folder_preflight(&token, Ok(&snapshot), &["file.large_files.preview"], || {
            picker_started.set(true);
            7usize
        });
        assert_eq!(result.unwrap(), 7);
        assert!(picker_started.get());
    }

    #[test]
    fn missing_or_malformed_native_folder_scope_fails_before_traversal() {
        assert!(require_selected_folder::<()>(Ok(None), "Folder selection cancelled.").is_err());
        assert!(require_selected_folder::<()>(Err("The selected folder is not a local filesystem path.".into()), "Folder selection cancelled.").is_err());
        assert_eq!(require_selected_folder(Ok(Some(7usize)), "Folder selection cancelled.").unwrap(), 7);
    }
}

/// Returns the bounded, built-in tool catalogue. Listing metadata never executes a tool or grants permissions.
#[tauri::command]
fn get_tool_catalogue() -> Vec<ToolManifest> {
    builtin_tool_manifests()
}

/// Plans an allow-listed local operation. This command does not execute or reserve resources.
#[tauri::command]
async fn plan_local_operation(operation_id: String, mode: String) -> Result<TaskPlan, String> {
    let snapshot = get_capability_snapshot().await?;
    Ok(plan_local_task(&operation_id, &mode, snapshot.available_memory_mb, &snapshot.capabilities))
}


/// Validates a bounded, versioned local workflow graph. This command never executes it.
#[tauri::command]
async fn plan_task_workflow(nodes: Vec<TaskNode>, mode: String) -> Result<TaskGraphPlan, String> {
    if mode.len() > 16 || !matches!(mode.as_str(), "fortress" | "smart") {
        return Err("Workflow mode must be Fortress or Smart.".into());
    }
    if nodes.iter().any(|node| {
        !valid_command_identifier(&node.id, 64)
            || !valid_command_identifier(&node.operation_id, 96)
            || node.depends_on.iter().any(|id| !valid_command_identifier(id, 64))
    }) {
        return Err("Workflow contains an invalid or oversized node identifier.".into());
    }
    if nodes.len() > 32 {
        return Err("Workflow is limited to 32 steps.".into());
    }
    if nodes.iter().any(|node| node.depends_on.len() > 16) {
        return Err("Each workflow step is limited to 16 dependencies.".into());
    }
    let snapshot = get_capability_snapshot().await?;
    let graph = TaskGraph { schema_version: 1, nodes };
    Ok(plan_task_graph(&graph, &mode, snapshot.available_memory_mb, &snapshot.capabilities))
}

#[derive(Serialize)]
struct OllamaStatus {
    available: bool,
    models: Vec<ollama::OllamaModel>,
    inventory: model_inventory::ModelRuntimeInventory,
    #[serde(skip_serializing_if = "Option::is_none")]
    inventory_v2: Option<model_inventory_v2::ModelRuntimeInventoryV2>,
    recommendation: ModelRecommendation,
}

/// Include only models whose runtime-reported chat capability and context capacity
/// satisfy the exact context size sent to Ollama. Unknown/short-context models remain
/// visible in inventory but cannot be recommended for this chat path.
fn chat_capable_model_sizes(
    models: &[ollama::OllamaModel],
    metadata: &HashMap<String, ollama::OllamaModelMetadata>,
) -> Vec<InstalledModelSize> {
    models
        .iter()
        .filter(|model| {
            metadata
                .get(&model.name)
                .filter(|item| ollama::metadata_matches_model_identity(model, item))
                .is_some_and(|item| {
                    item.context_length_tokens
                        .is_some_and(|context| context >= ollama::NUM_CTX as u64)
                        && item.capabilities
                            .iter()
                            .any(|capability| capability == "chat")
                })
        })
        .map(|model| InstalledModelSize {
            name: model.name.clone(),
            size_bytes: model.size,
        })
        .collect()
}

/// Keep one normalized OS-resource sample for inventory and fit advice; do not re-read it in each path.
struct OllamaStatusInput {
    available: bool,
    models: Vec<ollama::OllamaModel>,
    metadata: HashMap<String, ollama::OllamaModelMetadata>,
    runtime_version: Option<String>,
    accelerator: Option<ollama::AcceleratorObservation>,
    os_name: String,
    os_version: Option<String>,
    architecture: String,
    cpu_logical_cores: Option<u32>,
    memory_total_mb: Option<u64>,
    memory_available_mb: Option<u64>,
    runtime_observed_at_unix_ms: Option<u64>,
    os_observed_at_unix_ms: Option<u64>,
}

/// Build the displayed inventory and recommendation from the same normalized hardware snapshot.
fn build_ollama_status(input: OllamaStatusInput) -> OllamaStatus {
    let OllamaStatusInput {
        available,
        models,
        metadata,
        runtime_version,
        accelerator,
        os_name,
        os_version,
        architecture,
        cpu_logical_cores,
        memory_total_mb,
        memory_available_mb,
        runtime_observed_at_unix_ms,
        os_observed_at_unix_ms,
    } = input;
    let (memory_total_mb, memory_available_mb) =
        model_inventory::normalize_memory_readings(memory_total_mb, memory_available_mb);
    let recommendation = recommend_local_model(
        &chat_capable_model_sizes(&models, &metadata),
        memory_available_mb.unwrap_or(0),
    );
    // Build v2 from the same bounded OS and loopback runtime observations; do not
    // trigger a second discovery pass or send this personal inventory to Enterprise.
    let inventory_v2 = model_inventory_v2::build_inventory_v2_with_observation(model_inventory::ModelInventoryInput {
        models: &models,
        metadata: &metadata,
        runtime_available: available,
        runtime_version: runtime_version.clone(),
        os_name: os_name.clone(),
        os_version: os_version.clone(),
        architecture: architecture.clone(),
        cpu_logical_cores,
        memory_total_mb,
        memory_available_mb,
        accelerator: accelerator.as_ref(),
    }, runtime_observed_at_unix_ms, os_observed_at_unix_ms);
    let inventory = model_inventory::build_inventory(model_inventory::ModelInventoryInput {
        models: &models,
        metadata: &metadata,
        runtime_available: available,
        runtime_version,
        os_name,
        os_version,
        architecture,
        cpu_logical_cores,
        memory_total_mb,
        memory_available_mb,
        accelerator: accelerator.as_ref(),
    });

    OllamaStatus {
        available,
        models,
        inventory,
        inventory_v2,
        recommendation,
    }
}

/// Advisory fit estimate over installed models whose local runtime explicitly reports chat support.
#[tauri::command]
async fn get_model_recommendation() -> Result<ModelRecommendation, String> {
    // Host memory probes are synchronous and can stall the async command executor.
    // Keep the model recommendation path consistent with the other resource snapshots.
    let available_memory_mb = tauri::async_runtime::spawn_blocking(|| {
        let mut system = System::new().ok()?;
        system.refresh_memory();
        let total_memory_bytes = system.total_memory();
        let memory_total_mb = (total_memory_bytes > 0).then_some(total_memory_bytes / (1024 * 1024));
        let reported_available_memory_mb =
            memory_total_mb.map(|_| system.available_memory() / (1024 * 1024));
        let (_, available_memory_mb) = model_inventory::normalize_memory_readings(
            memory_total_mb,
            reported_available_memory_mb,
        );
        available_memory_mb
    })
    .await
    .map_err(|error| format!("Model recommendation memory probe failed: {error}"))?;
    let models = if ollama::is_available().await {
        let installed = ollama::list_models().await?;
        let metadata = ollama::inspect_models(&installed).await;
        chat_capable_model_sizes(&installed, &metadata)
    } else {
        Vec::new()
    };
    Ok(recommend_local_model(&models, available_memory_mb.unwrap_or(0)))
}

#[derive(Serialize)]
struct WorkflowExecutionResult { plan: TaskGraphPlan, result: task_engine::DocumentPipelineResult }

const MAX_DOCUMENT_WORKFLOW_CONTENT_BYTES: usize = 256 * 1024;

/// Permit only the two local execution modes for the fixed document workflow.
/// Matching is intentionally exact: unknown aliases and future modes fail closed.
fn require_local_document_workflow_mode(mode: &str) -> Result<(), String> {
    match mode {
        "fortress" | "smart" => Ok(()),
        _ => Err("Executable document workflows are local-only (Fortress or Smart).".into()),
    }
}

/// Enforces the workflow input bound before hashing, task scheduling or model/runtime probes.
fn validate_document_workflow_content(content: &str) -> Result<(), String> {
 if content.len() > MAX_DOCUMENT_WORKFLOW_CONTENT_BYTES {
  return Err("Workflow input exceeds the 256 KiB document limit.".into());
 }
 Ok(())
}

#[cfg(test)]
mod document_workflow_input_tests {
 use super::{
  require_local_document_workflow_mode, validate_document_workflow_content,
  MAX_DOCUMENT_WORKFLOW_CONTENT_BYTES,
 };

 #[test]
 fn document_workflow_content_limit_is_checked_before_processing() {
  assert!(validate_document_workflow_content(&"x".repeat(MAX_DOCUMENT_WORKFLOW_CONTENT_BYTES)).is_ok());
  assert_eq!(
   validate_document_workflow_content(&"x".repeat(MAX_DOCUMENT_WORKFLOW_CONTENT_BYTES + 1)),
   Err("Workflow input exceeds the 256 KiB document limit.".into())
  );
 }
 #[test]
 fn document_workflow_accepts_only_exact_local_modes() {
  assert!(require_local_document_workflow_mode("fortress").is_ok());
  assert!(require_local_document_workflow_mode("smart").is_ok());
  for mode in ["worker", "partner", "cloud", "", "SMART", "Fortress"] {
   assert!(require_local_document_workflow_mode(mode).is_err(), "unexpectedly accepted {mode}");
  }
 }
}


/// Build only the operations the user actually requested. Translation is optional,
/// so the returned plan must not advertise an unrequested stage or future dependency.
fn document_workflow_task_graph(translation_requested: bool) -> TaskGraph {
    let mut nodes = vec![
        TaskNode { id: "analyse".into(), operation_id: "file.analyze_text".into(), depends_on: vec![] },
        TaskNode { id: "summarise".into(), operation_id: "document.summarize".into(), depends_on: vec!["analyse".into()] },
    ];
    if translation_requested {
        nodes.push(TaskNode {
            id: "translate".into(),
            operation_id: "translate.text".into(),
            depends_on: vec!["summarise".into()],
        });
    }
    TaskGraph { schema_version: 1, nodes }
}

/// Dispatch only after the fixed document workflow plan has been accepted.
///
/// The closure is lazy by contract: rejected plans cannot start managed execution,
/// reserve a receipt, or invoke the local task engine.
async fn dispatch_document_workflow_after_preflight<T, F, Fut>(
    token: &CancellationToken,
    accepted: bool,
    reason: &str,
    dispatch: F,
) -> Result<T, String>
where
    T: Send,
    F: FnOnce() -> Fut + Send,
    Fut: std::future::Future<Output = Result<T, String>> + Send,
{
    // Cancellation wins even when the plan was accepted; the lazy closure must not run.
    ensure_task_not_cancelled(token)?;
    if !accepted {
        return Err(format!("Workflow preflight rejected execution: {reason}"));
    }
    dispatch().await
}

#[cfg(test)]
mod document_workflow_dispatch_tests {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    #[tokio::test]
    async fn rejected_plan_never_invokes_managed_dispatch() {
        let dispatched = AtomicBool::new(false);
        let result = super::dispatch_document_workflow_after_preflight(
            &tokio_util::sync::CancellationToken::new(),
            false,
            "required local capability unavailable",
            || async {
                dispatched.store(true, Ordering::SeqCst);
                Ok(())
            },
        )
        .await;

        assert!(result.is_err());
        assert!(!dispatched.load(Ordering::SeqCst));
    }

    #[tokio::test]
    async fn cancelled_plan_never_invokes_managed_dispatch_even_when_accepted() {
        let token = tokio_util::sync::CancellationToken::new();
        token.cancel();
        let dispatched = AtomicBool::new(false);
        let result = super::dispatch_document_workflow_after_preflight(
            &token,
            true,
            "",
            || async {
                dispatched.store(true, Ordering::SeqCst);
                Ok(())
            },
        )
        .await;

        assert!(result.is_err());
        assert!(!dispatched.load(Ordering::SeqCst));
    }

    #[tokio::test]
    async fn accepted_plan_invokes_managed_dispatch_exactly_once() {
        let dispatch_count = AtomicUsize::new(0);
        let result = super::dispatch_document_workflow_after_preflight(
            &tokio_util::sync::CancellationToken::new(),
            true,
            "",
            || async {
                dispatch_count.fetch_add(1, Ordering::SeqCst);
                Ok("dispatched")
            },
        )
        .await;

        assert_eq!(result, Ok("dispatched"));
        assert_eq!(dispatch_count.load(Ordering::SeqCst), 1);
    }
}

/// Validates and executes only the fixed local analyse → summarise → optional translate workflow.
#[tauri::command]
#[allow(clippy::too_many_arguments)] // Preserve the stable named Tauri IPC argument contract.
async fn execute_document_workflow(
 app: AppHandle,
 control: State<'_, TaskControlState>,
 task_id: String,
 file_name: String,
 content: String,
 mode: String,
 model: String,
 translation_language: Option<String>,
) -> Result<WorkflowExecutionResult, String> {
 // Reject cloud/peer modes before task registration, runtime probes or receipt reservation.
 require_local_document_workflow_mode(&mode)?;
 if !validate_model_identifier(&model) {
  return Err("Model identifier cannot be recorded safely in execution provenance.".into());
 }
 // Reject invalid metadata/content before task registration, receipts or capability probes.
 task_engine::validate_document_request(&file_name, &content, &mode)?;
 validate_document_workflow_content(&content)?;
 if let Some(language) = translation_language.as_deref() {
  task_engine::validate_translation_target_language(language)?;
 }
 let registration = register_active_task(&control, &task_id)?;
 let token = registration.token.clone();
 ensure_task_not_cancelled(&token)?;
 let snapshot = get_capability_snapshot_for_task(&token).await?;
 ensure_task_not_cancelled(&token)?;
 // Authorize every stage in the fixed workflow before receipt reservation or dispatch.
 require_document_workflow_operations(&snapshot, &mode, translation_language.is_some())?;
 let graph = document_workflow_task_graph(translation_language.is_some());
 let plan = plan_task_graph(&graph, &mode, snapshot.available_memory_mb, &snapshot.capabilities);
 // Re-check cancellation after planning and immediately before the lazy dispatch gate.
 ensure_task_not_cancelled(&token)?;
 let plan_accepted = plan.accepted;
 let plan_reason = plan.reason.clone();
 let language = translation_language.as_deref().unwrap_or("").to_string();
 let progress_app = app.clone();
 let progress_task_id = task_id.clone();
 dispatch_document_workflow_after_preflight(&token, plan_accepted, &plan_reason, || async move {
  let receipt = local_document_receipt_context(
   "document.workflow", &model, &mode, content.len(), &language,
  )?;
  run_managed_task_registered(
   app,
   task_id,
   "Document workflow",
   receipt,
   NetworkActivity::inferred(vec!["127.0.0.1:11434".into()]),
   async move {
    // Only the fixed validated sequence is executable; arbitrary graph data is never interpreted as code.
    let result = LocalTaskEngine::process_document(
     file_name, content, mode, model, translation_language,
     move |stage, percent| emit_task_progress(&progress_app, &progress_task_id, stage, stage, percent),
    ).await?;
    Ok(WorkflowExecutionResult { plan, result })
   },
   registration,
  ).await
 }).await
}


/// Sends one explicitly approved prompt to a user-configured OpenAI-compatible provider.
/// The supplied API key is used for this invocation only and is never persisted.
#[tauri::command]
#[allow(clippy::too_many_arguments)] // Preserve the stable named Tauri IPC argument contract.
async fn execute_cloud_ai_task(
 app: AppHandle,
 control: State<'_, TaskControlState>,
 task_id: String,
 endpoint: String,
 model: String,
 api_key: String,
 prompt: String,
 mode: String,
 external_data_approved: bool,
 data_classification: String,
 token_parameter: String,
) -> Result<String, String> {
 if task_id.is_empty() || task_id.len() > 96 || !task_id.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c)) {
  return Err("Invalid task identifier.".into());
 }
 let started_at_unix_ms = SystemTime::now().duration_since(UNIX_EPOCH)
  .map_err(|error| format!("System clock is before Unix epoch: {error}"))?
  .as_millis().min(u64::MAX as u128) as u64;
 flush_pending_receipts(&app).await;
 // Reserve provenance capacity before policy/consent checks. If local audit storage
 // is unavailable, fail closed before asking the user or attempting any transfer.
 let receipt_slot = security_store::reserve_execution_receipt_slot(&app, &task_id)?;
 let data_class = match ujani_core::policy_gate::parse_data_class(&data_classification) {
  Ok(value) => value,
  Err(error) => return Err(record_cloud_preflight_outcome(
   receipt_slot, &task_id, started_at_unix_ms, ExecutionOutcome::Failed, error.to_string(),
  )),
 };
 let transfer_decision = ujani_core::policy_gate::evaluate_registered_external_transfer(
  "cloud.ai.generate", data_class, external_data_approved,
 );
 match transfer_decision {
  ujani_core::policy_gate::GateDecision::Allow => {}
  ujani_core::policy_gate::GateDecision::RequireReview => {
   return Err(record_cloud_preflight_outcome(
    receipt_slot, &task_id, started_at_unix_ms, ExecutionOutcome::Failed,
    "Cloud transfer requires explicit approval for this exact task. No request was sent.".into(),
   ));
  }
  ujani_core::policy_gate::GateDecision::Deny => {
   return Err(record_cloud_preflight_outcome(
    receipt_slot, &task_id, started_at_unix_ms, ExecutionOutcome::Failed,
    "Confidential or restricted data cannot be sent through the generic cloud gateway. No request was sent.".into(),
   ));
  }
 }
 let data_class_label = match data_class {
  ujani_core::policy_gate::DataClass::Public => "Public / non-sensitive",
  ujani_core::policy_gate::DataClass::Internal => "Internal",
  ujani_core::policy_gate::DataClass::Confidential => "Confidential",
  ujani_core::policy_gate::DataClass::Restricted => "Restricted",
 };
 if let Err(error) = cloud_gateway::validate_request(
  &endpoint, &model, &api_key, &prompt, &mode, external_data_approved, &token_parameter,
 ) {
  return Err(record_cloud_preflight_outcome(
   receipt_slot, &task_id, started_at_unix_ms, ExecutionOutcome::Failed, error,
  ));
 }
 let provider_host = match cloud_gateway::endpoint_host(&endpoint) {
  Some(host) => host,
  None => return Err(record_cloud_preflight_outcome(
   receipt_slot, &task_id, started_at_unix_ms, ExecutionOutcome::Failed,
   "Cloud endpoint host could not be validated. No request was sent.".into(),
  )),
 };
 if !validate_model_identifier(&model) {
  return Err(record_cloud_preflight_outcome(
   receipt_slot, &task_id, started_at_unix_ms, ExecutionOutcome::Failed,
   "Model identifier cannot be recorded safely in execution provenance.".into(),
  ));
 }
 let preview: String = prompt.chars().take(600).collect();
 let truncated = prompt.chars().count() > 600;
 let consent_message = format!(
  "UJANI is about to send this single request to an external provider.\n\nProvider host: {provider_host}\nModel: {model}\nDeclared data classification: {data_class_label}\nPrompt size: {} characters\n\nPrompt preview:\n{}{}\n\nThis classification is your declaration, not an automatic content scan. The provider will receive the prompt and may process it under its own privacy and retention terms. Continue?\n\nUJANI stores a local metadata-only outcome receipt for this attempt whether you approve or decline. If no provider request is dispatched, it stores only task/operation identifiers, preflight adapter version, bounded outcome/time and fixed empty-payload/outcome digests (no prompt, API key, model or provider hostname). If the approved request is dispatched, it records the provider hostname, model and one-way prompt/output digests; it never stores prompt text or the API key.",
  prompt.chars().count(), preview, if truncated { "\n[preview truncated]" } else { "" }
 );
 // Register before showing consent so the user can cancel while the native dialog is pending.
 let token = CancellationToken::new();
 {
  let mut active = match control.active.lock() {
   Ok(active) => active,
   Err(_) => return Err(record_cloud_preflight_outcome(
    receipt_slot, &task_id, started_at_unix_ms, ExecutionOutcome::Failed,
    "Task registry unavailable; no provider request was sent.".into(),
   )),
  };
  if active.contains_key(&task_id) {
   // A receipt slot was reserved before policy evaluation. Consume it with a
   // metadata-only failure receipt rather than leaking an unresolved reservation.
   drop(active);
   return Err(record_cloud_preflight_outcome(
    receipt_slot,
    &task_id,
    started_at_unix_ms,
    ExecutionOutcome::Failed,
    "Task identifier is already active.".into(),
   ));
  }
  active.insert(task_id.clone(), token.clone());
 }
 let _active_task_guard = ActiveTaskGuard { control: &control, task_id: task_id.clone() };
 if !native_consent::confirm_native(
  &app,
  "Approve one-time cloud data transfer",
  consent_message,
  token.clone(),
  Duration::from_secs(120),
 ).await {
  return Err(record_cloud_preflight_outcome(
   receipt_slot, &task_id, started_at_unix_ms, ExecutionOutcome::Cancelled,
   "Cloud transfer consent was declined, cancelled or timed out. No provider request was dispatched.".into(),
  ));
 }
 let input_digest = sha256_hex(prompt.as_bytes());
 let receipt_model_id = model.clone();
 // This reference binds the native approval to this task, endpoint, model and exact prompt digest.
 let approval_id = sha256_hex(format!(
  "{task_id}:{endpoint}:{model}:{data_class_label}:{input_digest}:{started_at_unix_ms}"
 ).as_bytes());
 let mut budget = match security_store::reserve_cloud_tokens(&app, prompt.len(), 8_192) {
  Ok(budget) => budget,
  Err(error) => return Err(record_cloud_preflight_outcome(
   receipt_slot, &task_id, started_at_unix_ms, ExecutionOutcome::Failed,
   format!("Cloud budget reservation failed before provider dispatch: {error}"),
  )),
 };
 emit_task_progress(&app, &task_id, "cloud_starting", &format!(
  "Cloud budget reserved; {} tokens remain in today's local allowance.", budget.status().remaining_tokens
 ), 5);
 emit_task_progress(&app, &task_id, "cloud_sending", "Preparing the approved provider request.", 25);
 let mut dispatch_started = false;
 let request = cloud_gateway::execute(
  endpoint, model, api_key, prompt, mode, external_data_approved, token_parameter,
  || {
   dispatch_started = true;
   budget.mark_dispatched();
  },
 );
 let mut result = tokio::select! {
  // If cancellation is already pending, do not poll the gateway or cross its dispatch boundary.
  biased;
  _ = token.cancelled() => Err("Cloud task cancelled by user.".to_string()),
  outcome = tokio::time::timeout(Duration::from_secs(95), request) => {
   match outcome {
    Ok(value) => value,
    Err(_) => Err("Cloud task exceeded the 95-second time budget.".into()),
   }
  }
 };
 let receipt_warning = if dispatch_started {
  let outcome = execution_outcome(&result, "95-second");
  let output_sha256 = match &result {
   Ok(output) => sha256_hex(output.text.as_bytes()),
   Err(_) => outcome_receipt_digest("UJANI-CLOUD-TASK-OUTCOME-V1", outcome),
  };
  let completed_at_unix_ms = SystemTime::now().duration_since(UNIX_EPOCH)
   .unwrap_or_default().as_millis().max(started_at_unix_ms as u128)
   .min(u64::MAX as u128) as u64;
  let receipt = ExecutionReceipt {
   schema_version: 3,
   task_id: task_id.clone(),
   operation_id: "cloud.ai.generate".into(),
   location: ReceiptExecutionLocation::ExternalProvider,
   adapter_id: "byok.cloud-gateway".into(),
   adapter_version: env!("CARGO_PKG_VERSION").into(),
   model_id: Some(receipt_model_id),
   model_version: Some("provider-reported-unverified".into()),
   input_sha256: input_digest,
   output_sha256,
   started_at_unix_ms,
   completed_at_unix_ms,
   user_approval_id: Some(approval_id),
   network_activity: NetworkActivity::inferred(vec![provider_host]),
   outcome: Some(outcome),
  };
  let archive_warning = receipt_slot.archive_warning().map(str::to_owned);
  combine_receipt_warnings(
   archive_warning,
   persist_receipt_or_warn("Cloud inference", receipt_slot, receipt),
  )
 } else {
  let error = result.as_ref().err().cloned().unwrap_or_else(|| {
   "Cloud adapter completed without reaching the provider dispatch boundary.".into()
  });
  let failure: Result<(), String> = Err(error.clone());
  let outcome = execution_outcome(&failure, "95-second");
  result = Err(record_cloud_preflight_outcome(
   receipt_slot, &task_id, started_at_unix_ms, outcome, error,
  ));
  None
 };
 match &result {
  Ok(_) => emit_task_progress(&app, &task_id, "completed", "Cloud task completed.", 100),
  Err(error) if error.contains("cancelled") => emit_task_progress(&app, &task_id, "cancelled", "Cloud request cancelled.", 0),
  Err(error) if error.contains("95-second") => emit_task_progress(&app, &task_id, "timed_out", error, 0),
  Err(error) => emit_task_progress(&app, &task_id, "failed", error, 0),
 }
 if let Some(message) = receipt_warning { emit_task_progress(&app, &task_id, "receipt_warning", &message, 100); }
 let budget_warning = if let Ok(output) = &result {
  match budget.settle(output.total_tokens) {
   Ok(()) => None,
   Err(error) => Some(format!("Cloud usage reconciliation failed; the conservative reservation remains counted: {error}")),
  }
 } else {
  drop(budget); // Unsent requests refund automatically; dispatched requests remain conservatively charged.
  None
 };
 if let Some(message) = budget_warning { emit_task_progress(&app, &task_id, "cloud_budget_warning", &message, 100); }
 result.map(|output| output.text)
}

/// Model pulls remain fail-closed until UJANI can verify the exact upstream
/// artifact and the storage directory/free space used by the Ollama daemon.
fn model_download_preflight_ready() -> bool {
    false
}

/// Keep the side-effecting download path behind the same readiness gate used by
/// the command. The closure is intentionally lazy so a denied preflight cannot
/// accidentally start a network request or mutate the Ollama model store.
fn with_verified_model_download_preflight<T>(
    start: impl FnOnce() -> T,
) -> Result<T, String> {
    if !model_download_preflight_ready() {
        return Err("UJANI-managed model downloads are temporarily disabled because UJANI cannot verify the exact registry artifact digest, licence, download size, or the Ollama daemon's actual model-store path and free space. You may install a model directly through your trusted Ollama interface after checking its source, licence and available storage, then refresh UJANI's model inventory.".into());
    }
    Ok(start())
}

#[cfg(test)]
mod model_download_preflight_tests {
    use std::cell::Cell;

    #[test]
    fn managed_model_downloads_stay_disabled_without_artifact_and_storage_evidence() {
        assert!(!super::model_download_preflight_ready());
    }

    #[test]
    fn failed_model_download_preflight_does_not_start_side_effecting_work() {
        let started = Cell::new(false);
        let result = super::with_verified_model_download_preflight(|| started.set(true));

        assert!(result.is_err());
        assert!(!started.get());
    }
}

/// Explicitly downloads a named model through the local Ollama service only.
#[tauri::command]
async fn pull_ollama_model(
    app: AppHandle,
    control: State<'_, TaskControlState>,
    task_id: String,
    model: String,
    mode: String,
) -> Result<(), String> {
    with_verified_model_download_preflight(|| ())?;
    if mode == "fortress" {
        return Err("Fortress mode blocks model downloads because they require internet access.".into());
    }
    if mode != "smart" {
        return Err("Model downloads are available only in Smart mode.".into());
    }
    if !ollama::valid_pull_model(&model) {
        return Err("Invalid Ollama model name. Use an official library identifier such as llama3.2.".into());
    }

    // Bind the receipt to the selected model and execution mode without storing content.
    let receipt_context = local_receipt_context("model.download", &model, &[mode.as_bytes()])?;

    // Register before showing the native prompt so cancellation works while consent is pending.
    let registration = register_active_task(&control, &task_id)?;
    let approved = native_consent::confirm_native(
        &app,
        "Approve model download",
        format!("Download {model} from the internet via the local Ollama service?\n\nOllama will contact its configured model registry. UJANI cannot independently verify the final model digest, exact download size, licence, or the storage directory and free space configured inside the Ollama service. Before approving, check the model source and licence and make sure the Ollama model store has enough free disk space. No download starts unless you approve."),
        registration.token.clone(),
        Duration::from_secs(120),
    ).await;
    if !approved {
        return Err("Model download consent was declined, cancelled or timed out. No download was started.".into());
    }
    ensure_task_not_cancelled(&registration.token)?;

    // Reserve durable receipt capacity before asking Ollama to mutate its local model store.
    flush_pending_receipts(&app).await;
    let receipt_slot = security_store::reserve_execution_receipt_slot(&app, &task_id)?;
    if let Some(warning) = receipt_slot.archive_warning() {
        emit_task_progress(&app, &task_id, "receipt_archive_warning", warning, 3);
    }

    let started_at_unix_ms = SystemTime::now().duration_since(UNIX_EPOCH)
        .map_err(|error| format!("System clock is before Unix epoch: {error}"))?
        .as_millis().min(u64::MAX as u128) as u64;
    let approval_id = sha256_hex(
        format!("UJANI-MODEL-DOWNLOAD-APPROVAL-V1:{task_id}:{model}:{mode}:{started_at_unix_ms}").as_bytes()
    );

    emit_task_progress(&app, &task_id, "model_pull_starting", "Starting download from the local Ollama service.", 1);
    let progress_app = app.clone();
    let progress_task = task_id.clone();
    let download = ollama::pull_model(&model, &registration.token, move |message, percent| {
        emit_task_progress(&progress_app, &progress_task, "model_downloading", &message, percent);
    });
    let (result, outcome) = tokio::select! {
        biased;
        _ = registration.token.cancelled() => (
            Err("Model download cancelled by user. Ollama may need a moment to release the connection.".to_string()),
            ExecutionOutcome::Cancelled,
        ),
        completed = tokio::time::timeout(Duration::from_secs(20 * 60), download) => {
            match completed {
                Ok(Ok(())) => (Ok(()), ExecutionOutcome::Completed),
                Ok(Err(error)) => (Err(error), ExecutionOutcome::Failed),
                Err(_) => (
                    Err("Model download exceeded the 20-minute task time budget.".into()),
                    ExecutionOutcome::TimedOut,
                ),
            }
        }
    };
    drop(registration);

    match &result {
        Ok(_) => emit_task_progress(&app, &task_id, "completed", "Local model installed successfully.", 100),
        Err(error) if outcome == ExecutionOutcome::Cancelled => emit_task_progress(&app, &task_id, "cancelled", error, 0),
        Err(error) if outcome == ExecutionOutcome::TimedOut => emit_task_progress(&app, &task_id, "timed_out", error, 0),
        Err(error) => emit_task_progress(&app, &task_id, "failed", error, 0),
    }

    // Ollama performs registry traffic inside its own daemon. UJANI cannot verify the
    // downstream host, byte counts or final artifact digest, so those fields stay unknown.
    let completed_at_unix_ms = SystemTime::now().duration_since(UNIX_EPOCH)
        .unwrap_or_default().as_millis().max(started_at_unix_ms as u128)
        .min(u64::MAX as u128) as u64;
    let outcome_digest = sha256_hex(format!("UJANI-MODEL-DOWNLOAD-OUTCOME-V1:{outcome:?}").as_bytes());
    let receipt = ExecutionReceipt {
        schema_version: 3,
        task_id: task_id.clone(),
        operation_id: receipt_context.operation_id.into(),
        location: ReceiptExecutionLocation::ExternalResource,
        adapter_id: "ollama.model-pull".into(),
        adapter_version: env!("CARGO_PKG_VERSION").into(),
        model_id: Some(receipt_context.model_id.clone()),
        model_version: Some("unknown".into()),
        input_sha256: receipt_context.finalized_input_sha256(),
        output_sha256: outcome_digest,
        started_at_unix_ms,
        completed_at_unix_ms,
        user_approval_id: Some(approval_id),
        network_activity: NetworkActivity::unknown(),
        outcome: Some(outcome),
    };
    if let Some(warning) = persist_receipt_or_warn("Model download", receipt_slot, receipt) {
        emit_task_progress(&app, &task_id, "receipt_warning", &warning, 100);
    }
    result
}

/// Read-only model and device discovery. All runtime requests are fixed to loopback Ollama.
#[tauri::command]
async fn get_ollama_status() -> Result<OllamaStatus, String> {
    // Conservative lower bound for all subsequent loopback/runtime observations.
    let runtime_observed_at_unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|duration| u64::try_from(duration.as_millis()).ok())
        .filter(|value| *value > 0);
    let available = ollama::is_available().await;
    let models = if available { ollama::list_models().await? } else { Vec::new() };
    let metadata = if available {
        ollama::inspect_models(&models).await
    } else {
        HashMap::new()
    };
    let (runtime_version, accelerator) = if available {
        let (version, observation) = tokio::join!(
            ollama::runtime_version(),
            ollama::accelerator_observation()
        );
        (version.ok(), observation.ok())
    } else {
        (None, None)
    };

    // Keep synchronous host inventory calls off the async command executor.
    let (cpu_logical_cores, total_memory_bytes, available_memory_bytes, os_name, os_version) =
        tauri::async_runtime::spawn_blocking(|| {
            // Memory remains unknown if sysinfo cannot initialise; do not invent a
            // zero-sized or default hardware reading. std can still report CPU count.
            let mut system = System::new().ok();
            if let Some(system) = system.as_mut() {
                system.refresh_cpu_list(sysinfo::CpuRefreshKind::nothing());
                system.refresh_memory();
            }
            let cpu_logical_cores = std::thread::available_parallelism()
                .ok()
                .map(|count| count.get().min(65_535) as u32)
                .or_else(|| {
                    system.as_ref().and_then(|system| {
                        let count = system.cpus().len();
                        (count > 0).then_some(count.min(65_535) as u32)
                    })
                });
            let (total_memory_bytes, available_memory_bytes) = system
                .map(|system| (system.total_memory(), system.available_memory()))
                .unwrap_or((0, 0));
            (
                cpu_logical_cores,
                total_memory_bytes,
                available_memory_bytes,
                System::name().ok(),
                System::os_version().ok(),
            )
        })
        .await
        .map_err(|error| format!("Ollama status host probe failed: {error}"))?;
    let memory_total_mb = (total_memory_bytes > 0).then_some(total_memory_bytes / (1024 * 1024));
    let memory_available_mb = memory_total_mb.map(|_| available_memory_bytes / (1024 * 1024));
    let os_name = os_name.unwrap_or_else(|| std::env::consts::OS.to_string());
    let architecture = std::env::consts::ARCH.to_string();
    // Capture OS evidence after the OS/hardware observations have been collected.
    let os_observed_at_unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|duration| u64::try_from(duration.as_millis()).ok())
        .filter(|value| *value > 0);

    Ok(build_ollama_status(OllamaStatusInput {
        available,
        models,
        metadata,
        runtime_version,
        accelerator,
        os_name,
        os_version,
        architecture,
        cpu_logical_cores,
        memory_total_mb,
        memory_available_mb,
        runtime_observed_at_unix_ms,
        os_observed_at_unix_ms,
    }))
}


#[derive(Default)]
struct TaskControlState {
    active: Mutex<HashMap<String, CancellationToken>>,
    /// Bounded, short-lived cancellation requests that arrive before PDF task registration.
    pending_cancellations: Mutex<HashMap<String, Instant>>,
    /// Recently completed PDF IDs reject late cancellation during receipt/history persistence.
    finished_pdf_tasks: Mutex<HashMap<String, Instant>>,
}

/// Removes a task registration even if its command future is cancelled or unwinds.
/// Without this guard, an aborted Tauri command could leave a stale task ID in the
/// process-local registry and make future cancellation/retry behavior inconsistent.
struct ActiveTaskGuard<'a> {
    control: &'a TaskControlState,
    task_id: String,
}

impl Drop for ActiveTaskGuard<'_> {
    /// Removes active registration and remembers completion to reject late PDF cancellation.
    fn drop(&mut self) {
        // Keep the active lock until the finished marker is committed. Otherwise a
        // concurrent cancel/re-register can observe a gap after active removal and
        // before completion is recorded, leaving a stale pending cancellation.
        if let Ok(mut active) = self.control.active.lock() {
            active.remove(&self.task_id);
            if self.task_id.starts_with("pdf-") {
                if let Ok(mut finished) = self.control.finished_pdf_tasks.lock() {
                    let now = Instant::now();
                    finished.retain(|_, completed_at| now.duration_since(*completed_at) <= FINISHED_PDF_TASK_TTL);
                    if !finished.contains_key(&self.task_id) && finished.len() >= MAX_FINISHED_PDF_TASKS {
                        if let Some(oldest) = finished.iter().min_by_key(|(_, at)| **at).map(|(id, _)| id.clone()) {
                            finished.remove(&oldest);
                        }
                    }
                    finished.insert(self.task_id.clone(), now);
                }
            }
        }
    }
}

const MAX_PENDING_CANCELLATIONS: usize = 64;
const PENDING_CANCELLATION_TTL: Duration = Duration::from_secs(30);
const MAX_FINISHED_PDF_TASKS: usize = 256;
const FINISHED_PDF_TASK_TTL: Duration = Duration::from_secs(5 * 60);

/// A task registration that can be created before bounded upload preparation.
struct ActiveTaskRegistration<'a> { task_id: String, token: CancellationToken, _guard: ActiveTaskGuard<'a> }

/// Rejects a task cancelled before an expensive preparation step starts.
fn ensure_task_not_cancelled(token: &CancellationToken) -> Result<(), String> {
    if token.is_cancelled() { Err("Task cancelled by user.".into()) } else { Ok(()) }
}

/// Registers a task, consumes a pending cancellation, and rejects reused completed PDF IDs.
fn register_active_task<'a>(control: &'a TaskControlState, task_id: &str) -> Result<ActiveTaskRegistration<'a>, String> {
    if !valid_command_identifier(task_id, 96) { return Err("Invalid task identifier.".into()); }
    // Preserve the stricter identifier contract required by the resource reservation queue.
    resource_runtime::validate_task_id(task_id)?;
    let token = CancellationToken::new();
    // Keep active -> pending lock order consistent with request_task_cancellation.
    let mut active = control.active.lock().map_err(|_| "Task registry unavailable.".to_string())?;
    if active.contains_key(task_id) { return Err("Task identifier is already active.".into()); }
    let now = Instant::now();
    let mut finished = control.finished_pdf_tasks.lock().map_err(|_| "Finished PDF registry unavailable.".to_string())?;
    finished.retain(|_, completed_at| now.duration_since(*completed_at) <= FINISHED_PDF_TASK_TTL);
    if finished.contains_key(task_id) {
        return Err("PDF task identifier was already completed; use a fresh identifier.".into());
    }
    drop(finished);
    let mut pending = control.pending_cancellations.lock().map_err(|_| "Pending cancellation registry unavailable.".to_string())?;
    pending.retain(|_, requested_at| now.duration_since(*requested_at) <= PENDING_CANCELLATION_TTL);
    let was_cancelled = pending.remove(task_id).is_some();
    active.insert(task_id.to_string(), token.clone());
    drop(pending); drop(active);
    if was_cancelled { token.cancel(); }
    Ok(ActiveTaskRegistration { task_id: task_id.to_string(), token, _guard: ActiveTaskGuard { control, task_id: task_id.to_string() } })
}

#[derive(Clone, Serialize)]
struct TaskProgressEvent {
    task_id: String,
    stage: String,
    message: String,
    progress_percent: u8,
}

#[derive(Clone, Serialize)]
struct ChatDeltaEvent {
    task_id: String,
    delta: String,
}

fn emit_chat_delta(app: &AppHandle, task_id: &str, delta: &str) {
    let _ = app.emit("ujani-chat-delta", ChatDeltaEvent {
        task_id: task_id.to_string(),
        delta: delta.to_string(),
    });
}

fn emit_task_progress(app: &AppHandle, task_id: &str, stage: &str, message: &str, progress_percent: u8) {
    let _ = app.emit("ujani-task-progress", TaskProgressEvent {
        task_id: task_id.to_string(),
        stage: stage.to_string(),
        message: message.to_string(),
        progress_percent,
    });
}

/// A pending receipt retains its original durable capacity reservation so retries
/// do not fail by trying to insert the same task slot again.
struct PendingReceipt {
    receipt: ExecutionReceipt,
    slot: security_store::ReceiptSlotReservation,
    attempts: u8,
}

/// Tracks queued and currently retrying provenance receipts for bounded capacity accounting.
struct PendingReceiptState {
    queued: Vec<PendingReceipt>,
    in_flight: usize,
    flush_in_progress: bool,
}

static PENDING_RECEIPTS: OnceLock<Mutex<PendingReceiptState>> = OnceLock::new();
const MAX_PENDING_RECEIPTS: usize = 100;
const RECEIPT_RETRY_BUDGET: Duration = Duration::from_secs(3);
const MAX_RECEIPT_RETRY_ATTEMPTS: u8 = 5;
static PENDING_RECEIPTS_CHANGED: OnceLock<Condvar> = OnceLock::new();

fn pending_receipts_changed() -> &'static Condvar {
    PENDING_RECEIPTS_CHANGED.get_or_init(Condvar::new)
}

fn next_receipt_retry_attempt(attempts: u8) -> Option<u8> {
    let next = attempts.saturating_add(1);
    (next < MAX_RECEIPT_RETRY_ATTEMPTS).then_some(next)
}

/// Returns the process-local bounded queue and its in-flight capacity accounting.
fn pending_receipts() -> &'static Mutex<PendingReceiptState> {
    PENDING_RECEIPTS.get_or_init(|| Mutex::new(PendingReceiptState { queued: Vec::new(), in_flight: 0, flush_in_progress: false }))
}

/// Adds a failed receipt and its still-live reservation without exceeding the
/// combined queued and in-flight bound.
fn enqueue_pending_receipt(receipt: ExecutionReceipt, slot: security_store::ReceiptSlotReservation) -> bool {
    let mut state = pending_receipts().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if state.queued.len().saturating_add(state.in_flight) >= MAX_PENDING_RECEIPTS { return false; }
    // The first persistence attempt already failed before the item entered this queue.
    state.queued.push(PendingReceipt { receipt, slot, attempts: 1 });
    true
}

/// Retries receipts on a blocking thread with bounded capacity and a bounded per-entry retry count.
/// Transient failures requeue the batch; a poison receipt is discarded after five attempts.
fn flush_pending_receipts_blocking(app: &AppHandle, budget: Duration, max_receipts: usize) {
    let batch = {
        let mut state = pending_receipts().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        // Only one worker may own the retry batch. Shutdown observes this flag
        // instead of mistaking an temporarily empty queue for completed work.
        if state.flush_in_progress {
            return;
        }
        let batch = std::mem::take(&mut state.queued);
        if batch.is_empty() {
            return;
        }
        state.flush_in_progress = true;
        state.in_flight = state.in_flight.saturating_add(batch.len());
        batch
    };
    let started = Instant::now();
    let mut iter = batch.into_iter();
    let mut processed = 0usize;
    while let Some(pending) = iter.next() {
        if processed >= max_receipts || started.elapsed() >= budget {
            let remaining = std::iter::once(pending).chain(iter).collect::<Vec<_>>();
            let mut state = pending_receipts().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            state.in_flight = state.in_flight.saturating_sub(remaining.len());
            state.queued.extend(remaining);
            break;
        }
        processed += 1;
        match pending.slot.persist_recoverable(pending.receipt.clone()) {
            Ok(_) => {
                let task_id = pending.receipt.task_id.clone();
                let mut state = pending_receipts().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                state.in_flight = state.in_flight.saturating_sub(1);
                drop(state);
                emit_task_progress(
                    app,
                    &task_id,
                    "receipt_recovered",
                    "The previously pending provenance receipt has now been stored.",
                    100,
                );
            }
            Err(error) => {
                let (slot, message) = *error;
                if let Some(attempts) = next_receipt_retry_attempt(pending.attempts) {
                    let failed = PendingReceipt { receipt: pending.receipt, slot, attempts };
                    let remaining = std::iter::once(failed).chain(iter).collect::<Vec<_>>();
                    let mut state = pending_receipts().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    state.in_flight = state.in_flight.saturating_sub(remaining.len());
                    state.queued.extend(remaining);
                    break;
                }

                // A poison receipt must not permanently block unrelated receipts.
                // Dropping the reservation releases its durable slot; the final warning
                // makes the provenance gap visible instead of retrying forever.
                let task_id = pending.receipt.task_id.clone();
                drop(slot);
                let mut state = pending_receipts().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                state.in_flight = state.in_flight.saturating_sub(1);
                drop(state);
                emit_task_progress(
                    app,
                    &task_id,
                    "receipt_warning",
                    &format!("The provenance receipt could not be stored after {MAX_RECEIPT_RETRY_ATTEMPTS} attempts and was discarded: {message}"),
                    100,
                );
            }
        }
    }
    let mut state = pending_receipts().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    state.flush_in_progress = false;
    drop(state);
    pending_receipts_changed().notify_all();
}

/// Wait for an active retry batch, then make one final bounded flush during shutdown.
fn flush_pending_receipts_on_exit(app: &AppHandle) {
    let deadline = Instant::now() + RECEIPT_RETRY_BUDGET;
    {
        let mut state = pending_receipts().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        while state.flush_in_progress {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return;
            }
            let (next, timeout) = pending_receipts_changed()
                .wait_timeout(state, remaining)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            state = next;
            if timeout.timed_out() && state.flush_in_progress {
                return;
            }
        }
    }
    let remaining = deadline.saturating_duration_since(Instant::now());
    if !remaining.is_zero() {
        flush_pending_receipts_blocking(app, remaining, MAX_PENDING_RECEIPTS);
    }
}

/// Retries pending receipts off the async runtime with a short, bounded time budget.
async fn flush_pending_receipts(app: &AppHandle) {
    let app = app.clone();
    let _ = tokio::task::spawn_blocking(move || flush_pending_receipts_blocking(&app, RECEIPT_RETRY_BUDGET, MAX_PENDING_RECEIPTS)).await;
}

/// Persists a receipt or returns a warning while preserving the completed task result.
fn execution_outcome<T>(result: &Result<T, String>, timeout_marker: &str) -> ExecutionOutcome {
    match result {
        Ok(_) => ExecutionOutcome::Completed,
        Err(error)
            if error.to_ascii_lowercase().contains("cancelled")
                || error.to_ascii_lowercase().contains("canceled") =>
        {
            ExecutionOutcome::Cancelled
        }
        Err(error)
            if error
                .to_ascii_lowercase()
                .contains(&timeout_marker.to_ascii_lowercase())
                || error.to_ascii_lowercase().contains("stalled for") =>
        {
            ExecutionOutcome::TimedOut
        }
        Err(_) => ExecutionOutcome::Failed,
    }
}

/// Failure receipts hash a stable outcome label, never the error text or task content.
fn outcome_receipt_digest(domain: &str, outcome: ExecutionOutcome) -> String {
    sha256_hex(format!("{domain}:{outcome:?}").as_bytes())
}

/// A pre-dispatch receipt records only that a cloud-transfer attempt did not
/// reach the provider request boundary. Its input digest is SHA-256(empty),
/// and network activity stays Unknown; no prompt, key, model or endpoint is stored.
fn cloud_preflight_receipt(
    task_id: &str,
    started_at_unix_ms: u64,
    completed_at_unix_ms: u64,
    outcome: ExecutionOutcome,
) -> ExecutionReceipt {
    ExecutionReceipt {
        schema_version: 3,
        task_id: task_id.to_string(),
        operation_id: "cloud.ai.generate".into(),
        location: ReceiptExecutionLocation::DeterministicTool,
        adapter_id: "ujani.cloud-transfer-preflight".into(),
        adapter_version: env!("CARGO_PKG_VERSION").into(),
        model_id: None,
        model_version: None,
        input_sha256: sha256_hex(b""),
        output_sha256: outcome_receipt_digest("UJANI-CLOUD-TRANSFER-PREFLIGHT-V1", outcome),
        started_at_unix_ms,
        completed_at_unix_ms: completed_at_unix_ms.max(started_at_unix_ms),
        user_approval_id: None,
        network_activity: NetworkActivity::unknown(),
        outcome: Some(outcome),
    }
}

fn combine_receipt_warnings(
    first: Option<String>,
    second: Option<String>,
) -> Option<String> {
    match (first, second) {
        (Some(first), Some(second)) => Some(format!("{first} {second}")),
        (Some(warning), None) | (None, Some(warning)) => Some(warning),
        (None, None) => None,
    }
}

/// Minimal metadata-only receipt for a local inference attempt rejected before Ollama chat dispatch.
/// It deliberately excludes prompt and model identifiers and makes no network claim.
fn local_preflight_receipt(
    task_id: &str,
    started_at_unix_ms: u64,
    completed_at_unix_ms: u64,
    outcome: ExecutionOutcome,
) -> ExecutionReceipt {
    ExecutionReceipt {
        schema_version: 3,
        task_id: task_id.to_string(),
        operation_id: "local.ai.generate".into(),
        location: ReceiptExecutionLocation::LocalUnverified,
        adapter_id: "ujani.local-ai-preflight".into(),
        adapter_version: env!("CARGO_PKG_VERSION").into(),
        model_id: None,
        model_version: None,
        input_sha256: sha256_hex(b""),
        output_sha256: outcome_receipt_digest("UJANI-LOCAL-AI-PREFLIGHT-V1", outcome),
        started_at_unix_ms,
        completed_at_unix_ms: completed_at_unix_ms.max(started_at_unix_ms),
        user_approval_id: None,
        network_activity: NetworkActivity::unknown(),
        outcome: Some(outcome),
    }
}

/// Persist the outcome of a local task rejected before inference dispatch.
fn record_local_preflight_outcome(
    slot: security_store::ReceiptSlotReservation,
    task_id: &str,
    started_at_unix_ms: u64,
    outcome: ExecutionOutcome,
    error: String,
) -> String {
    let archive_warning = slot.archive_warning().map(str::to_owned);
    let completed_at_unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .max(started_at_unix_ms as u128)
        .min(u64::MAX as u128) as u64;
    let receipt = local_preflight_receipt(
        task_id,
        started_at_unix_ms,
        completed_at_unix_ms,
        outcome,
    );
    let persistence_warning = persist_receipt_or_warn("Local inference preflight", slot, receipt);
    match combine_receipt_warnings(archive_warning, persistence_warning) {
        Some(warning) => format!("{error} Privacy receipt warning: {warning}"),
        None => format!("{error} A minimal local preflight outcome receipt was recorded."),
    }
}

/// Persist a bounded local receipt for a cloud attempt that never reached provider dispatch.
/// The schema has no separate Denied outcome, so explicit user non-approval is recorded as Cancelled.
fn record_cloud_preflight_outcome(
    slot: security_store::ReceiptSlotReservation,
    task_id: &str,
    started_at_unix_ms: u64,
    outcome: ExecutionOutcome,
    error: String,
) -> String {
    let archive_warning = slot.archive_warning().map(str::to_owned);
    let completed_at_unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .max(started_at_unix_ms as u128)
        .min(u64::MAX as u128) as u64;
    let receipt = cloud_preflight_receipt(
        task_id,
        started_at_unix_ms,
        completed_at_unix_ms,
        outcome,
    );
    let persistence_warning = persist_receipt_or_warn("Cloud transfer preflight", slot, receipt);
    match combine_receipt_warnings(archive_warning, persistence_warning) {
        Some(warning) => format!("{error} {warning}"),
        None => format!("{error} A minimal local outcome receipt was recorded locally."),
    }
}


/// Hash successful local output bytes or a stable outcome label for failures.
/// Error text is deliberately excluded because it may contain paths or provider details.
fn local_ai_output_digest(output: Option<&str>, outcome: ExecutionOutcome) -> String {
    match output {
        Some(output) => sha256_hex(output.as_bytes()),
        None => outcome_receipt_digest("UJANI-LOCAL-TASK-OUTCOME-V1", outcome),
    }
}

#[cfg(test)]
mod local_preflight_receipt_tests {
    use super::{execution_outcome, local_preflight_receipt, sha256_hex};
    use ujani_core::{ExecutionOutcome, NetworkActivity, ReceiptExecutionLocation};

    #[test]
    fn local_preflight_receipt_excludes_prompt_and_model_and_marks_network_unknown() {
        let receipt = local_preflight_receipt(
            "local-preflight-test",
            100,
            90,
            ExecutionOutcome::Failed,
        );
        assert_eq!(receipt.operation_id, "local.ai.generate");
        assert_eq!(receipt.location, ReceiptExecutionLocation::LocalUnverified);
        assert_eq!(receipt.adapter_id, "ujani.local-ai-preflight");
        assert_eq!(receipt.model_id, None);
        assert_eq!(receipt.model_version, None);
        assert_eq!(receipt.input_sha256, sha256_hex(b""));
        assert_eq!(receipt.network_activity, NetworkActivity::unknown());
        assert_eq!(receipt.outcome, Some(ExecutionOutcome::Failed));
        assert_eq!(receipt.completed_at_unix_ms, 100);
        ujani_core::validate_receipt(&receipt).unwrap();
        let serialized = serde_json::to_string(&receipt).unwrap();
        assert!(!serialized.contains("private prompt"));
        assert!(!serialized.contains("private-model"));
    }

    #[test]
    fn local_preflight_timeout_classifies_both_capability_and_model_inventory_budgets() {
        let capability_timeout = Err::<(), _>(
            "Local Ollama availability check exceeded its 4-second time budget.".to_string(),
        );
        let inventory_timeout = Err::<(), _>(
            "Local Ollama model inventory exceeded its 7-second time budget.".to_string(),
        );
        assert_eq!(
            execution_outcome(&capability_timeout, "time budget"),
            ujani_core::ExecutionOutcome::TimedOut,
        );
        assert_eq!(
            execution_outcome(&inventory_timeout, "time budget"),
            ujani_core::ExecutionOutcome::TimedOut,
        );
    }

    #[test]
    fn local_preflight_receipt_digest_is_stable_and_outcome_bound() {
        let failed = local_preflight_receipt(
            "local-preflight-test",
            100,
            101,
            ExecutionOutcome::Failed,
        );
        let cancelled = local_preflight_receipt(
            "local-preflight-test",
            100,
            101,
            ExecutionOutcome::Cancelled,
        );
        assert_eq!(failed.output_sha256.len(), 64);
        assert_ne!(failed.output_sha256, cancelled.output_sha256);
    }
}

#[cfg(test)]
mod receipt_outcome_tests {
    use super::{execution_outcome, local_ai_output_digest, outcome_receipt_digest};
    use ujani_core::{ExecutionOutcome, ExecutionReceipt, NetworkActivity, ReceiptExecutionLocation};

    #[test]
    fn managed_task_outcomes_are_classified_for_receipts() {
        assert_eq!(
            execution_outcome::<()>(&Ok(()), "budget"),
            ExecutionOutcome::Completed
        );
        assert_eq!(
            execution_outcome::<()>(&Err("Task cancelled by user.".into()), "budget"),
            ExecutionOutcome::Cancelled
        );
        assert_eq!(
            execution_outcome::<()>(&Err("Task canceled by user.".into()), "budget"),
            ExecutionOutcome::Cancelled
        );
        assert_eq!(
            execution_outcome::<()>(&Err("operation exceeded 95-second budget".into()), "95-second"),
            ExecutionOutcome::TimedOut
        );
        assert_eq!(
            execution_outcome::<()>(&Err("Local Ollama chat stream stalled for 35 seconds.".into()), "140-second"),
            ExecutionOutcome::TimedOut
        );
        assert_eq!(
            execution_outcome::<()>(&Err("provider unavailable".into()), "95-second"),
            ExecutionOutcome::Failed
        );
    }

    #[test]
    fn failed_receipt_digest_does_not_include_error_text() {
        let first = outcome_receipt_digest("UJANI-CLOUD-TASK-OUTCOME-V1", ExecutionOutcome::Failed);
        let second = outcome_receipt_digest("UJANI-CLOUD-TASK-OUTCOME-V1", ExecutionOutcome::Failed);
        let cancelled = outcome_receipt_digest("UJANI-CLOUD-TASK-OUTCOME-V1", ExecutionOutcome::Cancelled);
        assert_eq!(first, second);
        assert_ne!(first, cancelled);
        assert_eq!(first.len(), 64);
    }

    #[test]
    fn local_ai_failure_receipt_digest_does_not_include_error_text() {
        let first = local_ai_output_digest(None, ExecutionOutcome::Failed);
        let second = local_ai_output_digest(None, ExecutionOutcome::Failed);
        let cancelled = local_ai_output_digest(None, ExecutionOutcome::Cancelled);
        let successful = local_ai_output_digest(Some("local output"), ExecutionOutcome::Completed);
        assert_eq!(first, second);
        assert_ne!(first, cancelled);
        assert_ne!(first, successful);
    }

    #[test]
    fn schema_three_failure_and_cancellation_receipts_validate() {
        for outcome in [
            ExecutionOutcome::Failed,
            ExecutionOutcome::Cancelled,
            ExecutionOutcome::TimedOut,
        ] {
            let receipt = ExecutionReceipt {
                schema_version: 3,
                task_id: "receipt-outcome-test".into(),
                operation_id: "document.summarize".into(),
                location: ReceiptExecutionLocation::LocalUnverified,
                adapter_id: "ollama.local".into(),
                adapter_version: env!("CARGO_PKG_VERSION").into(),
                model_id: Some("test-model".into()),
                model_version: Some("unknown".into()),
                input_sha256: "a".repeat(64),
                output_sha256: outcome_receipt_digest("UJANI-LOCAL-TASK-OUTCOME-V1", outcome),
                started_at_unix_ms: 100,
                completed_at_unix_ms: 101,
                user_approval_id: None,
                network_activity: NetworkActivity::unknown(),
                outcome: Some(outcome),
            };
            ujani_core::validate_receipt(&receipt).unwrap();
        }
    }
}

#[cfg(test)]
mod cloud_preflight_receipt_tests {
    use super::cloud_preflight_receipt;
    use ujani_core::{
        sha256_hex, validate_receipt, ExecutionOutcome, NetworkActivity,
        ReceiptExecutionLocation,
    };

    #[test]
    fn cloud_preflight_receipt_omits_payload_and_provider_details() {
        let receipt = cloud_preflight_receipt(
            "cloud-preflight-test",
            100,
            101,
            ExecutionOutcome::Cancelled,
        );
        validate_receipt(&receipt).unwrap();
        assert_eq!(receipt.location, ReceiptExecutionLocation::DeterministicTool);
        assert_eq!(receipt.input_sha256, sha256_hex(b""));
        assert_eq!(receipt.network_activity, NetworkActivity::unknown());
        assert_eq!(receipt.model_id, None);
        assert_eq!(receipt.model_version, None);
        assert_eq!(receipt.user_approval_id, None);

        let encoded = serde_json::to_string(&receipt).unwrap();
        for sensitive in [
            "private prompt text",
            "sk-test-secret",
            "api.example.com",
            "/v1/chat/completions",
        ] {
            assert!(!encoded.contains(sensitive));
        }
    }

    #[test]
    fn cloud_preflight_receipts_validate_denied_cancelled_and_timed_out_attempts() {
        for outcome in [
            ExecutionOutcome::Failed,
            ExecutionOutcome::Cancelled,
            ExecutionOutcome::TimedOut,
        ] {
            let receipt = cloud_preflight_receipt(
                "cloud-preflight-outcome",
                200,
                201,
                outcome,
            );
            validate_receipt(&receipt).unwrap();
            assert_eq!(receipt.outcome, Some(outcome));
        }
    }
}

/// Reserve durable receipt capacity before allowing a local persistent-state mutation.
/// The operation closure is never invoked if reservation fails; its result is retained
/// so callers can persist a completed or failed outcome against the reservation.
type ReceiptExecutionOutcome<T> = Result<(T, Vec<u8>), String>;
type ReceiptReservationResult<R, T> = Result<(R, ReceiptExecutionOutcome<T>), String>;

fn run_after_receipt_reservation<R, T, Reserve, Execute>(
    reserve: Reserve,
    execute: Execute,
) -> ReceiptReservationResult<R, T>
where
    Reserve: FnOnce() -> Result<R, String>,
    Execute: FnOnce() -> Result<(T, Vec<u8>), String>,
{
    let reservation = reserve()?;
    let outcome = execute();
    Ok((reservation, outcome))
}

fn with_local_state_receipt<T, F>(
    app: &AppHandle,
    operation_id: &'static str,
    input_metadata: &[u8],
    execute: F,
) -> Result<T, String>
where
    F: FnOnce() -> Result<(T, Vec<u8>), String>,
{
    if input_metadata.len() > 16 * 1024 {
        return Err("Local state audit metadata exceeds its size limit.".into());
    }
    let started_at_unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("System clock is before Unix epoch: {error}"))?
        .as_millis()
        .min(u64::MAX as u128) as u64;
    let operation_nonce = os_random_bytes::<16>()
        .map_err(|_| "The OS random source is unavailable; no state change was started.".to_string())?;
    let task_id = format!(
        "state-{}",
        operation_nonce
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    );
    let (receipt_slot, execution) = run_after_receipt_reservation(
        || security_store::reserve_execution_receipt_slot(app, &task_id),
        execute,
    )?;
    if let Some(warning) = receipt_slot.archive_warning() {
        emit_task_progress(app, &task_id, "receipt_archive_warning", warning, 3);
    }
    let completed_at_unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .max(started_at_unix_ms as u128)
        .min(u64::MAX as u128) as u64;
    let (outcome, output_sha256) = match &execution {
        Ok((_, output_metadata)) => (
            ExecutionOutcome::Completed,
            sha256_hex(output_metadata),
        ),
        // Never persist error text: it may contain paths, provider details or other
        // sensitive diagnostics. The stable outcome digest records only failure state.
        Err(_) => (
            ExecutionOutcome::Failed,
            outcome_receipt_digest("UJANI-LOCAL-STATE-OUTCOME-V1", ExecutionOutcome::Failed),
        ),
    };
    let receipt = ExecutionReceipt {
        schema_version: 3,
        task_id,
        operation_id: operation_id.into(),
        location: ReceiptExecutionLocation::DeterministicTool,
        adapter_id: "ujani.local-state".into(),
        adapter_version: env!("CARGO_PKG_VERSION").into(),
        model_id: None,
        model_version: None,
        input_sha256: sha256_hex(input_metadata),
        output_sha256,
        started_at_unix_ms,
        completed_at_unix_ms,
        user_approval_id: None,
        network_activity: NetworkActivity::unknown(),
        outcome: Some(outcome),
    };
    let receipt_warning = persist_receipt_or_warn(operation_id, receipt_slot, receipt);
    match execution {
        Ok((value, _)) => {
            if let Some(warning) = receipt_warning {
                return Err(format!("The local state change was committed, but its execution receipt needs attention: {warning}"));
            }
            Ok(value)
        }
        Err(error) => {
            if let Some(warning) = receipt_warning {
                Err(format!("{error}; failure receipt also needs attention: {warning}"))
            } else {
                Err(error)
            }
        }
    }
}

fn persist_receipt_or_warn(
    label: &str,
    slot: security_store::ReceiptSlotReservation,
    receipt: ExecutionReceipt,
) -> Option<String> {
    match slot.persist_recoverable(receipt.clone()) {
        Ok(_) => None,
        Err(recovery) => {
            let (slot, error) = *recovery;
            Some(if enqueue_pending_receipt(receipt, slot) {
                format!("{label} operation ended; its provenance receipt could not be stored yet and has been queued for retry: {error}")
            } else {
                format!("{label} operation ended, but receipt storage and the bounded retry queue are unavailable. Preserve the operation result before closing UJANI: {error}")
            })
        },
    }
}

#[derive(Debug, Clone)]
struct LocalReceiptContext {
    operation_id: &'static str,
    model_id: String,
    input_sha256: String,
    additional_input_fields: Arc<Mutex<Vec<Vec<u8>>>>,
}

impl LocalReceiptContext {
    /// Append privacy-minimised metadata discovered after receipt capacity is
    /// reserved but before the managed operation completes.
    fn append_input_fields(&self, fields: &[Vec<u8>]) {
        let mut additional = self
            .additional_input_fields
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        additional.extend(fields.iter().cloned());
    }

    /// Preserve the original digest when no late-bound metadata was added.
    fn finalized_input_sha256(&self) -> String {
        let additional = self
            .additional_input_fields
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if additional.is_empty() {
            return self.input_sha256.clone();
        }

        let mut material = b"UJANI-LOCAL-TASK-INPUT-AUGMENT-V1".to_vec();
        material.extend_from_slice(&(self.input_sha256.len() as u64).to_be_bytes());
        material.extend_from_slice(self.input_sha256.as_bytes());
        for field in additional.iter() {
            material.extend_from_slice(&(field.len() as u64).to_be_bytes());
            material.extend_from_slice(field);
        }
        sha256_hex(&material)
    }
}

/// Hash a domain-separated, length-prefixed description of the exact user task
/// inputs. Source bytes are never copied into the receipt ledger.
fn local_receipt_context(
    operation_id: &'static str,
    model_id: &str,
    fields: &[&[u8]],
) -> Result<LocalReceiptContext, String> {
    if !validate_model_identifier(model_id) {
        return Err("Model identifier cannot be recorded safely in execution provenance.".into());
    }
    let mut material = b"UJANI-LOCAL-TASK-INPUT-V1".to_vec();
    for field in [operation_id.as_bytes(), model_id.as_bytes()]
        .into_iter()
        .chain(fields.iter().copied())
    {
        material.extend_from_slice(&(field.len() as u64).to_be_bytes());
        material.extend_from_slice(field);
    }
    Ok(LocalReceiptContext {
        operation_id,
        model_id: model_id.to_string(),
        input_sha256: sha256_hex(&material),
        additional_input_fields: Arc::new(Mutex::new(Vec::new())),
    })
}

/// Build a document-operation receipt from non-content metadata only.
/// Content bytes and filenames are intentionally excluded: hashing private or
/// low-entropy documents can reveal equality/linkability even when bytes are not stored.
fn local_document_receipt_context(
    operation_id: &'static str,
    model_id: &str,
    mode: &str,
    content_bytes: usize,
    language: &str,
) -> Result<LocalReceiptContext, String> {
    let content_length = (content_bytes as u64).to_be_bytes();
    local_receipt_context(
        operation_id,
        model_id,
        &[mode.as_bytes(), &content_length, language.as_bytes()],
    )
}

/// Runs a native task with cancellation, a hard wall-clock budget and a
/// reserved provenance slot. The ledger stores digests and metadata, never content.
async fn await_task_with_limits<T, F>(
    token: &CancellationToken,
    budget: std::time::Duration,
    timeout_message: &str,
    future: F,
) -> Result<T, String>
where
    F: std::future::Future<Output = Result<T, String>>,
{
    tokio::select! {
        biased;
        _ = token.cancelled() => Err("Task cancelled by user.".to_string()),
        outcome = tokio::time::timeout(budget, future) => {
            match outcome {
                Ok(value) => value,
                Err(_) => Err(timeout_message.to_string()),
            }
        }
    }
}

/// Runs the local capability probe under the task's cancellation token and a bounded deadline.
/// Dropping this future also drops any in-flight loopback HTTP request made by the probe.
pub(crate) async fn get_capability_snapshot_for_task(
    token: &CancellationToken,
) -> Result<CapabilitySnapshot, String> {
    await_task_with_limits(
        token,
        Duration::from_secs(8),
        "Local capability discovery exceeded its 8-second time budget.",
        get_capability_snapshot(),
    ).await
}

/// Build the minimal capability view needed by OS-native selected-folder tools.
/// These operations must not depend on Ollama, GPU probes or model availability.
fn selected_folder_capability_snapshot(
    available_memory_mb: u64,
    cpu_available: bool,
    pdf_available: bool,
) -> CapabilitySnapshot {
    CapabilitySnapshot {
        capabilities: vec![
            CapabilityRecord {
                id: "cpu".into(),
                category: "compute".into(),
                state: if cpu_available { CapabilityState::Available } else { CapabilityState::Unavailable },
                source: "Rust standard library / OS".into(),
                detail: "Local filesystem work uses the device CPU; no model runtime is required.".into(),
            },
            CapabilityRecord {
                id: "pdf.text_extraction".into(),
                category: "document".into(),
                state: if pdf_available { CapabilityState::Available } else { CapabilityState::Unavailable },
                source: if pdf_available { "Bundled PDF text parser".into() } else { "Platform capability gate".into() },
                detail: if pdf_available {
                    "Bundled parser is present for text-based PDFs, but PDF operations also require verified worker resource, filesystem and network isolation.".into()
                } else {
                    "PDF text extraction is unavailable on this platform build.".into()
                },
            },
            CapabilityRecord { id: "pdf.worker.resource_limits".into(), category: "security".into(), state: pdf_worker_resource_limits_state(), source: "OS-specific PDF worker launcher".into(), detail: "Worker resource-limit enforcement remains Unknown until supported-platform smoke tests pass.".into() },
            CapabilityRecord { id: "pdf.worker.filesystem_isolation".into(), category: "security".into(), state: pdf_worker_filesystem_isolation_state(), source: "OS-specific PDF worker filesystem policy".into(), detail: "PDF operations require a verified deny-by-default filesystem-read boundary.".into() },
            CapabilityRecord { id: "pdf.worker.network_isolation".into(), category: "security".into(), state: pdf_worker_network_isolation_state(), source: "OS-specific PDF worker network policy".into(), detail: "PDF operations require verified worker network denial.".into() },
        ],
        operations: registered_operations(),
        available_memory_mb,
    }
}

/// Bounded capability discovery for local file operations without probing Ollama.
pub(crate) async fn get_selected_folder_capability_snapshot_for_task(
    token: &CancellationToken,
) -> Result<CapabilitySnapshot, String> {
    ensure_task_not_cancelled(token)?;
    let probe = tauri::async_runtime::spawn_blocking(|| {
        let mut system = System::new()
            .map_err(|error| format!("Local file capability memory probe unavailable: {error}"))?;
        system.refresh_memory();
        Ok::<_, String>(selected_folder_capability_snapshot(
            system.available_memory() / (1024 * 1024),
            std::thread::available_parallelism().is_ok(),
            !cfg!(target_os = "android"),
        ))
    });
    await_task_with_limits(
        token,
        Duration::from_secs(2),
        "Local file capability discovery exceeded its 2-second time budget.",
        async move {
            probe.await.map_err(|error| format!("Local file capability worker failed: {error}"))?
        },
    ).await
}

/// Runs a task using an existing cancellation registration through admission, execution, and receipt handling.
async fn run_managed_task_registered<T, F>(app: AppHandle, task_id: String, label: &'static str, receipt_context: LocalReceiptContext, network_activity: NetworkActivity, future: F, registration: ActiveTaskRegistration<'_>) -> Result<T, String>
where
    T: Serialize,
    F: std::future::Future<Output = Result<T, String>>,
{
    if registration.task_id != task_id { return Err("Task registration does not match the requested task identifier.".into()); }
    ensure_task_not_cancelled(&registration.token)?;
    let token = registration.token.clone();
    emit_task_progress(&app, &task_id, "queued", &format!("{label}: waiting for local device capacity (up to four tasks may wait)."), 1);
    let _memory_reservation = resource_runtime::MemoryReservation::acquire_queued(&task_id, &token).await?;
    flush_pending_receipts(&app).await;
    let receipt_slot = security_store::reserve_execution_receipt_slot(&app, &task_id)?;
    if let Some(warning) = receipt_slot.archive_warning() {
        emit_task_progress(&app, &task_id, "receipt_archive_warning", warning, 3);
    }
    let started_at_unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_millis() as u64;
    emit_task_progress(&app, &task_id, "starting", &format!("{label}: starting locally."), 5);
    let result = await_task_with_limits(
        &token,
        std::time::Duration::from_secs(240),
        &format!("{label} exceeded the 240-second overall time budget."),
        future,
    ).await;
    drop(registration);
    let outcome = execution_outcome(&result, "240-second");
    let output_sha256 = match &result {
        Ok(value) => serde_json::to_vec(value)
            .map(|bytes| sha256_hex(&bytes))
            .unwrap_or_else(|_| outcome_receipt_digest("UJANI-LOCAL-OUTPUT-SERIALIZATION-FAILED-V1", outcome)),
        Err(_) => outcome_receipt_digest("UJANI-LOCAL-TASK-OUTCOME-V1", outcome),
    };
    let completed_at_unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .max(started_at_unix_ms as u128)
        .min(u64::MAX as u128) as u64;
    let location = if outcome == ExecutionOutcome::Completed {
        match ollama::accelerator_observation().await.ok() {
            Some(observation) if observation.gpu_vram_allocated_bytes > 0 => ReceiptExecutionLocation::LocalGpu,
            _ => ReceiptExecutionLocation::LocalUnverified,
        }
    } else {
        ReceiptExecutionLocation::LocalUnverified
    };
    let receipt = ExecutionReceipt {
        schema_version: 3,
        task_id: task_id.clone(),
        operation_id: receipt_context.operation_id.into(),
        location,
        adapter_id: "ollama.local".into(),
        adapter_version: env!("CARGO_PKG_VERSION").into(),
        model_id: Some(receipt_context.model_id.clone()),
        model_version: Some("unknown".into()),
        input_sha256: receipt_context.finalized_input_sha256(),
        output_sha256,
        started_at_unix_ms,
        completed_at_unix_ms,
        user_approval_id: None,
        network_activity,
        outcome: Some(outcome),
    };
    let receipt_warning = persist_receipt_or_warn(label, receipt_slot, receipt);
    match &result {
        Ok(_) => emit_task_progress(&app, &task_id, "completed", &format!("{label}: completed."), 100),
        Err(error) if error.contains("cancelled") => emit_task_progress(&app, &task_id, "cancelled", &format!("{label}: cancelled."), 0),
        Err(error) if error.contains("240-second") => emit_task_progress(&app, &task_id, "timed_out", error, 0),
        Err(error) => emit_task_progress(&app, &task_id, "failed", error, 0),
    }
    if let Some(message) = receipt_warning { emit_task_progress(&app, &task_id, "receipt_warning", &message, 100); }
    result
}

#[cfg(test)]
mod local_operation_policy_tests {
    use super::*;

    fn snapshot(ollama_available: bool, pdf_available: bool) -> CapabilitySnapshot {
        CapabilitySnapshot {
            capabilities: vec![
                CapabilityRecord {
                    id: "cpu".into(),
                    category: "compute".into(),
                    state: CapabilityState::Available,
                    source: "test".into(),
                    detail: "test CPU".into(),
                },
                CapabilityRecord {
                    id: "ollama.local".into(),
                    category: "model_runtime".into(),
                    state: if ollama_available {
                        CapabilityState::Available
                    } else {
                        CapabilityState::Unavailable
                    },
                    source: "test".into(),
                    detail: "test Ollama".into(),
                },
                CapabilityRecord {
                    id: "pdf.text_extraction".into(),
                    category: "document".into(),
                    state: if pdf_available { CapabilityState::Available } else { CapabilityState::Unavailable },
                    source: "test".into(), detail: "test PDF parser".into(),
                },
                CapabilityRecord { id: "pdf.worker.resource_limits".into(), category: "security".into(), state: CapabilityState::Available, source: "test".into(), detail: "verified worker limits".into() },
                CapabilityRecord { id: "pdf.worker.filesystem_isolation".into(), category: "security".into(), state: CapabilityState::Available, source: "test".into(), detail: "verified filesystem isolation".into() },
                CapabilityRecord { id: "pdf.worker.network_isolation".into(), category: "security".into(), state: CapabilityState::Available, source: "test".into(), detail: "verified network isolation".into() },
            ],
            operations: registered_operations(),
            available_memory_mb: 4096,
        }
    }

    #[test]
    fn summary_and_translation_fail_closed_without_local_ollama() {
        let unavailable = snapshot(false, true);
        assert!(require_local_operation(&unavailable, "document.summarize", "smart").is_err());
        assert!(require_local_operation(&unavailable, "translate.text", "fortress").is_err());
        assert!(require_local_operation(&unavailable, "file.analyze_text", "smart").is_ok());
    }

    #[test]
    fn pdf_pipeline_requires_parser_and_local_model_capabilities() {
        let no_parser = snapshot(true, false);
        assert!(require_local_operation(&no_parser, "pdf.extract_and_summarize", "smart").is_err());
        let no_model = snapshot(false, true);
        assert!(require_local_operation(&no_model, "pdf.extract_and_summarize", "smart").is_err());
        let ready = snapshot(true, true);
        assert!(require_local_operation(&ready, "pdf.extract_and_summarize", "smart").is_ok());
    }

    #[test]
    fn pdf_pipeline_fails_closed_when_worker_security_is_unverified() {
        for capability in ["pdf.worker.resource_limits", "pdf.worker.filesystem_isolation", "pdf.worker.network_isolation"] {
            let mut unverified = snapshot(true, true);
            unverified.capabilities.iter_mut().find(|record| record.id == capability)
                .expect("PDF worker security capability is registered").state = CapabilityState::Unknown;
            assert!(require_local_operation(&unverified, "pdf.extract_and_summarize", "smart").is_err(), "PDF summary must fail closed without {capability}");
            assert!(require_local_operation(&unverified, "file.search.pdf_text", "fortress").is_err(), "PDF folder search must fail closed without {capability}");
        }
    }

    #[test]
    fn worker_and_partner_are_not_scheduled_by_the_local_policy() {
        let ready = snapshot(true, true);
        assert!(require_local_operation(&ready, "document.summarize", "worker").is_err());
        assert!(require_local_operation(&ready, "document.summarize", "partner").is_err());
    }
}

#[cfg(test)]
mod document_workflow_policy_regressions {
    use super::{authorize_document_workflow_operations, document_workflow_task_graph};
    use std::cell::RefCell;

    #[test]
    fn workflow_authorizes_only_the_requested_stages_in_execution_order() {
        for (translation_requested, expected) in [
            (false, vec!["file.analyze_text", "document.summarize"]),
            (true, vec!["file.analyze_text", "document.summarize", "translate.text"]),
        ] {
            let observed = RefCell::new(Vec::new());
            authorize_document_workflow_operations(translation_requested, |operation| {
                observed.borrow_mut().push(operation.to_owned());
                Ok(())
            })
            .expect("all requested stages should be checked");
            assert_eq!(*observed.borrow(), expected);
        }
    }

    #[test]
    fn workflow_stops_before_dispatch_when_any_requested_stage_is_denied() {
        let stages = ["file.analyze_text", "document.summarize", "translate.text"];
        for (denied_index, denied_stage) in stages.iter().enumerate() {
            let observed = RefCell::new(Vec::new());
            let result = authorize_document_workflow_operations(true, |operation| {
                observed.borrow_mut().push(operation.to_owned());
                if operation == *denied_stage {
                    Err(format!("denied {operation}"))
                } else {
                    Ok(())
                }
            });
            assert_eq!(result, Err(format!("denied {denied_stage}")));
            assert_eq!(
                *observed.borrow(),
                stages[..=denied_index]
                    .iter()
                    .map(|stage| (*stage).to_owned())
                    .collect::<Vec<_>>(),
                "later stages must not be authorized or dispatched after a denial"
            );
        }
    }

    #[test]
    fn task_graph_contains_translation_only_when_requested() {
        let summarize_only = document_workflow_task_graph(false);
        assert_eq!(
            summarize_only.nodes.iter().map(|node| node.operation_id.as_str()).collect::<Vec<_>>(),
            vec!["file.analyze_text", "document.summarize"],
        );
        let with_translation = document_workflow_task_graph(true);
        assert_eq!(
            with_translation.nodes.iter().map(|node| node.operation_id.as_str()).collect::<Vec<_>>(),
            vec!["file.analyze_text", "document.summarize", "translate.text"],
        );
        assert_eq!(with_translation.nodes[2].depends_on, vec!["summarise"]);
    }
}

#[cfg(test)]
mod model_inventory_recommendation_tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn chat_recommendation_requires_digest_bound_metadata() {
        let model = ollama::OllamaModel {
            name: "small-chat".into(),
            size: 512 * 1024 * 1024,
            digest: Some(format!("sha256:{}", "a".repeat(64))),
            details: None,
        };
        let models = [model.clone()];
        let unbound = HashMap::from([(
            model.name.clone(),
            ollama::OllamaModelMetadata {
                model_digest: None,
                context_length_tokens: Some(4_096),
                capabilities: vec!["chat".into()],
            },
        )]);
        assert!(chat_capable_model_sizes(&models, &unbound).is_empty());

        let bound = HashMap::from([(
            model.name.clone(),
            ollama::OllamaModelMetadata {
                model_digest: model.digest.clone(),
                context_length_tokens: Some(4_096),
                capabilities: vec!["chat".into()],
            },
        )]);
        assert_eq!(chat_capable_model_sizes(&models, &bound).len(), 1);
    }

    #[test]
    fn displayed_recommendation_uses_the_same_normalized_ram_as_inventory() {
        let models = vec![ollama::OllamaModel {
            name: "small-chat".into(),
            size: 512 * 1024 * 1024,
            digest: None,
            details: None,
        }];
        let metadata = HashMap::from([(
            "small-chat".to_string(),
            ollama::OllamaModelMetadata {
                model_digest: None,
                context_length_tokens: Some(4_096),
                capabilities: vec!["chat".into()],
            },
        )]);

        let status = build_ollama_status(OllamaStatusInput {
            available: true,
            models,
            metadata,
            runtime_version: Some("test-runtime".into()),
            accelerator: None,
            os_name: "Linux".into(),
            os_version: None,
            architecture: "x86_64".into(),
            cpu_logical_cores: Some(8),
            memory_total_mb: Some(8_192),
            memory_available_mb: Some(16_384),
            runtime_observed_at_unix_ms: None,
            os_observed_at_unix_ms: None,
        });
        let inventory = serde_json::to_value(&status.inventory).expect("inventory serializes");

        assert_eq!(inventory["hardware"]["memory_total_mb"], 8_192);
        assert!(inventory["hardware"]["memory_available_mb"].is_null());
        assert_eq!(status.recommendation.available_memory_mb, 0);
        assert!(status.recommendation.recommended_model.is_none());
    }
}

#[cfg(test)]
mod managed_task_liveness_tests {
    use super::await_task_with_limits;
    use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
    use std::time::Duration;
    use tokio_util::sync::CancellationToken;

    #[test]
    fn managed_task_timeout_does_not_block_the_async_executor() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let timer_ran = Arc::new(AtomicBool::new(false));
        let observed = Arc::clone(&timer_ran);
        let result = runtime.block_on(async {
            let timer = tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(1)).await;
                observed.store(true, Ordering::SeqCst);
            });
            let result = await_task_with_limits(
                &CancellationToken::new(),
                Duration::from_millis(10),
                "test task timed out",
                std::future::pending::<Result<(), String>>(),
            ).await;
            timer.await.unwrap();
            result
        });
        assert_eq!(result, Err("test task timed out".to_string()));
        assert!(timer_ran.load(Ordering::SeqCst), "executor timer must run while task is pending");
    }

    #[test]
    fn managed_task_cancellation_interrupts_a_pending_operation() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let result = runtime.block_on(async {
            let token = CancellationToken::new();
            let cancel = token.clone();
            let cancel_task = tokio::spawn(async move {
                tokio::task::yield_now().await;
                cancel.cancel();
            });
            let result = await_task_with_limits(
                &token,
                Duration::from_secs(1),
                "test task timed out",
                std::future::pending::<Result<(), String>>(),
            ).await;
            cancel_task.await.unwrap();
            result
        });
        assert_eq!(result, Err("Task cancelled by user.".to_string()));
    }
}

#[cfg(test)]
mod local_receipt_context_tests {
    use super::{local_document_receipt_context, local_receipt_context};

    #[test]
    fn active_task_guard_cleans_registry_on_scope_exit() {
        use super::{ActiveTaskGuard, TaskControlState};
        use tokio_util::sync::CancellationToken;

        let control = TaskControlState::default();
        control.active.lock().unwrap().insert("cancel-me".into(), CancellationToken::new());
        {
            let _guard = ActiveTaskGuard { control: &control, task_id: "cancel-me".into() };
            assert!(control.active.lock().unwrap().contains_key("cancel-me"));
        }
        assert!(!control.active.lock().unwrap().contains_key("cancel-me"));
    }

    #[test]
    fn document_receipts_do_not_hash_private_content_or_filenames() {
        let first = local_document_receipt_context(
            "document.summarize", "llama3.2", "smart", 64, "",
        ).unwrap();
        let same_shape_different_content = local_document_receipt_context(
            "document.summarize", "llama3.2", "smart", 64, "",
        ).unwrap();
        let different_size = local_document_receipt_context(
            "document.summarize", "llama3.2", "smart", 65, "",
        ).unwrap();
        let different_language = local_document_receipt_context(
            "document.summarize", "llama3.2", "smart", 64, "hi",
        ).unwrap();

        assert_eq!(first.input_sha256, same_shape_different_content.input_sha256);
        assert_ne!(first.input_sha256, different_size.input_sha256);
        assert_ne!(first.input_sha256, different_language.input_sha256);
    }

    #[test]
    fn input_digest_is_deterministic_and_bound_to_operation_model_and_fields() {
        let first = local_receipt_context(
            "document.summarize",
            "llama3.2",
            &[&b"report.txt"[..], &b"private source text"[..]],
        ).unwrap();
        let same = local_receipt_context(
            "document.summarize",
            "llama3.2",
            &[&b"report.txt"[..], &b"private source text"[..]],
        ).unwrap();
        let different_operation = local_receipt_context(
            "translate.text",
            "llama3.2",
            &[&b"report.txt"[..], &b"private source text"[..]],
        ).unwrap();
        let different_model = local_receipt_context(
            "document.summarize",
            "qwen2.5",
            &[&b"report.txt"[..], &b"private source text"[..]],
        ).unwrap();

        assert_eq!(first.input_sha256, same.input_sha256);
        assert_ne!(first.input_sha256, different_operation.input_sha256);
        assert_ne!(first.input_sha256, different_model.input_sha256);
        assert_eq!(first.input_sha256.len(), 64);
    }

    #[test]
    fn late_bound_receipt_digest_preserves_legacy_hash_when_no_fields_are_added() {
        let context = local_receipt_context(
            "folder.import",
            "analysis-only",
            &[b"smart"],
        )
        .unwrap();

        assert_eq!(context.finalized_input_sha256(), context.input_sha256);

        let augmented = local_receipt_context(
            "folder.import",
            "analysis-only",
            &[b"smart"],
        )
        .unwrap();
        augmented.append_input_fields(&[
            1_u64.to_be_bytes().to_vec(),
            2_u64.to_be_bytes().to_vec(),
            64_u64.to_be_bytes().to_vec(),
        ]);
        let finalized = augmented.finalized_input_sha256();

        assert_ne!(finalized, augmented.input_sha256);
        assert_eq!(finalized.len(), 64);
    }
}

/// Interactive local chat with a cancellation token and an overall time budget.
#[tauri::command]
async fn execute_local_ai_task(
    app: AppHandle,
    control: State<'_, TaskControlState>,
    task_id: String,
    prompt: String,
    mode: String,
    model: String,
) -> Result<task_engine::AiTaskResult, String> {
    if task_id.is_empty() || task_id.len() > 96 || !task_id.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c)) {
        return Err("Invalid task identifier.".into());
    }
    if !validate_model_identifier(&model) {
        return Err("Model identifier cannot be recorded safely in execution provenance.".into());
    }
    // Reject invalid or oversized input before task registration, OS/runtime discovery,
    // resource reservation or receipt persistence. The adapter repeats this check
    // immediately before constructing the HTTP request.
    ollama::validate_chat_input(&model, &prompt)?;
    // Read the clock before task registration so a clock failure cannot leave
    // an active task without a corresponding preflight receipt reservation.
    let started_at_unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("System clock is before Unix epoch: {error}"))?
        .as_millis()
        .min(u64::MAX as u128) as u64;

    // Register before local runtime probes so duplicate IDs are rejected and
    // cancellation reaches capability discovery and model inventory, not only inference.
    let registration = register_active_task(&control, &task_id)?;
    let token = registration.token.clone();

    // Reserve durable receipt capacity before capability discovery, local model
    // inventory or resource queueing so every registered pre-dispatch outcome is
    // auditable. The receipt contains no prompt/model data unless inference starts.
    flush_pending_receipts(&app).await;
    let receipt_slot = security_store::reserve_execution_receipt_slot(&app, &task_id)?;

    let preflight = async {
        ensure_task_not_cancelled(&token)?;

        // A UI-selected model is not proof that the local service is actually available.
        let capability_snapshot = get_capability_snapshot_for_task(&token).await?;
        ensure_task_not_cancelled(&token)?;
        let local_plan = plan_local_task(
            "local.ai.generate",
            &mode,
            capability_snapshot.available_memory_mb,
            &capability_snapshot.capabilities,
        );
        if !local_plan.accepted {
            return Err(format!("UJANI local-first policy blocked this task: {}", local_plan.reason));
        }
        let installed_models = await_task_with_limits(
            &token,
            Duration::from_secs(7),
            "Local Ollama model inventory exceeded its 7-second time budget.",
            ollama::list_models(),
        ).await?;
        ensure_task_not_cancelled(&token)?;
        if !installed_models.iter().any(|installed| installed.name == model) {
            return Err("The selected model is not installed in the local Ollama runtime. Choose an installed model or download it explicitly; UJANI will not silently send this task to the cloud.".into());
        }
        emit_task_progress(&app, &task_id, "queued", "Local chat: waiting for device capacity (up to four tasks may wait).", 1);
        let reservation = resource_runtime::MemoryReservation::acquire_queued(&task_id, &token).await?;
        // Close the cancellation race between queue admission and inference dispatch.
        ensure_task_not_cancelled(&token)?;
        Ok(reservation)
    }.await;

    let _memory_reservation = match preflight {
        Ok(reservation) => reservation,
        Err(error) => {
            let outcome = execution_outcome::<()>(&Err(error.clone()), "time budget");
            return Err(record_local_preflight_outcome(
                receipt_slot,
                &task_id,
                started_at_unix_ms,
                outcome,
                error,
            ));
        }
    };
    if let Some(warning) = receipt_slot.archive_warning() {
        emit_task_progress(&app, &task_id, "receipt_archive_warning", warning, 3);
    }
    let input_digest = sha256_hex(prompt.as_bytes());
    let receipt_model_id = model.clone();
    emit_task_progress(&app, &task_id, "starting", "Checking local policy and preparing inference.", 5);
    emit_task_progress(&app, &task_id, "inference", "Local model request sent; streaming the response from Ollama.", 25);
    let execution = LocalTaskEngine::execute_stream(prompt, mode, model, |chunk| {
        emit_chat_delta(&app, &task_id, chunk);
    });
    // Poll cancellation first so an already-cancelled task never polls the Ollama request future.
    let result = tokio::select! {
        biased;
        _ = token.cancelled() => Err("Task cancelled by user.".to_string()),
        outcome = tokio::time::timeout(std::time::Duration::from_secs(140), execution) => {
            match outcome {
                Ok(value) => value,
                Err(_) => Err("Local task exceeded the 140-second overall time budget. Try a smaller prompt or faster model.".into()),
            }
        }
    };
    let outcome = execution_outcome(&result, "140-second");
    let completed_at_unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .max(started_at_unix_ms as u128)
        .min(u64::MAX as u128) as u64;
    let location = if outcome == ExecutionOutcome::Completed {
        match ollama::accelerator_observation().await.ok() {
            Some(observation) if observation.gpu_vram_allocated_bytes > 0 => ReceiptExecutionLocation::LocalGpu,
            _ => ReceiptExecutionLocation::LocalUnverified,
        }
    } else {
        ReceiptExecutionLocation::LocalUnverified
    };
    let receipt = ExecutionReceipt {
        schema_version: 3,
        task_id: task_id.clone(),
        operation_id: "local.ai.generate".into(),
        location,
        adapter_id: "ollama.local".into(),
        adapter_version: env!("CARGO_PKG_VERSION").into(),
        model_id: Some(receipt_model_id),
        model_version: Some("unknown".into()),
        input_sha256: input_digest,
        output_sha256: local_ai_output_digest(
            result.as_ref().ok().map(|value| value.output.as_str()),
            outcome,
        ),
        started_at_unix_ms,
        completed_at_unix_ms,
        user_approval_id: None,
        network_activity: NetworkActivity::inferred(vec!["127.0.0.1:11434".into()]),
        outcome: Some(outcome),
    };
    let receipt_warning = persist_receipt_or_warn("Local inference", receipt_slot, receipt);
    match outcome {
        ExecutionOutcome::Completed => emit_task_progress(&app, &task_id, "completed", "Local task completed.", 100),
        ExecutionOutcome::Cancelled => emit_task_progress(&app, &task_id, "cancelled", "Task cancelled.", 0),
        ExecutionOutcome::TimedOut => {
            let message = result.as_ref().err().map(String::as_str).unwrap_or("Local inference timed out.");
            emit_task_progress(&app, &task_id, "timed_out", message, 0);
        }
        ExecutionOutcome::Failed => {
            let message = result.as_ref().err().map(String::as_str).unwrap_or("Local inference failed.");
            emit_task_progress(&app, &task_id, "failed", message, 0);
        }
    }
    if let Some(message) = receipt_warning { emit_task_progress(&app, &task_id, "receipt_warning", &message, 100); }
    result
}

/// Requests cancellation for an active task or a bounded PDF registration handoff.
fn request_task_cancellation(control: &TaskControlState, task_id: &str) -> Result<bool, String> {
    if !valid_command_identifier(task_id, 96) { return Err("Invalid task identifier.".into()); }
    resource_runtime::validate_task_id(task_id)?;
    let active = control.active.lock().map_err(|_| "Task registry unavailable.".to_string())?;
    if let Some(token) = active.get(task_id) { token.cancel(); return Ok(true); }
    if !task_id.starts_with("pdf-") { return Ok(false); }
    let now = Instant::now();
    let mut finished = control.finished_pdf_tasks.lock().map_err(|_| "Finished PDF registry unavailable.".to_string())?;
    finished.retain(|_, completed_at| now.duration_since(*completed_at) <= FINISHED_PDF_TASK_TTL);
    if finished.contains_key(task_id) { return Ok(false); }
    drop(finished);
    let mut pending = control.pending_cancellations.lock().map_err(|_| "Pending cancellation registry unavailable.".to_string())?;
    pending.retain(|_, requested_at| now.duration_since(*requested_at) <= PENDING_CANCELLATION_TTL);
    if !pending.contains_key(task_id) && pending.len() >= MAX_PENDING_CANCELLATIONS { return Ok(false); }
    pending.insert(task_id.to_string(), now); Ok(true)
}

/// Invoke the acknowledgement only when cancellation was accepted.
fn acknowledge_accepted_cancellation<F>(accepted: bool, acknowledge: F) -> bool
where
    F: FnOnce(),
{
    if accepted {
        acknowledge();
    }
    accepted
}

/// Cancels a registered task and emits a metadata-only acknowledgement when accepted.
#[tauri::command]
fn cancel_active_task(app: AppHandle, control: State<'_, TaskControlState>, task_id: String) -> Result<bool, String> {
    let accepted = request_task_cancellation(&control, &task_id)?;
    Ok(acknowledge_accepted_cancellation(accepted, || {
        emit_task_progress(&app, &task_id, "cancel_requested", "Cancellation request accepted.", 0);
    }))
}

#[cfg(test)]
mod cancellation_acknowledgement_tests {
    use super::acknowledge_accepted_cancellation;
    use std::cell::Cell;

    #[test]
    fn rejected_or_unknown_cancellation_never_emits_an_acknowledgement() {
        let acknowledgements = Cell::new(0);
        let accepted = acknowledge_accepted_cancellation(false, || {
            acknowledgements.set(acknowledgements.get() + 1);
        });

        assert!(!accepted);
        assert_eq!(acknowledgements.get(), 0);
    }

    #[test]
    fn accepted_cancellation_emits_exactly_one_acknowledgement() {
        let acknowledgements = Cell::new(0);
        let accepted = acknowledge_accepted_cancellation(true, || {
            acknowledgements.set(acknowledgements.get() + 1);
        });

        assert!(accepted);
        assert_eq!(acknowledgements.get(), 1);
    }
}


fn validate_text_analysis_ipc(file_name: &str, content: &str) -> Result<(), String> {
    if !ujani_core::valid_display_file_name(file_name) {
        return Err("A valid file name without path separators or control characters is required.".into());
    }
    if content.len() > ujani_core::file_processor::MAX_TEXT_BYTES {
        return Err("Text file exceeds the 1 MiB processing limit.".into());
    }
    Ok(())
}

/// Processes bounded user-supplied text on a blocking worker; never opens a path.
#[tauri::command]
async fn analyze_text_file(file_name: String, content: String) -> Result<FileAnalysis, String> {
    // Reject oversized/malformed IPC values before they consume a blocking-pool
    // slot. The core repeats validation before processing; this does not change
    // the fact that Tauri has already deserialized the IPC payload into memory.
    validate_text_analysis_ipc(&file_name, &content)?;
    tauri::async_runtime::spawn_blocking(move || {
        LocalTaskEngine::analyze_text(&file_name, &content)
    })
    .await
    .map_err(|error| format!("Text analysis worker failed: {error}"))?
}


/// Summarises explicitly selected text with Ollama on loopback only.
#[tauri::command]
async fn summarize_selected_text(
    app: AppHandle,
    control: State<'_, TaskControlState>,
    task_id: String,
    file_name: String,
    content: String,
    mode: String,
    model: String,
) -> Result<String, String> {
    // Reject unsafe model metadata before task registration or local service probes.
    if !validate_model_identifier(&model) {
        return Err("Model identifier cannot be recorded safely in execution provenance.".into());
    }
    // Validate untrusted IPC input before registering a task or probing local services.
    // LocalTaskEngine::summarize repeats the same checks before inference.
    task_engine::validate_summarize_input(&file_name, &content, &mode)?;
    let registration = register_active_task(&control, &task_id)?;
    let token = registration.token.clone();
    ensure_task_not_cancelled(&token)?;
    let snapshot = get_capability_snapshot_for_task(&token).await?;
    ensure_task_not_cancelled(&token)?;
    require_local_operation(&snapshot, "document.summarize", &mode)?;

    let receipt = local_document_receipt_context(
        "document.summarize", &model, &mode, content.len(), "",
    )?;
    run_managed_task_registered(
        app,
        task_id,
        "Text summary",
        receipt,
        NetworkActivity::inferred(vec!["127.0.0.1:11434".into()]),
        LocalTaskEngine::summarize(file_name, content, mode, model),
        registration,
    ).await
}

/// Runs bounded text analysis followed by local-only Ollama summarisation.
/// The arguments intentionally mirror the stable Tauri IPC payload fields.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn process_selected_document(
    app: AppHandle,
    control: State<'_, TaskControlState>,
    task_id: String,
    file_name: String,
    content: String,
    mode: String,
    model: String,
    translation_language: Option<String>,
) -> Result<task_engine::DocumentPipelineResult, String> {
    // Reject unsafe model metadata before task registration or local service probes.
    if !validate_model_identifier(&model) {
        return Err("Model identifier cannot be recorded safely in execution provenance.".into());
    }
    task_engine::validate_document_request(&file_name, &content, &mode)?;
    if let Some(language) = translation_language.as_deref() {
        task_engine::validate_translation_target_language(language)?;
    }
    let registration = register_active_task(&control, &task_id)?;
    let token = registration.token.clone();
    ensure_task_not_cancelled(&token)?;
    let snapshot = get_capability_snapshot_for_task(&token).await?;
    ensure_task_not_cancelled(&token)?;
    // The pipeline performs analysis and summarization, and may translate only when
    // the caller explicitly requested a target language. Authorize each operation
    // independently before receipt reservation or managed execution.
    require_local_operation(&snapshot, "file.analyze_text", &mode)?;
    require_local_operation(&snapshot, "document.summarize", &mode)?;
    if translation_language.is_some() {
        require_local_operation(&snapshot, "translate.text", &mode)?;
    }

    let language = translation_language.as_deref().unwrap_or("");
    let receipt = local_document_receipt_context(
        "document.summarize", &model, &mode, content.len(), language,
    )?;
    let progress_app = app.clone();
    let progress_task_id = task_id.clone();
    run_managed_task_registered(
        app,
        task_id,
        "Document pipeline",
        receipt,
        NetworkActivity::inferred(vec!["127.0.0.1:11434".into()]),
        LocalTaskEngine::process_document(
            file_name, content, mode, model, translation_language,
            move |stage, percent| emit_task_progress(&progress_app, &progress_task_id, stage, stage, percent),
        ),
        registration,
    ).await
}

const MAX_PDF_UPLOAD_BYTES: usize = 10 * 1024 * 1024;

/// Decode base64 IPC data with an encoded and decoded size bound.
fn validate_bounded_pdf_encoded_length(data_base64: &str, max_bytes: usize) -> Result<(), String> {
    let max_base64_bytes = max_bytes.div_ceil(3) * 4;
    if data_base64.len() > max_base64_bytes {
        return Err("PDF upload exceeds the 10 MiB limit.".into());
    }
    Ok(())
}

fn decode_bounded_pdf_payload(data_base64: &str, max_bytes: usize) -> Result<Vec<u8>, String> {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    validate_bounded_pdf_encoded_length(data_base64, max_bytes)?;
    let data = STANDARD.decode(data_base64.as_bytes())
        .map_err(|_| "PDF upload could not be decoded. Please select the PDF again.".to_string())?;
    if data.is_empty() || data.len() > max_bytes {
        return Err("PDF files must be non-empty and no larger than 10 MiB.".into());
    }
    Ok(data)
}

/// Decodes a non-empty PDF upload after enforcing the encoded and decoded 10 MiB bounds.
fn decode_pdf_upload(data_base64: &str) -> Result<Vec<u8>, String> {
    let data = decode_bounded_pdf_payload(data_base64, MAX_PDF_UPLOAD_BYTES)?;
    if !task_engine::has_pdf_header(&data) {
        return Err("The selected file does not have a valid PDF signature.".into());
    }
    Ok(data)
}

const MAX_CONCURRENT_PDF_DECODERS: usize = 1;
static PDF_DECODE_SLOTS: OnceLock<Arc<tokio::sync::Semaphore>> = OnceLock::new();

/// Returns the process-wide semaphore that allows only one PDF decoder at a time.
fn pdf_decode_slots() -> Arc<tokio::sync::Semaphore> {
    Arc::clone(PDF_DECODE_SLOTS.get_or_init(|| Arc::new(tokio::sync::Semaphore::new(MAX_CONCURRENT_PDF_DECODERS))))
}

/// Runs bounded blocking work while retaining its admission permit until the worker exits.
fn spawn_bounded_pdf_worker<T, F, R>(slots: Arc<tokio::sync::Semaphore>, work: F, on_permit_released: R) -> Result<tokio::task::JoinHandle<T>, String>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
    R: FnOnce() + Send + 'static,
{
    let permit = slots.try_acquire_owned().map_err(|_| "Another PDF upload is still being prepared. Please wait before retrying.".to_string())?;
    Ok(tokio::task::spawn_blocking(move || {
        let result = work();
        drop(permit);
        on_permit_released();
        result
    }))
}

/// Decodes the bounded PDF payload off the async executor and reports decoder lifecycle stages.
async fn decode_pdf_upload_off_thread(app: AppHandle, task_id: String, data_base64: String) -> Result<Vec<u8>, String> {
    let release_app = app.clone();
    let release_task_id = task_id.clone();
    let worker = spawn_bounded_pdf_worker(
        pdf_decode_slots(),
        move || {
            emit_task_progress(&app, &task_id, "decode_started", "PDF upload decoding started in the bounded worker.", 8);
            let result = decode_pdf_upload(&data_base64);
            emit_task_progress(&app, &task_id, "decode_finished", "PDF upload decoder work has finished.", 10);
            result
        },
        move || emit_task_progress(&release_app, &release_task_id, "decode_permit_released", "PDF decoder capacity has been released.", 10),
    )?;
    worker.await.map_err(|error| format!("PDF decode worker failed: {error}"))?
}


#[cfg(test)]
mod pdf_cancellation_registration_tests {
    use super::{register_active_task, request_task_cancellation, TaskControlState, MAX_PENDING_CANCELLATIONS};

    #[test]
    fn registration_preserves_resource_queue_identifier_validation() {
        let control = TaskControlState::default();
        assert!(register_active_task(&control, "pdf-upload.valid").is_err());
        assert!(register_active_task(&control, "pdf-upload:valid").is_err());
        assert!(request_task_cancellation(&control, "pdf-upload.valid").is_err());
        assert!(request_task_cancellation(&control, "pdf-upload:valid").is_err());
        assert!(register_active_task(&control, "pdf-upload-valid").is_ok());
    }

    #[test]
    fn malformed_cancellation_ids_are_denied_before_registry_mutation() {
        let control = TaskControlState::default();
        let overlong = format!("pdf-{}", "x".repeat(96));
        for invalid in ["", "bad task", "pdf-upload.valid", "pdf-upload:valid", overlong.as_str()] {
            assert!(request_task_cancellation(&control, invalid).is_err());
        }
        assert!(control.active.lock().unwrap().is_empty());
        assert!(control.pending_cancellations.lock().unwrap().is_empty());
        assert!(control.finished_pdf_tasks.lock().unwrap().is_empty());
    }

    #[test]
    fn duplicate_active_pdf_registration_is_rejected_and_fresh_id_allows_retry() {
        let control = TaskControlState::default();
        let first = register_active_task(&control, "pdf-upload-duplicate").unwrap();
        assert!(register_active_task(&control, "pdf-upload-duplicate").is_err());
        drop(first);
        assert!(register_active_task(&control, "pdf-upload-duplicate").is_err());
        assert!(register_active_task(&control, "pdf-upload-fresh-retry").is_ok());
    }

    #[test]
    fn cancellation_during_native_pdf_preparation_reaches_registered_task() {
        let control = TaskControlState::default();
        let registration = register_active_task(&control, "pdf-upload-active").unwrap();
        assert!(request_task_cancellation(&control, "pdf-upload-active").unwrap());
        assert!(registration.token.is_cancelled());
    }

    #[test]
    fn cancellation_in_ipc_handoff_is_applied_on_registration() {
        let control = TaskControlState::default();
        assert!(request_task_cancellation(&control, "pdf-upload-pending").unwrap());
        let registration = register_active_task(&control, "pdf-upload-pending").unwrap();
        assert!(registration.token.is_cancelled());
        assert!(!control.pending_cancellations.lock().unwrap().contains_key("pdf-upload-pending"));
    }

    #[test]
    fn late_cancellation_is_rejected_after_pdf_registration_finishes() {
        let control = TaskControlState::default();
        {
            let registration = register_active_task(&control, "pdf-upload-finished").unwrap();
            assert!(!registration.token.is_cancelled());
        }
        assert!(!request_task_cancellation(&control, "pdf-upload-finished").unwrap());
        assert!(control.pending_cancellations.lock().unwrap().is_empty());
        // A fresh ID for a retry is not blocked by the prior completed attempt.
        assert!(request_task_cancellation(&control, "pdf-upload-retry-unique").unwrap());
        let retry = register_active_task(&control, "pdf-upload-retry-unique").unwrap();
        assert!(retry.token.is_cancelled());
    }

    #[test]
    fn concurrent_late_cancel_cannot_leave_stale_pending_registration() {
        use std::sync::Barrier;
        use std::thread;

        for index in 0..32 {
            let control = TaskControlState::default();
            let task_id = format!("pdf-cancel-race-{index}");
            let registration = register_active_task(&control, &task_id).unwrap();
            let barrier = std::sync::Arc::new(Barrier::new(2));
            let cancel_barrier = barrier.clone();

            thread::scope(|scope| {
                let cancel = scope.spawn(|| {
                    cancel_barrier.wait();
                    request_task_cancellation(&control, &task_id).unwrap()
                });
                barrier.wait();
                drop(registration);
                let _ = cancel.join().unwrap();
            });

            assert!(control.pending_cancellations.lock().unwrap().is_empty());
            assert!(control.finished_pdf_tasks.lock().unwrap().contains_key(&task_id));
            assert!(!request_task_cancellation(&control, &task_id).unwrap());
        }
    }

    #[test]
    fn pre_registration_cancellation_is_bounded_and_pdf_only() {
        let control = TaskControlState::default();
        assert!(!request_task_cancellation(&control, "ordinary-task").unwrap());
        for index in 0..MAX_PENDING_CANCELLATIONS {
            assert!(request_task_cancellation(&control, &format!("pdf-pending-{index}")).unwrap());
        }
        assert!(!request_task_cancellation(&control, "pdf-pending-overflow").unwrap());
        assert_eq!(control.pending_cancellations.lock().unwrap().len(), MAX_PENDING_CANCELLATIONS);
    }
}

#[cfg(test)]
mod pdf_upload_tests {
    use super::{decode_bounded_pdf_payload, decode_pdf_upload, MAX_PDF_UPLOAD_BYTES};
    use base64::{engine::general_purpose::STANDARD, Engine as _};

    #[test]
    fn pdf_upload_decoder_accepts_exact_limit_and_rejects_decoded_overflow() {
        let exact = STANDARD.encode(b"12345678");
        assert_eq!(decode_bounded_pdf_payload(&exact, 8).unwrap(), b"12345678");
        // This payload is within the encoded-length ceiling but decodes to 9 bytes.
        let decoded_overflow = STANDARD.encode(b"123456789");
        assert!(decode_bounded_pdf_payload(&decoded_overflow, 8).is_err());
    }

    #[test]
    fn pdf_upload_decoder_rejects_empty_malformed_and_zero_limit_payloads() {
        assert!(decode_bounded_pdf_payload("", 8).is_err());
        assert!(decode_bounded_pdf_payload("not base64!", 8).is_err());
        assert!(decode_bounded_pdf_payload(&STANDARD.encode(b"x"), 0).is_err());
    }

    #[test]
    fn pdf_upload_decoder_rejects_non_pdf_content_before_worker_start() {
        let malformed = STANDARD.encode(b"not a PDF document");
        assert!(decode_pdf_upload(&malformed).unwrap_err().contains("valid PDF signature"));
        let valid_header = STANDARD.encode(b"%PDF-1.7\n");
        assert_eq!(decode_pdf_upload(&valid_header).unwrap(), b"%PDF-1.7\n");
        let mut offset_header = vec![0; 512];
        offset_header.extend_from_slice(b"%PDF-1.7\n");
        assert_eq!(decode_pdf_upload(&STANDARD.encode(&offset_header)).unwrap(), offset_header);
    }

    #[test]
    fn pdf_upload_decoder_rejects_encoded_payloads_over_the_predecode_bound() {
        let too_large = "A".repeat(16);
        assert!(decode_bounded_pdf_payload(&too_large, 8).is_err());
    }

    /// Dropping the async waiter must not release the single-decoder permit before its worker exits.
    #[tokio::test]
    async fn cancelled_pdf_worker_retains_decoder_permit_until_exit() {
        use super::spawn_bounded_pdf_worker;
        use std::sync::{mpsc, Arc};
        use std::time::Duration;

        let slots = Arc::new(tokio::sync::Semaphore::new(1));
        let (started_tx, started_rx) = mpsc::sync_channel(1);
        let (release_tx, release_rx) = mpsc::sync_channel(1);
        let (permit_released_tx, permit_released_rx) = mpsc::sync_channel(1);
        let callback_slots = slots.clone();
        let worker = spawn_bounded_pdf_worker(slots.clone(), move || {
            started_tx.send(()).unwrap();
            release_rx.recv().unwrap();
        }, move || {
            assert!(callback_slots.try_acquire().is_ok(), "release callback must run after the permit is dropped");
            permit_released_tx.send(()).unwrap();
        }).unwrap();
        started_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        drop(worker);
        assert!(spawn_bounded_pdf_worker(slots.clone(), || (), || {}).is_err());
        assert!(permit_released_rx.try_recv().is_err(), "permit release must not be reported while decode work is blocked");
        release_tx.send(()).unwrap();
        permit_released_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        assert!(spawn_bounded_pdf_worker(slots, || (), || {}).unwrap().await.is_ok());
    }

    #[test]
    fn maximum_upload_decode_runs_on_blocking_pool_not_async_executor_thread() {
        use std::thread;
        let caller = thread::current().id();
        let mut maximum_pdf = vec![0x5a; MAX_PDF_UPLOAD_BYTES];
        maximum_pdf[..5].copy_from_slice(b"%PDF-");
        let payload = STANDARD.encode(maximum_pdf);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let (decoded, worker) = runtime.block_on(async {
            tokio::task::spawn_blocking(move || {
                (decode_pdf_upload(&payload).unwrap(), thread::current().id())
            }).await.unwrap()
        });
        assert_eq!(decoded.len(), MAX_PDF_UPLOAD_BYTES);
        assert_ne!(caller, worker, "PDF decoding must never occupy the async executor thread");
    }
}

/// Extracts and summarises text from a user-selected PDF, entirely on this computer.
/// The arguments intentionally mirror the stable Tauri IPC payload fields.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn process_selected_pdf(
    app: AppHandle,
    control: State<'_, TaskControlState>,
    task_id: String,
    file_name: String,
    data_base64: String,
    mode: String,
    model: String,
    translation_language: Option<String>,
) -> Result<task_engine::DocumentPipelineResult, String> {
    // Reject unsafe model metadata before registration, capability discovery or PDF decoding.
    if !validate_model_identifier(&model) {
        return Err("Model identifier cannot be recorded safely in execution provenance.".into());
    }
    // Reject caller-controlled metadata and oversized base64 before registration,
    // capability discovery, receipt creation or the blocking decode worker.
    task_engine::validate_pdf_metadata(&file_name, &mode)?;
    validate_bounded_pdf_encoded_length(&data_base64, MAX_PDF_UPLOAD_BYTES)?;
    if let Some(language) = translation_language.as_deref() {
        task_engine::validate_translation_target_language(language)?;
    }
    // Reserve before capability probes and decoding so cancellation covers the
    // entire preparation path and duplicate task IDs cause no runtime requests.
    let registration = register_active_task(&control, &task_id)?;
    let token = registration.token.clone();
    ensure_task_not_cancelled(&token)?;
    let snapshot = get_capability_snapshot_for_task(&token).await?;
    ensure_task_not_cancelled(&token)?;
    require_local_operation(&snapshot, "pdf.extract_and_summarize", &mode)?;

    emit_task_progress(&app, &task_id, "preparing", "Preparing the selected PDF upload…", 5);
    let data = await_task_with_limits(
        &token,
        Duration::from_secs(30),
        "PDF upload decoding exceeded its 30-second time budget.",
        decode_pdf_upload_off_thread(app.clone(), task_id.clone(), data_base64),
    ).await?;

    let language = translation_language.as_deref().unwrap_or("");
    let receipt = local_document_receipt_context(
        "pdf.extract_and_summarize", &model, &mode, data.len(), language,
    )?;
    let progress_app = app.clone();
    let progress_task_id = task_id.clone();
    run_managed_task_registered(
        app,
        task_id,
        "PDF extraction and summary",
        receipt,
        NetworkActivity::inferred(vec!["127.0.0.1:11434".into()]),
        LocalTaskEngine::process_pdf(
            file_name, data, mode, model, translation_language,
            move |stage, percent| emit_task_progress(&progress_app, &progress_task_id, stage, stage, percent),
        ),
        registration,
    ).await
}

/// Translates user-provided text through the selected local Ollama model.
#[tauri::command]
async fn translate_text_local(
    app: AppHandle,
    control: State<'_, TaskControlState>,
    task_id: String,
    text: String,
    target_language: String,
    mode: String,
    model: String,
) -> Result<String, String> {
    // Reject unsafe model metadata before task registration or local service probes.
    if !validate_model_identifier(&model) {
        return Err("Model identifier cannot be recorded safely in execution provenance.".into());
    }
    // Reject invalid translation input before task registration or local service probes.
    // LocalTaskEngine::translate_local repeats this validation before inference.
    task_engine::validate_translation_input(&text, &target_language, &mode)?;
    let registration = register_active_task(&control, &task_id)?;
    let token = registration.token.clone();
    ensure_task_not_cancelled(&token)?;
    let snapshot = get_capability_snapshot_for_task(&token).await?;
    ensure_task_not_cancelled(&token)?;
    require_local_operation(&snapshot, "translate.text", &mode)?;

    let receipt = local_document_receipt_context(
        "translate.text", &model, &mode, text.len(), &target_language,
    )?;
    run_managed_task_registered(
        app,
        task_id,
        "Local translation",
        receipt,
        NetworkActivity::inferred(vec!["127.0.0.1:11434".into()]),
        LocalTaskEngine::translate_local(text, target_language, mode, model),
        registration,
    ).await
}

fn validate_image_inspection_ipc(file_name: &str, data: &[u8], original_size_bytes: u64) -> Result<(), String> {
    if !ujani_core::valid_display_file_name(file_name) {
        return Err("A valid image file name without path separators or control characters is required.".into());
    }
    if data.is_empty()
        || data.len() > ujani_core::image_processor::MAX_IMAGE_BYTES
        || original_size_bytes == 0
        || original_size_bytes > ujani_core::image_processor::MAX_ORIGINAL_IMAGE_BYTES
        || data.len() as u64 > original_size_bytes
    {
        return Err("Image must be 1 byte–20 MiB; only its first 64 KiB header is processed.".into());
    }
    Ok(())
}

/// Inspects image bytes supplied by the user through the UI; never opens a path.
#[tauri::command]
fn inspect_image_file(file_name: String, data: Vec<u8>, file_size_bytes: u64) -> Result<ImageInfo, String> {
    // Reject invalid sizes and path-like metadata at the IPC boundary before
    // invoking the image parser. The core repeats these checks.
    validate_image_inspection_ipc(&file_name, &data, file_size_bytes)?;
    LocalTaskEngine::inspect_image(&file_name, &data, file_size_bytes)
}

#[cfg(test)]
mod bounded_in_memory_ipc_tests {
    use super::{validate_image_inspection_ipc, validate_text_analysis_ipc};

    #[test]
    fn text_analysis_rejects_oversized_or_path_like_values_before_worker_dispatch() {
        assert!(validate_text_analysis_ipc("notes.txt", "hello").is_ok());
        assert!(validate_text_analysis_ipc("../notes.txt", "hello").is_err());
        assert!(validate_text_analysis_ipc("notes.txt", &"x".repeat(ujani_core::file_processor::MAX_TEXT_BYTES + 1)).is_err());
    }

    #[test]
    fn image_inspection_rejects_oversized_or_inconsistent_headers_before_parse() {
        assert!(validate_image_inspection_ipc("photo.jpg", &[0xff, 0xd8, 0xff], 3).is_ok());
        assert!(validate_image_inspection_ipc("../photo.jpg", &[0xff, 0xd8, 0xff], 3).is_err());
        assert!(validate_image_inspection_ipc("photo.jpg", &vec![0; ujani_core::image_processor::MAX_IMAGE_BYTES + 1], (ujani_core::image_processor::MAX_IMAGE_BYTES + 1) as u64).is_err());
        assert!(validate_image_inspection_ipc("photo.jpg", &[0xff, 0xd8, 0xff], 2).is_err());
        assert!(validate_image_inspection_ipc("photo.jpg", &[0xff, 0xd8, 0xff], ujani_core::image_processor::MAX_ORIGINAL_IMAGE_BYTES + 1).is_err());
    }
}

#[derive(Serialize)]
struct DeviceInfo {
    os: String,
    architecture: String,
    logical_cpus: usize,
    total_memory_mb: u64,
    available_memory_mb: u64,
    system_locale: String,
}

#[derive(Serialize)]
struct RunResult {
    operation: String,
    output: String,
    execution: String,
}

/// Collects OS device information on a blocking worker thread.
fn collect_device_info() -> Result<DeviceInfo, String> {
    let mut system = System::new()
        .map_err(|error| format!("OS hardware inventory is unavailable: {error}"))?;
    system.refresh_cpu_list(sysinfo::CpuRefreshKind::nothing());
    system.refresh_memory();
    let logical_cpus = std::thread::available_parallelism()
        .map(|count| count.get())
        .unwrap_or_else(|_| system.cpus().len());
    Ok(DeviceInfo {
        os: System::name().unwrap_or_else(|_| std::env::consts::OS.to_string()),
        architecture: std::env::consts::ARCH.to_string(),
        logical_cpus,
        total_memory_mb: system.total_memory() / (1024 * 1024),
        available_memory_mb: system.available_memory() / (1024 * 1024),
        system_locale: sys_locale::get_locale().unwrap_or_else(|| "Unknown".into()),
    })
}

/// Keep synchronous OS inventory probes off the async command executor.
#[tauri::command]
async fn get_device_info() -> Result<DeviceInfo, String> {
    tauri::async_runtime::spawn_blocking(collect_device_info)
        .await
        .map_err(|error| format!("Device information probe worker failed: {error}"))?
}

#[cfg(test)]
mod device_info_probe_tests {
    #[test]
    fn device_inventory_probe_returns_basic_os_identity() {
        let info = super::collect_device_info().expect("host OS inventory should be available in CI");
        assert!(!info.os.trim().is_empty());
        assert!(!info.architecture.trim().is_empty());
        assert!(!info.system_locale.trim().is_empty());
    }
}

/// Debug-only deterministic adapters are never exposed as production AI capabilities.
fn debug_demo_commands_enabled() -> bool {
    cfg!(debug_assertions)
}

#[cfg(test)]
mod debug_demo_command_tests {
    #[test]
    fn demo_command_gate_matches_the_build_profile() {
        assert_eq!(super::debug_demo_commands_enabled(), cfg!(debug_assertions));
    }
}

/// Returns only models registered by the application. No model files are scanned.
#[tauri::command]
fn list_local_models() -> Vec<ModelInfo> {
    if !debug_demo_commands_enabled() {
        return Vec::new();
    }
    discover_models(std::thread::available_parallelism().is_ok())
}

/// Runs an explicitly selected local adapter. No network or cloud fallback exists.
#[tauri::command]
fn run_local_model_task(model_id: String, prompt: String) -> Result<InferenceResult, String> {
    if !debug_demo_commands_enabled() {
        return Err("The deterministic mock model adapter is disabled in release builds.".into());
    }
    let _reservation = resource_runtime::MemoryReservation::acquire("registered-local-model")?;
    run_local_model(
        &model_id,
        &prompt,
        std::thread::available_parallelism().is_ok(),
    )
    .map_err(|error| error.to_string())
}

/// Narrow demonstration operation: no shell, scripts, filesystem or network access.
#[tauri::command]
fn run_local_task(request: String) -> Result<RunResult, String> {
    if !debug_demo_commands_enabled() {
        return Err("The deterministic word-count demonstration is disabled in release builds.".into());
    }
    let trimmed = request.trim();
    if trimmed.is_empty() {
        return Err("Request cannot be empty.".into());
    }
    if trimmed.len() > 20_000 {
        return Err("Request is too long for the local demonstration tool.".into());
    }
    let word_count = trimmed.split_whitespace().count();
    Ok(RunResult {
        operation: "local.word_count".into(),
        output: format!("Your request contains {word_count} words. This is a deterministic local demonstration, not an AI-generated answer."),
        execution: "Native local runtime".into(),
    })
}

fn validate_security_provider_ids(provider_ids: &[String]) -> Result<(), &'static str> {
    if provider_ids.is_empty() || provider_ids.len() > 2 {
        return Err("select one or two supported security provider categories");
    }
    for (index, id) in provider_ids.iter().enumerate() {
        if !matches!(id.as_str(), "windows.antivirus" | "windows.firewall") {
            return Err("unsupported security provider category");
        }
        if provider_ids[..index].contains(id) {
            return Err("duplicate security provider category");
        }
    }
    Ok(())
}


/// Run a sensitive read-only provider query only after native confirmation succeeds.
/// Accept a closure rather than a future so the OS query is not even constructed on denial.
async fn run_after_native_confirmation<T, F, Fut>(
    approved: bool,
    denied_message: &'static str,
    operation: F,
) -> Result<T, String>
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = Result<T, String>>,
{
    if !approved {
        return Err(denied_message.to_string());
    }
    operation().await
}

#[cfg(test)]
mod native_confirmation_gate_tests {
    use super::run_after_native_confirmation;
    use std::{cell::Cell, future};

    #[tokio::test]
    async fn declined_native_confirmation_does_not_construct_the_sensitive_operation() {
        let operation_started = Cell::new(false);
        let result = run_after_native_confirmation(
            false,
            "native approval required",
            || {
                operation_started.set(true);
                future::ready(Ok::<_, String>(()))
            },
        )
        .await;

        assert_eq!(result, Err("native approval required".into()));
        assert!(!operation_started.get(), "denial must happen before constructing the provider operation");
    }

    #[tokio::test]
    async fn approved_native_confirmation_invokes_the_operation_once() {
        let operation_calls = Cell::new(0);
        let result = run_after_native_confirmation(
            true,
            "native approval required",
            || {
                operation_calls.set(operation_calls.get() + 1);
                future::ready(Ok::<_, String>(42_u8))
            },
        )
        .await;

        assert_eq!(result, Ok(42));
        assert_eq!(operation_calls.get(), 1);
    }

    #[tokio::test]
    async fn provider_operation_errors_are_not_converted_to_success() {
        let result = run_after_native_confirmation(
            true,
            "native approval required",
            || future::ready(Err::<(), _>("provider unavailable".to_string())),
        )
        .await;

        assert_eq!(result, Err("provider unavailable".into()));
    }
}

/// Reads aggregate OS security-provider status only after a native confirmation.
/// The React consent checkbox is a usability gate, not an authorization boundary:
/// direct IPC callers must receive the same native, scope-specific confirmation.
#[tauri::command]
async fn get_security_provider_status(
    app: AppHandle,
    provider_ids: Vec<String>,
) -> Result<security_providers::SecurityProviderSnapshot, String> {
    validate_security_provider_ids(&provider_ids).map_err(str::to_owned)?;

    let scope = provider_ids.iter().map(|id| match id.as_str() {
        "windows.antivirus" => "Windows Security Center antivirus category, registered product names/state, provider-reported signature status and antivirus update substatus",
        "windows.firewall" => "Windows Security Center firewall category, registered product names/state and domain/private/public firewall profile substatus",
        _ => unreachable!("provider identifiers were validated above"),
    }).collect::<Vec<_>>().join("\n• ");
    let approved = crate::native_consent::confirm_native(
        &app,
        "Approve UJANI local security status check",
        format!("UJANI is requesting a read-only local status query for:\n• {scope}\n\nWindows Security Center may return provider-reported product names, product state, antivirus signature/update status and firewall profile status. Product paths, product GUIDs and remediation paths are not collected. Product identity and latest engine/platform versions are not independently verified. No files are scanned, no settings are changed and no data is uploaded. Allow this one-time query?"),
        CancellationToken::new(),
        Duration::from_secs(120),
    ).await;
    run_after_native_confirmation(
        approved,
        "The native confirmation was declined, cancelled or expired; no provider query was made.",
        || security_providers::read_only_status(&provider_ids),
    )
    .await
}

/// Reads detailed local Defender update and protection metadata only after a
/// separate native confirmation. No vendor network request or remediation occurs.
#[tauri::command]
async fn get_defender_status(
    app: AppHandle,
) -> Result<security_providers::DefenderStatus, String> {
    let approved = crate::native_consent::confirm_native(
        &app,
        "Approve Microsoft Defender status check",
        "UJANI requests a bounded, read-only query of Microsoft Defender status on this device: protection enabled flags, signature age and timestamp, and engine/product/service versions. No files are scanned, no settings are changed, and no data is uploaded. This does not independently verify the latest Microsoft release. Allow this one-time query?".to_string(),
        CancellationToken::new(),
        Duration::from_secs(120),
    ).await;
    run_after_native_confirmation(
        approved,
        "The native confirmation was declined, cancelled or expired; no Defender query was made.",
        security_providers::read_defender_status,
    )
    .await
}

macro_rules! ujani_invoke_handler {
    ($($peer_command:path),* $(,)?) => {
        {
            let handler: Box<dyn Fn(tauri::ipc::Invoke) -> bool + Send + Sync> = Box::new(
                tauri::generate_handler![
                    execute_cloud_ai_task, get_device_info, get_capability_snapshot, get_tool_catalogue,
                    get_security_provider_status,
                    get_defender_status,
                    plan_local_operation, plan_task_workflow, list_local_models, run_local_model_task,
                    run_local_task, evaluate_task_route, get_ollama_status, pull_ollama_model,
                    get_model_recommendation, execute_document_workflow, execute_local_ai_task,
                    cancel_active_task, analyze_text_file, summarize_selected_text, process_selected_document,
                    process_selected_pdf, translate_text_local, inspect_image_file,
                    folder_import::process_selected_folder, local_search::find_local_files,
                    search_cache::get_local_search_cache_settings, search_cache::list_recent_local_searches,
                    search_cache::set_local_search_cache_settings, search_cache::clear_local_search_cache,
                    everyday_tools::get_local_clock, everyday_tools::find_duplicate_files,
                    file_insights::find_large_files, recent_files::find_recent_files, history::get_task_history_settings,
                    history::set_task_history_enabled, history::save_task_history, history::list_task_history,
                    history::delete_task_history, history::clear_task_history,
                    reminder_store::manage_local_reminders,
                    security_store::verify_execution_receipt_ledger, security_store::list_execution_receipts,
                    security_store::get_cloud_budget_status,
                    security_store::set_cloud_budget_limit,
                    $($peer_command),*
                ]
            );
            move |invoke| guard_ipc_invoke(invoke, &handler)
        }
    };
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .manage(TaskControlState::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init());

    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());

    #[cfg(feature = "peer-preview")]
    let builder = builder.invoke_handler(ujani_invoke_handler!(
        security_store::enroll_trusted_peer,
        security_store::revoke_trusted_peer,
        security_store::list_trusted_peers,
        security_store::verify_and_claim_peer_envelope,
        device_identity::get_or_create_device_identity,
        device_identity::rotate_device_identity,
        device_identity::sign_peer_task_envelope
    ));

    #[cfg(not(feature = "peer-preview"))]
    let builder = builder.invoke_handler(ujani_invoke_handler!());

    let app = builder.build(tauri::generate_context!())
        .expect("error while building UJANI Public AI");
    app.run(|app, event| {
        if matches!(event, tauri::RunEvent::Exit) {
            flush_pending_receipts_on_exit(app);
        }
    });
}

#[cfg(test)]
mod local_state_receipt_gate_tests {
    use super::run_after_receipt_reservation;
    use std::cell::Cell;

    #[test]
    fn receipt_reservation_failure_prevents_the_state_change_closure() {
        let mutation_started = Cell::new(false);
        let result = run_after_receipt_reservation(
            || Err::<(), _>("receipt store unavailable".to_string()),
            || {
                mutation_started.set(true);
                Ok::<_, String>(((), Vec::new()))
            },
        );

        assert_eq!(result.unwrap_err(), "receipt store unavailable");
        assert!(!mutation_started.get());
    }

    #[test]
    fn reserved_state_change_runs_once_and_preserves_failure_for_receipt_recording() {
        let calls = Cell::new(0);
        let (reservation, outcome) = run_after_receipt_reservation(
            || Ok::<_, String>("reserved-slot"),
            || {
                calls.set(calls.get() + 1);
                Err::<((), Vec<u8>), _>("state transaction failed".to_string())
            },
        )
        .expect("reservation succeeds");

        assert_eq!(reservation, "reserved-slot");
        assert_eq!(calls.get(), 1);
        assert_eq!(outcome.unwrap_err(), "state transaction failed");
    }
}

#[cfg(test)]
mod pending_receipt_retry_tests {
    use super::{next_receipt_retry_attempt, MAX_RECEIPT_RETRY_ATTEMPTS};

    #[test]
    fn receipt_retry_attempts_include_the_initial_failure_and_are_bounded() {
        let mut attempts = 1; // initial persist_receipt_or_warn attempt
        for expected in 2..MAX_RECEIPT_RETRY_ATTEMPTS {
            attempts = next_receipt_retry_attempt(attempts).expect("retry remains available");
            assert_eq!(attempts, expected);
        }
        assert_eq!(next_receipt_retry_attempt(attempts), None);
        assert_eq!(next_receipt_retry_attempt(u8::MAX), None);
    }
}

#[cfg(test)]
mod ipc_input_tests {
    use super::valid_command_identifier;

    #[test]
    fn command_identifiers_are_bounded_and_path_safe() {
        assert!(valid_command_identifier("task-01", 96));
        assert!(!valid_command_identifier("", 96));
        assert!(!valid_command_identifier("../task", 96));
        assert!(!valid_command_identifier("task\nadmin", 96));
        assert!(!valid_command_identifier(&"x".repeat(97), 96));
    }
}


#[cfg(test)]
mod security_provider_command_tests {
    use super::validate_security_provider_ids;

    #[test]
    fn provider_scope_rejects_empty_unknown_duplicate_and_oversized_requests() {
        assert!(validate_security_provider_ids(&[]).is_err());
        assert!(validate_security_provider_ids(&["windows.unknown".into()]).is_err());
        assert!(validate_security_provider_ids(&[
            "windows.antivirus".into(),
            "windows.antivirus".into(),
        ]).is_err());
        assert!(validate_security_provider_ids(&[
            "windows.antivirus".into(),
            "windows.firewall".into(),
            "windows.firewall".into(),
        ]).is_err());
    }

    #[test]
    fn provider_scope_accepts_each_supported_category_and_both_together() {
        assert!(validate_security_provider_ids(&["windows.antivirus".into()]).is_ok());
        assert!(validate_security_provider_ids(&["windows.firewall".into()]).is_ok());
        assert!(validate_security_provider_ids(&[
            "windows.antivirus".into(),
            "windows.firewall".into(),
        ]).is_ok());
    }
}

#[cfg(test)]
mod native_confirmation_boundary_tests {
    use super::run_after_native_confirmation;
    use std::cell::Cell;

    #[tokio::test]
    async fn denied_confirmation_does_not_construct_or_run_the_provider_query() {
        let query_started = Cell::new(false);
        let result = run_after_native_confirmation(
            false,
            "native confirmation denied",
            || async {
                query_started.set(true);
                Ok::<(), String>(())
            },
        )
        .await;

        assert_eq!(result.unwrap_err(), "native confirmation denied");
        assert!(!query_started.get());
    }

    #[tokio::test]
    async fn approved_confirmation_runs_the_query_once_and_returns_its_result() {
        let query_calls = Cell::new(0);
        let result = run_after_native_confirmation(
            true,
            "native confirmation denied",
            || async {
                query_calls.set(query_calls.get() + 1);
                Ok::<_, String>("read-only provider result")
            },
        )
        .await
        .unwrap();

        assert_eq!(result, "read-only provider result");
        assert_eq!(query_calls.get(), 1);
    }

    #[tokio::test]
    async fn approved_query_failures_are_not_hidden() {
        let result = run_after_native_confirmation(
            true,
            "native confirmation denied",
            || async { Err::<(), _>("provider unavailable".to_string()) },
        )
        .await;

        assert_eq!(result.unwrap_err(), "provider unavailable");
    }
}

#[cfg(test)]
mod model_capability_selection_tests {
    use super::chat_capable_model_sizes;
    use crate::ollama::{OllamaModel, OllamaModelMetadata};
    use std::collections::HashMap;

    #[test]
    fn automatic_chat_recommendation_excludes_unknown_and_non_chat_models() {
        let models = vec![
            OllamaModel { name: "chat-model".into(), size: 1_000, digest: Some("sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()), details: None },
            OllamaModel { name: "vision-model".into(), size: 2_000, digest: Some("sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into()), details: None },
            OllamaModel { name: "unknown-model".into(), size: 3_000, digest: None, details: None },
            OllamaModel { name: "short-context-chat".into(), size: 4_000, digest: Some("sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc".into()), details: None },
            OllamaModel { name: "unknown-context-chat".into(), size: 5_000, digest: Some("sha256:dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd".into()), details: None },
        ];
        let metadata = HashMap::from([
            ("chat-model".into(), OllamaModelMetadata {
                model_digest: Some("sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()),
                context_length_tokens: Some(crate::ollama::NUM_CTX as u64),
                capabilities: vec!["chat".into()],
            }),
            ("vision-model".into(), OllamaModelMetadata {
                model_digest: Some("sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into()),
                context_length_tokens: Some(4_096),
                capabilities: vec!["vision".into()],
            }),
            ("short-context-chat".into(), OllamaModelMetadata {
                model_digest: Some("sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc".into()),
                context_length_tokens: Some(2_048),
                capabilities: vec!["chat".into()],
            }),
            ("unknown-context-chat".into(), OllamaModelMetadata {
                model_digest: Some("sha256:dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd".into()),
                context_length_tokens: None,
                capabilities: vec!["chat".into()],
            }),
        ]);

        let candidates = chat_capable_model_sizes(&models, &metadata);
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].name, "chat-model");
        assert_eq!(candidates[0].size_bytes, 1_000);
    }

    #[test]
    fn automatic_chat_recommendation_is_empty_when_capability_evidence_is_unknown() {
        let models = vec![
            OllamaModel { name: "legacy-model".into(), size: 1_000, digest: None, details: None },
        ];
        assert!(chat_capable_model_sizes(&models, &HashMap::new()).is_empty());
    }

    #[test]
    fn pdf_worker_isolation_is_not_claimed_available_without_device_verification() {
        let expected_pdf_state = if cfg!(target_os = "android") {
            super::CapabilityState::Unavailable
        } else {
            super::CapabilityState::Unknown
        };
        assert_eq!(super::pdf_text_extraction_state(), expected_pdf_state);
        assert_ne!(super::pdf_text_extraction_state(), super::CapabilityState::Available);
        assert_eq!(super::pdf_worker_resource_limits_state(), super::CapabilityState::Unknown);
        let expected_filesystem_state = if cfg!(target_os = "linux") {
            super::CapabilityState::Unknown
        } else {
            super::CapabilityState::Unavailable
        };
        assert_eq!(
            super::pdf_worker_filesystem_isolation_state(),
            expected_filesystem_state
        );
        let expected_network_state = if cfg!(target_os = "windows") {
            super::CapabilityState::Unavailable
        } else {
            super::CapabilityState::Unknown
        };
        assert_eq!(super::pdf_worker_network_isolation_state(), expected_network_state);
    }
}


#[cfg(test)]
mod cancellable_preflight_tests {
    use super::await_task_with_limits;
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    };
    use std::time::Duration;
    use tokio_util::sync::CancellationToken;

    struct DropProbe(Arc<AtomicBool>);

    impl Drop for DropProbe {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    #[tokio::test]
    async fn cancellation_drops_the_in_flight_preflight_future() {
        let token = CancellationToken::new();
        let dropped = Arc::new(AtomicBool::new(false));
        let (started_tx, started_rx) = tokio::sync::oneshot::channel();
        let future_dropped = dropped.clone();
        let future = async move {
            let _probe = DropProbe(future_dropped);
            let _ = started_tx.send(());
            std::future::pending::<Result<(), String>>().await
        };

        let task_token = token.clone();
        let task = tokio::spawn(async move {
            await_task_with_limits(
                &task_token,
                Duration::from_secs(5),
                "Preflight exceeded its test time budget.",
                future,
            ).await
        });

        started_rx.await.expect("preflight future should start");
        token.cancel();

        assert_eq!(
            task.await.expect("preflight task should join"),
            Err("Task cancelled by user.".to_string())
        );
        assert!(dropped.load(Ordering::SeqCst));
    }
}


#[cfg(test)]
mod configured_dev_authority_validation_tests {
    use super::configured_dev_authority;

    #[test]
    fn accepts_dns_and_ip_literals_with_a_fixed_development_port() {
        assert_eq!(configured_dev_authority("localhost").as_deref(), Some("localhost:1420"));
        assert_eq!(configured_dev_authority("dev-box.local").as_deref(), Some("dev-box.local:1420"));
        assert_eq!(configured_dev_authority("DEV-BOX.LOCAL").as_deref(), Some("dev-box.local:1420"));
        assert_eq!(configured_dev_authority("192.168.1.42").as_deref(), Some("192.168.1.42:1420"));
        assert_eq!(configured_dev_authority("fd00::42").as_deref(), Some("[fd00::42]:1420"));
        assert_eq!(configured_dev_authority("[fd00::42]").as_deref(), Some("[fd00::42]:1420"));
    }

    #[test]
    fn rejects_authority_injection_malformed_hosts_and_user_supplied_ports() {
        for host in [
            "", " ", "localhost:1420", "example.com:443", "bad host",
            "user@localhost", "localhost/path", "localhost?x=1", "localhost#fragment",
            "[not-ipv6]", "2001:db8::not-an-address", "bad_host", "-invalid.example",
            "invalid-.example", "a..b",
        ] {
            assert_eq!(configured_dev_authority(host), None, "accepted invalid host: {host}");
        }
    }
}


#[cfg(test)]
mod cloud_dispatch_boundary_tests {
    const SOURCE: &str = include_str!("lib.rs");

    #[test]
    fn cloud_transfer_requires_receipt_policy_validation_and_native_consent_before_dispatch() {
        let start = SOURCE
            .find("async fn execute_cloud_ai_task(")
            .expect("cloud command must exist");
        let tail = &SOURCE[start..];
        let end = tail
            .find("\n#[tauri::command]")
            .expect("cloud command must end before the next Tauri command");
        let command = &tail[..end];
        let markers = [
            "reserve_execution_receipt_slot(&app, &task_id)?",
            "evaluate_registered_external_transfer(",
            "cloud_gateway::validate_request(",
            "native_consent::confirm_native(",
            "reserve_cloud_tokens(&app, prompt.len(), 8_192)",
            "cloud_gateway::execute(",
        ];
        let mut previous = 0;
        for marker in markers {
            let offset = command[previous..]
                .find(marker)
                .unwrap_or_else(|| panic!("expected {marker:?} after byte {previous}"));
            previous += offset + marker.len();
        }
        assert!(command.contains("GateDecision::RequireReview"));
        assert!(command.contains("GateDecision::Deny"));
        assert!(command.contains("No provider request was dispatched"));
        assert!(command.contains("dispatch_started = true"));
    }
}
