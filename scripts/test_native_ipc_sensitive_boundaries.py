"""Unit tests for the native IPC source-order guard's marker matching."""

import unittest

from check_native_ipc_sensitive_boundaries import (
    async_function_body,
    function_signature,
    generic_function_body,
    require_order,
    check_document_mode_preflight,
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



class DocumentModePreflightTests(unittest.TestCase):
    SOURCE = """
        async fn process_selected_document() {
            require_local_document_workflow_mode(&mode)?;
            validate_model_identifier(&model);
            task_engine::validate_document_request(&request);
            register_active_task(&control, &task_id)?;
            let token = registration.token.clone();
            ensure_task_not_cancelled(&token)?;
            let snapshot = get_capability_snapshot_for_task(&token).await?;
            ensure_task_not_cancelled(&token)?;
            require_local_operation(&snapshot, "document.summarize", &mode)?;
            local_document_receipt_context();
            run_managed_task_registered();
        }
        async fn process_selected_pdf() {
            require_local_document_workflow_mode(&mode)?;
            validate_model_identifier(&model);
            task_engine::validate_pdf_metadata(&metadata);
            validate_bounded_pdf_encoded_length(&data);
            register_active_task(&control, &task_id)?;
            get_capability_snapshot_for_task(&token).await?;
            require_local_operation(&snapshot, "document.summarize", &mode)?;
            decode_pdf_upload_off_thread();
            local_document_receipt_context();
            run_managed_task_registered();
        }
        async fn summarize_selected_text() {
            require_local_document_workflow_mode(&mode)?;
            validate_model_identifier(&model);
            task_engine::validate_summarize_input(&request);
            register_active_task(&control, &task_id)?;
            let token = registration.token.clone();
            ensure_task_not_cancelled(&token)?;
            let snapshot = get_capability_snapshot_for_task(&token).await?;
            ensure_task_not_cancelled(&token)?;
            require_local_operation(&snapshot, "document.summarize", &mode)?;
            local_document_receipt_context();
            run_managed_task_registered();
        }
        async fn translate_text_local() {
            require_local_document_workflow_mode(&mode)?;
            validate_model_identifier(&model);
            task_engine::validate_translation_input(&request);
            register_active_task(&control, &task_id)?;
            let token = registration.token.clone();
            ensure_task_not_cancelled(&token)?;
            let snapshot = get_capability_snapshot_for_task(&token).await?;
            ensure_task_not_cancelled(&token)?;
            require_local_operation(&snapshot, "translate.text", &mode)?;
            local_document_receipt_context();
            run_managed_task_registered();
        }
    """

    def test_selected_document_and_pdf_require_mode_preflight_before_side_effects(self):
        check_document_mode_preflight(self.SOURCE)

    def test_selected_document_rejects_late_mode_preflight(self):
        source = self.SOURCE.replace(
            "require_local_document_workflow_mode(&mode)?;\n            validate_model_identifier(&model);",
            "validate_model_identifier(&model);\n            require_local_document_workflow_mode(&mode)?;",
            1,
        )
        with self.assertRaisesRegex(ValueError, "missing or out of order"):
            check_document_mode_preflight(source)

    def test_selected_pdf_rejects_late_mode_preflight(self):
        source = self.SOURCE.replace(
            "require_local_document_workflow_mode(&mode)?;\n            validate_model_identifier(&model);",
            "validate_model_identifier(&model);\n            require_local_document_workflow_mode(&mode)?;",
            2,
        )
        with self.assertRaisesRegex(ValueError, "missing or out of order"):
            check_document_mode_preflight(source)


    def test_selected_text_summary_rejects_late_mode_preflight(self):
        start = self.SOURCE.index("async fn summarize_selected_text()")
        source = self.SOURCE[:start] + self.SOURCE[start:].replace(
            "require_local_document_workflow_mode(&mode)?;\\n            validate_model_identifier(&model);",
            "validate_model_identifier(&model);\\n            require_local_document_workflow_mode(&mode)?;",
            1,
        )
        with self.assertRaisesRegex(ValueError, "missing or out of order"):
            check_document_mode_preflight(source)

    def test_local_translation_rejects_late_mode_preflight(self):
        start = self.SOURCE.index("async fn translate_text_local()")
        source = self.SOURCE[:start] + self.SOURCE[start:].replace(
            "require_local_document_workflow_mode(&mode)?;\\n            validate_model_identifier(&model);",
            "validate_model_identifier(&model);\\n            require_local_document_workflow_mode(&mode)?;",
            1,
        )
        with self.assertRaisesRegex(ValueError, "missing or out of order"):
            check_document_mode_preflight(source)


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

    def test_document_handlers_require_local_mode_before_registration_and_runtime_probe(self):
        markers = (
            "require_local_document_workflow_mode(&mode)?;",
            "validate_model_identifier(",
            "register_active_task(",
            "get_capability_snapshot_for_task(",
        )
        require_order(
            "process_selected_document",
            "require_local_document_workflow_mode(&mode)?; validate_model_identifier( register_active_task( get_capability_snapshot_for_task(",
            markers,
        )
        require_order(
            "process_selected_pdf",
            "require_local_document_workflow_mode(&mode)?; validate_model_identifier( register_active_task( get_capability_snapshot_for_task( decode_pdf_upload_off_thread(",
            (*markers, "decode_pdf_upload_off_thread("),
        )

    def test_document_handlers_reject_mode_gate_after_any_runtime_side_effect(self):
        markers = (
            "require_local_document_workflow_mode(&mode)?;",
            "validate_model_identifier(",
            "register_active_task(",
            "get_capability_snapshot_for_task(",
        )
        for unsafe_body in (
            "validate_model_identifier( require_local_document_workflow_mode(&mode)?; register_active_task( get_capability_snapshot_for_task(",
            "validate_model_identifier( register_active_task( require_local_document_workflow_mode(&mode)?; get_capability_snapshot_for_task(",
        ):
            with self.assertRaisesRegex(ValueError, "missing or out of order"):
                require_order("document handler", unsafe_body, markers)



if __name__ == "__main__":
    unittest.main()
