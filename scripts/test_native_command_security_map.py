import unittest

from check_native_command_security_map import (
    command_tokens,
    find_matching_delimiter,
    rust_function_body,
    missing_demo_command_guards,
    missing_file_metadata_guards,
    missing_document_ipc_preflight_guards,
    missing_document_workflow_stage_policy_guards,
    missing_selected_document_operation_policy_guards,
    missing_history_receipt_guards,
    missing_history_listing_receipt_guards,
    missing_history_delete_input_guards,
    missing_history_destructive_confirmation_guards,
    missing_history_key_recovery_guards,
    missing_history_enable_confirmation_guards,
    missing_chat_ipc_preflight_guards,
    registered_commands,
    manifest_mapping_errors,
    missing_cloud_transfer_preflight_guards,
    missing_folder_import_preflight_guards,
    missing_update_network_consent_guards,
    plugin_surface_mapping_errors,
    missing_pdf_decode_cancellation_guards,
    missing_cancel_command_ack_guards,
    missing_local_search_picker_cancellation_guard,
    folder_import_snapshot_branch_errors,
    missing_local_state_mutation_receipt_guards,
    missing_reminder_destructive_confirmation_guards,
    missing_async_os_probe_offload_guards,
    missing_defender_status_guards,
    missing_model_recommendation_probe_offload_guards,
    missing_ollama_status_probe_offload_guards,
    manifest_entry_errors,
    manifest_specificity_errors,
)




class RustFunctionBodyGenericSignatureTests(unittest.TestCase):
    def test_finds_async_generic_helper_with_where_clause(self):
        source = """
            async fn run_after_native_confirmation<T, F, Fut>(
                approved: bool,
                operation: F,
            ) -> Result<T, String>
            where
                F: FnOnce() -> Fut,
                Fut: std::future::Future<Output = Result<T, String>>,
            {
                if !approved { return Err("denied".into()); }
                operation().await
            }
        """
        body = rust_function_body(source, "run_after_native_confirmation")
        self.assertIn("if !approved", body)
        self.assertIn("operation().await", body)


class DefenderNativeConfirmationGuardTests(unittest.TestCase):
    SOURCE = """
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

        async fn get_security_provider_status() {
            validate_security_provider_ids(&provider_ids)?;
            let approved = confirm_native(&app, "security status", message, token, Duration::from_secs(120)).await;
            run_after_native_confirmation(
                approved,
                "denied",
                || security_providers::read_only_status(&provider_ids),
            ).await
        }

        async fn get_defender_status() {
            let approved = confirm_native(&app, "Defender status", message, token, Duration::from_secs(120)).await;
            run_after_native_confirmation(
                approved,
                "denied",
                security_providers::read_defender_status,
            ).await
        }
    """
    ADAPTER = """
        const MAX_OUTPUT_BYTES: usize = 16 * 1024;
        const QUERY_TIMEOUT: Duration = Duration::from_secs(8);
        fn query() {
            GetSystemDirectoryW();
            Get-MpComputerStatus -ErrorAction Stop;
            child.kill_on_drop(true);
        }
    """

    def test_both_provider_queries_require_the_lazy_native_confirmation_gate(self):
        self.assertEqual(missing_defender_status_guards(self.SOURCE, self.ADAPTER), [])

    def test_helper_must_return_before_invoking_query_on_denial(self):
        source = self.SOURCE.replace(
            "if !approved {\n                return Err(denied_message.to_string());\n            }",
            "",
        )
        self.assertIn(
            "native confirmation helper must fail closed before invoking the query closure",
            missing_defender_status_guards(source, self.ADAPTER),
        )

    def test_query_cannot_be_called_before_native_confirmation(self):
        source = self.SOURCE.replace(
            "run_after_native_confirmation(\n                approved,\n                \"denied\",\n                security_providers::read_defender_status,",
            "security_providers::read_defender_status().await;\n            run_after_native_confirmation(\n                approved,\n                \"denied\",\n                security_providers::read_defender_status,",
        )
        self.assertIn(
            "get_defender_status consent/order",
            missing_defender_status_guards(source, self.ADAPTER),
        )

    def test_defender_adapter_limits_remain_required(self):
        adapter = self.ADAPTER.replace("child.kill_on_drop(true);", "")
        self.assertIn(
            "Defender adapter .kill_on_drop(true)",
            missing_defender_status_guards(self.SOURCE, adapter),
        )


class ReminderNativeConfirmationTests(unittest.TestCase):
    GUARDED_SOURCE = """
        fn native_confirmation(request: &ReminderRequest) -> Result<Option<(&'static str, &'static str)>, String> {
            match request {
                ReminderRequest::SetEnabled { enabled: true } => Ok(Some(("Enable local reminders", "explicit local opt-in"))),
                ReminderRequest::Delete { id } => {
                    valid_id(id)?;
                    Ok(Some(("Delete local reminder", "delete only this reminder")))
                }
                ReminderRequest::ClearAll => Ok(Some(("Clear all local reminders", "delete every reminder"))),
                _ => Ok(None),
            }
        }
        fn start_storage_worker_after_native_approval<T>(
            approved: bool,
            decline_message: &'static str,
            start: impl FnOnce() -> T,
        ) -> Result<T, String> {
            if !approved {
                return Err(decline_message.into());
            }
            Ok(start())
        }
        async fn manage_local_reminders(app: AppHandle, request: ReminderRequest) -> Result<(), String> {
            let approved = if let Some((title, message)) = native_confirmation(&request)? {
                crate::native_consent::confirm_native(
                    &app,
                    title,
                    message.to_string(),
                    tokio_util::sync::CancellationToken::new(),
                    std::time::Duration::from_secs(120),
                ).await
            } else {
                true
            };
            start_storage_worker_after_native_approval(approved, "declined", || {
                tauri::async_runtime::spawn_blocking(move || manage_blocking(app, request))
            })?.await
        }
    """

    def test_enable_delete_and_clear_all_require_native_confirmation_before_storage_worker(self):
        self.assertEqual(missing_reminder_destructive_confirmation_guards(self.GUARDED_SOURCE), [])

    def test_enable_must_be_explicitly_covered(self):
        source = self.GUARDED_SOURCE.replace(
            "ReminderRequest::SetEnabled { enabled: true }",
            "ReminderRequest::SetEnabled { enabled: false }",
        )
        self.assertEqual(missing_reminder_destructive_confirmation_guards(source), ["enable"])

    def test_each_destructive_action_must_be_covered(self):
        source = self.GUARDED_SOURCE.replace(
            "ReminderRequest::Delete { id }",
            "ReminderRequest::Create { id }",
        )
        self.assertEqual(missing_reminder_destructive_confirmation_guards(source), ["delete"])
        source = self.GUARDED_SOURCE.replace(
            "ReminderRequest::ClearAll",
            "ReminderRequest::List",
        )
        self.assertEqual(missing_reminder_destructive_confirmation_guards(source), ["clear_all"])

    def test_delete_identifier_is_validated_before_consent(self):
        source = self.GUARDED_SOURCE.replace("valid_id(id)?;", "")
        self.assertEqual(missing_reminder_destructive_confirmation_guards(source), ["delete"])

    def test_missing_confirmation_fails_closed_in_static_audit(self):
        source = self.GUARDED_SOURCE.replace(
            "crate::native_consent::confirm_native",
            "crate::skip_native_confirmation",
        )
        self.assertEqual(
            missing_reminder_destructive_confirmation_guards(source),
            ["clear_all", "delete", "enable"],
        )

    def test_storage_worker_gate_must_reject_before_invoking_callback(self):
        source = self.GUARDED_SOURCE.replace("if !approved", "if approved")
        self.assertEqual(
            missing_reminder_destructive_confirmation_guards(source),
            ["approval_gate"],
        )


class NativeCommandManifestContractTests(unittest.TestCase):
    REQUIRED_FIELDS = (
        "classification", "capability", "scope", "effects", "boundary",
        "receipt", "tests", "status", "caller", "data_classification",
        "consent", "cancellation", "resource_limits", "failure_mode",
    )

    def complete_entry(self):
        entry = {field: "documented" for field in self.REQUIRED_FIELDS}
        entry["classification"] = "read_only_local"
        entry["receipt"] = "none-read-only"
        entry["status"] = "source-mapped; review pending"
        return entry

    def test_manifest_exactly_covers_registered_commands(self):
        groups = {
            "default_commands": (["read_a", "mutate_b"], {
                "read_a": self.complete_entry(),
                "mutate_b": self.complete_entry(),
            }),
            "peer_preview_commands": (["peer_x"], {"peer_x": {**self.complete_entry(), "status": "peer-preview only; review pending"}}),
        }
        self.assertEqual(manifest_mapping_errors(groups, self.REQUIRED_FIELDS), [])

    def test_missing_and_stale_entries_are_both_reported(self):
        groups = {"default_commands": (["registered"], {"stale": self.complete_entry()})}
        errors = manifest_mapping_errors(groups, self.REQUIRED_FIELDS)
        self.assertEqual(len(errors), 2)
        self.assertIn("commands missing audit mapping: registered", errors[0])
        self.assertIn("mappings no longer registered: stale", errors[1])

    def test_duplicate_registration_and_non_object_mapping_fail_closed(self):
        groups = {
            "default_commands": (["dup", "dup"], {"dup": self.complete_entry()}),
            "peer_preview_commands": (["peer"], None),
        }
        errors = manifest_mapping_errors(groups, self.REQUIRED_FIELDS)
        self.assertIn("default_commands: duplicate command in native handler", errors)
        self.assertIn("peer_preview_commands: manifest entries must be an object", errors)

    def test_missing_fields_and_disabled_mutation_status_are_reported(self):
        entry = self.complete_entry()
        entry["consent"] = " "
        entry["receipt"] = "required-but-disabled"
        entry["status"] = "preflight"
        groups = {"default_commands": (["command"], {"command": entry})}
        errors = manifest_mapping_errors(groups, self.REQUIRED_FIELDS)
        self.assertIn("default_commands:command: missing non-empty consent", errors)
        self.assertIn("default_commands:command: disabled mutation must say so in status", errors)


