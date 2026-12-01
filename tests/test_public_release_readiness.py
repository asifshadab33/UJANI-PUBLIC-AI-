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

    def test_signed_release_workflow_is_tag_or_manual_only_and_requires_main_ancestry(self):
        root = Path(__file__).resolve().parents[1]
        workflow = (root / ".github/workflows/release.yml").read_text(encoding="utf-8")

        # Signed publishing is an explicit tag/manual operation, never a PR side effect.
        self.assertIn('on:\n  push:\n    tags:\n      - "v*"\n  workflow_dispatch:', workflow)
        self.assertNotIn("\n  pull_request:", workflow)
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

    def test_signed_updater_release_workflow_fails_closed_on_missing_trust_material(self):
        from pathlib import Path

        root = Path(__file__).resolve().parents[1]
        workflow = (root / ".github" / "workflows" / "release.yml").read_text(
            encoding="utf-8"
        )
        required_fragments = (
            "TAURI_UPDATER_PUBLIC_KEY: ${{ secrets.TAURI_UPDATER_PUBLIC_KEY }}",
            "TAURI_SIGNING_PRIVATE_KEY: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY }}",
            'test -n "$TAURI_UPDATER_PUBLIC_KEY"',
            'test -n "$TAURI_SIGNING_PRIVATE_KEY"',
            "c.plugins.updater.pubkey=process.env.TAURI_UPDATER_PUBLIC_KEY",
            "c.bundle.createUpdaterArtifacts=true",
            "Refuse release build with an empty updater public key",
            "if(!c.plugins.updater.pubkey)",
            "if(c.plugins.updater.requireSignedVersion !== true)",
            "if(c.bundle.createUpdaterArtifacts !== true)",
            "needs: verify",
        )
        for fragment in required_fragments:
            with self.subTest(required=fragment):
                self.assertIn(fragment, workflow)

        self.assertLess(
            workflow.index("Validate release signing secrets and inject public key"),
            workflow.index("Refuse release build with an empty updater public key"),
        )
        self.assertLess(
            workflow.index("Refuse release build with an empty updater public key"),
            workflow.index("tauri-apps/tauri-action"),
        )


if __name__ == "__main__":
    unittest.main()
