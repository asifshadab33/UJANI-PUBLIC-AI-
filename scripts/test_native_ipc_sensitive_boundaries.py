"""Unit tests for the native IPC source-order guard's marker matching."""

import unittest

from check_native_ipc_sensitive_boundaries import (
    async_function_body,
    function_signature,
    generic_function_body,
    require_order,
    check_document_workflow_policy,
    check_selected_folder_preview_boundary,
    check_selected_folder_preflight_capabilities,
)


class FunctionSignatureTests(unittest.TestCase):
    def test_signature_extractor_preserves_real_parameters_not_body_text(self):
        source = r'''
            async fn process_selected_folder(app: App, mode: String) -> Result<(), String> {
                let message = "path: is ordinary body text";
                assert!(message.contains("path:"));
                Ok(())
            }
        '''
        signature = function_signature(source, "process_selected_folder")
        self.assertIn("app: App", signature)
        self.assertIn("mode: String", signature)
        self.assertNotIn("path:", signature)
        self.assertNotIn("message", signature)


class FunctionBodyExtractionTests(unittest.TestCase):
    def test_async_extractor_handles_nested_blocks_comments_and_brace_strings(self):
        source = r'''
            // async fn target() { this declaration is not code }
            async fn target() {
                let braces = "{ this is a string }";
                /* A comment with unmatched braces: } } { */
                if true {
                    let nested = "still inside the function";
                    assert!(!nested.is_empty());
                }
                let close_brace = '}';
                assert_eq!(close_brace, '}');
            }

            async fn following() {
                panic!("must not be included");
            }
        '''
        body = async_function_body(source, "target")
        self.assertIn("assert!(!nested.is_empty())", body)
        self.assertIn("let close_brace", body)
        self.assertNotIn("must not be included", body)
        self.assertNotIn("this declaration is not code", body)

    def test_generic_extractor_handles_nested_blocks_and_ignores_comment_markers(self):
        source = r'''
            // fn target<T>() { fake }
            fn target<T>(value: T) -> T {
                if true {
                    value
                } else {
                    panic!("not reached")
                }
            }
        '''
        body = generic_function_body(source, "target")
        self.assertIn("if true", body)
        self.assertIn("panic!", body)
        self.assertNotIn("fake", body)



class DocumentWorkflowPolicyTests(unittest.TestCase):
    SOURCE = """
        fn authorize_document_workflow_operations(translation_requested: bool, mut authorize: impl FnMut(&str) -> Result<(), String>) -> Result<(), String> {
            authorize("file.analyze_text")?;
            authorize("document.summarize")?;
            if translation_requested {
                authorize("translate.text")?;
            }
            Ok(())
        }

        fn document_workflow_task_graph(translation_requested: bool) -> TaskGraph {
            let mut nodes = vec!["file.analyze_text", "document.summarize"];
            if translation_requested {
                nodes.push("translate.text");
            }
            TaskGraph { nodes }
        }

        async fn execute_document_workflow() {
            require_local_document_workflow_mode(&mode)?;
            task_engine::validate_document_request(&request)?;
            validate_document_workflow_content(&content)?;
            register_active_task(&control, &task_id)?;
            get_capability_snapshot_for_task(&token).await?;
            require_document_workflow_operations(&snapshot, &mode, translation_language.is_some())?;
            document_workflow_task_graph(translation_language.is_some());
            plan_task_graph(&graph);
            local_document_receipt_context();
            run_managed_task_registered();
            LocalTaskEngine::process_document();
        }
    """

    def test_each_requested_document_stage_has_a_policy_gate_before_planning(self):
        check_document_workflow_policy(self.SOURCE)

    def test_missing_analysis_gate_is_rejected(self):
        source = self.SOURCE.replace('authorize("file.analyze_text")?;', "", 1)
        with self.assertRaisesRegex(ValueError, "file.analyze_text"):
            check_document_workflow_policy(source)

    def test_missing_translation_gate_is_rejected(self):
        source = self.SOURCE.replace('authorize("translate.text")?;', "", 1)
        with self.assertRaisesRegex(ValueError, "translate.text"):
            check_document_workflow_policy(source)

    def test_handler_cannot_move_stage_authorization_after_plan(self):
        source = self.SOURCE.replace(
            'require_document_workflow_operations(&snapshot, &mode, translation_language.is_some())?;\n            document_workflow_task_graph',
            'document_workflow_task_graph',
            1,
        ).replace(
            'plan_task_graph(&graph);',
            'plan_task_graph(&graph);\n            require_document_workflow_operations(&snapshot, &mode, translation_language.is_some())?;',
            1,
        )
        with self.assertRaisesRegex(ValueError, "missing or out of order"):
            check_document_workflow_policy(source)


