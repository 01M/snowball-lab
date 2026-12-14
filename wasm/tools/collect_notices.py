#!/usr/bin/env python3
"""Collect version-specific distribution notices without rebuilding the WASM.

Python 3.11+, authenticated gh, and the pinned Rust toolchain are required.
No publication, branch mutation or upload is performed by this script.
"""
import argparse
import hashlib
import io
import json
from pathlib import Path, PurePosixPath
import re
import subprocess
import tarfile
import tempfile
import tomllib
import urllib.request
import zipfile

from verify_release import prerelease_tag


ROOT = Path(__file__).resolve().parents[2]


def run(*args):
    return subprocess.check_output(args, cwd=ROOT)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def get(url):
    request = urllib.request.Request(url, headers={
        "User-Agent": "Snowball-Lab-license-collector/1.0 (github.com/01M/snowball-lab)",
        "Accept": "*/*",
    })
    with urllib.request.urlopen(request, timeout=60) as response:
        return response.read()


def tagged_file(tag, path):
    return run("git", "show", f"{tag}:{path}")


def rust_notices(m, z):
    selector = "+" + m["rust_toolchain"]
    version = run("rustc", selector, "--version", "--verbose").decode()
    if f'commit-hash: {m["rust_commit"]}' not in version.splitlines():
        raise RuntimeError("Rust toolchain commit does not match the release")
    sysroot = Path(run("rustc", selector, "--print", "sysroot").decode().strip())
    docs = sysroot / "share" / "doc"
    library = sorted(docs.rglob("COPYRIGHT-library.html"))
    if not library:
        raise RuntimeError("Pinned Rust COPYRIGHT-library.html missing; do not publish an incomplete notice bundle")
    z.writestr("rust/COPYRIGHT-library.html", library[0].read_bytes())
    for name in ("COPYRIGHT", "LICENSE-MIT", "LICENSE-APACHE"):
        url = f'https://raw.githubusercontent.com/rust-lang/rust/{m["rust_commit"]}/{name}'
        data = get(url)
        if not data or data.lstrip().startswith(b"<html"):
            raise RuntimeError(f"Missing Rust notice: {name}")
        z.writestr("rust/" + name, data)
    z.writestr("rust/toolchain.txt", version)