class ManifestSpecificityRegressionTests(unittest.TestCase):
    def test_side_effecting_commands_reject_generic_consent_and_resource_limits(self):
        entry = {
            "classification": "persistent_local_mutation",
            "consent": "Local state mutation; any required native confirmation is described in boundary.",
            "resource_limits": "Validate identifiers, schema and storage bounds before mutation; command-specific numeric limits require review.",
        }
        groups = {"default_commands": (["clear_state"], {"clear_state": entry})}
        errors = manifest_specificity_errors(groups)
        self.assertEqual(len(errors), 2)
        self.assertTrue(any(": consent " in error for error in errors))
        self.assertTrue(any(": resource_limits " in error for error in errors))

    def test_command_specific_limits_and_consent_are_accepted(self):
        entry = {
            "classification": "persistent_local_mutation",
            "consent": "Fresh native confirmation before the three-table deletion; decline has no side effects.",
            "resource_limits": "Three-table IMMEDIATE transaction; SQLite busy timeout 3 seconds; 50 entries / 10 MiB.",
        }
        groups = {"default_commands": (["clear_state"], {"clear_state": entry})}
        self.assertEqual(manifest_specificity_errors(groups), [])

    def test_read_only_commands_are_not_required_to_have_mutation_consent(self):
        entry = {
            "classification": "read_only_local",
            "consent": "No per-call approval expected for this read-only operation; confirm that no hidden state mutation or external transfer is introduced.",
            "resource_limits": "Read-only output and underlying OS/runtime calls must remain bounded; command-specific numeric limits require review.",
        }
        groups = {"default_commands": (["read_state"], {"read_state": entry})}
        self.assertEqual(manifest_specificity_errors(groups), [])


class AsyncOsProbeOffloadRegressionTests(unittest.TestCase):
    def test_os_resource_probes_are_offloaded_and_reused(self):
        native = """
        async fn get_capability_snapshot() {
            let (cpus, memory) = tauri::async_runtime::spawn_blocking(|| {
                let mut system = System::new();
                system.refresh_memory();
                (system.available_memory(), std::thread::available_parallelism())
            }).await?;
        }
        async fn get_device_info() {
            tauri::async_runtime::spawn_blocking(collect_device_info).await
        }
        fn collect_device_info() {
            let mut system = System::new();
            system.refresh_cpu_list(sysinfo::CpuRefreshKind::nothing());
            system.refresh_memory();
        }
        """
        task_engine = """
        async fn read_local_resource_snapshot() {
            tauri::async_runtime::spawn_blocking(|| {
                let mut system = sysinfo::System::new();
                system.refresh_memory();
                system.available_memory()
            }).await
        }
        async fn ensure_local_model_ready() {
            let snapshot = read_local_resource_snapshot().await?;
            check_runtime(snapshot).await?;
        }
        """
        self.assertEqual(missing_async_os_probe_offload_guards(native, task_engine), [])

    def test_direct_sysinfo_probe_inside_model_admission_is_rejected(self):
        native = """
        async fn get_capability_snapshot() {
            tauri::async_runtime::spawn_blocking(|| {
                let mut system = System::new();
                system.refresh_memory();
                system.available_memory()
            }).await
        }
        async fn get_device_info() {
            tauri::async_runtime::spawn_blocking(collect_device_info).await
        }
        fn collect_device_info() {
            let mut system = System::new();
            system.refresh_cpu_list(sysinfo::CpuRefreshKind::nothing());
            system.refresh_memory();
        }
        """
        task_engine = """
        async fn read_local_resource_snapshot() {
            tauri::async_runtime::spawn_blocking(|| {
                let mut system = System::new();
                system.refresh_memory();
                system.available_memory()
            }).await
        }
        async fn ensure_local_model_ready() {
            let mut system = System::new();
            system.refresh_memory();
            let snapshot = read_local_resource_snapshot().await?;
            check_runtime(snapshot).await?;
        }
        """
        self.assertIn(
            "ensure_local_model_ready must not perform synchronous OS probes",
            missing_async_os_probe_offload_guards(native, task_engine),
        )

    def test_missing_blocking_pool_for_device_info_is_rejected(self):
        native = """
        async fn get_capability_snapshot() {
            tauri::async_runtime::spawn_blocking(|| {
                let mut system = System::new();
                system.refresh_memory();
                system.available_memory()
            }).await
        }
        async fn get_device_info() {
            collect_device_info()
        }
        fn collect_device_info() {
            let mut system = System::new();
            system.refresh_cpu_list(sysinfo::CpuRefreshKind::nothing());
            system.refresh_memory();
        }
        """
        task_engine = """
        async fn read_local_resource_snapshot() {
            tauri::async_runtime::spawn_blocking(|| {
                let mut system = System::new();
                system.refresh_memory();
                system.available_memory()
            }).await
        }
        async fn ensure_local_model_ready() {
            read_local_resource_snapshot().await?
        }
        """
        self.assertIn(
            "get_device_info must call its collector through spawn_blocking",
            missing_async_os_probe_offload_guards(native, task_engine),
        )


class ModelRecommendationProbeOffloadTests(unittest.TestCase):
    def test_memory_probe_runs_inside_blocking_pool(self):
        source = """
        async fn get_model_recommendation() {
            let memory = tauri::async_runtime::spawn_blocking(|| {
                let mut system = System::new();
                system.refresh_memory();
                let total = system.total_memory();
                let available = system.available_memory();
                (total, available)
            }).await?;
            recommend(memory)
        }
        """
        self.assertEqual(missing_model_recommendation_probe_offload_guards(source), [])

    def test_direct_memory_probe_on_async_executor_is_rejected(self):
        source = """
        async fn get_model_recommendation() {
            let mut system = System::new();
            system.refresh_memory();
            let total = system.total_memory();
            let available = system.available_memory();
            recommend((total, available))
        }
        """
        self.assertTrue(missing_model_recommendation_probe_offload_guards(source))


class OllamaStatusProbeOffloadTests(unittest.TestCase):
    def test_host_inventory_probes_run_inside_blocking_pool(self):
        source = """
        async fn get_ollama_status() {
            let inventory = tauri::async_runtime::spawn_blocking(|| {
                let mut system = System::new();
                system.refresh_cpu_list(sysinfo::CpuRefreshKind::nothing());
                system.refresh_memory();
                let cores = std::thread::available_parallelism();
                let total = system.total_memory();
                let available = system.available_memory();
                let name = System::name();
                let version = System::os_version();
                (cores, total, available, name, version)
            }).await?;
            build_status(inventory)
        }
        """
        self.assertEqual(missing_ollama_status_probe_offload_guards(source), [])

    def test_valid_worker_followed_by_direct_host_probes_is_rejected(self):
        source = """
        async fn get_ollama_status() {
            let inventory = tauri::async_runtime::spawn_blocking(|| {
                let mut system = System::new();
                system.refresh_cpu_list(sysinfo::CpuRefreshKind::nothing());
                system.refresh_memory();
                let cores = std::thread::available_parallelism();
                let total = system.total_memory();
                let available = system.available_memory();
                let name = System::name();
                let version = System::os_version();
                (cores, total, available, name, version)
            }).await?;
            let mut system = System::new();
            system.refresh_cpu_list(sysinfo::CpuRefreshKind::nothing());
            system.refresh_memory();
            build_status(inventory)
        }
        """
        self.assertIn(
            "get_ollama_status must not perform synchronous host inventory probes outside spawn_blocking",
            missing_ollama_status_probe_offload_guards(source),
        )

    def test_direct_host_inventory_probe_on_async_executor_is_rejected(self):
        source = """
        async fn get_ollama_status() {
            let mut system = System::new();
            system.refresh_cpu_list(sysinfo::CpuRefreshKind::nothing());
            system.refresh_memory();
            let cores = std::thread::available_parallelism();
            let total = system.total_memory();
            let available = system.available_memory();
            let name = System::name();
            let version = System::os_version();
            build_status((cores, total, available, name, version))
        }
        """
        self.assertTrue(missing_ollama_status_probe_offload_guards(source))

