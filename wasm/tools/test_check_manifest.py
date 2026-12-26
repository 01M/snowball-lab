"""Synthetic manifest tests: no network or host needed."""
import json
import unittest

from check_manifest import COMPONENT, CORE, NAME, DESCRIPTION, verify


def leb(n):
    out = bytearray()
    while n >= 128:
        out.append((n & 127) | 128)
        n >>= 7
    out.append(n)
    return bytes(out)


def section(kind, payload):
    return bytes([kind]) + leb(len(payload)) + payload


def custom(name, data):
    return section(0, leb(len(name)) + name + data)


class ManifestTests(unittest.TestCase):
    def setUp(self):
        self.package = {"name": "snowball-lab", "version": "2.2.1"}
        self.manifest = {"version": self.package["version"], "author": "01M",
                         "description": DESCRIPTION, "platform": ["desktop"],
                         "min-sunbird": "2026.12.14.2141"}

    def component(self, m):
        return COMPONENT + section(1, CORE + custom(NAME, json.dumps(m).encode()))

    def test_valid(self):
        self.assertEqual(verify(self.component(self.manifest), self.package), self.manifest)

    def test_nested_component(self):
        self.assertEqual(verify(COMPONENT + section(4, self.component(self.manifest)),
                                self.package), self.manifest)

    def test_missing(self):
        with self.assertRaisesRegex(ValueError, "exactly one"):
            verify(COMPONENT + section(1, CORE + custom(b"other", NAME)), self.package)

    def test_duplicate(self):
        raw = self.component(self.manifest)
        with self.assertRaisesRegex(ValueError, "exactly one"):
            verify(raw + raw[8:], self.package)

    def test_wrong_version(self):
        for version in ("2.2.0", "2.2.1-rc.2"):
            with self.subTest(version=version), self.assertRaisesRegex(ValueError, "Unexpected manifest"):
                verify(self.component(dict(self.manifest, version=version)), self.package)

    def test_missing_platform(self):
        m = dict(self.manifest)
        del m["platform"]
        with self.assertRaisesRegex(ValueError, "Unexpected manifest"):
            verify(self.component(m), self.package)

    def test_wrong_minimum(self):
        for minimum in ("0.8.0", "0.8.2", "0.8.3", "2026.12.12.2131", "2026.12.26.0103"):
            with self.subTest(minimum=minimum), self.assertRaisesRegex(ValueError, "Unexpected manifest"):
                verify(self.component(dict(self.manifest, **{"min-sunbird": minimum})), self.package)

    def test_missing_minimum(self):
        m = dict(self.manifest)
        del m["min-sunbird"]
        with self.assertRaisesRegex(ValueError, "Unexpected manifest"):
            verify(self.component(m), self.package)

    def test_stable_sunbird_build_boundary(self):
        minimum = verify(self.component(self.manifest), self.package)["min-sunbird"]
        self.assertLess("2026.12.12.2131-2282a20fd", minimum)          # 0.8.2
        self.assertGreaterEqual("2026.12.14.2141-30a86732d", minimum)  # 0.8.3
        self.assertGreaterEqual("2026.12.26.0103-836e0fd0b", minimum)  # 0.8.8

    def test_default_off(self):
        with self.assertRaisesRegex(ValueError, "Unexpected manifest"):
            verify(self.component(dict(self.manifest, enabled=False)), self.package)

    def test_truncated(self):
        with self.assertRaisesRegex(ValueError, "Truncated"):
            verify(self.component(self.manifest)[:-1], self.package)

    def test_invalid_length(self):
        with self.assertRaisesRegex(ValueError, "Invalid u32"):
            verify(COMPONENT + b"\x01\xff\xff\xff\xff\x10", self.package)

    def test_core_only(self):
        with self.assertRaisesRegex(ValueError, "Not a WASM component"):
            verify(CORE, self.package)

    def test_duplicate_json_key(self):
        raw = b'{"version":"2.2.0","version":"2.2.1-dev.1"}'
        with self.assertRaisesRegex(ValueError, "Duplicate manifest key"):
            verify(COMPONENT + section(1, CORE + custom(NAME, raw)), self.package)


if __name__ == "__main__":
    unittest.main()
