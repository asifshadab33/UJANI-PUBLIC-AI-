from __future__ import annotations

import unittest

from check_native_ipc_policy_map import (
    manifest_commands,
    policy_classifications,
    registered_peer_preview_commands,
)


class PeerPreviewRegistrationParityTests(unittest.TestCase):
    SOURCE = """
        macro_rules! ujani_invoke_handler {
            ($($peer_command:path),* $(,)?) => {
                tauri::generate_handler![
                    get_device_info,
                    $($peer_command),*
                ]
            };
        }

        #[cfg(feature = "peer-preview")]
        let builder = builder.invoke_handler(ujani_invoke_handler!(
            security_store::enroll_trusted_peer,
            device_identity::rotate_device_identity
        ));

        #[cfg(not(feature = "peer-preview"))]
        let builder = builder.invoke_handler(ujani_invoke_handler!());
    """

    def test_peer_preview_invocation_is_parsed_as_a_separate_set(self):
        self.assertEqual(
            registered_peer_preview_commands(self.SOURCE),
            {"enroll_trusted_peer", "rotate_device_identity"},
        )

    def test_missing_peer_preview_registration_fails_closed(self):
        with self.assertRaisesRegex(ValueError, "registration is missing"):
            registered_peer_preview_commands("fn main() {}")

    def test_peer_manifest_is_read_from_its_own_section(self):
        self.assertEqual(
            manifest_commands(
                {
                    "peer_preview_commands": {
                        "security_store::enroll_trusted_peer": {},
                        "device_identity::rotate_device_identity": {},
                    }
                },
                "peer_preview_commands",
            ),
            {"enroll_trusted_peer", "rotate_device_identity"},
        )

    def test_missing_manifest_section_fails_closed(self):
        with self.assertRaisesRegex(ValueError, "must be an object"):
            manifest_commands({}, "peer_preview_commands")


class SensitiveCommandPolicyTests(unittest.TestCase):
    SOURCE = """
        fn ipc_command_policy(command: &str) -> Option<IpcCommandPolicy> {
            use IpcCommandPolicy::*;
            Some(match command {
                "execute_cloud_ai_task" | "pull_ollama_model" => ExternalTransfer,
                "list_recent_local_searches" | "list_execution_receipts" => ScopedLocalRead,
                "execute_document_workflow" | "process_selected_folder" => LocalMutation,
                _ => return None,
            })
        }
        fn ipc_policy_allowed() {}
    """

    def test_high_risk_commands_keep_minimum_policy_classification(self):
        self.assertEqual(
            policy_classifications(self.SOURCE),
            {
                "execute_cloud_ai_task": "ExternalTransfer",
                "pull_ollama_model": "ExternalTransfer",
                "list_recent_local_searches": "ScopedLocalRead",
                "list_execution_receipts": "ScopedLocalRead",
                "execute_document_workflow": "LocalMutation",
                "process_selected_folder": "LocalMutation",
            },
        )

    def test_duplicate_sensitive_command_classification_is_rejected(self):
        duplicate = self.SOURCE.replace(
            '"execute_document_workflow" | "process_selected_folder" => LocalMutation,',
            '"execute_document_workflow" | "process_selected_folder" => LocalMutation,\\n'
            '"pull_ollama_model" => ReadOnly,',
        )
        with self.assertRaisesRegex(ValueError, "duplicate policy command"):
            policy_classifications(duplicate)


if __name__ == "__main__":
    unittest.main()