class NativeCommandSideEffectOrderingTests(unittest.TestCase):
    def test_cloud_receipt_reservation_precedes_policy_but_dispatch_requires_native_approval(self):
        source = """
        async fn execute_cloud_ai_task() {
            reserve_execution_receipt_slot();
            ujani_core::policy_gate::parse_data_class();
            record_cloud_preflight_outcome();
            ujani_core::policy_gate::evaluate_registered_external_transfer();
            record_cloud_preflight_outcome();
            cloud_gateway::validate_request();
            record_cloud_preflight_outcome();
            cloud_gateway::endpoint_host();
            record_cloud_preflight_outcome();
            validate_model_identifier();
            record_cloud_preflight_outcome();
            native_consent::confirm_native().await;
            record_cloud_preflight_outcome();
            reserve_cloud_tokens();
            record_cloud_preflight_outcome();
            cloud_gateway::execute().await;
            if dispatch_started { persist_external_receipt(); } else { record_cloud_preflight_outcome(); }
        }
        """
        self.assertEqual(missing_cloud_transfer_preflight_guards(source), [])
        unsafe = source.replace(
            "native_consent::confirm_native().await;",
            "cloud_gateway::execute().await; native_consent::confirm_native().await;",
        )
        self.assertEqual(missing_cloud_transfer_preflight_guards(unsafe), ["execute_cloud_ai_task"])
        early_budget = source.replace(
            "native_consent::confirm_native().await;",
            "reserve_cloud_tokens(); native_consent::confirm_native().await;",
        )
        self.assertEqual(
            missing_cloud_transfer_preflight_guards(early_budget),
            ["execute_cloud_ai_task"],
        )
        missing_preflight_receipt = source.replace(
            "record_cloud_preflight_outcome();\n            ujani_core::policy_gate::evaluate_registered_external_transfer();",
            "ujani_core::policy_gate::evaluate_registered_external_transfer();",
        )
        self.assertEqual(
            missing_cloud_transfer_preflight_guards(missing_preflight_receipt),
            ["execute_cloud_ai_task"],
        )

    def test_selected_folder_capability_gate_precedes_native_picker_and_walk(self):
        source = """
        async fn process_selected_folder() {
            register_active_task();
            get_selected_folder_capability_snapshot_for_task().await;
            require_local_operation(snapshot, "file.import.selected", mode);
            require_local_operation(snapshot, "file.analyze_text", mode);
            local_receipt_context();
            run_managed_task_registered();
            folder_import_capability_snapshot().await;
            blocking_pick_folder();
            folder_import_capability_snapshot().await;
            run_folder_read_preflight();
            collect_selected_folder();
        }
        async fn folder_import_capability_snapshot() {
            if folder_import_needs_model_runtime() {
                get_capability_snapshot_for_task().await;
            } else {
                get_selected_folder_capability_snapshot_for_task().await;
            }
        }
        fn folder_import_needs_model_runtime() -> bool { true }
        fn run_folder_read_preflight() {
            ensure_task_not_cancelled();
            require_local_operation(snapshot, "file.import.selected", mode);
            require_local_operation(snapshot, "file.analyze_text", mode);
            start_read();
        }
        """
        self.assertEqual(missing_folder_import_preflight_guards(source), [])
        self.assertEqual(folder_import_snapshot_branch_errors(source), [])
        wrong_branch = source.replace(
            "get_capability_snapshot_for_task().await;\n            } else {\n                get_selected_folder_capability_snapshot_for_task().await;",
            "get_selected_folder_capability_snapshot_for_task().await;\n            } else {\n                get_capability_snapshot_for_task().await;",
            1,
        )
        self.assertEqual(
            folder_import_snapshot_branch_errors(wrong_branch),
            ["folder_import_capability_snapshot:branch-mapping"],
        )
        wrong_operation = source.replace('"file.import.selected"', '"file.analyze_text"')
        self.assertEqual(
            missing_folder_import_preflight_guards(wrong_operation),
            ["process_selected_folder:pre-picker-policy-or-receipt-order"],
        )
        comment_only_capability = source.replace(
            '            require_local_operation(snapshot, "file.analyze_text", mode);',
            '            // require_local_operation(snapshot, "file.analyze_text", mode);',
            1,
        )
        self.assertEqual(
            missing_folder_import_preflight_guards(comment_only_capability),
            ["process_selected_folder:pre-picker-policy-or-receipt-order"],
            "commented capability text must not satisfy the live pre-picker guard",
        )
        unsafe = source.replace(
            'require_local_operation(snapshot, "file.import.selected", mode);\n            require_local_operation(snapshot, "file.analyze_text", mode);\n            local_receipt_context();',
            'local_receipt_context();',
            1,
        )
        self.assertEqual(
            missing_folder_import_preflight_guards(unsafe),
            ["process_selected_folder:pre-picker-policy-or-receipt-order"],
        )

    def test_folder_import_does_not_accept_a_webview_path(self):
        source = """
        async fn process_selected_folder(selected_path: PathBuf) {
            register_active_task();
            get_selected_folder_capability_snapshot_for_task().await;
            require_local_operation(snapshot, "file.import.selected", mode);
            require_local_operation(snapshot, "file.analyze_text", mode);
            local_receipt_context();
            run_managed_task_registered();
            folder_import_capability_snapshot().await;
            blocking_pick_folder();
            folder_import_capability_snapshot().await;
            run_folder_read_preflight();
            collect_selected_folder();
        }
        async fn folder_import_capability_snapshot() {
            if folder_import_needs_model_runtime() {
                get_capability_snapshot_for_task().await;
            } else {
                get_selected_folder_capability_snapshot_for_task().await;
            }
        }
        fn folder_import_needs_model_runtime() -> bool { true }
        fn run_folder_read_preflight() {
            ensure_task_not_cancelled();
            require_local_operation(snapshot, "file.import.selected", mode);
            require_local_operation(snapshot, "file.analyze_text", mode);
            start_read();
        }
        """
        self.assertEqual(
            missing_folder_import_preflight_guards(source),
            ["process_selected_folder:webview-path-parameter"],
        )



class LocalChatPreflightOrderingTests(unittest.TestCase):
    SOURCE = """
        async fn execute_local_ai_task() {
            ollama::validate_chat_input(&model, &prompt)?;
            let started_at_unix_ms = SystemTime::now();
            register_active_task();
            reserve_execution_receipt_slot();
            let preflight = async {
                ensure_task_not_cancelled();
                get_capability_snapshot_for_task().await;
                ollama::list_models();
                MemoryReservation::acquire_queued().await;
                record_local_preflight_outcome();
            };
            LocalTaskEngine::execute_stream();
        }
    """

    def test_chat_input_is_rejected_before_task_registration_and_receipt_reservation(self):
        self.assertEqual(missing_chat_ipc_preflight_guards(self.SOURCE), [])
        late_validation = self.SOURCE.replace(
            "ollama::validate_chat_input(&model, &prompt)?;\n            let started_at_unix_ms = SystemTime::now();\n            register_active_task();",
            "let started_at_unix_ms = SystemTime::now();\n            register_active_task();\n            ollama::validate_chat_input(&model, &prompt)?;",
        )
        self.assertEqual(missing_chat_ipc_preflight_guards(late_validation), ["execute_local_ai_task"])

    def test_receipt_slot_precedes_local_discovery_and_queueing(self):
        late_receipt = self.SOURCE.replace(
            "reserve_execution_receipt_slot();\n            let preflight = async {",
            "let preflight = async {",
        ).replace(
            "            };\n            LocalTaskEngine::execute_stream();",
            "            };\n            reserve_execution_receipt_slot();\n            LocalTaskEngine::execute_stream();",
        )
        self.assertEqual(missing_chat_ipc_preflight_guards(late_receipt), ["execute_local_ai_task"])

    def test_preflight_outcome_must_be_recorded_before_inference(self):
        missing_receipt = self.SOURCE.replace("record_local_preflight_outcome();", "record_other_outcome();")
        self.assertEqual(missing_chat_ipc_preflight_guards(missing_receipt), ["execute_local_ai_task"])

    def test_chat_validator_in_comment_cannot_satisfy_executable_order(self):
        source = self.SOURCE.replace(
            "ollama::validate_chat_input(&model, &prompt)?;",
            "// ollama::validate_chat_input(&model, &prompt)?;",
        )
        self.assertEqual(missing_chat_ipc_preflight_guards(source), ["execute_local_ai_task"])


