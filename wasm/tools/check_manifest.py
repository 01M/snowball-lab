#!/usr/bin/env python3
"""Check the actual Sunbird custom section inside a WASM component.

Checks metadata, not arbitrary WASM semantics or host ABI compatibility.
The host uses wasmparser to find the core module's sunbird:manifest.
"""
import argparse
import json
from pathlib import Path
import tomllib

CORE = b"\x00asm\x01\x00\x00\x00"
COMPONENT = b"\x00asm\x0d\x00\x01\x00"
NAME = b"sunbird:manifest"
DESCRIPTION = "Snowball game statistics, leaderboard history and upgrade planner"


def u32(data, pos):
    value = 0
    for shift in range(0, 35, 7):
        if pos >= len(data):
            raise ValueError("Truncated section length")
        byte = data[pos]
        pos += 1
        if shift == 28 and byte > 15:
            raise ValueError("Invalid u32 LEB128")
        value |= (byte & 127) << shift
        if byte < 128:
            return value, pos
    raise ValueError("Invalid u32 LEB128")


def sections(data, depth=0):
    if depth > 32:
        raise ValueError("Excessive module nesting")
    header = data[:8]
    if header not in (CORE, COMPONENT):
        raise ValueError("Invalid WASM header")
    pos = 8
    while pos < len(data):
        kind = data[pos]
        length, start = u32(data, pos + 1)
        end = start + length
        if end > len(data):
            raise ValueError("Truncated WASM section")
        payload = data[start:end]
        if kind == 0:
            n, offset = u32(payload, 0)
            if n > len(payload) - offset:
                raise ValueError("Truncated custom section name")
            if payload[offset:offset+n] == NAME:
                yield payload[offset+n:]
        elif header == COMPONENT and kind in (1, 4):
            expected = CORE if kind == 1 else COMPONENT
            if payload[:8] != expected:
                raise ValueError("Invalid nested WASM header")
            yield from sections(payload, depth + 1)
        pos = end


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("Duplicate manifest key: " + key)
        result[key] = value
    return result


def verify(data, package):
    if data[:8] != COMPONENT:
        raise ValueError("Not a WASM component")
    matches = list(sections(data))
    if len(matches) != 1:
        raise ValueError(f"Expected exactly one Sunbird manifest, found {len(matches)}")
    m = json.loads(matches[0], object_pairs_hook=unique_object)
    if package["name"] != "snowball-lab":
        raise ValueError("Unexpected Cargo package identity")
    # Sunbird compares build strings lexically. Stable 0.8.3 is the first
    # release with settings.define-shortcuts. Omit the build's commit suffix.
    expected = {"version": package["version"], "author": "01M",
                "description": DESCRIPTION, "platform": ["desktop"],
                "min-sunbird": "2026.12.14.2141"}
    if m != expected:
        raise ValueError(f"Unexpected manifest: {m!r}; expected {expected!r}")
    return m


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("wasm", type=Path)
    parser.add_argument("--cargo", type=Path, required=True)
    args = parser.parse_args()
    package = tomllib.loads(args.cargo.read_text(encoding="utf-8"))["package"]
    m = verify(args.wasm.read_bytes(), package)
    print("Verified embedded Sunbird manifest: " + json.dumps(m, sort_keys=True))


if __name__ == "__main__":
    main()
