# Building Snowball Lab

The recommended installation is the ready-made [stable WASM release](https://github.com/01M/snowball-lab/releases/latest). This guide is for development and building from source.

## Source status

| Track | Status |
| --- | --- |
| Stable installation / distribution | [Latest published release](https://github.com/01M/snowball-lab/releases/latest) and [distribution branch](https://github.com/01M/snowball-lab/tree/distribution). |
| Release source | 2.2.1-dev.27 — redesign R8.1; v2.2.0 remains stable. See [integration audit](SUNBIRD_INTEGRATION.md) and [refactoring audit](REFACTORING_AUDIT.md). |
| Latest CI-verified development build | 2.2.1-dev.26, [CI #165](https://github.com/01M/snowball-lab/actions/runs/49217230235), 277/277 native tests, 12/12 manifest tests, both benchmarks and WASM/component verification passed, no compiler warnings in inspected logs. All five core EN visual batches reviewed; Scores correction and behavioral/edge-state acceptance pending. See [working audit and next-session handoff](REDESIGN_WORKING_NOTES.md#start-here--передача-следующей-сессии-актуально-на-2026-12-14). |
| Phoenix acceptance | H05–H17 sampled corrected layouts, MAX analysis and guest performance; H18 user-confirmed final release smoke passed. Residual gaps remain documented. |

Road to MAX and Beyond adds the dated complete reference, remaining-cost estimate, multi-level strategy planner, MAX forecast and paired payback, independent Endgame projection and optional retained receipt comparison. AnySpace remains the default collection rule; FullYield is an explicitly selected alternative. The stable one-step simulator, observer and storage formats are retained. The candidate also includes opt-in performance measurements and isolated synthetic probes.

Use [RELEASE_VALIDATION.md](RELEASE_VALIDATION.md) for the active acceptance and publication gates, [ECONOMY_AUDIT.md](ECONOMY_AUDIT.md) for audit history, and [CHANGELOG.md](../CHANGELOG.md) for version history. See [Planner](PLANNER.md), [Optimizer](OPTIMIZER.md), [Forecast](FORECAST.md), [Endgame](ENDGAME.md), [Performance](PERFORMANCE.md) and [Architecture](../ARCHITECTURE.md) for methodology and limits.

Stable v2.1.2: push and tag CI passed 176/176; the user confirmed the push candidate worked in Phoenix and both channels share personal stats and public leaderboards. The same-size published WASM has a different digest; repeat live testing of that exact binary was omitted by user decision. Version-specific notices and distribution succeeded. Historical evidence, including the 2.1.0 upgrade/restart and earlier UI sampling, remains in [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md).

## Before updating

Keep the existing plugin identity and update in place. Close Phoenix normally and back up the active local storage file before changing versions. Do not delete history. The v4 journal reads valid v3 records in place; no deliberately deleted or pre-v3 archives are recovered. The expanded v1 segment archive and v4 journal may not be readable by older versions. Downgrade is not a supported history-preserving operation; restoring a backup discards observations recorded after it.

The pinned desktop host has a process-global 1024-unique-SVG registry. Trends defaults to Wide SVG, Balance history to Text; both provide independent Wide/Compact/Text choices. If SVG becomes blank or incomplete, switch to Text or restart Phoenix. Text uses approximate resolution. dev.23 Trends uses a bounded palette of at most 581 distinct SVG bodies; the balance SVG renderer is unchanged. This mitigates, not fixes, the shared host limitation. See [CHART_RENDERING.md](CHART_RENDERING.md).

See [RELEASE_VALIDATION.md](RELEASE_VALIDATION.md) for active candidate checks and [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md) for historical stable release evidence. No automated game commands or outgoing requests are included in this build.

## Prerequisites (Windows)

- PowerShell 7 and Git
- Rust via rustup, with the Windows MSVC linker (Visual Studio Build Tools if needed)
- Binaryen's `wasm-opt` on PATH

The 2.2.1-dev.27 development build pins Sunbird SDK revision `d4ea59d6f6f4faaaaa09c49eb0a82a68ba77b913` (latest upstream main at selection on 2026-12-10, SDK 0.8.0) and retains Rust `nightly-2026-11-20`. Its candidate minimum host metadata is 0.8.0. Use the compatible Prerelease host for development smoke; [v0.8.0](https://github.com/sunbird-tools/sunbird/releases/tag/v0.8.0) itself predates native controls, and the rolling channel may have advanced since the pin was selected. Do not treat the minimum version as a verified compatibility floor. dev.13 uses native progress imports; the legacy SVG fallback cannot compensate for missing WASM imports on older hosts. dev.12 remains the no-new-control comparison baseline. Stable v2.2.0 retains its original SDK revision. dev.12 passed CI and maintainer-reported host smoke; dev.13 initial CI #151 failed to check out the previous SDK after upstream history diverged; CI #152 and English desktop native progress acceptance passed on the Prerelease build 0223a64ab / Phoenix 2.0.100825. Stable 0.8.0 failed to link the new UI import. See integration audit for remaining compatibility and performance gates. dev.14 adds page-local draft sliders with explicit Apply (CI #153 passed); dev.15 adds Planner and Endgame horizon dropdowns to the same draft. dev.14 screenshots show working slider input at endpoints but clipped thumbs; Apply and calculations remain unverified. dev.15 CI #154 passed (263 native tests); dropdown host acceptance pending. dev.16 adds segmented goals and collection policies (CI #155 passed, 264 native tests); host acceptance pending. dev.17 adds Settings language radio and Composer/Performance checkboxes (CI #156 passed, 264 native tests); host acceptance pending. dev.18 adds Economy badges; CI #157 passed and host screenshot audit found red default badges, overlapping segmented controls, radio fallback and slider clipping. dev.19 begins redesign R1 with compact choice buttons, explicit success badge fill, shorter scenario labels and display formatting; CI #158 passed (266 native, 12 manifest tests); seven EN screenshots establish partial visual acceptance. dev.20 R2 separates persistent destinations from content filters/actions and combines Economy destinations into one wrapping row; CI #159 passed (266 native, 12 manifest tests), host acceptance pending. The control fallback applies only after the WASM imports link.

## Build and test

For a new checkout:

```powershell
git clone https://github.com/01M/snowball-lab.git
cd snowball-lab
```

For an existing checkout, inspect `git status --short` before changing anything. Use `git pull --ff-only` only from the intended clean branch; do not discard local changes. To build an exact candidate, use a separate clean checkout at its commit. Use a fresh output directory and record the actual commit and hash.

```powershell
git status --short
git log -1 --oneline
rustup toolchain install nightly-2026-11-20 --profile minimal --component rust-src --target wasm32-unknown-unknown
if ($LASTEXITCODE -ne 0) { throw "Toolchain installation failed" }
$test = Join-Path $env:TEMP ("snowball-tests-" + [guid]::NewGuid().ToString("N") + ".exe")
rustc +nightly-2026-11-20 --edition=2024 -D warnings --test .\wasm\src\tests.rs -o $test
if ($LASTEXITCODE -ne 0) { throw "Test compilation failed" }
& $test
if ($LASTEXITCODE -ne 0) { throw "Tests failed" }

$commit = (git rev-parse --short HEAD).Trim()
if ($LASTEXITCODE -ne 0) { throw "Could not resolve source commit" }
$out = Join-Path $PWD ("wasm/out/" + $commit + "-" + [guid]::NewGuid().ToString("N"))
pwsh -File .\wasm\build.ps1 -OutputDir $out
if ($LASTEXITCODE -ne 0) { throw "WASM build failed" }
Get-FileHash -LiteralPath (Join-Path $out "snowball-lab.wasm") -Algorithm SHA256
```

The current native suite checks the dated catalog against the actual repository Markdown table. Use the complete checkout, not a copied src directory, for native tests. The build script validates package identity and SDK plugin version against Cargo.toml, discovers all source files, verifies copied source, package README and manifest hashes and refuses changed or unexpected source or existing output. Use a fresh SDK checkout for changed source; `-Reuse -WorkDir` is suitable only for a dedicated compatible checkout.

Install the verified output via Sunbird's local installer only for development testing. Keep stable binary and pre-upgrade storage backup. Prefer the exact CI candidate artifact with its SHA256SUMS.txt for shared host validation; do not mix local/CI/tag-build evidence. Instructions above do not publish or update the stable distribution. For earlier release builds use the corresponding tag in a separate checkout.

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

The [historical experiments index](../experiments/README.md) links to the immutable archived source revision and separate-worktree reproduction instructions. Earlier prototypes are no longer duplicated in the active checkout; see the [changelog](../CHANGELOG.md) for milestones. Do not commit credentials, personal logs or generated binaries.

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

CI builds on Windows using the existing pinned SDK/build script, Rust nightly and Binaryen 133 (archive SHA-256 verified). It runs native tests and produces the optimized component and checksum as a 14-day artifact. Source/build, both native benchmark harnesses, the reference mechanics document and selected workflow changes on main and PRs trigger CI; other docs-only changes do not. CI treats native test warnings as errors and runs both optimized synthetic benchmark harnesses. The reference document is checked by a native test, not embedded into the guest. Manual CI runs are available. No host smoke test is automated.

For a new stable release, first close or explicitly accept outstanding [release gates](RELEASE_VALIDATION.md) and obtain explicit approval to create a tag. Update the Cargo version, SDK plugin attribute version and public release notes on main; runtime labels derive from Cargo. Pass CI, then push a new matching vX.Y.Z tag on main only when authorized. The release workflow checks tag ancestry and version, calls CI and creates a draft release with the exact artifact and checksum. The first H1 in RELEASE_NOTES.md supplies the release title and is excluded from the generated body (title/body separation verified in the v2.1.2 draft; see historical evidence). It never replaces an existing release or automatically publishes a draft. Review the exact draft artifact and perform risk-appropriate host verification, documenting any explicit user-approved deferrals. Prepare and attach the release-specific third-party notice/source bundle before manually publishing as Latest. CI builds may differ byte-for-byte from prior local builds; do not substitute a different build after testing.

Publishing a stable Latest release triggers distribution. It downloads the WASM and checksum release assets (the companion notice ZIP remains available on Releases), verifies the checksum and GitHub asset digests, and updates only the WASM file on the existing distribution branch, using the previous blob SHA as a conflict guard. Older/non-Latest releases and prereleases do not replace the stable URL. If needed, manually dispatch Stable distribution from main; the run is a no-op when the identical blob is already installed. No rebuild or tag movement occurs. The distribution branch must already contain the WASM file. Publishing from another workflow using GITHUB_TOKEN does not reliably trigger another workflow; manual publication is intentional.

The initial end-to-end release workflow was verified with v2.1.1: CI, automatic draft, manual publication, and automatic stable distribution all succeeded. See the release checklist for exact evidence.

## Release-specific notices

For each new version, derive a new manifest from its actual guest build logs, verify the release artifact, review dependency/license scope, and use the matching manifest with the notice collector. Do not reuse the v2.1.1 manifest for a different version. The collector currently requires an unpublished matching draft, Python 3.11+, authenticated gh and the pinned Rust nightly.

Historical example (already completed for v2.1.1; do not rerun against the published release):

```powershell
$bundle = Join-Path $env:TEMP "snowball-lab-v2.1.1-THIRD_PARTY_LICENSES.zip"
py -3 wasm/tools/collect_notices.py --manifest wasm/licenses/v2.2.0.json --out $bundle
if ($LASTEXITCODE -ne 0) { throw "Notice collection failed" }
```

For a new draft, review the ZIP and its dependency index; then upload as `THIRD_PARTY_LICENSES.zip` to that draft. The collector requires the actual draft artifact to match its recorded checksum, rejects an existing output, and does not publish. If the pinned toolchain's COPYRIGHT-library.html is missing or any source/notice fails verification, stop rather than distributing an incomplete bundle. This companion package does not relicense dependencies or certify the legal status of the combined binary. The exact release tag and build remain unchanged.

## Pre-publication verification

After collecting and uploading the version-specific THIRD_PARTY_LICENSES.zip to the matching draft, run from the repository root:

```powershell
python .\wasm\tools\test_verify_release.py -v
python .\wasm\tools\verify_release.py --manifest .\wasm\licenses\v2.2.0.json
```

The read-only verifier downloads the three release assets into a temporary directory, checks draft/tag/manifest identity, uploaded asset digests, WASM header/size/hash, checksum file, ZIP integrity, required notices, exact embedded manifest and indexed dependency source checksums. It also checks the draft has not changed during verification. This is not a legal compliance determination, host test or publication approval. The separate Release tooling checks workflow runs synthetic verifier tests without rebuilding the WASM. The enhanced release notes on main may be copied to the existing draft without moving the tag.