def crate_notices(package, z):
    name, version = package["name"], package["version"]
    if not re.fullmatch(r"[A-Za-z0-9_-]+", name) or not re.fullmatch(r"[0-9][A-Za-z0-9.+-]*", version):
        raise RuntimeError("Invalid package identity")
    meta = json.loads(get(f"https://crates.io/api/v1/crates/{name}/{version}"))["version"]
    if meta["num"] != version or meta["crate"] != name:
        raise RuntimeError(f"Registry identity mismatch: {name} {version}")
    url = f"https://static.crates.io/crates/{name}/{name}-{version}.crate"
    blob = get(url)
    if sha(blob) != meta["checksum"]:
        raise RuntimeError(f"Registry checksum mismatch: {name} {version}")
    prefix = f"{name}-{version}"
    copied = []
    with tarfile.open(fileobj=io.BytesIO(blob), mode="r:gz") as archive:
        manifest = archive.extractfile(f"{prefix}/Cargo.toml")
        if manifest is None:
            raise RuntimeError(f"Missing Cargo.toml: {prefix}")
        info = tomllib.loads(manifest.read().decode("utf-8"))["package"]
        declared_file = info.get("license-file")
        for member in archive:
            parts = PurePosixPath(member.name).parts
            if not member.isfile() or not parts or parts[0] != prefix or ".." in parts:
                continue
            relative = "/".join(parts[1:])
            base = parts[-1].lower()
            is_notice = re.match(r"^(license|licence|copying|copyright|notice|authors|patents)(?:[._-]|$)", base)
            if is_notice or "licenses" in [p.lower() for p in parts[1:-1]] or relative == declared_file or relative == "Cargo.toml":
                source = archive.extractfile(member)
                if source is not None:
                    z.writestr(f"crates/{prefix}/{relative}", source.read())
                    copied.append(relative)
    # Preserve the exact published source archive, including any per-file
    # attribution or README-only license declaration not caught by filenames.
    z.writestr(f"crate-sources/{prefix}.crate", blob)
    if not info.get("license") and not declared_file:
        raise RuntimeError(f"No license declaration for {prefix}; manual review required")
    if declared_file and declared_file not in copied:
        raise RuntimeError(f"Declared license file missing: {prefix}/{declared_file}")
    return {
        "name": name, "version": version,
        "license": info.get("license"), "license_file": declared_file,
        "registry_sha256": meta["checksum"], "source": url,
        "copied_files": sorted(copied),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--manifest", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    m = json.loads(args.manifest.read_text(encoding="utf-8"))
    tag, repo = m["tag"], m["repository"]
    if repo != "01M/snowball-lab":
        raise RuntimeError("Unexpected release identity")
    pre = prerelease_tag(tag)
    if run("git", "rev-parse", f"{tag}^{{commit}}").decode().strip() != m["source_commit"]:
        raise RuntimeError("Local release tag differs from the verified build")
    release = json.loads(run("gh", "release", "view", tag, "--repo", repo, "--json", "tagName,isDraft,isPrerelease"))
    if release != {"tagName": tag, "isDraft": True, "isPrerelease": pre}:
        raise RuntimeError("Expected the matching unpublished draft")
    out = args.out.resolve()
    if out.exists():
        raise RuntimeError(f"Output already exists: {out}")
    out.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp)
        run("gh", "release", "download", tag, "--repo", repo,
            "--pattern", "snowball-lab.wasm", "--pattern", "SHA256SUMS.txt",
            "--dir", str(work))
        wasm = (work / "snowball-lab.wasm").read_bytes()
        expected = m["wasm_sha256"]
        if len(wasm) != m["wasm_size"] or sha(wasm) != expected:
            raise RuntimeError("Draft WASM differs from the verified build")
        if (work / "SHA256SUMS.txt").read_text(encoding="ascii").strip() != f"{expected}  snowball-lab.wasm":
            raise RuntimeError("Draft checksum mismatch")
        partial = work / "THIRD_PARTY_LICENSES.zip"
        with zipfile.ZipFile(partial, "w", compression=zipfile.ZIP_DEFLATED) as z:
            for path in ("LICENSE", "THIRD_PARTY_NOTICES.md", "licenses/EUPL-1.2.txt"):
                z.writestr(path, tagged_file(tag, path))
            z.writestr("BUILD-IDENTITY.json", json.dumps(m, indent=2) + "\n")
            rust_notices(m, z)
            index = []
            for package in m["packages"]:
                print(f'Collecting {package["name"]} {package["version"]}', flush=True)
                index.append(crate_notices(package, z))
            z.writestr("DEPENDENCIES.json", json.dumps(index, indent=2) + "\n")
            z.writestr("README.txt", (
                f"Snowball Lab {tag} - companion license/source notices\n"
                f"WASM SHA-256: {expected}\n"
                f'Snowball Lab source: https://github.com/{repo}/tree/{m["source_commit"]}\n'
                f'Sunbird source: https://github.com/sunbird-tools/sunbird/tree/{m["sdk_commit"]}\n'
                f'Rust source: https://github.com/rust-lang/rust/tree/{m["rust_commit"]}\n'
                "Original Snowball Lab source: MIT; SDK: EUPL-1.2; other components retain their applicable terms.\n"
                "The package list deliberately includes guest build-time dependencies, not only linked code.\n"
                "Registry archives are checked against published registry checksums, not a retained build lockfile.\n"
                "Crate archives preserve published source and per-file notices. Review DEPENDENCIES.json and\n"
                "any applicable additional obligations before distribution. This bundle is not legal certification.\n"
            ))
        with zipfile.ZipFile(partial) as z:
            if z.testzip() is not None:
                raise RuntimeError("Notice ZIP integrity failure")
        # No partially generated output on a collection failure.
        with out.open("xb") as dest:
            dest.write(partial.read_bytes())
    print(f"Created {out} ({out.stat().st_size} bytes)")
    print(f"SHA-256: {sha(out.read_bytes())}")
    print("Review the package before uploading it to the draft. Nothing published.")


if __name__ == "__main__":
    main()
