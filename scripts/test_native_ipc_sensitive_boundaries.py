"""Unit tests for the native IPC source-order guard's marker matching."""

import unittest

from check_native_ipc_sensitive_boundaries import require_order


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