class LocalStateMutationReceiptOrderingTests(unittest.TestCase):
    def test_cache_mutations_reserve_receipt_before_transactional_writes(self):
        cache = """
        fn set_local_search_cache_settings() {
            with_local_state_receipt(|| {
                transaction_with_behavior();
                UPDATE cache_settings;
                DELETE FROM search_cache;
                DELETE FROM recent_searches;
                DELETE FROM approved_scopes;
            });
        }
        fn clear_local_search_cache() {
            confirm_native().await;
            if !approved { return; }
            with_local_state_receipt(|| {
                transaction_with_behavior();
                DELETE FROM search_cache;
                DELETE FROM recent_searches;
                DELETE FROM approved_scopes;
            });
        }
        """
        history = """
        fn set_task_history_enabled() {
            if enabled_value {
                confirm_native().await;
                if !approved { return; }
            }
            with_local_state_receipt(|| {
                migrate_plaintext_rows();
                UPDATE history_settings;
            });
        }
        fn delete_task_history() {
            confirm_native().await;
            if !approved { return; }
            with_local_state_receipt(|| { DELETE FROM task_history; });
        }
        fn clear_task_history() {
            confirm_native().await;
            if !approved { return; }
            with_local_state_receipt(|| { DELETE FROM task_history; });
        }
        """
        security = """
        fn set_cloud_budget_limit() {
            confirm_native().await;
            if !approved { return; }
            with_local_state_receipt(|| { set_cloud_budget_limit_db(); });
        }
        """
        self.assertEqual(missing_local_state_mutation_receipt_guards(cache, history, security), [])

    def test_cache_clear_without_receipt_is_rejected(self):
        cache = """
        fn set_local_search_cache_settings() {
            with_local_state_receipt(|| {
                transaction_with_behavior(); UPDATE cache_settings;
                DELETE FROM search_cache; DELETE FROM recent_searches; DELETE FROM approved_scopes;
            });
        }
        fn clear_local_search_cache() {
            confirm_native().await;
            if !approved { return; }
            transaction_with_behavior(); DELETE FROM search_cache;
            DELETE FROM recent_searches; DELETE FROM approved_scopes;
        }
        """
        history = """
        fn set_task_history_enabled() { if enabled_value { confirm_native().await; if !approved { return; } } with_local_state_receipt(|| { migrate_plaintext_rows(); UPDATE history_settings; }); }
        fn delete_task_history() { confirm_native().await; if !approved { return; } with_local_state_receipt(|| { DELETE FROM task_history; }); }
        fn clear_task_history() { confirm_native().await; if !approved { return; } with_local_state_receipt(|| { DELETE FROM task_history; }); }
        """
        security = """
        fn set_cloud_budget_limit() { confirm_native(); if !approved { return; } with_local_state_receipt(|| { set_cloud_budget_limit_db(); }); }
        """
        self.assertEqual(missing_local_state_mutation_receipt_guards(cache, history, security), ["clear_local_search_cache"])

    def test_cloud_budget_change_requires_consent_before_receipt_and_write(self):
        cache = """
        fn set_local_search_cache_settings() { with_local_state_receipt(|| { transaction_with_behavior(); UPDATE cache_settings; DELETE FROM search_cache; DELETE FROM recent_searches; DELETE FROM approved_scopes; }); }
        fn clear_local_search_cache() { confirm_native().await; if !approved { return; } with_local_state_receipt(|| { transaction_with_behavior(); DELETE FROM search_cache; DELETE FROM recent_searches; DELETE FROM approved_scopes; }); }
        """
        history = """
        fn set_task_history_enabled() { if enabled_value { confirm_native().await; if !approved { return; } } with_local_state_receipt(|| { migrate_plaintext_rows(); UPDATE history_settings; }); }
        fn delete_task_history() { confirm_native().await; if !approved { return; } with_local_state_receipt(|| { DELETE FROM task_history; }); }
        fn clear_task_history() { confirm_native().await; if !approved { return; } with_local_state_receipt(|| { DELETE FROM task_history; }); }
        """
        security = """
        fn set_cloud_budget_limit() { with_local_state_receipt(|| { confirm_native(); set_cloud_budget_limit_db(); }); }
        """
        self.assertEqual(missing_local_state_mutation_receipt_guards(cache, history, security), ["set_cloud_budget_limit"])

    def test_history_enable_requires_native_consent_before_receipt_and_migration(self):
        cache = """
        fn set_local_search_cache_settings() { with_local_state_receipt(|| { transaction_with_behavior(); UPDATE cache_settings; DELETE FROM search_cache; DELETE FROM recent_searches; DELETE FROM approved_scopes; }); }
        fn clear_local_search_cache() { confirm_native().await; if !approved { return; } with_local_state_receipt(|| { transaction_with_behavior(); DELETE FROM search_cache; DELETE FROM recent_searches; DELETE FROM approved_scopes; }); }
        """
        history = """
        fn set_task_history_enabled() {
            if enabled_value {
                confirm_native().await;
                if !approved { return; }
            }
            with_local_state_receipt(|| {
                migrate_plaintext_rows();
                UPDATE history_settings;
            });
        }
        fn delete_task_history() { confirm_native().await; if !approved { return; } with_local_state_receipt(|| { DELETE FROM task_history; }); }
        fn clear_task_history() { confirm_native().await; if !approved { return; } with_local_state_receipt(|| { DELETE FROM task_history; }); }
        """
        security = """
        fn set_cloud_budget_limit() {
            confirm_native().await;
            if !approved { return; }
            with_local_state_receipt(|| { set_cloud_budget_limit_db(); });
        }
        """
        self.assertEqual(missing_local_state_mutation_receipt_guards(cache, history, security), [])
        consent_after_receipt = history.replace(
            "if enabled_value {\n                confirm_native().await;",
            "if enabled_value {\n                with_local_state_receipt(); confirm_native().await;",
        )
        self.assertEqual(
            missing_local_state_mutation_receipt_guards(cache, consent_after_receipt, security),
            ["set_task_history_enabled"],
        )
        without_consent = history.replace(
            "if enabled_value {\n                confirm_native().await;",
            "if enabled_value {\n                skip_confirmation();",
        )
        self.assertEqual(
            missing_local_state_mutation_receipt_guards(cache, without_consent, security),
            ["set_task_history_enabled"],
        )

class HistoryDestructiveConfirmationOrderingTests(unittest.TestCase):
    GUARDED_SOURCE = """
        async fn delete_task_history() {
            if entry_id <= 0 { return Err("invalid".into()); }
            let approved = native_consent::confirm_native().await;
            if !approved { return Err("declined".into()); }
            with_local_state_receipt(|| {
                let db = open(&app)?;
                db.execute("DELETE FROM task_history WHERE id=?1", params![entry_id])?;
            });
        }
        async fn clear_task_history() {
            let approved = native_consent::confirm_native().await;
            if !approved { return Err("declined".into()); }
            with_local_state_receipt(|| {
                let db = open(&app)?;
                db.execute("DELETE FROM task_history", [])?;
            });
        }
    """

    def test_both_destructive_commands_confirm_before_receipt_and_sqlite(self):
        self.assertEqual(
            missing_history_destructive_confirmation_guards(self.GUARDED_SOURCE),
            [],
        )

    def test_receipt_before_confirmation_is_rejected(self):
        source = self.GUARDED_SOURCE.replace(
            "            let approved = native_consent::confirm_native().await;",
            "            with_local_state_receipt();\n            let approved = native_consent::confirm_native().await;",
        )
        self.assertEqual(
            missing_history_destructive_confirmation_guards(source),
            ["clear_task_history", "delete_task_history"],
        )

    def test_missing_decline_gate_is_rejected(self):
        source = self.GUARDED_SOURCE.replace(
            '            if !approved { return Err("declined".into()); }',
            "",
        )
        self.assertEqual(
            missing_history_destructive_confirmation_guards(source),
            ["clear_task_history", "delete_task_history"],
        )

    def test_delete_identifier_validation_must_precede_confirmation(self):
        source = self.GUARDED_SOURCE.replace(
            '            if entry_id <= 0 { return Err("invalid".into()); }\n',
            "",
        )
        self.assertEqual(
            missing_history_destructive_confirmation_guards(source),
            ["delete_task_history"],
        )


class HistoryEnableConditionalConsentTests(unittest.TestCase):
    GUARDED_SOURCE = """
        fn set_task_history_enabled() {
            if enabled_value {
                native_consent::confirm_native().await;
                if !approved {
                    return Err("declined".into());
                }
            }
            with_local_state_receipt(|| {
                migrate_plaintext_rows();
                UPDATE history_settings;
            });
        }
    """

    def test_native_confirmation_is_inside_enable_branch_before_receipt(self):
        self.assertEqual(
            missing_history_enable_confirmation_guards(self.GUARDED_SOURCE),
            [],
        )

    def test_unconditional_confirmation_does_not_satisfy_enable_branch(self):
        source = self.GUARDED_SOURCE.replace(
            "            if enabled_value {\n                native_consent::confirm_native().await;\n                if !approved {\n                    return Err(\"declined\".into());\n                }\n            }",
            "            native_consent::confirm_native().await;\n            if enabled_value {\n                if !approved { return Err(\"declined\".into()); }\n            }",
        )
        self.assertEqual(
            missing_history_enable_confirmation_guards(source),
            ["set_task_history_enabled"],
        )

    def test_receipt_inside_enable_branch_before_consent_is_rejected(self):
        source = self.GUARDED_SOURCE.replace(
            "                native_consent::confirm_native().await;",
            "                with_local_state_receipt();\n                native_consent::confirm_native().await;",
        )
        self.assertEqual(
            missing_history_enable_confirmation_guards(source),
            ["set_task_history_enabled"],
        )

    def test_missing_decline_path_is_rejected(self):
        source = self.GUARDED_SOURCE.replace(
            '                if !approved {\n                    return Err("declined".into());\n                }',
            "",
        )
        self.assertEqual(
            missing_history_enable_confirmation_guards(source),
            ["set_task_history_enabled"],
        )


