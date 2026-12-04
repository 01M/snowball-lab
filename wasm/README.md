# Building Snowball Lab

The recommended installation is the ready-made [stable WASM release](https://github.com/01M/snowball-lab/releases/latest). This guide is for development and building from source.

## Source status

**Stable release: 2.1.2; main: 2.2.0-dev.16** — automatic observation of both snowball channels with shared history. Push and tag CI passed 176/176; user confirms the CI candidate works in Phoenix and public leaderboards are shared. Published WASM digest differs from the same-size CI candidate; user elected to skip repeat live testing. Release notice bundle published and automatic distribution succeeded. Development dev.10 exposes independent Endgame MAX projections and optional observed rate comparison. All planned economy features now have UI source; polish and host validation remain. The existing simulation remains unchanged. Dev.1 CI passed 180/180; dev.2 passed 185/185; dev.3 passed 195/195; dev.4 passed 201/201; dev.5 passed 209/209; dev.6 passed 217/217; dev.7 passed 223/223; dev.8 passed 225/225; dev.9 passed 227/227; dev.10 passed 229/229; [dev.11 audit ledger](ECONOMY_AUDIT.md) recorded, dev.11 evidence hardening passed 233/233; dev.12 enables every planner horizon with a deterministic bounded search profile (236/236); dev.13 adds explicit hypothetical collection policy, legacy default retained (243/243); dev.14 clarifies strategy outcomes and permits an explicit frozen MAX forecast for compatible inventory/balance drift (246/246); dev.15 polishes Economy navigation and compact layouts (247/247); dev.16 adds opt-in guest performance measurements and synthetic probes, CI/host pending. See [integration contract](PLANNER.md). See [optimizer methodology](OPTIMIZER.md), [forecast methodology](FORECAST.md) and [endgame methodology](ENDGAME.md). See [roadmap](ROADMAP.md).

The 2.1 update adds expanded local history, cumulative journal analytics, three leaderboard categories, retained history filters, JSON/CSV export, offline upgrade comparison/simulation, English/Russian UI, optional Composer quick actions and shortcut, and redacted diagnostics. See [2.1.0 release notes](https://github.com/01M/snowball-lab/releases/tag/v2.1.0), [2.1.1 release notes](https://github.com/01M/snowball-lab/releases/tag/v2.1.1), [2.1.2 release notes](RELEASE_NOTES.md) and [architecture](../ARCHITECTURE.md). Detailed development history is preserved in [CHANGELOG.md](../CHANGELOG.md).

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
$test = Join-Path $env:TEMP "snowball-2.1.2-tests.exe"
rustc --edition=2024 --test .\wasm\src\tests.rs -o $test
if ($LASTEXITCODE -ne 0) { throw "Test compilation failed" }
& $test
if ($LASTEXITCODE -ne 0) { throw "Tests failed" }

pwsh -File .\wasm\build.ps1 -OutputDir .\wasm\out\v2.1.2
if ($LASTEXITCODE -ne 0) { throw "WASM build failed" }
explorer .\wasm\out\v2.1.2
```

The 2.1.2 release passed 176 native tests in both push and tag CI (three new tests over 2.1.1). Install the output `snowball-lab.wasm` via Sunbird's local installer. The stable identity is still `snowball-lab`; update without deleting storage. Keep the stable binary and pre-upgrade storage backup; do not silently downgrade after v4 writes. Use a fresh SDK checkout for changed source; `-Reuse -WorkDir` is suitable only for a dedicated compatible checkout. The script discovers the complete src tree recursively, verifies copied source hashes and refuses changed or unexpected existing sources or output files. A fresh SDK checkout is recommended. The pinned script passed a clean dev.47 build with all 12 source files plus Cargo.toml verified. Build the final source afresh.

To build a previous release rather than the current source, check out its tag (`v2.1.0` or `v2.0.0`) in a separate checkout and follow its build instructions.

## Journal export

Open Session → Event journal and press Copy JSON or Copy CSV. Paste into a local editor. The export contains up to 1024 retained accepted entries in receipt order, not the full account history or a backup of internal storage. Timestamps are Unix milliseconds, not server execution times. Segment numbers start at 1 per export and are not persistent identifiers. Snapshot rows report the observed balance; earned/spent describe only verified individual events and must not be added to balance values. Missing and evicted observations are not reconstructed.

JSON has schema_version 1, scope retained_journal, retained_limit and events. CSV has a header, comma delimiters, CRLF rows and schema_version in each row. Both formats include receipt_ms, segment, event, upgrade (null/empty if not applicable), collected, earned, spent, balls, capacity, coins and listed_chance_pct. Counts and balances are numeric. Event and upgrade names are fixed ASCII tokens, not raw server text. Export includes neither account nor message snowflakes; timestamps and gameplay statistics are still personal activity data. Do not combine repeated exports without accounting for overlapping observations. No clipboard write occurs on automatic refresh or when there are no entries; the host does not confirm clipboard success.

## Historical JavaScript reference and tests

The pinned [JavaScript 1.2.1 bundle](https://raw.githubusercontent.com/01M/snowball-lab/9e9a99048fbdead2f290a10dfc23f097fe51ba26/dist/snowball-lab-observer.js) can be installed with Sunbird's URL installer. Disable other observers first; JS and WASM have separate storage.

From the repository root:

```sh
node tests/observer-regression.mjs
node tests/mock-executor.mjs 60
```

The mock workload targets 100 synthetic events per second; its final truth is the last valid state before a deliberately malformed event. It does not measure native UI, actual storage or prove absence of memory leaks.

## Historical 2.0.0 validation

All 39 host-independent tests passed on Windows in 0.03 seconds. The WASM component built without warnings, and installation, five-screen navigation and persistence were reported working in Phoenix. The published binary is 121,775 bytes, with a matching SHA-256 digest on [GitHub Releases](https://github.com/01M/snowball-lab/releases/tag/v2.0.0).

Stable 2.0.0, 2.1.0 and 2.1.1 use the same plugin identity. This does not imply backward storage compatibility. Prior beta/RC and JavaScript history is not migrated. See [architecture](../ARCHITECTURE.md), [game mechanics](../GAME_MECHANICS.md), [release notes](RELEASE_NOTES.md) and [historical benchmarks](../benchmarks/README.md) for details. Native benchmarks are not measurements of actual Phoenix runtime performance.

The [experiments directory](../experiments) preserves earlier development stages; see the [changelog](../CHANGELOG.md) for milestones. Do not commit credentials, personal logs or generated binaries.

## Native performance harness

Run from the repository root with an optimized standalone Rust build (no host or network):

```powershell
$bench = Join-Path $env:TEMP "snowball-native-bench.exe"
rustc --edition=2024 -O .\wasm\bench.rs -o $bench
if ($LASTEXITCODE -ne 0) { throw "Benchmark build failed" }
& $bench
if ($LASTEXITCODE -ne 0) { throw "Benchmark failed" }
```

Synthetic fixtures fill all retained capacities. The harness asserts round-trip equality, reports encoded bytes and median/p95 per-operation native time, and compares cold simulation, unchanged cache and one changed interval. It does not measure WASM, host IPC, SVG rendering, disk durability or process memory. See [PERFORMANCE.md](PERFORMANCE.md) for controlled Phoenix checks. Dev.47 actual native measurements are recorded in the release checklist; repeat only when needed.

## GitHub Actions and future releases

CI builds on Windows using the existing pinned SDK/build script, Rust nightly and Binaryen 133 (archive SHA-256 verified). It runs native tests and produces the optimized component and checksum as a 14-day artifact. Source/build and selected workflow changes on main and PRs trigger CI; ordinary docs-only changes do not. Manual CI runs are available. No host smoke test is automated.

For a new stable release, update the Cargo version, plugin manifest/UI version and public release notes on main; pass CI, then push a new matching vX.Y.Z tag on main. The release workflow checks tag ancestry and version, calls CI and creates a draft release with the exact artifact and checksum. The first H1 in RELEASE_NOTES.md supplies the release title and is excluded from the generated body (workflow updated after v2.1.1; next real draft will exercise this change). It never replaces an existing release or automatically publishes a draft. Review the exact draft artifact and perform risk-appropriate host verification, documenting any explicit user-approved deferrals. Prepare and attach the release-specific third-party notice/source bundle before manually publishing as Latest. CI builds may differ byte-for-byte from prior local builds; do not substitute a different build after testing.

Publishing a stable Latest release triggers distribution. It downloads the WASM and checksum release assets (the companion notice ZIP remains available on Releases), verifies the checksum and GitHub asset digests, and updates only the WASM file on the existing distribution branch, using the previous blob SHA as a conflict guard. Older/non-Latest releases and prereleases do not replace the stable URL. If needed, manually dispatch Stable distribution from main; the run is a no-op when the identical blob is already installed. No rebuild or tag movement occurs. The distribution branch must already contain the WASM file. Publishing from another workflow using GITHUB_TOKEN does not reliably trigger another workflow; manual publication is intentional.

The initial end-to-end release workflow was verified with v2.1.1: CI, automatic draft, manual publication, and automatic stable distribution all succeeded. See the release checklist for exact evidence.

## Release-specific notices

For each new version, derive a new manifest from its actual guest build logs, verify the release artifact, review dependency/license scope, and use the matching manifest with the notice collector. Do not reuse the v2.1.1 manifest for a different version. The collector currently requires an unpublished matching draft, Python 3.11+, authenticated gh and the pinned Rust nightly.

Historical example (already completed for v2.1.1; do not rerun against the published release):

```powershell
$bundle = Join-Path $env:TEMP "snowball-lab-v2.1.1-THIRD_PARTY_LICENSES.zip"
py -3 wasm/tools/collect_notices.py --manifest wasm/licenses/v2.1.1.json --out $bundle
if ($LASTEXITCODE -ne 0) { throw "Notice collection failed" }
```

For a new draft, review the ZIP and its dependency index; then upload as `THIRD_PARTY_LICENSES.zip` to that draft. The collector requires the actual draft artifact to match its recorded checksum, rejects an existing output, and does not publish. If the pinned toolchain's COPYRIGHT-library.html is missing or any source/notice fails verification, stop rather than distributing an incomplete bundle. This companion package does not relicense dependencies or certify the legal status of the combined binary. The exact release tag and build remain unchanged.
