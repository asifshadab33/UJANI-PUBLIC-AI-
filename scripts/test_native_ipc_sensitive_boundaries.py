"""Unit tests for the native IPC source-order guard's marker matching."""

import unittest

from check_native_ipc_sensitive_boundaries import (
    async_function_body,
    function_signature,
    generic_function_body,
    require_order,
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
