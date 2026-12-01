import json
import unittest
from pathlib import Path

from scripts.public_release_readiness import (
    REQUIRED_EVIDENCE, missing_release_evidence, release_ready,
)


class PublicReleaseReadinessTests(unittest.TestCase):
    def test_incomplete_evidence_fails_closed(self):
        self.assertFalse(release_ready(set()))
        self.assertEqual(set(missing_release_evidence(set())), REQUIRED_EVIDENCE)

    def test_complete_evidence_is_required_for_release(self):
        self.assertTrue(release_ready(set(REQUIRED_EVIDENCE)))

    def test_each_required_security_gate_blocks_release_when_missing(self):
        complete = set(REQUIRED_EVIDENCE)
        for required_item in REQUIRED_EVIDENCE:
            with self.subTest(missing=required_item):
                evidence = complete - {required_item}
                self.assertFalse(release_ready(evidence))
                self.assertIn(required_item, missing_release_evidence(evidence))

    def test_dependency_audit_and_os_isolation_are_independent_release_gates(self):
        evidence = set(REQUIRED_EVIDENCE)
        evidence.remove("frontend_and_rust_dependency_audits")
        evidence.remove("os_enforced_sandbox_all_supported_os")
        self.assertFalse(release_ready(evidence))
        self.assertEqual(
            set(missing_release_evidence(evidence)),
            {
                "frontend_and_rust_dependency_audits",
                "os_enforced_sandbox_all_supported_os",
            },
        )

    def test_one_missing_external_report_blocks_release(self):
        evidence = set(REQUIRED_EVIDENCE) - {"independent_external_test_report"}
        self.assertFalse(release_ready(evidence))
        self.assertEqual(
            missing_release_evidence(evidence), ["independent_external_test_report"]
        )

    def test_signed_updater_release_workflow_validates_injected_trust_anchor(self):
        root = Path(__file__).resolve().parents[1]
        config = json.loads(
            (root / "apps/desktop/src-tauri/tauri.conf.json").read_text(encoding="utf-8")
        )
        workflow = (root / ".github/workflows/release.yml").read_text(encoding="utf-8")

        self.assertIs(config["plugins"]["updater"]["requireSignedVersion"], True)
        self.assertIn('test -n "$TAURI_UPDATER_PUBLIC_KEY"', workflow)
        self.assertIn('test -n "$TAURI_SIGNING_PRIVATE_KEY"', workflow)
        self.assertIn("c.plugins.updater.pubkey=process.env.TAURI_UPDATER_PUBLIC_KEY", workflow)
        self.assertIn("c.bundle.createUpdaterArtifacts=true", workflow)
        self.assertIn("Verify release updater trust configuration", workflow)
        self.assertIn("publicKey.trim().length === 0", workflow)
        self.assertIn("config.plugins?.updater?.requireSignedVersion !== true", workflow)
        self.assertIn("config.bundle?.createUpdaterArtifacts !== true", workflow)

    def test_signed_release_workflow_is_tag_or_manual_only_and_requires_main_ancestry(self):
        root = Path(__file__).resolve().parents[1]
        workflow = (root / ".github/workflows/release.yml").read_text(encoding="utf-8")

        # Signed publishing is an explicit tag/manual operation, never a PR side effect.
        self.assertIn('on:\n  push:\n    tags:\n      - "v*"\n  workflow_dispatch:', workflow)
        self.assertNotIn("\\n  pull_request:", workflow)
        # A manually selected tag is still rejected unless its commit is reachable from main.
        self.assertIn(
            'git merge-base --is-ancestor "$(git rev-parse HEAD)" origin/main',
            workflow,
        )
        self.assertIn("needs: verify", workflow)
        self.assertIn("environment: release", workflow)

    def test_unknown_or_malformed_evidence_never_counts_as_release_ready(self):
        self.assertFalse(release_ready(None))
        self.assertFalse(release_ready(["native_builds_all_supported_os"]))
        self.assertFalse(release_ready(set(REQUIRED_EVIDENCE) | {"someone_said_ok"}))


if __name__ == "__main__":
    unittest.main()
