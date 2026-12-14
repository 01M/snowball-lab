"""Synthetic tests; no network, release or account access."""
import copy
import json
from pathlib import Path
import tempfile
import unittest
import zipfile

from verify_release import FILES, REQUIRED, REPO, digest, verify_bundle, prerelease_tag


class BundleTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.folder = Path(self.temp.name)
        self.wasm = bytes.fromhex("0061736d0d000100") + b"fixture"
        self.crate = b"synthetic crate source"
        self.manifest = {
            "repository": REPO, "tag": "v2.2.0", "source_commit": "a" * 40,
            "wasm_size": len(self.wasm), "wasm_sha256": digest(self.wasm),
            "packages": [{"name": "example", "version": "1.0.0"}],
        }
        self.index = [{"name": "example", "version": "1.0.0", "license": "MIT",
                       "license_file": None, "registry_sha256": digest(self.crate),
                       "copied_files": ["Cargo.toml", "LICENSE"]}]
        (self.folder / FILES[0]).write_bytes(self.wasm)
        (self.folder / FILES[1]).write_text(f"{digest(self.wasm)}  snowball-lab.wasm\n", encoding="ascii")
        self.write_zip()

    def write_zip(self, identity=None, index=None, omit=None, crate=None):
        entries = {name: b"fixture" for name in REQUIRED}
        entries["BUILD-IDENTITY.json"] = json.dumps(self.manifest if identity is None else identity).encode()
        entries["DEPENDENCIES.json"] = json.dumps(self.index if index is None else index).encode()
        entries["crate-sources/example-1.0.0.crate"] = self.crate if crate is None else crate
        entries["crates/example-1.0.0/Cargo.toml"] = b"fixture"
        entries["crates/example-1.0.0/LICENSE"] = b"fixture"
        if omit:
            entries.pop(omit)
        with zipfile.ZipFile(self.folder / FILES[2], "w") as z:
            for name, data in entries.items():
                z.writestr(name, data)

    def release(self):
        assets = []
        for name in FILES:
            p = self.folder / name
            data = p.read_bytes()
            assets.append({"name": name, "state": "uploaded", "size": len(data),
                           "digest": "sha256:" + digest(data)})
        return {"tag_name": "v2.2.0", "draft": True, "prerelease": False, "assets": assets}

    def check(self, release=None):
        verify_bundle(self.folder, self.manifest, self.release() if release is None else release)

    def test_valid(self):
        self.check()

    def test_rc_draft_and_channel_mismatch(self):
        self.manifest["tag"] = "v2.2.1-rc.1"
        self.write_zip()
        release = self.release()
        release["tag_name"] = self.manifest["tag"]
        release["prerelease"] = True
        self.check(release)
        release["prerelease"] = False
        with self.assertRaisesRegex(ValueError, "matching prerelease draft"):
            self.check(release)

    def test_published_rc_requires_explicit_mode_and_matching_channel(self):
        self.manifest["tag"] = "v2.2.1-rc.1"
        self.write_zip()
        release = self.release()
        release.update(tag_name=self.manifest["tag"], draft=False, prerelease=True)
        verify_bundle(self.folder, self.manifest, release, published_rc=True)
        with self.assertRaisesRegex(ValueError, "matching prerelease draft"):
            self.check(release)
        release["draft"] = True
        with self.assertRaisesRegex(ValueError, "matching published prerelease"):
            verify_bundle(self.folder, self.manifest, release, published_rc=True)
        release.update(draft=False, prerelease=False)
        with self.assertRaisesRegex(ValueError, "matching published prerelease"):
            verify_bundle(self.folder, self.manifest, release, published_rc=True)

    def test_rc_distribution_rejects_stable(self):
        release = self.release()
        release["draft"] = False
        with self.assertRaisesRegex(ValueError, "Expected RC tag"):
            verify_bundle(self.folder, self.manifest, release, published_rc=True)

    def test_stable_cannot_be_prerelease(self):
        release = self.release()
        release["prerelease"] = True
        with self.assertRaisesRegex(ValueError, "matching stable draft"):
            self.check(release)

    def test_tag_formats(self):
        self.assertFalse(prerelease_tag("v2.2.1"))
        self.assertTrue(prerelease_tag("v2.2.1-rc.1"))
        for tag in ("v2.2.1-dev.36", "v2.2.1-rc.0", "v02.2.1", "v2.2.1-rc.1-extra"):
            with self.assertRaises(ValueError):
                prerelease_tag(tag)

    def test_wrong_version(self):
        release = self.release()
        release["tag_name"] = "v2.1.2"
        with self.assertRaisesRegex(ValueError, "matching stable draft"):
            self.check(release)

    def test_published(self):
        release = self.release()
        release["draft"] = False
        with self.assertRaisesRegex(ValueError, "matching stable draft"):
            self.check(release)

    def test_missing_asset(self):
        release = self.release()
        release["assets"].pop()
        with self.assertRaisesRegex(ValueError, "Missing or duplicate"):
            self.check(release)

    def test_asset_hash(self):
        release = self.release()
        release["assets"][0]["digest"] = "sha256:" + "0" * 64
        with self.assertRaisesRegex(ValueError, "Asset digest mismatch"):
            self.check(release)

    def test_wrong_wasm(self):
        (self.folder / FILES[0]).write_bytes(self.wasm + b"x")
        with self.assertRaisesRegex(ValueError, "WASM does not match"):
            self.check()

    def test_bad_checksum(self):
        (self.folder / FILES[1]).write_text("wrong\n")
        with self.assertRaisesRegex(ValueError, "Invalid checksum"):
            self.check()

    def test_incomplete_zip(self):
        self.write_zip(omit="LICENSE")
        with self.assertRaisesRegex(ValueError, "Missing required notices"):
            self.check()

    def test_wrong_identity(self):
        identity = copy.deepcopy(self.manifest)
        identity["tag"] = "v2.1.2"
        self.write_zip(identity=identity)
        with self.assertRaisesRegex(ValueError, "build identity mismatch"):
            self.check()

    def test_wrong_inventory(self):
        self.write_zip(index=[])
        with self.assertRaisesRegex(ValueError, "inventory mismatch"):
            self.check()

    def test_crate_hash(self):
        self.write_zip(crate=b"changed")
        with self.assertRaisesRegex(ValueError, "Crate checksum mismatch"):
            self.check()

    def test_missing_crate_notice(self):
        self.write_zip(omit="crates/example-1.0.0/LICENSE")
        with self.assertRaisesRegex(ValueError, "Missing crate notice"):
            self.check()


if __name__ == "__main__":
    unittest.main()
