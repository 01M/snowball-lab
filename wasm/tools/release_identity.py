#!/usr/bin/env python3
"""Derive the RC notice manifest from the exact clean guest compiler log."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tomllib

from verify_release import REPO, prerelease_tag, require

ROOT = Path(__file__).resolve().parents[2]
SCOPE = "All registry packages reported as compiled during the guest build, including build-time dependencies; not a linked-symbol inventory."


def guest_packages(log, version):
    # plugin-pack is compiled on the host first. Only the subsequent fresh
    # guest Cargo invocation belongs to the distributed component inventory.
    lines = log.splitlines()
    markers = [i for i, line in enumerate(lines)
               if re.match(r"\s*Running `.*plugin-pack(?:\.exe)?\s", line)]
    require(len(markers) == 1, "Expected exactly one plugin-pack invocation")
    packages = set()
    guest = False
    sdk = False
    for line in lines[markers[0] + 1:]:
        m = re.fullmatch(r"\s*Compiling ([A-Za-z0-9_-]+) v([0-9][A-Za-z0-9.+-]*)(?: \((.*)\))?\s*", line)
        if not m:
            continue
        name, ver, path = m.groups()
        if path is None:
            packages.add((name, ver))
        elif name == "snowball-lab":
            require(ver == version and not guest, "Unexpected guest compile identity")
            guest = True
        elif name == "sunbird-sdk":
            sdk = True
    require(guest and sdk and packages, "Incomplete guest compiler inventory")
    return [{"name": n, "version": v} for n, v in sorted(packages)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tag", required=True)
    parser.add_argument("--log", type=Path, required=True)
    parser.add_argument("--wasm", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    a = parser.parse_args()
    require(prerelease_tag(a.tag), "RC identity requires a prerelease tag")
    version = tomllib.loads((ROOT / "wasm/Cargo.toml").read_text())["package"]["version"]
    require(a.tag == "v" + version, "Tag/version mismatch")
    require(os.environ["GITHUB_REPOSITORY"] == REPO, "Unexpected repository")
    run = lambda *cmd: subprocess.check_output(cmd, cwd=ROOT, text=True).strip()
    commit = run("git", "rev-parse", "HEAD")
    require(commit == run("git", "rev-parse", a.tag + "^{commit}"), "Tag/checkout mismatch")
    build = (ROOT / "wasm/build.ps1").read_text()
    sdk = re.search(r"(?m)^\$commit = '([0-9a-f]{40})'$", build)
    require(sdk is not None, "Missing SDK pin")
    rust = "nightly-2026-11-20"
    rust_info = run("rustc", "+" + rust, "--version", "--verbose")
    rust_commit = re.search(r"(?m)^commit-hash: ([0-9a-f]{40})$", rust_info)
    require(rust_commit is not None, "Missing Rust commit")
    wasm = a.wasm.read_bytes()
    require(wasm[:8] == bytes.fromhex("0061736d0d000100"), "Not a WASM component")
    digest = hashlib.sha256(wasm).hexdigest()
    require((a.wasm.parent / "SHA256SUMS.txt").read_text(encoding="ascii").splitlines()
            == [f"{digest}  snowball-lab.wasm"], "Build checksum mismatch")
    m = {
        "repository": REPO, "tag": a.tag, "source_commit": commit,
        "run_id": int(os.environ["GITHUB_RUN_ID"]),
        "wasm_size": len(wasm), "wasm_sha256": digest,
        "sdk_commit": sdk.group(1), "rust_toolchain": rust,
        "rust_commit": rust_commit.group(1), "scope": SCOPE,
        "packages": guest_packages(a.log.read_text(encoding="utf-8-sig"), version),
    }
    with a.out.open("x", encoding="utf-8") as out:
        json.dump(m, out, indent=2)
        out.write("\n")
    print(f"Recorded {len(m['packages'])} guest registry packages for {a.tag}: {digest}")


if __name__ == "__main__":
    main()