class RequireOrderTests(unittest.TestCase):
    def test_repeated_marker_uses_distinct_sequential_occurrences(self):
        require_order(
            "folder import",
            "preflight before picker; picker; preflight after picker; traverse",
            ("preflight", "picker", "preflight", "traverse"),
        )

    def test_repeated_marker_fails_when_second_occurrence_is_missing(self):
        with self.assertRaisesRegex(ValueError, "missing or out of order"):
            require_order(
                "folder import",
                "preflight before picker; picker; traverse",
                ("preflight", "picker", "preflight", "traverse"),
            )

    def test_out_of_order_markers_fail(self):
        with self.assertRaisesRegex(ValueError, "missing or out of order"):
            require_order(
                "document workflow",
                "dispatch; consent; receipt",
                ("consent", "receipt", "dispatch"),
            )

    def test_single_occurrence_sequence_passes(self):
        require_order(
            "history",
            "validate; consent; receipt; write",
            ("validate", "consent", "receipt", "write"),
        )


class SelectedFolderPreviewBoundaryTests(unittest.TestCase):
    SOURCE = """
        pub async fn find_duplicate_files(
            app: AppHandle,
            control: State<'_, TaskControlState>,
            task_id: String,
        ) -> Result<DuplicateScanResult, String> {
            register_active_task(&control, &task_id)?;
            ensure_task_not_cancelled(&token)?;
            get_selected_folder_capability_snapshot_for_task(&token).await;
            run_selected_folder_preflight(&token, snapshot, &[\"file.duplicates.preview\"], picker);
            blocking_pick_folder();
            await_selected_folder_picker(&token).await;
            require_selected_folder(selected, \"cancelled\")?;
            if token.is_cancelled() { return Err(\"cancelled\".into()); }
            get_selected_folder_capability_snapshot_for_task(&token).await;
            run_selected_folder_preflight(&token, fresh_snapshot, &[\"file.duplicates.preview\"], scanner);
            scan_duplicates(&folder, &token)
        }
    """

    def check(self, source):
        check_selected_folder_preview_boundary(
            source,
            "find_duplicate_files",
            '"file.duplicates.preview"',
            "await_selected_folder_picker(",
            "scan_duplicates",
        )

    def test_requires_fresh_authorization_after_picker_before_scan(self):
        self.check(self.SOURCE)

    def test_rejects_missing_post_picker_authorization(self):
        source = self.SOURCE.replace(
            'get_selected_folder_capability_snapshot_for_task(&token).await;',
            'get_selected_folder_capability_snapshot_for_task(&token).await;',
            1,
        )
        marker = '            get_selected_folder_capability_snapshot_for_task(&token).await;'
        first = source.find(marker)
        second = source.find(marker, first + len(marker))
        source = source[:second] + source[second:].replace(marker, '            // post-picker authorization removed', 1)
        with self.assertRaisesRegex(ValueError, "missing or out of order"):
            self.check(source)

    def test_rejects_traversal_before_post_picker_authorization(self):
        source = self.SOURCE.replace(
            '            run_selected_folder_preflight(&token, fresh_snapshot, &[\"file.duplicates.preview\"], scanner);',
            '            scan_duplicates(&folder, &token);',
            1,
        )
        with self.assertRaisesRegex(ValueError, "missing or out of order"):
            self.check(source)

    def test_rejects_webview_supplied_path_parameter(self):
        source = self.SOURCE.replace(
            '            task_id: String,',
            '            task_id: String,\n            path: String,',
            1,
        )
        with self.assertRaisesRegex(ValueError, "webview-supplied filesystem paths are forbidden"):
            self.check(source)

    def test_rejects_capability_missing_from_post_picker_preflight(self):
        before, separator, after = self.SOURCE.rpartition("file.duplicates.preview")
        self.assertTrue(separator)
        source = before + after
        with self.assertRaisesRegex(ValueError, "after picker preflight does not request"):
            self.check(source)

    def test_rejects_wrong_capability_in_post_picker_preflight(self):
        before, separator, after = self.SOURCE.rpartition("file.duplicates.preview")
        self.assertTrue(separator)
        source = before + "file.other.preview" + after
        with self.assertRaisesRegex(ValueError, "after picker preflight does not request"):
            self.check(source)


class SelectedFolderPreflightArgumentTests(unittest.TestCase):
    BODY = r'''
        run_selected_folder_preflight(
            &token,
            snapshot.as_ref(),
            &["file.duplicates.preview"],
            picker,
        )?;
        await_selected_folder_picker(&token).await;
        let fresh_snapshot = get_selected_folder_capability_snapshot_for_task(&token).await;
        run_selected_folder_preflight(
            &token,
            fresh_snapshot.as_ref(),
            &["file.duplicates.preview"],
            scanner,
        )?;
    '''

    def test_both_preflights_request_the_operation_capability(self):
        check_selected_folder_preflight_capabilities(
            self.BODY, "find_duplicate_files", '"file.duplicates.preview"',
        )

    def test_missing_post_picker_capability_is_rejected(self):
        source = self.BODY.replace(
            'fresh_snapshot.as_ref(),\n            &["file.duplicates.preview"]',
            'fresh_snapshot.as_ref(),\n            &[]',
            1,
        )
        with self.assertRaisesRegex(ValueError, "after picker preflight does not request"):
            check_selected_folder_preflight_capabilities(
                source, "find_duplicate_files", '"file.duplicates.preview"',
            )

    def test_wrong_post_picker_capability_is_rejected(self):
        source = self.BODY.replace(
            'fresh_snapshot.as_ref(),\n            &["file.duplicates.preview"]',
            'fresh_snapshot.as_ref(),\n            &["file.other.preview"]',
            1,
        )
        with self.assertRaisesRegex(ValueError, "after picker preflight does not request"):
            check_selected_folder_preflight_capabilities(
                source, "find_duplicate_files", '"file.duplicates.preview"',
            )