class NativeCommandSecurityMapParserTests(unittest.TestCase):
    def test_square_bracket_in_line_comment_does_not_truncate_handler(self):
        source = """tauri::generate_handler![
            alpha,
            // A comment with a fake close bracket: ]
            beta,
        ];
        #[cfg(feature = "peer-preview")]
        let builder = builder.invoke_handler(ujani_invoke_handler!(
            peer::one,
            // A fake close parenthesis: )
            peer::two,
        ));
        """
        default, peer = registered_commands(source)
        self.assertEqual(default, ["alpha", "beta"])
        self.assertEqual(peer, ["peer::one", "peer::two"])

    def test_delimiters_inside_nested_block_comments_and_strings_are_ignored(self):
        source = 'call(["text ] )", /* outer ] /* nested ) */ still ] */ item])'
        opening = source.index("(")
        closing = find_matching_delimiter(source, opening, "(", ")")
        self.assertEqual(source[closing], ")")
        self.assertEqual(closing, len(source) - 1)

    def test_comment_markers_inside_line_comments_do_not_hide_commands(self):
        source = """alpha,
            // The text /* is not a block comment opener here: beta::hidden
            beta,
            /* outer comment
               /* nested comment with gamma::hidden */
               still a comment
            */
            gamma,
        """
        self.assertEqual(command_tokens(source), ["alpha", "beta", "gamma"])

    def test_commands_inside_strings_and_raw_strings_are_ignored(self):
        source = 'alpha, "fake::command", r#"other::fake"#, beta'
        self.assertEqual(command_tokens(source), ["alpha", "beta"])

    def test_character_literals_are_masked_without_masking_lifetimes(self):
        source = """
        fn unrelated() {
            let quote = '"';
        }
        fn guarded<'a>(value: &'a str) {
            if !debug_demo_commands_enabled() { return; }
            let _ = value;
        }
        """
        cleaned = __import__("check_native_command_security_map").strip_rust_noncode(source)
        self.assertNotIn('"', cleaned)
        self.assertIn("&'a str", cleaned)
        self.assertEqual(
            missing_demo_command_guards(
                source + """
                fn list_local_models() { if !debug_demo_commands_enabled() { return; } }
                fn run_local_model_task() { if !debug_demo_commands_enabled() { return; } }
                """
            ),
            ["run_local_task"],
        )

    def test_unterminated_comment_fails_closed(self):
        with self.assertRaises(ValueError):
            find_matching_delimiter("call(/* never closes", 4, "(", ")")

    def test_commented_fake_function_cannot_mask_unguarded_command(self):
        source = """
        // fn run_local_task() {
        //     if !debug_demo_commands_enabled() { return; }
        // }
        fn run_local_task() {
            return;
        }
        """
        self.assertEqual(missing_demo_command_guards(source), [
            "list_local_models",
            "run_local_model_task",
            "run_local_task",
        ])

    def test_each_demo_command_guard_is_checked_independently(self):
        source = """
        fn list_local_models() {
            if !debug_demo_commands_enabled() { return; }
        }
        fn run_local_model_task() {
            if !debug_demo_commands_enabled() { return; }
        }
        fn run_local_task() {
            if !debug_demo_commands_enabled() { return; }
        }
        """
        self.assertEqual(missing_demo_command_guards(source), [])

        for name in ("list_local_models", "run_local_model_task", "run_local_task"):
            guarded = (
                f"        fn {name}() {{\n"
                "            if !debug_demo_commands_enabled() { return; }\n"
                "        }"
            )
            unguarded = f"fn {name}() {{ return; }}"
            altered = source.replace(guarded, unguarded)
            self.assertNotEqual(altered, source, f"test fixture did not remove {name} guard")
            self.assertEqual(missing_demo_command_guards(altered), [name])


    def test_selected_document_authorizes_each_requested_operation_before_receipt_and_dispatch(self):
        source = """
        fn process_selected_document() {
            require_local_operation(&snapshot, "file.analyze_text", &mode)?;
            require_local_operation(&snapshot, "document.summarize", &mode)?;
            if translation_language.is_some() {
                require_local_operation(&snapshot, "translate.text", &mode)?;
            }
            let receipt = local_document_receipt_context();
            run_managed_task_registered();
        }
        """
        self.assertEqual(missing_selected_document_operation_policy_guards(source), [])

        missing_analysis = source.replace(
            '            require_local_operation(&snapshot, "file.analyze_text", &mode)?;\n',
            "",
            1,
        )
        self.assertTrue(missing_selected_document_operation_policy_guards(missing_analysis))

        missing_translation = source.replace(
            '                require_local_operation(&snapshot, "translate.text", &mode)?;\n',
            "",
            1,
        )
        self.assertTrue(missing_selected_document_operation_policy_guards(missing_translation))

        late_translation = source.replace(
            '            if translation_language.is_some() {\n'
            '                require_local_operation(&snapshot, "translate.text", &mode)?;\n'
            '            }\n'
            '            let receipt = local_document_receipt_context();',
            '            let receipt = local_document_receipt_context();\n'
            '            if translation_language.is_some() {\n'
            '                require_local_operation(&snapshot, "translate.text", &mode)?;\n'
            '            }',
        )
        self.assertTrue(missing_selected_document_operation_policy_guards(late_translation))

    def test_selected_file_metadata_commands_must_use_the_core_validators(self):
        source = """
        fn analyze_text_file() {
            LocalTaskEngine::analyze_text(file_name, content)
        }
        fn inspect_image_file() {
            LocalTaskEngine::inspect_image(file_name, data, file_size_bytes)
        }
        """
        self.assertEqual(missing_file_metadata_guards(source), [])
        altered = source.replace("LocalTaskEngine::inspect_image", "Ok")
        self.assertEqual(missing_file_metadata_guards(altered), ["inspect_image_file"])


    def test_history_listing_maintenance_is_receipt_wrapped(self):
        source = """
        async fn list_task_history() -> Result<(), String> {
            tauri::async_runtime::spawn_blocking(move || list_task_history_blocking(&app))
                .await
                .map_err(|error| error.to_string())?
        }
        fn list_task_history_blocking(app: &AppHandle) -> Result<(), String> {
            with_local_state_receipt(
                app,
                "history.entry.list",
                b"history.entry.list-maintenance.v1",
                || {
                    migrate_plaintext_rows(&db, &key)?;
                    db.execute("DELETE FROM task_history WHERE created_at < ?1", [])?;
                    let entries = list_secure(&db, &key)?;
                    let output_metadata = serde_json::to_vec(&entries.len())?;
                    Ok((entries, output_metadata))
                },
            )
        }
        """
        self.assertEqual(missing_history_listing_receipt_guards(source), [])
        unwrapped = source.replace("with_local_state_receipt(", "execute_without_receipt(")
        self.assertEqual(missing_history_listing_receipt_guards(unwrapped), ["list_task_history"])
        content_bearing = source.replace("serde_json::to_vec(&entries.len())", "serde_json::to_vec(&entries)")
        self.assertEqual(missing_history_listing_receipt_guards(content_bearing), ["list_task_history"])
        inline = source.replace("spawn_blocking(move || list_task_history_blocking(&app))", "list_task_history_blocking(&app)")
        self.assertEqual(missing_history_listing_receipt_guards(inline), ["list_task_history"])

    def test_history_receipt_is_metadata_only_and_validation_precedes_reservation(self):
        source = """
        fn save_task_history() {
            validate_history_values(prompt, output, mode, model, kind)?;
            let input = history_receipt_metadata(mode, model, kind, prompt.len(), output.len())?;
            with_local_state_receipt(input);
        }
        fn history_receipt_metadata(
            mode: &str, model: &str, kind: &str,
            prompt_bytes: usize, output_bytes: usize,
        ) {
            serde_json::to_vec(&(mode, model, kind, prompt_bytes, output_bytes))
        }
        """
        self.assertEqual(missing_history_receipt_guards(source), [])
        late_validation = source.replace("validate_history_values", "sha256_hex")
        self.assertEqual(missing_history_receipt_guards(late_validation), ["save_task_history"])
        content_bearing_metadata = source.replace("prompt_bytes", "prompt")
        self.assertEqual(missing_history_receipt_guards(content_bearing_metadata), ["history_receipt_metadata"])



    def test_document_workflow_policy_wrapper_delegates_each_stage_to_shared_local_policy(self):
        source = """
        fn require_document_workflow_operations() {
            authorize_document_workflow_operations(|operation_id| {
                require_local_operation(snapshot, operation_id, mode)
            });
        }
        """
        self.assertEqual(missing_document_workflow_stage_policy_guards(source), [])
        missing_delegate = source.replace(
            "require_local_operation(snapshot, operation_id, mode)",
            "Ok(())",
        )
        self.assertEqual(
            missing_document_workflow_stage_policy_guards(missing_delegate),
            ["require_document_workflow_operations:must-authorize-each-stage-with-local-operation-policy"],
        )

    def test_document_ipc_preflight_precedes_registration_runtime_and_decode(self):
        source = """
        fn execute_document_workflow() {
            task_engine::validate_document_request(file_name, content, mode)?;
            register_active_task();
            get_capability_snapshot_for_task();
            require_document_workflow_operations();
            dispatch_document_workflow_after_preflight();
        }
        fn require_document_workflow_operations() {
            authorize_document_workflow_operations(|operation_id| {
                require_local_operation(snapshot, operation_id, mode)
            });
        }
        fn process_selected_document() {
            task_engine::validate_document_request(file_name, content, mode)?;
            register_active_task();
            get_capability_snapshot_for_task();
            require_local_operation();
            run_managed_task_registered();
        }
        fn process_selected_pdf() {
            task_engine::validate_pdf_metadata(file_name, mode)?;
            validate_bounded_pdf_encoded_length(data_base64, MAX_PDF_UPLOAD_BYTES)?;
            register_active_task();
            get_capability_snapshot_for_task();
            require_local_operation();
            decode_pdf_upload_off_thread();
            run_managed_task_registered();
        }
        fn summarize_selected_text() {
            task_engine::validate_summarize_input(file_name, content, mode)?;
            register_active_task();
            get_capability_snapshot_for_task();
            require_local_operation();
            run_managed_task_registered();
        }
        fn translate_text_local() {
            task_engine::validate_translation_input(text, target_language, mode)?;
            register_active_task();
            get_capability_snapshot_for_task();
            require_local_operation();
            run_managed_task_registered();
        }
        """
        self.assertEqual(missing_document_ipc_preflight_guards(source), [])
        late_pdf_check = source.replace(
            "task_engine::validate_pdf_metadata(file_name, mode)?;\n            validate_bounded_pdf_encoded_length(data_base64, MAX_PDF_UPLOAD_BYTES)?;\n            register_active_task();",
            "validate_bounded_pdf_encoded_length(data_base64, MAX_PDF_UPLOAD_BYTES)?;\n            register_active_task();\n            task_engine::validate_pdf_metadata(file_name, mode)?;",
        )
        self.assertEqual(
            missing_document_ipc_preflight_guards(late_pdf_check),
            ["process_selected_pdf"],
        )

        missing_policy_gate = source.replace("            require_document_workflow_operations();\n", "", 1)
        self.assertEqual(
            missing_document_ipc_preflight_guards(missing_policy_gate),
            ["execute_document_workflow"],
        )

        late_policy_gate = source.replace(
            "            require_local_operation();\n            decode_pdf_upload_off_thread();",
            "            decode_pdf_upload_off_thread();\n            require_local_operation();",
        )
        self.assertEqual(
            missing_document_ipc_preflight_guards(late_policy_gate),
            ["process_selected_pdf"],
        )


    def test_selected_file_metadata_commands_must_use_the_core_validators(self):
        source = """
        fn analyze_text_file() {
            LocalTaskEngine::analyze_text(file_name, content)
        }
        fn inspect_image_file() {
            LocalTaskEngine::inspect_image(file_name, data, file_size_bytes)
        }
        """
        self.assertEqual(missing_file_metadata_guards(source), [])
        altered = source.replace("LocalTaskEngine::inspect_image", "Ok")
        self.assertEqual(missing_file_metadata_guards(altered), ["inspect_image_file"])


    def test_missing_history_key_does_not_get_silently_replaced(self):
        source = """
        fn history_has_rows(db) {}
        fn history_key_was_initialized(db) {}
        fn mark_history_key_initialized(db) {}
        fn history_has_encrypted_rows(db) {}
        fn missing_history_key_error(has_rows, key_was_initialized, has_encrypted_rows) {}
        fn history_key(db) {
            let has_rows = history_has_rows(db)?;
            let key_was_initialized = history_key_was_initialized(db)?;
            let has_encrypted_rows = history_has_encrypted_rows(db)?;
            if let Some(message) = missing_history_key_error(has_rows, key_was_initialized, has_encrypted_rows) {
                return Err(message.into());
            }
            entry.set_password(encoded.as_str())?;
            mark_history_key_initialized(db)?;
        }
        fn call_sites() {
            history_key(&db)?;
            history_key(&db)?;
            history_key(&db)?;
        }
        """
        self.assertEqual(missing_history_key_recovery_guards(source), [])
        unsafe = source.replace(
            "if let Some(message) = missing_history_key_error(has_rows, key_was_initialized, has_encrypted_rows) {\n                return Err(message.into());\n            }\n            entry.set_password(encoded.as_str())?;",
            "entry.set_password(encoded.as_str())?;\n            if let Some(message) = missing_history_key_error(has_rows, key_was_initialized, has_encrypted_rows) {\n                return Err(message.into());\n            }",
        )
        self.assertNotEqual(unsafe, source)
        self.assertEqual(missing_history_key_recovery_guards(unsafe), ["history_key"])


