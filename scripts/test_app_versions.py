"""Tests for scripts/app_versions.py."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import app_versions as av  # noqa: E402

PATINA = '''[dependencies]
eframe = "0.38.0"
# The apps, fetched next to this crate.
hangar = { package = "patina-hangar", path = "apps/hangar" }
relay = { package = "patina-relay", path = "apps/relay", version = "=0.4.1" }
'''


class AppVersions(unittest.TestCase):
    def test_package_version(self):
        self.assertEqual(av.package_version('[package]\nname = "patina-relay"\nversion = "0.4.3"\nedition = "2024"\n\n[dependencies]\nx = { version = "1.0" }\n'), "0.4.3")
        self.assertEqual(av.package_version('[workspace]\nversion = "9"\n'), None)

    def test_pin(self):
        new, missing = av.pin(PATINA, {"apps/hangar": "0.8.5", "apps/relay": "0.4.3"})
        self.assertEqual(missing, [])
        self.assertIn('hangar = { package = "patina-hangar", path = "apps/hangar", version = "=0.8.5" }', new)
        self.assertIn('relay = { package = "patina-relay", path = "apps/relay", version = "=0.4.3" }', new)
        self.assertIn('eframe = "0.38.0"', new)
        again, _ = av.pin(new, {"apps/hangar": "0.8.5", "apps/relay": "0.4.3"})
        self.assertEqual(again, new)

    def test_missing(self):
        new, missing = av.pin(PATINA, {"apps/relay": "0.4.3"})
        self.assertEqual(missing, ["apps/hangar"])
        self.assertIn('path = "apps/hangar" }', new)


if __name__ == "__main__":
    unittest.main()
