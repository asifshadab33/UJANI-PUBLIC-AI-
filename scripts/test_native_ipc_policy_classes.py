#!/usr/bin/env python3
"""Regression guard for high-risk native IPC policy classifications.

This is a static classification check only. It does not prove that a command's
runtime authorization, consent gate, side-effect ordering, or receipt wiring is
correct; those remain covered by separate tests and review.
"""
from __future__ import annotations

import re
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))

import check_native_command_security_map as security_map  # noqa: E402


EXPECTED_CLASSES = {
    # Network/model transfer must never be treated as a local read.
    "execute_cloud_ai_task": "ExternalTransfer",
    "pull_ollama_model": "ExternalTransfer",
    # Filesystem discovery is scoped to a user-selected local folder.
    "find_local_files": "ScopedLocalRead",
    "find_duplicate_files": "ScopedLocalRead",
    "find_large_files": "ScopedLocalRead",
    "find_recent_files": "ScopedLocalRead",
    # Native security-provider queries require their separate consent flow.
    "get_security_provider_status": "NativeConsent",
    "get_defender_status": "NativeConsent",
    # Persistent state and task operations are never read-only.
    "set_local_search_cache_settings": "LocalMutation",
    "clear_local_search_cache": "LocalMutation",
    "save_task_history": "LocalMutation",
    "delete_task_history": "LocalMutation",
    "clear_task_history": "LocalMutation",
    "set_cloud_budget_limit": "LocalMutation",
    # Peer trust/cryptographic operations remain explicitly debug-preview gated.
    "enroll_trusted_peer": "PeerPreview",
    "revoke_trusted_peer": "PeerPreview",
    "sign_peer_task_envelope": "PeerPreview",
}


def parse_policy_classes(source: str) -> dict[str, str]:
    """Extract string-literal command names and their match-arm policy class."""
    body = security_map.rust_function_body(source, "ipc_command_policy")
    arm_pattern = re.compile(
        r'((?:"[A-Za-z_]\w*"\s*\|?\s*)+)'
        r'=>\s*(ReadOnly|ScopedLocalRead|LocalMutation|NativeConsent|ExternalTransfer|PeerPreview)\b',
        re.MULTILINE,
    )
    mapping: dict[str, str] = {}
    for names, policy_class in arm_pattern.findall(body):
        for command in re.findall(r'"([A-Za-z_]\w*)"', names):
            if command in mapping:
                raise ValueError(f"duplicate IPC policy classification: {command}")
            mapping[command] = policy_class
    return mapping


class NativeIpcPolicyClassificationTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.source = (ROOT / "apps/desktop/src-tauri/src/lib.rs").read_text(encoding="utf-8")
        cls.mapping = parse_policy_classes(cls.source)

    def test_high_risk_commands_keep_their_required_policy_class(self) -> None:
        for command, expected in EXPECTED_CLASSES.items():
            with self.subTest(command=command):
                self.assertEqual(self.mapping.get(command), expected)

    def test_policy_parser_covers_all_classified_match_arms(self) -> None:
        self.assertTrue(self.mapping, "IPC policy parser found no classified commands")
        self.assertEqual(len(self.mapping), len(set(self.mapping)))


if __name__ == "__main__":
    unittest.main()
