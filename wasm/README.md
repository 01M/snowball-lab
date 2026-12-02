# Building Snowball Lab

The recommended installation is the ready-made [stable WASM release](https://github.com/01M/snowball-lab/releases/tag/v2.0.0). This guide is for development and building from source.

## Development status

**main: 2.1.0-dev.49** — pre-release polish, not a published release. Dev.25 adds separate accepted-state and stats receipt ages, account/segment accuracy labels, historical own-rank fallback and explicit missing-storage ambiguity. Dev.26 places top-level tabs outside a bounded scroll body, removes redundant Back to shop, and adds wide/compact tiled charts. Dev.27 paginates all retained journal, rank and segment history, newest first, ten rows per page. Export remains full-retained. Dev.28 remembers navigation within an account session, shows offer receipt timestamps, and adds a clipboard-only aggregate diagnostics report. Dev.29 shows the current segment's accepted-receipt span (not active play time) and separate marginal Wilson intervals for retained listed-chance groups. Dev.30 adds installation-wide Composer opt-out and selectable Ctrl+Alt+7/8/9 presets with separate persistent UI preferences; shortcut interception remains off after reload. Dev.31 adds selectable English/Russian presentation, saves language in the UI preference record (reads dev.30 schema 1, writes schema 2 on explicit change), and clarifies empty history/storage states. Canonical parsing, journal exports and diagnostics remain English. Translation/layout coverage in Phoenix is pending. Dev.32 reuses unchanged simulation scenarios, rejects out-of-tile line segments before floating-point clipping, fixes Refresh translation on language switch and adds a synthetic native performance harness. Dev.33 guards asynchronous Quick Actions and old-account UI state with in-memory epochs and invalidates exact personal rank evidence on routed malformed leaderboard rows. Dev.33 passed 138 native tests, packing, a native synthetic benchmark and principal live checks; further UI problems were identified from actual screenshots. Dev.35 starts UI Polish 2.0: compact snapshot status, grouped Overview figures and fractional accuracy indicator, full receipt details in Diagnostics. Dev.34 is a separate animation experiment, not merged. Dev.36 improves chart boundary markers, stroke visibility, scale and size labels, and includes an explicit local PNG image capability probe in Diagnostics. The tiled renderer remains the default. Dev.36 was shown running in Phoenix with fresh Overview, both SVG chart sizes and zero UI errors; the local PNG probe was blank despite accepted node creation. Dev.37 removes that probe, tightens Overview spacing, adds account heading and verified upgrade effects, unifies progress geometry with 21 bounded fill assets, and groups wide Trends in two columns. Optional experimental Braille text charts avoid SVG asset registration; font support is unverified. Dev.37 screenshots confirmed both SVG and Braille charts on Trends and Balance history, and compact Overview. Full test/build output was not supplied. Dev.38 adds balance-only receipt-window filtering, compact methodology toggles, equal wide Trends cells, and moves personal rank and active segment ahead of historical tables. Dev.39 compacts all five Economy sections, clarifies comparison deltas and their best positive displayed values, groups timing controls, and adds optional methodology. Model, storage and parser unchanged. Dev.40 separates Diagnostics into Status, Storage and Settings, groups counters and typed storage statuses, and restricts preference actions to the Settings body. Diagnostic export remains v1. Dev.41 completes a source-level cross-screen audit: tighter wrapping rows, no duplicate version strip, corrected Pelted terminology, explicit unknown storage counts, empty-state/export controls and visible chart scope caveats. Dev.41 passed all 153 native tests in 0.25 s; WASM compilation failed with E0308 in the Diagnostics branch of content(), introduced in dev.40. Dev.42 passed 153 native tests and WASM packing; screenshots of all five principal screens were reviewed. Dev.43 addresses observed layout issues: secondary navigation outside the scroll body, retention-aware analytics, compact metrics, Economy balance comparison and storage count clarity. Dev.43 is shown running in 17 supplied screenshots covering all 15 subviews; secondary navigation remains visible in the tested Session scroll. Exact build/test logs and remaining functional checks are pending. See the [master roadmap](ROADMAP.md) and release checklist. Dev.44 expands journal to 1024 and archive to 256; reads journal v3 at the same key and writes v4 on accepted events; archive v1 layout unchanged. Dev.45 adds retained journal event filters, archive throw filtering/accuracy, rank summary and changes, and clarifies model objectives and all-offer price. Model parameters unchanged. Dev.46 compacts all screens, adds direct Wide/Compact/Text choices, grouped numbers, retained/cumulative analytics distinction, diagnostic details and storage fill percentages. Dev.47 hardens initial writes and clarifies uncertainty. Combined native suite (166/166), benchmark and clean WASM pack passed; see release checklist section 13. Phoenix upgrade/restart and sampled history/filter/rank/RU Overview checks passed. Dev.48 makes Text the default chart renderer because the pinned desktop host has a process-global 1024-asset SVG registry without eviction. Wide/Compact remain optional with visible warning; if SVG is blank, choose Text. Dev.48 shown running on Sunbird host 2026.12.02.1126-eee357b with zero UI errors and working Text charts; user prefers compact SVG Trends. Dev.49 separates session chart choices: Trends defaults to Wide SVG, Balance history to Text. Both retain manual fallback and existing SVG warning. Choices are in-memory and reset on account change/reload, not persisted. Dev.49 build and targeted smoke checks pending. Native tests do not compile lib.rs against the SDK. Dev.23 (commit 2a18042) passed 103 native tests, clean WASM packing and the principal Windows/Phoenix integration and normal-restart checks. Dev.24 removes temporary journal cleanup after physical storage verification; its own build and smoke checks remain pending. See the release checklist for remaining negative scenarios and limitations. Stable v2.0.0 remains the recommended release.

The current observer includes account-scoped validation, bounded deduplication, separate MESSAGE_UPDATE handling, cumulative journal v3/v4, three leaderboard categories, session review, offline economy, local JSON/CSV export and optional Quick Actions / Ctrl+Alt+9. See [architecture](../ARCHITECTURE.md) for current behavior and [changelog](../CHANGELOG.md) for version-by-version history.

The journal reads valid current v3/v4 at the existing v3-named key; next accepted event writes v4. No pre-v3 import or deletion. Dev.43 cannot read v4, and older archive readers reject more than 32 rows. Back up the current storage file after normal close before updating; downgrade after writing new data is unsupported without a compatible backup (restoring it would discard subsequent observations). Temporary deletion was present in dev.18–23 and removed in dev.24 after the active installation's disk check confirmed no old journal keys. Existing archive and rank data are not retrospectively verified. Live self-stats ownership checks worked on the tested host; foreign/ambiguous live responses still need verification.

## Pre-release blocking checklist

See [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md) for the canonical checklist and dev.23 validation evidence. Temporary journal cleanup has been removed. Rebuild and verify the polished candidate preserves existing v3 history through the v4 upgrade before any stable release.

## Prerequisites (Windows)

- PowerShell 7 and Git
- Rust via rustup, with the Windows MSVC linker (Visual Studio Build Tools if needed)
- Binaryen's `wasm-opt` on PATH

The build script pins Sunbird SDK revision `3c0869fec4353e1dd46355c78f9b515c9eb0ffda` and Rust `nightly-2026-11-20`.

## Build and test

From a new checkout:

```powershell
git clone https://github.com/01M/snowball-lab.git
cd snowball-lab
```

For an existing checkout, use `git pull --ff-only`.

```powershell
$test = Join-Path $env:TEMP "snowball-dev49-tests.exe"
rustc --edition=2024 --test .\wasm\src\tests.rs -o $test
if ($LASTEXITCODE -ne 0) { throw "Test compilation failed" }
& $test
if ($LASTEXITCODE -ne 0) { throw "Tests failed" }

pwsh -File .\wasm\build.ps1 -OutputDir .\wasm\out\dev49
if ($LASTEXITCODE -ne 0) { throw "WASM build failed" }
explorer .\wasm\out\dev49
```

The development suite contains 166 expected tests. Install the output `snowball-lab.wasm` via Sunbird's local installer. The stable identity is still `snowball-lab`; update without deleting storage. Keep the stable binary and pre-upgrade storage backup; do not silently downgrade after v4 writes. Use a fresh SDK checkout for changed source; `-Reuse -WorkDir` is suitable only for a dedicated compatible checkout. The script discovers the complete src tree recursively, verifies copied source hashes and refuses changed or unexpected existing sources or output files. A fresh SDK checkout is recommended. The revised build script passed a clean dev.23 build with all ten source files verified. The polished candidate must be rebuilt.

To build the released 2.0.0 source rather than development main, check out tag `v2.0.0` in a separate checkout and follow its build instructions.

## Journal export

Open Session → Event journal and press Copy JSON or Copy CSV. Paste into a local editor. The export contains up to 1024 retained accepted entries in receipt order, not the full account history or a backup of internal storage. Timestamps are Unix milliseconds, not server execution times. Segment numbers start at 1 per export and are not persistent identifiers. Snapshot rows report the observed balance; earned/spent describe only verified individual events and must not be added to balance values. Missing and evicted observations are not reconstructed.

JSON has schema_version 1, scope retained_journal, retained_limit and events. CSV has a header, comma delimiters, CRLF rows and schema_version in each row. Both formats include receipt_ms, segment, event, upgrade (null/empty if not applicable), collected, earned, spent, balls, capacity, coins and listed_chance_pct. Counts and balances are numeric. Event and upgrade names are fixed ASCII tokens, not raw server text. Export includes neither account nor message snowflakes; timestamps and gameplay statistics are still personal activity data. Do not combine repeated exports without accounting for overlapping observations. No clipboard write occurs on automatic refresh or when there are no entries; the host does not confirm clipboard success.

## JavaScript reference and tests

The pinned [JavaScript 1.2.1 bundle](https://raw.githubusercontent.com/01M/snowball-lab/9e9a99048fbdead2f290a10dfc23f097fe51ba26/dist/snowball-lab-observer.js) can be installed with Sunbird's URL installer. Disable other observers first; JS and WASM have separate storage.

From the repository root:

```sh
node tests/observer-regression.mjs
node tests/mock-executor.mjs 60
```

The mock workload targets 100 synthetic events per second; its final truth is the last valid state before a deliberately malformed event. It does not measure native UI, actual storage or prove absence of memory leaks.

## Stable 2.0.0 validation

All 39 host-independent tests passed on Windows in 0.03 seconds. The WASM component built without warnings, and installation, five-screen navigation and persistence were reported working in Phoenix. The published binary is 121,775 bytes, with a matching SHA-256 digest on [GitHub Releases](https://github.com/01M/snowball-lab/releases/tag/v2.0.0).

Stable 2.0.0 uses its own storage namespace; prior beta/RC and JavaScript history is not migrated. See [architecture](../ARCHITECTURE.md), [game mechanics](../GAME_MECHANICS.md), [release notes](RELEASE_NOTES.md) and [historical benchmarks](../benchmarks/README.md) for details. Native benchmarks are not measurements of actual Phoenix runtime performance.

The [experiments directory](../experiments) preserves earlier development stages; see the [changelog](../CHANGELOG.md) for milestones. Do not commit credentials, personal logs or generated binaries.

## Native performance harness

Run from the repository root with an optimized standalone Rust build (no host or network):

```powershell
$bench = Join-Path $env:TEMP "snowball-dev49-bench.exe"
rustc --edition=2024 -O .\wasm\bench.rs -o $bench
if ($LASTEXITCODE -ne 0) { throw "Benchmark build failed" }
& $bench
if ($LASTEXITCODE -ne 0) { throw "Benchmark failed" }
```

Synthetic fixtures fill all retained capacities. The harness asserts round-trip equality, reports encoded bytes and median/p95 per-operation native time, and compares cold simulation, unchanged cache and one changed interval. It does not measure WASM, host IPC, SVG rendering, disk durability or process memory. See [PERFORMANCE.md](PERFORMANCE.md) for controlled Phoenix checks. No results claimed until executed.