class NativeCommandManifestEnumTests(unittest.TestCase):
    def test_known_read_only_mapping_is_accepted(self):
        entry = {
            "classification": "read_only_local",
            "receipt": "none-read-only",
            "status": "source-mapped; full review pending",
        }
        self.assertEqual(manifest_entry_errors("default_commands", "get_capability_snapshot", entry), [])

    def test_unknown_classification_and_receipt_are_rejected(self):
        entry = {
            "classification": "admin_magic",
            "receipt": "optional-maybe",
            "status": "source-mapped; full review pending",
        }
        errors = manifest_entry_errors("default_commands", "x", entry)
        self.assertTrue(any("unknown classification" in error for error in errors))
        self.assertTrue(any("unknown receipt state" in error for error in errors))

    def test_mutating_command_cannot_claim_no_receipt(self):
        entry = {
            "classification": "persistent_local_mutation",
            "receipt": "none-read-only",
            "status": "source-mapped; full review pending",
        }
        errors = manifest_entry_errors("default_commands", "clear_state", entry)
        self.assertTrue(any("mutating command cannot" in error for error in errors))


    def test_external_transfer_and_execution_commands_cannot_claim_no_receipt(self):
        for classification in (
            "external_data_transfer",
            "task_control",
            "local_model_execution",
            "local_tool_execution",
            "local_document_execution",
            "local_image_execution",
            "selected_folder_read_and_local_execution",
        ):
            with self.subTest(classification=classification):
                entry = {
                    "classification": classification,
                    "receipt": "none-read-only",
                    "status": "source-mapped; full review pending",
                }
                errors = manifest_entry_errors("default_commands", "unsafe", entry)
                self.assertTrue(any("mutating command cannot be classified as read-only/no-receipt" in error for error in errors))

    def test_external_transfer_requires_native_consent_and_approval_before_dispatch(self):
        entry = {
            "classification": "external_data_transfer",
            "receipt": "metadata-outcome-receipt",
            "status": "review pending",
            "consent": "Explicit native consent is required for this task.",
            "boundary": "Require approval before network dispatch.",
        }
        self.assertEqual(manifest_entry_errors("default_commands", "cloud_task", entry), [])

        entry["consent"] = "Consent is implicit."
        errors = manifest_entry_errors("default_commands", "cloud_task", entry)
        self.assertTrue(any("native consent and approval before dispatch" in error for error in errors))

        entry["consent"] = "Explicit native consent is required."
        entry["boundary"] = "Network dispatch follows policy checks."
        errors = manifest_entry_errors("default_commands", "cloud_task", entry)
        self.assertTrue(any("native consent and approval before dispatch" in error for error in errors))

        entry["consent"] = None
        errors = manifest_entry_errors("default_commands", "cloud_task", entry)
        self.assertTrue(any("native consent and approval before dispatch" in error for error in errors))

    def test_peer_preview_commands_must_keep_their_feature_gate_label(self):
        entry = {
            "classification": "peer_trust_mutation",
            "receipt": "metadata-outcome-receipt",
            "status": "full review pending",
        }
        errors = manifest_entry_errors("peer_preview_commands", "enroll", entry)
        self.assertTrue(any("peer-preview-only status" in error for error in errors))

    def test_default_command_cannot_be_mislabelled_peer_preview_only(self):
        entry = {
            "classification": "read_only_local",
            "receipt": "none-read-only",
            "status": "peer-preview only; full review pending",
        }
        errors = manifest_entry_errors("default_commands", "x", entry)
        self.assertTrue(any("cannot be labelled peer-preview only" in error for error in errors))


class HistoryDeleteInputValidationTests(unittest.TestCase):
    def test_invalid_entry_id_is_rejected_before_receipt(self):
        source = """
        fn delete_task_history(entry_id) {
            if entry_id <= 0 {
                return Err("Invalid history entry identifier.".into());
            }
            with_local_state_receipt();
            DELETE FROM task_history;
        }
        """
        self.assertEqual(missing_history_delete_input_guards(source), [])

    def test_validation_after_receipt_or_missing_rejection_fails(self):
        source = """
        fn delete_task_history(entry_id) {
            with_local_state_receipt();
            if entry_id <= 0 {
                return Err("Invalid history entry identifier.".into());
            }
            DELETE FROM task_history;
        }
        """
        self.assertEqual(missing_history_delete_input_guards(source), ["delete_task_history"])
        no_message = source.replace("Invalid history entry identifier.", "bad input")
        self.assertEqual(missing_history_delete_input_guards(no_message), ["delete_task_history"])