class SelectedFolderInputValidationTests(unittest.TestCase):
    CASES = (
        (
            "find_large_files",
            "min_size_bytes: u64",
            "if !(MIN_THRESHOLD_BYTES..=MAX_THRESHOLD_BYTES).contains(&min_size_bytes)",
            '"file.large_files.preview"',
            "scan_large_files(&folder",
        ),
        (
            "find_recent_files",
            "days: u32",
            "validate_recent_file_window(days)?",
            '"file.recent.preview"',
            "scan_recent_files(&folder",
        ),
    )

    def source_for(self, command, parameter, validation, capability, scanner):
        return f"""
            pub async fn {command}(task_id: String, {parameter}) {{
                {validation};
                register_active_task(&control, &task_id)?;
                ensure_task_not_cancelled(&token)?;
                get_selected_folder_capability_snapshot_for_task(&token).await;
                run_selected_folder_preflight(&token, snapshot, &[{capability}], picker);
                blocking_pick_folder();
                await_selected_folder_picker(&token).await;
                require_selected_folder(selected, "cancelled")?;
                if token.is_cancelled() {{ return Err("cancelled".into()); }}
                get_selected_folder_capability_snapshot_for_task(&token).await;
                run_selected_folder_preflight(&token, fresh_snapshot, &[{capability}], scanner);
                {scanner}(&folder, &token)
            }}
        """

    def check_case(self, source, command, validation, capability, scanner):
        check_selected_folder_preview_boundary(
            source,
            command,
            capability,
            "await_selected_folder_picker(",
            scanner,
            validation,
        )

    def test_large_and_recent_inputs_are_validated_before_task_registration(self):
        for command, parameter, validation, capability, scanner in self.CASES:
            with self.subTest(command=command):
                self.check_case(
                    self.source_for(command, parameter, validation, capability, scanner),
                    command, validation, capability, scanner,
                )

    def test_missing_large_or_recent_input_validation_is_rejected(self):
        for command, parameter, validation, capability, scanner in self.CASES:
            with self.subTest(command=command):
                source = self.source_for(command, parameter, validation, capability, scanner)
                source = source.replace(validation + ";", "// validation removed", 1)
                with self.assertRaisesRegex(ValueError, "missing or out of order"):
                    self.check_case(source, command, validation, capability, scanner)

    def test_large_or_recent_validation_after_registration_is_rejected(self):
        for command, parameter, validation, capability, scanner in self.CASES:
            with self.subTest(command=command):
                source = self.source_for(command, parameter, validation, capability, scanner)
                source = source.replace(
                    validation + ";\n                register_active_task",
                    "register_active_task",
                    1,
                ).replace(
                    "register_active_task(&control, &task_id)?;",
                    "register_active_task(&control, &task_id)?;\n                " + validation + ";",
                    1,
                )
                with self.assertRaisesRegex(ValueError, "missing or out of order"):
                    self.check_case(source, command, validation, capability, scanner)



if __name__ == "__main__":
    unittest.main()

if __name__ == "__main__":
    unittest.main()

class SelectedFolderPreflightCommentTests(unittest.TestCase):
    CAPABILITY = '"file.duplicates.preview"'

    def test_comment_cannot_supply_fresh_snapshot_identifier(self):
        body = (
            'run_selected_folder_preflight(&token, snapshot, &["file.duplicates.preview"], picker);\\n'
            'run_selected_folder_preflight(&token, stale_snapshot, &["file.duplicates.preview"], scanner '
            '/* fresh_snapshot */);'
        )
        with self.assertRaisesRegex(ValueError, "fresh capability snapshot"):
            check_selected_folder_preflight_capabilities(
                body, "find_duplicate_files", self.CAPABILITY
            )

    def test_comment_cannot_supply_missing_operation_capability(self):
        body = (
            'run_selected_folder_preflight(&token, snapshot, &["file.duplicates.preview"], picker);\\n'
            'run_selected_folder_preflight(&token, fresh_snapshot, &[], scanner '
            '/* "file.duplicates.preview" */);'
        )
        with self.assertRaisesRegex(ValueError, "after picker preflight"):
            check_selected_folder_preflight_capabilities(
                body, "find_duplicate_files", self.CAPABILITY
            )
