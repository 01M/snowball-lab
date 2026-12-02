# Building Snowball Lab

The recommended installation is the ready-made [stable WASM release](https://github.com/01M/snowball-lab/releases/tag/v2.0.0). This guide is for development and building from source.

## Development status

**main: 2.1.0-dev.23** — pre-release source audit, not a validated release. The latest reported successful development build is dev.8 (58 native tests and WASM packing); dev.9–23 still require combined native, packing and Phoenix validation. Stable v2.0.0 remains the recommended release.

The current observer includes account-scoped validation, bounded deduplication, separate MESSAGE_UPDATE handling, cumulative journal v3, three leaderboard categories, session review, offline economy, local JSON/CSV export and optional Quick Actions / Ctrl+Alt+9. See [architecture](../ARCHITECTURE.md) for current behavior and [changelog](../CHANGELOG.md) for version-by-version history.

The new journal intentionally starts empty and never migrates v1/v2. Dev.18+ contains temporary deletion of obsolete journal keys. Existing archive and rank data are not retrospectively verified. The exact live self-stats subject mention format is still unconfirmed; prior probes redacted it.

## Pre-release blocking checklist

See [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md) for the canonical checklist. In particular, verify old journal cleanup in Phoenix and remove the temporary `storage::delete` calls before stable release. Do not delete the v3 journal.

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
$test = Join-Path $env:TEMP "snowball-dev23-tests.exe"
rustc --edition=2024 --test .\wasm\src\tests.rs -o $test
if ($LASTEXITCODE -ne 0) { throw "Test compilation failed" }
& $test
if ($LASTEXITCODE -ne 0) { throw "Tests failed" }

pwsh -File .\wasm\build.ps1 -OutputDir .\wasm\out\dev23
if ($LASTEXITCODE -ne 0) { throw "WASM build failed" }
explorer .\wasm\out\dev23
```

The development suite contains 103 expected tests. Install the output `snowball-lab.wasm` via Sunbird's local installer. The stable identity is still `snowball-lab`; update without deleting storage. Keep the stable binary for rollback. Use a fresh SDK checkout for changed source; `-Reuse -WorkDir` is suitable only for a dedicated compatible checkout. The script discovers the complete src tree recursively, verifies copied source hashes and refuses changed or unexpected existing sources or output files. A fresh SDK checkout is recommended. The build script has not yet been executed after this change.

To build the released 2.0.0 source rather than development main, check out tag `v2.0.0` in a separate checkout and follow its build instructions.

## Journal export

Open Session → Event journal and press Copy JSON or Copy CSV. Paste into a local editor. The export contains up to 128 retained accepted entries in receipt order, not the full account history or a backup of internal storage. Timestamps are Unix milliseconds, not server execution times. Segment numbers start at 1 per export and are not persistent identifiers. Snapshot rows report the observed balance; earned/spent describe only verified individual events and must not be added to balance values. Missing and evicted observations are not reconstructed.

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