class SelectedFolderImportSecurityOrderTests(unittest.TestCase):
    SOURCE = """
        fn run_folder_read_preflight(token, snapshot, mode, ollama_available, start_read) {
            ensure_task_not_cancelled(token)?;
            require_local_operation(snapshot, "file.import.selected", mode)?;
            require_local_operation(snapshot, "file.analyze_text", mode)?;
            if ollama_available {
                require_local_operation(snapshot, "document.summarize", mode)?;
            }
            ensure_task_not_cancelled(token)?;
            start_read()
        }

        fn folder_import_needs_model_runtime(model: &str) -> bool {
            !model.trim().is_empty()
        }

        async fn folder_import_capability_snapshot(token, model) {
            if folder_import_needs_model_runtime(model) {
                get_capability_snapshot_for_task(token).await
            } else {
                get_selected_folder_capability_snapshot_for_task(token).await
            }
        }

        async fn process_selected_folder(app, control, task_id, mode, model) {
            validate_optional_model_identifier(&model)?;
            register_active_task(&control, &task_id)?;
            let initial_snapshot = get_selected_folder_capability_snapshot_for_task(&task_token).await?;
            require_local_operation(&initial_snapshot, "file.import.selected", &mode)?;
            require_local_operation(&initial_snapshot, "file.analyze_text", &mode)?;
            let receipt = local_receipt_context("folder.import", "analysis-only", &[])?;
            run_managed_task_registered(app, task_id, receipt, async move {
                let capability_snapshot = folder_import_capability_snapshot(&operation_token, &operation_model).await?;
                require_local_operation(&capability_snapshot, "file.import.selected", &operation_mode)?;
                require_local_operation(&capability_snapshot, "file.analyze_text", &operation_mode)?;
                blocking_pick_folder();
                let selected = await_selected_folder_picker(&operation_token, picker).await??;
                let Some(folder) = selected else { return Ok(cancelled_result()); };
                let fresh_capability_snapshot = folder_import_capability_snapshot(&operation_token, &operation_model).await?;
                run_folder_read_preflight(&operation_token, Ok(&fresh_capability_snapshot), &operation_mode, false, || {
                    collect_selected_folder(&folder, &operation_token)
                })?;
            });
        }
    """

    def test_folder_import_has_distinct_pre_picker_and_post_picker_gate_and_early_receipt(self):
        self.assertEqual(missing_folder_import_preflight_guards(self.SOURCE), [])

    def test_analysis_permission_alone_does_not_authorize_folder_import(self):
        source = self.SOURCE.replace(
            'require_local_operation(&initial_snapshot, "file.import.selected", &mode)?;',
            "",
            1,
        )
        self.assertEqual(
            missing_folder_import_preflight_guards(source),
            ["process_selected_folder:pre-picker-policy-or-receipt-order"],
        )

    def test_receipt_context_must_precede_picker_and_file_read(self):
        source = self.SOURCE.replace(
            'let receipt = local_receipt_context("folder.import", "analysis-only", &[])?;',
            "",
        )
        self.assertEqual(
            missing_folder_import_preflight_guards(source),
            ["process_selected_folder:pre-picker-policy-or-receipt-order"],
        )

    def test_runtime_snapshot_must_follow_receipt_reservation_and_precede_picker(self):
        source = self.SOURCE.replace(
            "let capability_snapshot = folder_import_capability_snapshot(&operation_token, &operation_model).await?;",
            "let capability_snapshot = Ok(snapshot);",
            1,
        )
        self.assertEqual(
            missing_folder_import_preflight_guards(source),
            ["process_selected_folder:post-receipt-runtime-preflight-order"],
        )

    def test_post_picker_gate_must_require_distinct_import_capability(self):
        source = self.SOURCE.replace(
            'require_local_operation(snapshot, "file.import.selected", mode)?;',
            "",
            1,
        )
        self.assertEqual(
            missing_folder_import_preflight_guards(source),
            ["run_folder_read_preflight:dedicated-lazy-import-gate"],
        )


class UpdaterPluginConsentTests(unittest.TestCase):
    def test_update_metadata_check_is_manual_and_install_is_separate(self):
        source = """
        async function checkWithTimeout() { return check({ timeout: 8_000 }); }
        async function checkForUpdates() { await checkWithTimeout(); }
        useEffect(() => {
            const onManualCheck = () => { void checkForUpdates(); };
            window.addEventListener("ujani-check-updates", onManualCheck);
            return () => window.removeEventListener("ujani-check-updates", onManualCheck);
        }, []);
        async function installUpdate() { await available.downloadAndInstall(); await relaunch(); }
        <button onClick={installUpdate} />
        """
        app_source = 'onClick={() => window.dispatchEvent(new Event("ujani-check-updates"))}'
        self.assertEqual(missing_update_network_consent_guards(source, app_source), [])

    def test_automatic_startup_check_is_rejected(self):
        source = """
        async function checkForUpdates() { await checkWithTimeout(); }
        useEffect(() => {
            const onManualCheck = () => { void checkForUpdates(); };
            window.addEventListener("ujani-check-updates", onManualCheck);
            const runInitialCheck = async () => { await checkWithTimeout(); };
            void runInitialCheck();
            return () => window.removeEventListener("ujani-check-updates", onManualCheck);
        }, []);
        async function installUpdate() { await available.downloadAndInstall(); await relaunch(); }
        <button onClick={installUpdate} />
        """
        app_source = 'onClick={() => window.dispatchEvent(new Event("ujani-check-updates"))}'
        self.assertTrue(missing_update_network_consent_guards(source, app_source))


    def test_update_event_must_be_dispatched_from_one_explicit_button(self):
        source = """
        async function checkWithTimeout() { return check({ timeout: 8_000 }); }
        async function checkForUpdates() { await checkWithTimeout(); }
        useEffect(() => {
            const onManualCheck = () => { void checkForUpdates(); };
            window.addEventListener("ujani-check-updates", onManualCheck);
            return () => window.removeEventListener("ujani-check-updates", onManualCheck);
        }, []);
        async function installUpdate() { await available.downloadAndInstall(); await relaunch(); }
        <button onClick={installUpdate} />
        """
        duplicate_trigger = 'onClick={() => window.dispatchEvent(new Event("ujani-check-updates"))} ' * 2
        self.assertTrue(missing_update_network_consent_guards(source, duplicate_trigger))

    def test_plugin_surfaces_must_be_mapped_and_receipt_gap_visible(self):
        manifest = {
            "plugin_surfaces": {
                "updater": {
                    "permission": "updater:default", "permission_file": "apps/desktop/src-tauri/capabilities/desktop-updater.json",
                    "caller": "UpdateNotice.tsx", "network_effect": "check", "network_consent": "manual",
                    "install_effect": "download and install", "install_consent": "separate click",
                    "receipt": "not-integrated", "status": "partial", "startup_network_check": False,
                },
                "process": {
                    "permission": "process:allow-restart", "permission_file": "apps/desktop/src-tauri/capabilities/default.json",
                    "caller": "UpdateNotice.tsx", "effects": "restart after install",
                    "receipt": "inherits update operation gap", "status": "partial",
                },
            }
        }
        self.assertEqual(plugin_surface_mapping_errors(manifest), [])
        manifest["plugin_surfaces"]["updater"]["startup_network_check"] = True
        self.assertTrue(plugin_surface_mapping_errors(manifest))


class PdfDecodeCancellationGuardTests(unittest.TestCase):
    def test_local_search_picker_wait_must_be_cancellation_aware(self):
        source = """
        async fn find_local_files() {
            let selected = run_selected_folder_preflight(&token, || blocking_pick_folder())?;
            let selected = await_selected_folder_picker(&token, selected, "cancelled", "picker failed").await??;
        }
        """
        self.assertEqual(missing_local_search_picker_cancellation_guard(source), [])
        unguarded = source.replace("await_selected_folder_picker(&token, selected, \"cancelled\", \"picker failed\").await??;", "selected.await??;")
        self.assertEqual(
            missing_local_search_picker_cancellation_guard(unguarded),
            ["find_local_files:picker-await-must-be-cancellation-aware"],
        )

    def test_pdf_decode_must_be_wrapped_in_cancellation_and_deadline(self):
        source = """
        async fn process_selected_pdf() {
            let token = registration.token.clone();
            get_capability_snapshot_for_task(&token).await?;
            let data = await_task_with_limits(
                &token,
                Duration::from_secs(30),
                "PDF upload decoding exceeded its 30-second time budget.",
                decode_pdf_upload_off_thread(app.clone(), task_id.clone(), data_base64),
            ).await?;
        }
        """
        self.assertEqual(missing_pdf_decode_cancellation_guards(source), [])
        unbounded = source.replace(
            "await_task_with_limits(\n                &token,\n                Duration::from_secs(30),\n                \"PDF upload decoding exceeded its 30-second time budget.\",\n                ",
            "",
        ).replace("            ).await?;", "            .await?;")
        self.assertEqual(
            missing_pdf_decode_cancellation_guards(unbounded),
            ["process_selected_pdf decode must use the bounded cancellation/deadline wrapper"],
        )


