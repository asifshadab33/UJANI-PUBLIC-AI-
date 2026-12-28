"""Unit tests for the native IPC source-order guard's marker matching."""

import unittest

from check_native_ipc_sensitive_boundaries import (
    async_function_body,
    function_signature,
    generic_function_body,
    require_order,
    check_document_workflow_policy,
    check_updater_plugin_user_control,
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


class UpdaterPluginUserControlTests(unittest.TestCase):
    SOURCE = '''
        async function checkWithTimeout(): Promise<Update | null> { return check({ timeout: 8_000 }); }
        async function checkForUpdates() { if (!isTauri() || isDevBuild || installingRef.current || checkingRef.current) return; const update = await checkWithTimeout(); }
        useEffect(() => {
            const onManualCheck = () => { void checkForUpdates(); };
            window.addEventListener("ujani-check-updates", onManualCheck);
            return () => { window.removeEventListener("ujani-check-updates", onManualCheck); };
        }, []);
        async function installUpdate() {
            if (!available || installingRef.current || checkingRef.current) return;
            await available.downloadAndInstall(() => {}, { timeout: 300_000 });
            setMessage("Update installed. Restarting UJANI…");
            await relaunch();
        }
        return <button onClick={installUpdate}>Install and restart</button>;
        <button onClick={() => { void checkForUpdates(); }}>Check again</button>
    '''

    def test_manual_check_and_separate_install_are_preserved(self):
        check_updater_plugin_user_control(self.SOURCE)

    def test_startup_auto_check_is_rejected(self):
        source = self.SOURCE.replace(
            'const onManualCheck = () => { void checkForUpdates(); };',
            'void checkForUpdates(); const onManualCheck = () => { void checkForUpdates(); };',
        )
        with self.assertRaisesRegex(ValueError, "manual event and explicit button"):
            check_updater_plugin_user_control(source)

    def test_startup_auto_check_without_void_is_rejected(self):
        source = self.SOURCE.replace(
            'const onManualCheck = () => { void checkForUpdates(); };',
            'checkForUpdates(); const onManualCheck = () => { void checkForUpdates(); };',
        )
        with self.assertRaisesRegex(ValueError, "exactly two user-triggered call sites"):
            check_updater_plugin_user_control(source)

    def test_unbounded_metadata_check_is_rejected(self):
        source = self.SOURCE.replace("check({ timeout: 8_000 })", "check()")
        with self.assertRaisesRegex(ValueError, "one bounded"):
            check_updater_plugin_user_control(source)

    def test_install_timeout_is_required(self):
        source = self.SOURCE.replace("{ timeout: 300_000 }", "{}")
        with self.assertRaisesRegex(ValueError, "missing or out of order"):
            check_updater_plugin_user_control(source)

    def test_relaunch_must_follow_successful_install(self):
        source = self.SOURCE.replace(
            'setMessage("Update installed. Restarting UJANI…");\n            await relaunch();',
            'await relaunch();\n            setMessage("Update installed. Restarting UJANI…");',
        )
        with self.assertRaisesRegex(ValueError, "missing or out of order"):
            check_updater_plugin_user_control(source)

    def test_install_must_remain_user_clicked(self):
        source = self.SOURCE.replace("onClick={installUpdate}", "onClick={checkForUpdates}")
        with self.assertRaisesRegex(ValueError, "explicit user button"):
            check_updater_plugin_user_control(source)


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


if __name__ == "__main__":
    unittest.main()
