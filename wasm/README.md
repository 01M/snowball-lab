# Building Snowball Lab

The recommended installation is the ready-made [stable WASM release](https://github.com/01M/snowball-lab/releases/latest). This guide is for development and building from source.

## Source status

**main: 2.1.0** — final build verified. Download the latest published stable component from GitHub Releases.

The 2.1 update adds expanded local history, cumulative journal analytics, three leaderboard categories, retained history filters, JSON/CSV export, offline upgrade comparison/simulation, English/Russian UI, optional Composer quick actions and shortcut, and redacted diagnostics. See [release notes](RELEASE_NOTES.md) and [architecture](../ARCHITECTURE.md). Detailed development history is preserved in [CHANGELOG.md](../CHANGELOG.md).

Dev.47 passed 166 native tests, pinned SDK packaging and the full synthetic native benchmark. In-place history continuity, normal restart, sampled filters, rank history and Russian Overview were verified in Phoenix. Dev.48 ran on updated Sunbird 2026.12.02.1126-eee357b with zero reported UI errors and working Text charts. Dev.49 splits chart modes; final 2.1.0 changes version strings, documentation and fixes a chart callback compilation error. 166 native tests passed on 7c176e9, and clean WASM packaging passed on 006424a (native inputs unchanged). User confirms final component works; supplied binary matches the recorded SHA-256. See the release checklist for remaining unverified cases.

## Before updating

Keep the existing plugin identity and update in place. Close Phoenix normally and back up the active local storage file before changing versions. Do not delete history. The v4 journal reads valid v3 records in place; no deliberately deleted or pre-v3 archives are recovered. The expanded v1 segment archive and v4 journal may not be readable by older versions. Downgrade is not a supported history-preserving operation; restoring a backup discards observations recorded after it.

The pinned desktop host has a process-global 1024-unique-SVG registry. Trends defaults to Wide SVG, Balance history to Text; both provide independent Wide/Compact/Text choices. If SVG becomes blank or incomplete, switch to Text or restart Phoenix. Text uses approximate resolution. This mitigates, not fixes, the host limitation.

See [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md) for actual evidence and open checks. No automated game commands or outgoing requests are included in this build.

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
$test = Join-Path $env:TEMP "snowball-2.1.0-tests.exe"
rustc --edition=2024 --test .\wasm\src\tests.rs -o $test
if ($LASTEXITCODE -ne 0) { throw "Test compilation failed" }
& $test
if ($LASTEXITCODE -ne 0) { throw "Tests failed" }

pwsh -File .\wasm\build.ps1 -OutputDir .\wasm\out\v2.1.0
if ($LASTEXITCODE -ne 0) { throw "WASM build failed" }
explorer .\wasm\out\v2.1.0
```

The final source contains 166 expected native tests. Install the output `snowball-lab.wasm` via Sunbird's local installer. The stable identity is still `snowball-lab`; update without deleting storage. Keep the stable binary and pre-upgrade storage backup; do not silently downgrade after v4 writes. Use a fresh SDK checkout for changed source; `-Reuse -WorkDir` is suitable only for a dedicated compatible checkout. The script discovers the complete src tree recursively, verifies copied source hashes and refuses changed or unexpected existing sources or output files. A fresh SDK checkout is recommended. The pinned script passed a clean dev.47 build with all 12 source files plus Cargo.toml verified. Build the final source afresh.

To build the released 2.0.0 source rather than the prepared 2.1.0 source, check out tag `v2.0.0` in a separate checkout and follow its build instructions.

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

Stable 2.0.0 and 2.1.0 use the same plugin identity. Prior beta/RC and JavaScript history is not migrated. See [architecture](../ARCHITECTURE.md), [game mechanics](../GAME_MECHANICS.md), [release notes](RELEASE_NOTES.md) and [historical benchmarks](../benchmarks/README.md) for details. Native benchmarks are not measurements of actual Phoenix runtime performance.

The [experiments directory](../experiments) preserves earlier development stages; see the [changelog](../CHANGELOG.md) for milestones. Do not commit credentials, personal logs or generated binaries.

## Native performance harness

Run from the repository root with an optimized standalone Rust build (no host or network):

```powershell
$bench = Join-Path $env:TEMP "snowball-2.1.0-bench.exe"
rustc --edition=2024 -O .\wasm\bench.rs -o $bench
if ($LASTEXITCODE -ne 0) { throw "Benchmark build failed" }
& $bench
if ($LASTEXITCODE -ne 0) { throw "Benchmark failed" }
```

Synthetic fixtures fill all retained capacities. The harness asserts round-trip equality, reports encoded bytes and median/p95 per-operation native time, and compares cold simulation, unchanged cache and one changed interval. It does not measure WASM, host IPC, SVG rendering, disk durability or process memory. See [PERFORMANCE.md](PERFORMANCE.md) for controlled Phoenix checks. Dev.47 actual native measurements are recorded in the release checklist; repeat only when needed.

## GitHub Actions and future releases

CI builds on Windows using the existing pinned SDK/build script, Rust nightly and Binaryen 133 (archive SHA-256 verified). It runs native tests and produces the optimized component and checksum as a 14-day artifact. Source/build changes on main and PRs trigger CI; docs-only changes do not. Manual CI runs are available. No host smoke test is automated.

For a new stable release, update the Cargo version, plugin manifest/UI version and public release notes on main; pass CI, then push a new matching vX.Y.Z tag on main. The release workflow checks tag ancestry and version, calls CI and creates a draft release with the exact artifact and checksum. It never replaces an existing release or automatically publishes a draft. Install the draft's binary in Phoenix and verify it before publishing manually as Latest. CI builds may differ byte-for-byte from prior local builds; do not substitute a different build after testing.

Publishing a stable Latest release triggers distribution. It downloads the two actual release assets, verifies the checksum and GitHub asset digests, and updates only the WASM file on the existing distribution branch, using the previous blob SHA as a conflict guard. Older/non-Latest releases and prereleases do not replace the stable URL. If needed, manually dispatch Stable distribution from main; the run is a no-op when the identical blob is already installed. No rebuild or tag movement occurs. The distribution branch must already contain the WASM file. Publishing from another workflow using GITHUB_TOKEN does not reliably trigger another workflow; manual publication is intentional.

The first workflow execution must be verified before relying on CI or future publishing. No change to the already published v2.1.0 binary, tag or distribution is required.

## Experimental branch: Companion diagnostics

The experimental WASM build 2.1.1-dev.5.auto.11 is based on stable 2.1.0.
Stable installation URLs and release artifacts still refer to the stable
release. Use paired Companion 0.7.0. This branch adds an explicit HTTP
grant and an opt-in local diagnostic stream (protocol v2).

Start and stop the stream from Diagnostics > Status. No command dispatch,
no periodic heartbeat and no automatic restart. The receiver is bounded
to one 30-minute session; restart it with a fresh key after a failure.
See [Companion documentation](../companion/README.md).

The bot-immunity refusal is recognized separately in Tracker diagnostics,
but encoded as rejected in protocol v2 for backward compatibility.

Protocol v3 adds collect cooldown and documented refill threshold to
observed snapshots. Pair with Companion 0.10.0. Old v2 cannot decode v3.

Refill threshold is the validated shop's current shovel effect; missing
shop means timing unavailable. Main's known refusal handling is included.