class NativeCommandManifestEnumTests(unittest.TestCase):
    def test_known_read_only_mapping_is_accepted(self):
        entry = {
            "classification": "read_only_local",
            "receipt": "none-read-only",
            "status": "source-mapped; full review pending",
        }
        self.assertEqual(manifest_entry_errors("default_commands", "get_capability_snapshot", entry), [])

    def test_unknown_classification_and_receipt_are_rejected(self):
        entry = {
            "classification": "admin_magic",
            "receipt": "optional-maybe",
            "status": "source-mapped; full review pending",
        }
        errors = manifest_entry_errors("default_commands", "x", entry)
        self.assertTrue(any("unknown classification" in error for error in errors))
        self.assertTrue(any("unknown receipt state" in error for error in errors))

    def test_mutating_command_cannot_claim_no_receipt(self):
        entry = {
            "classification": "persistent_local_mutation",
            "receipt": "none-read-only",
            "status": "source-mapped; full review pending",
        }
        errors = manifest_entry_errors("default_commands", "clear_state", entry)
        self.assertTrue(any("mutating command cannot" in error for error in errors))


    def test_external_transfer_and_execution_commands_cannot_claim_no_receipt(self):
        for classification in (
            "external_data_transfer",
            "task_control",
            "selected_folder_read_and_local_execution",
        ):
            with self.subTest(classification=classification):
                entry = {
                    "classification": classification,
                    "receipt": "none-read-only",
                    "status": "source-mapped; full review pending",
                }
                errors = manifest_entry_errors("default_commands", "unsafe", entry)
                self.assertTrue(any("mutating command cannot be classified as read-only/no-receipt" in error for error in errors))

    def test_external_transfer_requires_native_consent_and_approval_before_dispatch(self):
        entry = {
            "classification": "external_data_transfer",
            "receipt": "metadata-outcome-receipt",
            "status": "review pending",
            "consent": "Explicit native consent is required for this task.",
            "boundary": "Require approval before network dispatch.",
        }
        self.assertEqual(manifest_entry_errors("default_commands", "cloud_task", entry), [])

        entry["consent"] = "Consent is implicit."
        errors = manifest_entry_errors("default_commands", "cloud_task", entry)
        self.assertTrue(any("native consent and approval before dispatch" in error for error in errors))

        entry["consent"] = "Explicit native consent is required."
        entry["boundary"] = "Network dispatch follows policy checks."
        errors = manifest_entry_errors("default_commands", "cloud_task", entry)
        self.assertTrue(any("native consent and approval before dispatch" in error for error in errors))

        entry["consent"] = None
        errors = manifest_entry_errors("default_commands", "cloud_task", entry)
        self.assertTrue(any("native consent and approval before dispatch" in error for error in errors))

    def test_peer_preview_commands_must_keep_their_feature_gate_label(self):
        entry = {
            "classification": "peer_trust_mutation",
            "receipt": "metadata-outcome-receipt",
            "status": "full review pending",
        }
        errors = manifest_entry_errors("peer_preview_commands", "enroll", entry)
        self.assertTrue(any("peer-preview-only status" in error for error in errors))

    def test_default_command_cannot_be_mislabelled_peer_preview_only(self):
        entry = {
            "classification": "read_only_local",
            "receipt": "none-read-only",
            "status": "peer-preview only; full review pending",
        }
        errors = manifest_entry_errors("default_commands", "x", entry)
        self.assertTrue(any("cannot be labelled peer-preview only" in error for error in errors))


class HistoryDeleteInputValidationTests(unittest.TestCase):
    def test_invalid_entry_id_is_rejected_before_receipt(self):
        source = """
        fn delete_task_history(entry_id) {
            if entry_id <= 0 {
                return Err("Invalid history entry identifier.".into());
            }
            with_local_state_receipt();
            DELETE FROM task_history;
        }
        """
        self.assertEqual(missing_history_delete_input_guards(source), [])

    def test_validation_after_receipt_or_missing_rejection_fails(self):
        source = """
        fn delete_task_history(entry_id) {
            with_local_state_receipt();
            if entry_id <= 0 {
                return Err("Invalid history entry identifier.".into());
            }
            DELETE FROM task_history;
        }
        """
        self.assertEqual(missing_history_delete_input_guards(source), ["delete_task_history"])
        no_message = source.replace("Invalid history entry identifier.", "bad input")
        self.assertEqual(missing_history_delete_input_guards(no_message), ["delete_task_history"])


class UpdaterPluginConsentTests(unittest.TestCase):
    def test_update_metadata_check_is_manual_and_install_is_separate(self):
        source = """
        async function checkWithTimeout() { return check({ timeout: 8_000 }); }
        async function checkForUpdates() { await checkWithTimeout(); }
        useEffect(() => {
            const onManualCheck = () => { void checkForUpdates(); };
            window.addEventListener("ujani-check-updates", onManualCheck);
            return () => window.removeEventListener("ujani-check-updates", onManualCheck);
        }, []);
        async function installUpdate() { await available.downloadAndInstall(); await relaunch(); }
        <button onClick={installUpdate} />
        """
        app_source = 'onClick={() => window.dispatchEvent(new Event("ujani-check-updates"))}'
        self.assertEqual(missing_update_network_consent_guards(source, app_source), [])

    def test_automatic_startup_check_is_rejected(self):
        source = """
        async function checkForUpdates() { await checkWithTimeout(); }
        useEffect(() => {
            const onManualCheck = () => { void checkForUpdates(); };
            window.addEventListener("ujani-check-updates", onManualCheck);
            const runInitialCheck = async () => { await checkWithTimeout(); };
            void runInitialCheck();
            return () => window.removeEventListener("ujani-check-updates", onManualCheck);
        }, []);
        async function installUpdate() { await available.downloadAndInstall(); await relaunch(); }
        <button onClick={installUpdate} />
        """
        app_source = 'onClick={() => window.dispatchEvent(new Event("ujani-check-updates"))}'
        self.assertTrue(missing_update_network_consent_guards(source, app_source))


    def test_update_event_must_be_dispatched_from_one_explicit_button(self):
        source = """
        async function checkWithTimeout() { return check({ timeout: 8_000 }); }
        async function checkForUpdates() { await checkWithTimeout(); }
        useEffect(() => {
            const onManualCheck = () => { void checkForUpdates(); };
            window.addEventListener("ujani-check-updates", onManualCheck);
            return () => window.removeEventListener("ujani-check-updates", onManualCheck);
        }, []);
        async function installUpdate() { await available.downloadAndInstall(); await relaunch(); }
        <button onClick={installUpdate} />
        """
        duplicate_trigger = 'onClick={() => window.dispatchEvent(new Event("ujani-check-updates"))} ' * 2
        self.assertTrue(missing_update_network_consent_guards(source, duplicate_trigger))

    def test_plugin_surfaces_must_be_mapped_and_receipt_gap_visible(self):
        manifest = {
            "plugin_surfaces": {
                "updater": {
                    "permission": "updater:default", "permission_file": "apps/desktop/src-tauri/capabilities/desktop-updater.json",
                    "caller": "UpdateNotice.tsx", "network_effect": "check", "network_consent": "manual",
                    "install_effect": "download and install", "install_consent": "separate click",
                    "receipt": "not-integrated", "status": "partial", "startup_network_check": False,
                },
                "process": {
                    "permission": "process:allow-restart", "permission_file": "apps/desktop/src-tauri/capabilities/default.json",
                    "caller": "UpdateNotice.tsx", "effects": "restart after install",
                    "receipt": "inherits update operation gap", "status": "partial",
                },
            }
        }
        self.assertEqual(plugin_surface_mapping_errors(manifest), [])
        manifest["plugin_surfaces"]["updater"]["startup_network_check"] = True
        self.assertTrue(plugin_surface_mapping_errors(manifest))


class NativeCancellationCommandWiringTests(unittest.TestCase):
    SOURCE = """
        fn cancel_active_task(app, control, task_id) -> Result<bool, String> {
            let accepted = request_task_cancellation(&control, &task_id)?;
            Ok(acknowledge_accepted_cancellation(accepted, || {
                emit_task_progress(&app, &task_id, "cancel_requested", "Cancellation request accepted.", 0);
            }))
        }
    """

    def test_cancellation_acknowledgement_is_emitted_only_through_accepted_helper(self):
        self.assertEqual(missing_cancel_command_ack_guards(self.SOURCE), [])

    def test_handler_must_not_acknowledge_before_requesting_cancellation(self):
        source = self.SOURCE.replace(
            "let accepted = request_task_cancellation(&control, &task_id)?;\n            Ok(acknowledge_accepted_cancellation(accepted, || {",
            "let accepted = true;\n            acknowledge_accepted_cancellation(accepted, || {\n                request_task_cancellation(&control, &task_id)?;",
        )
        self.assertTrue(missing_cancel_command_ack_guards(source))

    def test_handler_must_not_emit_acknowledgement_outside_accepted_closure(self):
        source = self.SOURCE.replace(
            "acknowledge_accepted_cancellation(accepted, || {\n                emit_task_progress(&app, &task_id, \"cancel_requested\", \"Cancellation request accepted.\", 0);\n            })",
            "emit_task_progress(&app, &task_id, \"cancel_requested\", \"Cancellation request accepted.\", 0);\n            acknowledge_accepted_cancellation(accepted, || {})",
        )
        self.assertTrue(missing_cancel_command_ack_guards(source))



if __name__ == "__main__":
    unittest.main()
