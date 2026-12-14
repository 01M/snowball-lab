#!/usr/bin/env python3
"""Read-only pre-publication check for an exact Snowball Lab draft."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile
import zipfile

FILES = ("snowball-lab.wasm", "SHA256SUMS.txt", "THIRD_PARTY_LICENSES.zip")
REQUIRED = {
    "BUILD-IDENTITY.json", "DEPENDENCIES.json", "LICENSE",
    "THIRD_PARTY_NOTICES.md", "licenses/EUPL-1.2.txt", "README.txt",
    "rust/COPYRIGHT-library.html", "rust/COPYRIGHT", "rust/LICENSE-MIT",
    "rust/LICENSE-APACHE", "rust/toolchain.txt",
}
REPO = "01M/snowball-lab"
TAG = re.compile(r"v(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)(?:-rc\.[1-9][0-9]*)?")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def prerelease_tag(tag):
    require(TAG.fullmatch(tag), "Invalid tag")
    return "-rc." in tag


def draft_channel(tag, release):
    pre = prerelease_tag(tag)
    kind = "prerelease" if pre else "stable"
    require(release["tag_name"] == tag and release["draft"] is True
            and release["prerelease"] is pre, f"Expected matching {kind} draft")


def published_rc_channel(tag, release):
    require(prerelease_tag(tag), "Expected RC tag")
    require(release["tag_name"] == tag and release["draft"] is False
            and release["prerelease"] is True, "Expected matching published prerelease")


def digest(data):
    return hashlib.sha256(data).hexdigest()


def run(*args):
    return subprocess.check_output(args)


def package_keys(items):
    return sorted((p["name"], p["version"]) for p in items)


def verify_bundle(folder, manifest, release, *, published_rc=False):
    require(manifest["repository"] == REPO, "Unexpected repository")
    if published_rc:
        published_rc_channel(manifest["tag"], release)
    else:
        draft_channel(manifest["tag"], release)
    expected = manifest["wasm_sha256"]
    require(re.fullmatch(r"[a-f0-9]{64}", expected), "Invalid manifest digest")
    for name in FILES:
        assets = [a for a in release["assets"] if a["name"] == name]
        require(len(assets) == 1 and assets[0]["state"] == "uploaded",
                f"Missing or duplicate uploaded asset: {name}")
        data = (folder / name).read_bytes()
        require(len(data) == assets[0]["size"], f"Asset size mismatch: {name}")
        require(assets[0]["digest"] == "sha256:" + digest(data),
                f"Asset digest mismatch: {name}")
    wasm = (folder / FILES[0]).read_bytes()
    require(wasm[:8] == bytes.fromhex("0061736d0d000100"), "Not a WASM component")
    require(len(wasm) == manifest["wasm_size"] and digest(wasm) == expected,
            "WASM does not match manifest")
    require((folder / FILES[1]).read_text(encoding="ascii").splitlines()
            == [f"{expected}  snowball-lab.wasm"], "Invalid checksum file")
    with zipfile.ZipFile(folder / FILES[2]) as z:
        names = z.namelist()
        require(len(names) == len(set(names)), "Duplicate ZIP entries")
        require(REQUIRED <= set(names), "Missing required notices")
        require(z.testzip() is None, "Notice ZIP CRC failure")
        require(all(z.getinfo(n).file_size > 0 for n in REQUIRED), "Empty required notice")
        require(json.loads(z.read("BUILD-IDENTITY.json")) == manifest,
                "Notice build identity mismatch")
        index = json.loads(z.read("DEPENDENCIES.json"))
        keys = package_keys(index)
        require(keys == package_keys(manifest["packages"]) and len(keys) == len(set(keys)),
                "Dependency inventory mismatch")
        for p in index:
            prefix = p["name"] + "-" + p["version"]
            source = "crate-sources/" + prefix + ".crate"
            require(source in names, f"Missing crate archive: {prefix}")
            require(digest(z.read(source)) == p["registry_sha256"],
                    f"Crate checksum mismatch: {prefix}")
            require(p.get("license") or p.get("license_file"), f"No license: {prefix}")
            require("Cargo.toml" in p["copied_files"], f"No manifest: {prefix}")
            if p.get("license_file"):
                require(p["license_file"] in p["copied_files"], f"No declared notice: {prefix}")
            for name in p["copied_files"]:
                require("crates/" + prefix + "/" + name in names, f"Missing crate notice: {prefix}/{name}")


def find_draft(tag):
    matches = []
    page = 1
    while True:
        batch = json.loads(run("gh", "api", f"repos/{REPO}/releases?per_page=100&page={page}"))
        matches.extend(r for r in batch if r["tag_name"] == tag)
        if len(batch) < 100:
            break
        page += 1
    require(len(matches) == 1, "Expected exactly one release for tag")
    release = matches[0]
    draft_channel(tag, release)
    return release


def signature(release):
    return (release["id"], release["tag_name"], release["draft"], release["prerelease"],
            sorted((a["id"], a["name"], a["state"], a["size"], a["digest"]) for a in release["assets"]))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--manifest", type=Path, required=True)
    args = parser.parse_args()
    m = json.loads(args.manifest.read_text(encoding="utf-8"))
    require(m["repository"] == REPO, "Unexpected manifest identity")
    tag = m["tag"]
    prerelease_tag(tag)
    require(run("git", "rev-parse", f"{tag}^{{commit}}").decode().strip() == m["source_commit"],
            "Local tag commit mismatch")
    release = find_draft(tag)
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        cmd = ["gh", "release", "download", tag, "--repo", REPO, "--dir", tmp]
        for name in FILES:
            cmd.extend(["--pattern", name])
        run(*cmd)
        verify_bundle(folder, m, release)
        require(signature(find_draft(tag)) == signature(release), "Draft changed during verification")
    print(f"PASS: {tag}; {m['wasm_size']} bytes; SHA-256 {m['wasm_sha256']}")
    print(f"PASS: {len(m['packages'])} dependency entries and companion notice archive")
    print("Read-only verification complete. No publication or distribution performed.")
    print("Still required: exact binary host smoke and explicit publication approval.")


if __name__ == "__main__":
    main()
