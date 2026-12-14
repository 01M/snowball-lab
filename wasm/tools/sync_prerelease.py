#!/usr/bin/env python3
"""Mirror an explicitly selected, already published RC without rebuilding it."""
import base64
import json
import os
from pathlib import Path
import subprocess
import tempfile
import zipfile

from verify_release import (
    FILES, REPO, digest, published_rc_channel, require, signature, verify_bundle,
)

ROOT = Path(__file__).resolve().parents[2]
SELECTION = "wasm/prerelease-channel.json"
BRANCH = "distribution-prerelease"
REF = "refs/heads/" + BRANCH


def api(path, method="GET", body=None):
    cmd = ["gh", "api", f"repos/{REPO}/{path}", "--method", method]
    if body is not None:
        cmd.extend(["--input", "-"])
    return json.loads(subprocess.check_output(
        cmd, input=None if body is None else json.dumps(body).encode("utf-8"),
    ))


def main():
    require(os.environ.get("GITHUB_REPOSITORY") == REPO
            and os.environ.get("GITHUB_REF") == "refs/heads/main",
            "Prerelease distribution must run from main")
    selected = json.loads((ROOT / SELECTION).read_text())
    tag = selected["tag"]
    release_path = "releases/tags/" + tag
    release = api(release_path)
    published_rc_channel(tag, release)
    source = subprocess.check_output(
        ["git", "rev-parse", tag + "^{commit}"], cwd=ROOT, text=True,
    ).strip()
    require(source == selected["source_commit"], "Selected tag moved")
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        cmd = ["gh", "release", "download", tag, "--repo", REPO, "--dir", tmp]
        for name in FILES:
            cmd.extend(["--pattern", name])
        subprocess.check_call(cmd)
        wasm = (folder / FILES[0]).read_bytes()
        require(digest(wasm) == selected["wasm_sha256"], "Selected WASM changed")
        require(digest((folder / FILES[2]).read_bytes()) == selected["notices_sha256"],
                "Selected notice bundle changed")
        with zipfile.ZipFile(folder / FILES[2]) as z:
            manifest = json.loads(z.read("BUILD-IDENTITY.json"))
        require(manifest["tag"] == tag and manifest["source_commit"] == source,
                "Notice identity does not match selected tag")
        verify_bundle(folder, manifest, release, published_rc=True)
        require(signature(api(release_path)) == signature(release),
                "Release changed during verification")

        # The channel is independent of stable; create only this named ref.
        # Publish one complete tree, not a series of partially visible files.
        refs = [r for r in api("git/matching-refs/heads/" + BRANCH) if r["ref"] == REF]
        require(len(refs) <= 1, "Ambiguous prerelease ref")
        parent = refs[0]["object"]["sha"] if refs else source
        blob = api("git/blobs", "POST", {
            "content": base64.b64encode(wasm).decode("ascii"), "encoding": "base64",
        })["sha"]
        notes = (f"# Snowball Lab prerelease distribution\n\n"
                 f"Exact published [{tag}](https://github.com/{REPO}/releases/tag/{tag}). "
                 "Requires a compatible Sunbird Prerelease. "
                 "Stable users should use the separate distribution branch.\n\n"
                 f"SHA-256: `{selected['wasm_sha256']}`\n\n"
                 "Source, license and dependency notices are attached to the linked release.\n")
        tree = api("git/trees", "POST", {"tree": [
            {"path": "snowball-lab.wasm", "mode": "100644", "type": "blob", "sha": blob},
            {"path": "SHA256SUMS.txt", "mode": "100644", "type": "blob",
             "content": (folder / FILES[1]).read_text(encoding="ascii")},
            {"path": "README.md", "mode": "100644", "type": "blob", "content": notes},
        ]})["sha"]
        # A queued run must not publish a selection superseded on main.
        live_selection = api("contents/" + SELECTION + "?ref=main")
        require(json.loads(base64.b64decode(live_selection["content"])) == selected,
                "Channel selection changed during verification")
        if refs and api("git/commits/" + parent)["tree"]["sha"] == tree:
            print(f"{tag} already distributed; SHA-256 {digest(wasm)}")
            return
        commit = api("git/commits", "POST", {
            "message": "Distribute Snowball Lab " + tag, "tree": tree, "parents": [parent],
        })["sha"]
        if refs:
            api("git/refs/heads/" + BRANCH, "PATCH", {"sha": commit, "force": False})
        else:
            api("git/refs", "POST", {"ref": REF, "sha": commit})
        require(api("git/ref/heads/" + BRANCH)["object"]["sha"] == commit,
                "Prerelease ref verification failed")
        require(api("contents/snowball-lab.wasm?ref=" + BRANCH)["sha"] == blob,
                "Distributed blob verification failed")
        print(f"Distributed {tag}: {len(wasm)} bytes; SHA-256 {digest(wasm)}")


if __name__ == "__main__":
    main()
