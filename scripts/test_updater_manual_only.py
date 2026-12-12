"""Keep update-network activity explicitly user initiated."""

from pathlib import Path
import unittest


ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "apps/desktop/src/UpdateNotice.tsx"


class UpdaterManualOnlyTests(unittest.TestCase):
    def test_component_mount_only_registers_manual_update_event(self):
        source = SOURCE.read_text(encoding="utf-8")
        self.assertIn('window.addEventListener("ujani-check-updates", onManualCheck)', source)
        self.assertIn('window.removeEventListener("ujani-check-updates", onManualCheck)', source)
        self.assertNotIn("runInitialCheck", source)
        self.assertNotIn("void runInitialCheck()", source)

        effect_start = source.index("useEffect(() => {")
        effect_end = source.index("}, []);", effect_start)
        effect_body = source[effect_start:effect_end]
        self.assertNotIn("checkWithTimeout()", effect_body)
        self.assertNotIn("checkForUpdates()", effect_body)

    def test_network_check_remains_behind_manual_handler(self):
        source = SOURCE.read_text(encoding="utf-8")
        handler_start = source.index("async function checkForUpdates()")
        handler_end = source.index("\n  useEffect", handler_start)
        handler = source[handler_start:handler_end]
        self.assertIn("await checkWithTimeout()", handler)
        self.assertIn("if (!isTauri() || isDevBuild", handler)


if __name__ == "__main__":
    unittest.main()
