from __future__ import annotations

import unittest

from check_native_ipc_policy_map import (
    manifest_commands,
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


class OriginDenialMatrixParityTests(unittest.TestCase):
    SOURCE = """
        fn ipc_command_policy(command: &str) -> Option<IpcCommandPolicy> {
            match command {
                "read_a" | "read_b" => ReadOnly,
                "write_a" => LocalMutation,
                "peer_a" => PeerPreview,
                _ => return None,
            }
        }

        fn ipc_policy_allowed() {}
        #[cfg(test)]
        mod ipc_origin_gate_tests {
            #[test]
            fn every_registered_command_denies_untrusted_origins_before_handler_side_effects() {
                let cases = [
                    ("read_a", IpcCommandPolicy::ReadOnly),
                    ("read_b", IpcCommandPolicy::ReadOnly),
                    ("write_a", IpcCommandPolicy::LocalMutation),
                    ("peer_a", IpcCommandPolicy::PeerPreview),
                ];
            }
        }
    """

    def test_denial_matrix_captures_each_command_and_policy(self):
        from check_native_ipc_policy_map import denial_matrix_entries, policy_assignments

        self.assertEqual(
            denial_matrix_entries(self.SOURCE),
            {
                "read_a": "ReadOnly",
                "read_b": "ReadOnly",
                "write_a": "LocalMutation",
                "peer_a": "PeerPreview",
            },
        )
        self.assertEqual(
            denial_matrix_entries(self.SOURCE),
            policy_assignments(self.SOURCE),
        )

    def test_missing_denial_matrix_fails_closed(self):
        from check_native_ipc_policy_map import denial_matrix_entries

        with self.assertRaisesRegex(ValueError, "matrix is missing"):
            denial_matrix_entries("fn main() {}")

    def test_duplicate_denial_case_fails_closed(self):
        from check_native_ipc_policy_map import denial_matrix_entries

        duplicate = self.SOURCE.replace(
            '("peer_a", IpcCommandPolicy::PeerPreview),',
            '("peer_a", IpcCommandPolicy::PeerPreview),\\n                    ("peer_a", IpcCommandPolicy::PeerPreview),',
        )
        with self.assertRaisesRegex(ValueError, "duplicate origin-denial"):
            denial_matrix_entries(duplicate)


if __name__ == "__main__":
    unittest.main()
