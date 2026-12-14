"""Synthetic RC compiler-inventory regressions."""
import unittest
from release_identity import guest_packages


class GuestInventoryTests(unittest.TestCase):
    def test_actual_log_shape(self):
        log = r"""
   Compiling host-only v1.2.3
   Compiling plugin-pack v0.8.2 (C:\sdk\crates\plugin-pack)
    Running `target\release\plugin-pack.exe C:\sdk\plugins\snowball-lab --out out`
   Compiling core v0.0.0 (C:\rust\library\core)
   Compiling hashbrown v0.17.1
   Compiling hashbrown v0.17.2
   Compiling hashbrown v0.17.2
   Compiling sunbird-sdk v0.8.2 (C:\sdk\crates\sdk)
   Compiling snowball-lab v2.2.1-rc.1 (C:\sdk\plugins\snowball-lab)
"""
        self.assertEqual(guest_packages(log, "2.2.1-rc.1"), [
            {"name": "hashbrown", "version": "0.17.1"},
            {"name": "hashbrown", "version": "0.17.2"},
        ])
        with self.assertRaises(ValueError):
            guest_packages(log, "2.2.1-rc.2")

    def test_incomplete(self):
        with self.assertRaises(ValueError):
            guest_packages("Compiling anyhow v1.0.105", "2.2.1-rc.1")
        with self.assertRaises(ValueError):
            guest_packages("Running `plugin-pack.exe plugin --out out`\nCompiling anyhow v1.0.105", "2.2.1-rc.1")


if __name__ == "__main__":
    unittest.main()
