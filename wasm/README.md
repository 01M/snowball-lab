# Building Snowball Lab

The recommended installation is the ready-made [stable WASM release](https://github.com/01M/snowball-lab/releases/latest). This guide is for development and building from source.

## Source status

| Track | Status |
| --- | --- |
| Stable installation / distribution | [Latest published release](https://github.com/01M/snowball-lab/releases/latest) and [distribution branch](https://github.com/01M/snowball-lab/tree/distribution). |
| Release source | 2.2.1-dev.35 — architecture simplification; v2.2.0 remains stable. See [current development handoff](NEXT.md). |
| Latest CI-verified candidate | 2.2.1-dev.35, [CI #180](https://github.com/01M/snowball-lab/actions/runs/49243418155), 289 native tests, 12 manifest tests, both benches and optimized component/checksum passed. [Artifact](https://github.com/01M/snowball-lab/actions/runs/49243418155/artifacts/16729524421). Host acceptance pending. |
| Phoenix acceptance | dev.31 live updates confirmed by maintainer; earlier dev.29–30 visual evidence and dev.30 guest performance retained. Final dev.35 on latest host pending. |

Road to MAX and Beyond adds the dated complete reference, remaining-cost estimate, multi-level strategy planner, MAX forecast and paired payback, independent Endgame projection and optional retained receipt comparison. AnySpace remains the default collection rule; FullYield is an explicitly selected alternative. The stable one-step simulator, observer and storage formats are retained. The candidate also includes opt-in performance measurements and isolated synthetic probes.

Use [NEXT.md](NEXT.md) for current acceptance and publication gates, [RELEASE_VALIDATION.md](RELEASE_VALIDATION.md) for historical 2.2.0 evidence, [ECONOMY_AUDIT.md](ECONOMY_AUDIT.md) for audit history, and [CHANGELOG.md](../CHANGELOG.md) for version history. See [Planner](PLANNER.md), [Optimizer](OPTIMIZER.md), [Forecast](FORECAST.md), [Endgame](ENDGAME.md), [Performance](PERFORMANCE.md) and [Architecture](../ARCHITECTURE.md) for methodology and limits.

## Before updating

Keep the existing plugin identity and update in place. Close Phoenix normally and back up the active local storage file before changing versions. Do not delete history. The v4 journal reads valid v3 records in place; no deliberately deleted or pre-v3 archives are recovered. The expanded v1 segment archive and v4 journal may not be readable by older versions. Downgrade is not a supported history-preserving operation; restoring a backup discards observations recorded after it.

The pinned desktop host has a process-global 1024-unique-SVG registry. Trends defaults to Wide SVG, Balance history to Text; both provide independent Wide/Compact/Text choices. If SVG becomes blank or incomplete, switch to Text or restart Phoenix. Text uses approximate resolution. dev.23 Trends uses a bounded palette of at most 581 distinct SVG bodies; the balance SVG renderer is unchanged. This mitigates, not fixes, the shared host limitation. See [CHART_RENDERING.md](CHART_RENDERING.md).

See [NEXT.md](NEXT.md) for active candidate checks and [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md) for historical stable release evidence. No automated game commands or outgoing requests are included in this build.

## Prerequisites (Windows)

- PowerShell 7 and Git
- Rust via rustup, with the Windows MSVC linker (Visual Studio Build Tools if needed)
- Binaryen's `wasm-opt` on PATH (134.a for the current candidate)
- Python 3.11+ for manifest and release tools; authenticated GitHub CLI only for release-specific operations

The development candidate pins Sunbird SDK revision `1bdb51fca03045775a9509744d8b0505ead288ba` (current main at selection on 2026-12-14, SDK 0.8.2), Rust `nightly-2026-11-20` as required by that upstream checkout, and Binaryen `version_134.a` in CI. Minimum metadata is Sunbird 0.8.2. Use current rolling Prerelease Sunbird/Phoenix desktop with native settings.define-shortcuts (current observed build 6e2a14fcb or newer). Published stable v0.8.2 lacks this import; metadata minimum 0.8.2 alone is not sufficient. Exact host compatibility subject to final smoke. The stable v2.2.0 build retains its original pin. Prior control experiments, source comparisons and acceptance evidence are preserved in [integration audit](SUNBIRD_INTEGRATION.md) and [working notes](REDESIGN_WORKING_NOTES.md).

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
python ./wasm/tools/test_check_manifest.py -v
if ($LASTEXITCODE -ne 0) { throw 'Manifest tests failed' }
python ./wasm/tools/check_manifest.py (Join-Path $out 'snowball-lab.wasm') --cargo ./wasm/Cargo.toml
if ($LASTEXITCODE -ne 0) { throw 'Embedded manifest verification failed' }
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

## Historical validation

Use [release records](RELEASE_CHECKLIST.md), [2.2.0 validation](RELEASE_VALIDATION.md), and the [previous build guide](https://github.com/01M/snowball-lab/blob/af5a98db9c1b5e05cb63b39643d6ae091e4bd76a/wasm/README.md) for older build evidence. Do not apply old toolchain pins to current main. Never commit credentials, personal logs or generated binaries.

## Native performance harness

Run from the repository root with an optimized standalone Rust build (no host or network):

```powershell
$bench = Join-Path $env:TEMP "snowball-native-bench.exe"
rustc +nightly-2026-11-20 --edition=2024 -O .\wasm\bench.rs -o $bench
if ($LASTEXITCODE -ne 0) { throw "Benchmark build failed" }
& $bench
if ($LASTEXITCODE -ne 0) { throw "Benchmark failed" }
```

Synthetic fixtures fill all retained capacities. Run the same sequence with `wasm/bench_planner.rs` and a separate output path for Planner benchmarks. The harness asserts round-trip equality, reports encoded bytes and median/p95 per-operation native time, and compares cold simulation, unchanged cache and one changed interval. It does not measure WASM, host IPC, SVG rendering, disk durability or process memory. See [PERFORMANCE.md](PERFORMANCE.md) for controlled Phoenix checks. Dev.47 actual native measurements are recorded in the release checklist; repeat only when needed.

## GitHub Actions and future releases

CI builds on Windows using the existing pinned SDK/build script, Rust nightly and Binaryen 134.a (archive SHA-256 verified). It runs native tests and produces the optimized component and checksum as a 14-day artifact. Source/build, both native benchmark harnesses, the reference mechanics document and selected workflow changes on main and PRs trigger CI; other docs-only changes do not. CI treats native test warnings as errors and runs both optimized synthetic benchmark harnesses. The reference document is checked by a native test, not embedded into the guest. Manual CI runs are available. No host smoke test is automated.

For a new stable release, first close or explicitly accept outstanding [release gates](NEXT.md) and obtain explicit approval to create a tag. Update the Cargo version, SDK plugin attribute version and public release notes on main; runtime labels derive from Cargo. Pass CI, then push a new matching vX.Y.Z tag on main only when authorized. The release workflow checks tag ancestry and version, calls CI and creates a draft release with the exact artifact and checksum. Approved RC tags use vX.Y.Z-rc.N and create prerelease drafts, never Latest. RC CI also records the exact guest dependency inventory; the draft job collects and verifies its companion notice bundle. The first H1 in RELEASE_NOTES.md supplies the release title and is excluded from the generated body (title/body separation verified in the v2.1.2 draft; see historical evidence). It never replaces an existing release or automatically publishes a draft. The workflow and verifier distinguish stable drafts from RC prerelease drafts. 2.2.1-rc.1 requires Prerelease Sunbird; do not publish stable 2.2.1 until a compatible stable host exists. Review the exact draft artifact and perform risk-appropriate host verification, documenting any explicit user-approved deferrals. Prepare and attach the release-specific third-party notice/source bundle before manually publishing as Latest. CI builds may differ byte-for-byte from prior local builds; do not substitute a different build after testing.

Publishing a stable Latest release triggers distribution. It downloads the WASM and checksum release assets (the companion notice ZIP remains available on Releases), verifies the checksum and GitHub asset digests, and updates only the WASM file on the existing distribution branch, using the previous blob SHA as a conflict guard. Older/non-Latest releases and prereleases do not replace the stable URL. If needed, manually dispatch Stable distribution from main; the run is a no-op when the identical blob is already installed. No rebuild or tag movement occurs. The distribution branch must already contain the WASM file. Publishing from another workflow using GITHUB_TOKEN does not reliably trigger another workflow; manual publication is intentional.

### Prerelease distribution

The separate branch `distribution-prerelease` provides the same URL installation workflow for opted-in RC users. Sunbird's GitHub URL parser accepts raw file links but not GitHub release-asset URLs (inspected at [3317fb429](https://github.com/sunbird-tools/sunbird/blob/3317fb429cc7577b4db40038a862e60a0e5d6776/crates/runtime/src/installer.rs)). Manual asset download remains supported.

After publication and approval of a new RC, update only [prerelease-channel.json](prerelease-channel.json) with its exact tag, source commit, verified WASM and notice ZIP SHA-256 values. The dedicated workflow runs on changes to that selection on main; manual dispatch from main retries the same selection. It reuses the release bundle verifier in explicit published-RC mode, checks both pinned hashes and release identity, then atomically writes only the separate distribution ref. An unchanged selection is a no-op. No new Rust build, automatic selection of arbitrary releases, stable URL change or release/tag mutation. The initial [run](https://github.com/01M/snowball-lab/actions/runs/49402827237) succeeded for v2.2.1-rc.1. Runtime installation from this new URL has not independently been tested.

The initial end-to-end release workflow was verified with v2.1.1: CI, automatic draft, manual publication, and automatic stable distribution all succeeded. See the release checklist for exact evidence.

## Release-specific notices

For each new version, derive a new manifest from its actual guest build logs, verify the release artifact, review dependency/license scope, and use the matching manifest with the notice collector. For RCs, the release workflow performs collection and verification automatically and leaves the verified draft unpublished for review. Do not reuse the v2.1.1 manifest for a different version. The collector currently requires an unpublished matching draft, Python 3.11+, authenticated gh and the pinned Rust nightly.

For a future approved 2.2.1 stable draft **after** creating its exact build-derived manifest (not present yet):

```powershell
$manifest = './wasm/licenses/v2.2.1.json'
if (-not (Test-Path -LiteralPath $manifest)) { throw 'Create the exact draft manifest first' }
$bundle = Join-Path $env:TEMP "snowball-lab-v2.2.1-THIRD_PARTY_LICENSES.zip"
python ./wasm/tools/collect_notices.py --manifest $manifest --out $bundle
if ($LASTEXITCODE -ne 0) { throw 'Notice collection failed' }
```

For a new draft, review the ZIP and its dependency index; then upload as `THIRD_PARTY_LICENSES.zip` to that draft. The collector requires the actual draft artifact to match its recorded checksum, rejects an existing output, and does not publish. If the pinned toolchain's COPYRIGHT-library.html is missing or any source/notice fails verification, stop rather than distributing an incomplete bundle. This companion package does not relicense dependencies or certify the legal status of the combined binary. The exact release tag and build remain unchanged.

## Pre-publication verification

After collecting and uploading the version-specific THIRD_PARTY_LICENSES.zip to the matching draft, run from the repository root:

```powershell
python .\wasm\tools\test_verify_release.py -v
if ($LASTEXITCODE -ne 0) { throw 'Release verifier tests failed' }
python ./wasm/tools/verify_release.py --manifest $manifest
if ($LASTEXITCODE -ne 0) { throw 'Draft verification failed' }
```

The read-only verifier downloads the three release assets into a temporary directory, checks draft/tag/manifest identity, uploaded asset digests, WASM header/size/hash, checksum file, ZIP integrity, required notices and indexed dependency source checksums. The embedded manifest is checked by CI and may also be checked with `check_manifest.py` on the exact artifact; the release verifier does not parse the manifest itself. It also checks the draft has not changed during verification. This is not a legal compliance determination, host test or publication approval. The separate Release tooling checks workflow runs synthetic verifier tests without rebuilding the WASM. The enhanced release notes on main may be copied to the existing draft without moving the tag.
