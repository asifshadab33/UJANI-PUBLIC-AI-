#!/usr/bin/env python3
"""Regression tests for the sensitive receipt checker itself."""
from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))

from check_sensitive_command_receipts import duplicate_literal_dict_keys  # noqa: E402


class DuplicateLiteralDictionaryKeyTests(unittest.TestCase):
    def test_duplicate_tuple_keys_are_detected(self) -> None:
        source = '''
POLICY = {
    ("lib.rs", "pull_ollama_model"): ("long safety sequence",),
    ("lib.rs", "pull_ollama_model"): ("short sequence",),
}
'''
        duplicates = duplicate_literal_dict_keys(source)
        self.assertEqual(len(duplicates), 1)
        self.assertEqual(duplicates[0][0], ("lib.rs", "pull_ollama_model"))

    def test_checker_configuration_has_no_duplicate_literal_keys(self) -> None:
        checker = Path(__file__).with_name("check_sensitive_command_receipts.py")
        self.assertEqual(duplicate_literal_dict_keys(checker.read_text(encoding="utf-8")), [])


if __name__ == "__main__":
    unittest.main()
