# Storage investigation — roadmap 1.1

Historical static investigation of the pinned host. The plugin-side retention and first-write safeguards have since changed; consult [current architecture](../ARCHITECTURE.md) for current behavior. Current dev.35 source review confirms host caching, queued/coalesced writes and atomic backing-file replacement, but no guest durability acknowledgment. See [current storage contract](../ARCHITECTURE.md#storage); the historical investigation below remains pinned to its original revision.

2026-12-02. Snowball Lab dev.43, source baseline db1ff2b; documentation baseline 8b3ef9b. Sunbird source pinned by build.ps1: 3c0869fec4353e1dd46355c78f9b515c9eb0ffda. This is a static source investigation, not a disk benchmark or a guarantee about the exact installed host binary.

## Sources (exact pin)

- [WIT storage contract](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/wit/types.wit#L44-L52).
- [WASM storage implementation](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/crates/runtime/src/wasm/imports.rs#L207-L379).
- [Runtime storage path](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/crates/runtime/src/lib.rs#L991-L994).
- [Atomic replacement implementation](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/crates/runtime/src/atomic_file.rs).
- [WASM engine configuration](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/crates/runtime/src/wasm/mod.rs#L312-L332), [session CPU budgets](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/crates/runtime/src/wasm/session.rs#L75-L93), [epoch callback](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/crates/runtime/src/wasm/session.rs#L333-L357).
- [JS storage](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/crates/runtime/src/js/storage.rs).
- [Read-only Phoenix SQL](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/crates/runtime/src/store.rs): not a writable plugin database.

## Verified static behavior

The WIT interface exposes get(key) -> option<string>, set(key,json) -> result<(),bad-json|disk>, delete(key) and keys(). It provides no quota query, durable-write acknowledgment, transaction or guest flush. Storage is one JSON object per plugin at <Sunbird home>/storage/<plugin>.json; WASM and old JS refer to the same file for the same plugin identity. Do not run competing JS and WASM writers; the inspected shared-state writer protection applies to WASM copies, not a cross-runtime guarantee.

The WASM host validates raw JSON on set, updates a BTreeMap<String, Box<RawValue>> in memory and marks the shared file dirty. The map is loaded lazily; existing malformed or unreadable files return errors rather than being replaced; a missing file is treated as an empty map. get suppresses errors to None and keys suppresses them to an empty vector, so neither proves data absence. A per-path shared Arc/Weak state permits replacement WASM instances to see queued changes while shared state survives. Reads can return in-memory changes; read-after-write is not disk verification.

The worker serializes the entire map under its mutex, releases the mutex, writes a same-directory temporary file, calls sync_all on the file, closes it and renames it over the destination. Changes arriving during writing set dirty again. Multiple updates may coalesce; there is no guarantee of one disk write per event, fixed flush interval or transactional grouping across separate set calls. Although I/O is detached, host serialization under the shared lock can block another get/set. Full-file write amplification applies even to a tiny changed key, and multiple account records can accumulate in the same file. Splitting a journal into multiple keys would not remove full-file serialization or disk writes; it may reduce guest encoding/copy cost but would add consistency/migration complexity.

The writer records a failed write in a sticky flag, which the next write_behind consumes. set may return Disk from a preceding failure after the new value was already inserted and a new write scheduled. A failed disk write without a new dirty change does not itself mark dirty for automatic retry. Do not interpret that error as a rollback or an Ok as disk confirmation. The internal host flush(wait) waits for outstanding writers only up to the supplied duration; it is not exposed to the guest and does not report successful durability. Actual shutdown call coverage was not established in this review. sync_all + rename protects against many partial writes, not all power-loss/crash cases; no parent-directory sync is shown in atomic_file.rs. Do not induce actual failure or corrupt user storage.

## Limits

No explicit per-value byte ceiling, total-file quota or key-count limit was found in the WIT contract or inspected get/set/read/writer implementations. This is a scoped negative finding, not proof of unlimited storage. Host allocations, JSON parsing, WASM ABI copies, guest encoding/decoding, lock contention, disk space and filesystem behavior constrain practical sizes. Wasmtime sets memory_reservation(128 << 20) and max_wasm_stack(256 << 10); reservation is not a storage quota or hard guest-memory cap. No explicit Store limiter was found in the inspected store constructor. The session source uses a 100 ms blocking CPU budget, 5 s async burst budget and 20 ms lock wait; epoch interruption measures guest thread CPU, not simply elapsed wall-clock latency. These are execution constraints, not permissible storage sizes. Exact installed host build equivalence and platform behavior need validation.

## Consequences for Snowball Lab

Dev.43 screenshot evidence: 117/128 journal entries, 28/32 archived segments. Dev.33 synthetic full-record encoded sizes from RELEASE_CHECKLIST: journal 9135 B, archive 3549 B, board 213020 B, combined history 7206 B. Not actual disk or peak memory measurements. A rough linear estimate for 1024 journal rows is ~71 KiB and 256 archive rows ~28 KiB, versus ~9 and ~3.5 KiB now; actual encoded size depends on fields, headers and data. Three full boards at that fixture size total ~624 KiB before other records; one account's expanded journal/archive would add roughly 87 KiB over existing full fixtures. These estimates are candidates for experiments, not approved retention limits.

Prefer retaining immediate queueing and existing keys/codecs if compatible; avoid unnecessary writes and user-visible data loss. No decision yet on capacity, key schema, migration or downgrade handling. Larger guest arrays may require changes beyond a constant: decode bounds, checksums, validation, cumulative vs retained analytics, graph and export costs, and old-reader behavior. Next inspect every relevant codec and call site (roadmap 1.2), then choose bounded retention (1.3–1.5). In particular, if an old build rejects expanded records, preserve rollback data or explicitly gate rollback; never let missing/invalid data silently become an empty overwrite.

## Practical validation plan (later stages)

- Synthetic full and worst-case encoded records for 128/512/1024/2048 journal and 32/128/256 archive, plus three full boards and multiple-account fixtures. Measure size, encode/decode, guest peak allocation, export and chart operations separately.
- Measure native median/p95 using existing harness, then actual Phoenix/WASM with a safe isolated test identity/namespace if a storage probe is needed; do not write synthetic observations into real history. No extra grants or outgoing gameplay actions.
- Compare complete-file size and queue/normal-restart behavior with before/after counts; verify disk separately by read-only inspection after normal close, redact all keys/IDs and do not upload personal JSON. No assumption that queued status is durable. Record host build and timing method.
- Check normal upgrade, account isolation, old reader behavior, bounded corruption fixtures, monotonic cumulative totals, eviction counts, no live-state restoration from history, and unchanged export semantics where promised.
- Choose conservative limits only after measuring. Defer chunking/compression/database changes unless evidence justifies them.

## Status

Roadmap 1.1 static source review complete; empirical capacity, actual shutdown durability and installed-host performance remain open under 1.2–1.9/9/10. No source code, storage records, version or runtime behavior changed.
