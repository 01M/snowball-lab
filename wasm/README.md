# Building Snowball Lab

For installation, use the [user guide](../USER_GUIDE.md). This guide covers source builds and release verification.

## Source status

| Track | Status |
| --- | --- |
| Stable | [v2.2.1](https://github.com/01M/snowball-lab/releases/tag/v2.2.1) is Latest and is served by the [Stable URL](https://raw.githubusercontent.com/01M/snowball-lab/distribution/snowball-lab.wasm). |
| Prerelease | [v2.2.1-rc.2](https://github.com/01M/snowball-lab/releases/tag/v2.2.1-rc.2) is served by the separate [prerelease URL](https://raw.githubusercontent.com/01M/snowball-lab/distribution-prerelease/snowball-lab.wasm). |
| Source on `main` | The [v2.2.1 tag](https://github.com/01M/snowball-lab/tree/v2.2.1) is the published source. Later commits record the release inventory, checks and documentation. |

The [2026 release record](NEXT.md) covers the exact published component, client evidence on Sunbird Prerelease and interface checks on Sunbird Stable. The [earlier acceptance record](https://github.com/01M/snowball-lab/blob/8c0dd0854efe78191bbdc03eda6d8e04ccac9df7/wasm/NEXT.md) covers the functional checks and Trends correction before RC.2.

See [RELEASE_VALIDATION.md](RELEASE_VALIDATION.md) for historical 2.2.0 evidence, [ECONOMY_AUDIT.md](ECONOMY_AUDIT.md) for audit history, and [CHANGELOG.md](../CHANGELOG.md) for version history. See [Planner](PLANNER.md), [Optimizer](OPTIMIZER.md), [Forecast](FORECAST.md), [Endgame](ENDGAME.md), [Performance](PERFORMANCE.md) and [Architecture](../ARCHITECTURE.md) for methodology and limits.

## Before updating

Close Phoenix normally and back up local storage and settings. Update in place under the exact filename `snowball-lab.wasm`. The [installer](https://github.com/sunbird-tools/sunbird/blob/v0.8.8/crates/runtime/src/installer.rs#L47-L176) derives plugin identity from the file, so a suffix such as ` (1)` opens a different namespace. Reuse the chosen raw URL with **Install from URL** or download the release asset and use **Install from File**. Use the latter for a verified private draft.

The journal reads valid v3 and v4 records under the existing key. Deleted records and pre-v3 archives cannot be recovered. Older versions may be unable to read the expanded segment archive and v4 journal. Restoring a backup loses later observations. Once the active account is known, saved history remains available in Session → Analytics and Journal even if the bot is offline. Live state still needs fresh self stats.

The [Sunbird 0.8.8 desktop registry](https://github.com/sunbird-tools/sunbird/blob/v0.8.8/crates/runtime-desktop/src/icons.rs#L45-L74) holds 1,024 unique SVGs across the process. Trends defaults to Wide SVG and uses at most 581 distinct chart bodies. Balance history defaults to Text and its SVG renderer has no equivalent palette limit. Both provide independent Wide, Compact and Text choices. If SVG becomes incomplete, try Text or restart Phoenix. Text uses approximate resolution. See [CHART_RENDERING.md](CHART_RENDERING.md).

See [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md) for historical stable release evidence. Snowball Lab never runs game commands or makes outgoing requests.

## Prerequisites (Windows)

- PowerShell 7 and Git
- Rust via rustup, with the Windows MSVC linker (Visual Studio Build Tools if needed)
- Binaryen's `wasm-opt` on PATH (134.a for 2.2.1)
- Python 3.11+ for manifest and release tools
- Authenticated GitHub CLI and Rust documentation for release-specific operations

The build pins [Sunbird SDK revision 1bdb51fca](https://github.com/sunbird-tools/sunbird/tree/1bdb51fca03045775a9509744d8b0505ead288ba), Rust `nightly-2026-11-20` and, in CI, Binaryen `version_134.a`. The SDK still reports 0.8.2 and includes `settings.define-shortcuts`. Published Sunbird Desktop 0.8.2 lacks the import, which the component needs even with shortcuts off.

[Sunbird Desktop 0.8.3](https://github.com/sunbird-tools/sunbird/blob/v0.8.3/wit/settings.wit#L50-L80) is the first compatible Stable by interface. The [loader compares build strings lexicographically](https://github.com/sunbird-tools/sunbird/blob/v0.8.8/crates/runtime/src/update.rs#L720-L727), so `min_sunbird` is the first compatible Stable build prefix `2026.12.14.2141`. A value like `0.8.3` would also admit the older date-based builds. The floor can exclude earlier experimental hosts with the API. Use current Stable ([0.8.8 on 2026-12-26](https://github.com/sunbird-tools/sunbird/releases/tag/v0.8.8)) with its supported Phoenix client. The published Stable and RC components passed interface checks against 0.8.3 through 0.8.8. Client acceptance remains a separate check.

For older SDK comparisons and experiments see the [integration audit](SUNBIRD_INTEGRATION.md) and [working notes](REDESIGN_WORKING_NOTES.md).

## Build and test

Start from a fresh checkout with Git.

```powershell
git clone https://github.com/01M/snowball-lab.git
Set-Location snowball-lab
```

For an existing checkout, inspect `git status --short` before changing anything. Use `git pull --ff-only` only from a clean `main`. Preserve local changes. To build an exact candidate, use a separate clean checkout at its commit. Use a fresh output directory and record the actual commit and hash.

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
$wasm = Join-Path $out 'snowball-lab.wasm'
$bytes = [IO.File]::ReadAllBytes($wasm)
if ($bytes.Length -lt 8 -or [BitConverter]::ToString($bytes, 0, 8) -ne '00-61-73-6D-0D-00-01-00') { throw 'Invalid component header' }
Get-FileHash -LiteralPath $wasm -Algorithm SHA256
```

Native tests compare the dated catalog with the repository Markdown table. Use the complete checkout. The build script validates package identity and SDK plugin version against Cargo.toml, discovers all source files, verifies copied source, package README and manifest hashes and refuses changed or unexpected source or existing output. Use a fresh SDK checkout for changed source. Reserve `-Reuse -WorkDir` for a dedicated compatible checkout.

Install local output only for development. Keep the stable binary and pre-upgrade backup. Match shared CI binaries to their own `SHA256SUMS.txt` and use the exact tagged binary for Stable acceptance. The commands above leave releases and distribution unchanged. For earlier builds use the corresponding tag in a separate checkout.

## Journal export

Open Session → Journal and press Copy JSON or Copy CSV. Paste into a local editor. The export contains up to 1,024 retained accepted entries in receipt order. It excludes evicted entries and internal storage metadata. Timestamps are Unix milliseconds at receipt. Segment numbers start at 1 per export and are local to it. Snapshot rows report the observed balance. Earned and spent amounts describe verified individual events and must never be added to balance values. Missing observations cannot be reconstructed.

JSON has schema_version 1, scope retained_journal, retained_limit and events. CSV has a header, comma delimiters, CRLF rows and schema_version in each row. Both formats include receipt_ms, segment, event, upgrade (null/empty if not applicable), collected, earned, spent, balls, capacity, coins and listed_chance_pct. Counts and balances are numeric. Event and upgrade names are fixed ASCII tokens, not raw server text. Export includes neither account nor message snowflakes; timestamps and gameplay statistics are still personal activity data. Do not combine repeated exports without accounting for overlapping observations. No clipboard write occurs on automatic refresh or when there are no entries; the host does not confirm clipboard success.

## Historical JavaScript reference and tests

The [JavaScript 1.2.1 bundle](https://raw.githubusercontent.com/01M/snowball-lab/9e9a99048fbdead2f290a10dfc23f097fe51ba26/dist/snowball-lab-observer.js) is a historical reference. JS and WASM have separate storage.

Run the legacy checks from the repository root.

```sh
node tests/observer-regression.mjs
node tests/mock-executor.mjs 60
```

The mock workload targets 100 synthetic events per second; its final truth is the last valid state before a deliberately malformed event. It does not measure native UI, actual storage or prove absence of memory leaks.

## Historical validation

Use [release records](RELEASE_CHECKLIST.md), [2.2.0 validation](RELEASE_VALIDATION.md), and the [previous build guide](https://github.com/01M/snowball-lab/blob/af5a98db9c1b5e05cb63b39643d6ae091e4bd76a/wasm/README.md) for older build evidence. Do not apply old toolchain pins to current main. Never commit credentials, personal logs or generated binaries.

## Native performance harness

Run both optimized, standalone Rust harnesses from the repository root. They need no host or network.

```powershell
foreach ($name in 'bench', 'bench_planner') {
    $bench = Join-Path $env:TEMP ("snowball-" + $name + "-" + [guid]::NewGuid().ToString("N") + ".exe")
    rustc +nightly-2026-11-20 --edition=2024 -O "./wasm/$name.rs" -o $bench
    if ($LASTEXITCODE -ne 0) { throw "$name compilation failed" }
    & $bench
    if ($LASTEXITCODE -ne 0) { throw "$name failed" }
}
```

Synthetic fixtures fill the retained capacities. The legacy harness checks round trips and reports encoded bytes and median/p95 native timings. The Planner harness exercises bounded calculations separately. These measurements exclude WASM, host IPC, SVG rendering, disk durability and process memory. See [PERFORMANCE.md](PERFORMANCE.md) for controlled Phoenix checks and the release checklist for older measurements.

## GitHub Actions and future releases

[CI](../.github/workflows/ci.yml) runs on Windows for changes to source, build inputs, benchmarks, selected workflows and `GAME_MECHANICS.md`. A native test reads the reference table. Manual runs are available. CI treats native test warnings as errors, runs both optimized benchmarks, verifies the pinned Binaryen download, builds the component and checks its embedded manifest and header. The `snowball-wasm` artifact contains the WASM and checksum for 14 days. The separate [Release tooling checks](../.github/workflows/release-tooling.yml) workflow runs synthetic verifier and identity tests on relevant changes or manual dispatch. Neither exercises Phoenix.

1. Match the Cargo and SDK plugin versions and the first H1 in [RELEASE_NOTES.md](RELEASE_NOTES.md). Runtime labels derive from Cargo. Verify the final CI jobs, downloaded component and checksum. Obtain approval for a new matching tag on `main` before creating it.
2. The [Release draft workflow](../.github/workflows/release.yml) validates tag ancestry, version and notes, invokes CI and creates an unpublished draft. The H1 supplies the title and the rest supplies the body. Stable tags use `vX.Y.Z`. Authorized `vX.Y.Z-rc.N` tags produce prerelease drafts with Latest disabled. Only RCs collect and verify notices automatically.
3. For Stable, complete [release-specific notices](#release-specific-notices) and [pre-publication verification](#pre-publication-verification). Check the exact draft in Phoenix. A fresh tag build may differ from an earlier CI or local build even when source changes were limited to documentation.
4. Obtain separate publication approval. After manual publication, verify Latest and all three public assets. [Stable distribution](../.github/workflows/distribution.yml) checks uploaded sizes and digests, the WASM header and checksum, ZIP integrity and the embedded release identity. It rechecks Latest and updates only the WASM on `distribution` using the previous blob SHA. Verify the raw Stable URL against the release SHA-256 and confirm the prerelease selection remains intact.

Older releases and prereleases cannot replace the Stable URL. A manual dispatch from `main` retries synchronization for Latest and skips an identical blob. Keep the existing distribution file in place.

### Prerelease distribution

The opt-in `distribution-prerelease` branch uses the same filename on its own raw URL. The [prerelease workflow](../.github/workflows/prerelease-distribution.yml) reads [prerelease-channel.json](prerelease-channel.json) on changes to that file on `main` or manual dispatch. It verifies the published RC tag, source commit, WASM and notice ZIP hashes before syncing the separate branch. Only an explicitly approved RC selection changes that channel. See the [RC.1](https://github.com/01M/snowball-lab/actions/runs/49402827237) and [RC.2](https://github.com/01M/snowball-lab/actions/runs/49428784538) distribution runs.

The [release checklist](RELEASE_CHECKLIST.md) preserves the initial end-to-end stable release evidence for v2.1.1.

## Release-specific notices

### Stable build identity

The [2.2.1 inventory](licenses/v2.2.1.json) and [public archive](https://github.com/01M/snowball-lab/releases/download/v2.2.1/THIRD_PARTY_LICENSES.zip) record the completed [tagged build](https://github.com/01M/snowball-lab/actions/runs/51947503493/job/160611710009). Use the [release hashes](NEXT.md#published-files) to check existing downloads.

The following procedure is for a **new, approved Stable draft**. Set `$tag` to its exact `vX.Y.Z` tag and use the matching source and toolchain. Prepare `wasm/licenses/<tag>.json` after the successful **Release draft** run. The stable workflow supplies `snowball-lab.wasm` and `SHA256SUMS.txt`. The `snowball-release-identity` artifact and [release_identity.py](tools/release_identity.py) CLI are RC-only. Never copy an RC identity, package list, checksum or notice ZIP.

1. From the repository root, confirm the unpublished draft is for `$tag` and has the prerelease flag off. Check the Release draft run's head SHA against `git rev-parse "${tag}^{commit}"`. Record the numeric run ID and the successful `build / build` job ID for the attempt that supplied the draft.
2. Download `snowball-wasm` from that run and both draft assets into separate fresh directories. Compare them byte for byte. Check the component header, length, SHA-256 against the single checksum line, and both asset digests against GitHub. Run `check_manifest.py` from the tagged source on that exact WASM with the tagged `wasm/Cargo.toml`.
3. Inspect the complete job log, including **Build optimized WASM**. Strip only the Actions job, step and timestamp prefixes. Pass the clean text to `guest_packages(log, version)` from the tagged identity module. It finds the single `plugin-pack` invocation, excludes the preceding host build and checks for SDK and guest compilation. Review the registry entries including guest build dependencies. Stop on a missing, truncated or ambiguous log. There is no predetermined package count.
4. Create a fresh UTF-8 JSON object with the fields below. Compare every value with the tagged build before collecting notices.

| Fields | Source |
| --- | --- |
| `repository`, `tag`, `source_commit` | `01M/snowball-lab`, the full tag name and the resolved tag commit |
| `run_id`, `build_job_id` | Numeric Release draft run and build job IDs |
| `wasm_size`, `wasm_sha256` | Draft component length in bytes and lowercase SHA-256 hex without a prefix |
| `sdk_commit` | Full pin from `git show "${tag}:wasm/build.ps1"`, cross-checked against the build log |
| `rust_toolchain`, `rust_commit` | Tagged Rust nightly selector and full `commit-hash` from `rustc "+$toolchain" --version --verbose`, matched to the logged compiler |
| `scope`, `packages` | `SCOPE` and the returned package array from `release_identity.py` |

For the inventory step, set `$buildJob` to the verified job ID and `$toolchain` to the tagged Rust selector. This PowerShell 7 example prints only the scope and packages. Keep the complete log available for review.

```powershell
if ($tag -cnotmatch '^v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$') { throw 'Set the approved Stable tag first' }
$jobLog = gh run view --repo 01M/snowball-lab --job $buildJob --log
if ($LASTEXITCODE -ne 0 -or -not $jobLog) { throw 'Missing tag build log' }
$cleanLog = $jobLog -replace '^[^\t]*\t[^\t]*\t\uFEFF?[0-9T.:-]+Z ', ''
$extractInventory = @'
import json, sys
sys.path.insert(0, 'wasm/tools')
from release_identity import SCOPE, guest_packages
packages = guest_packages(sys.stdin.read(), sys.argv[1])
print(json.dumps(dict(scope=SCOPE, packages=packages), indent=2))
'@
$cleanLog | python -B -X utf8 -c $extractInventory ($tag.Substring(1))
if ($LASTEXITCODE -ne 0) { throw 'Guest inventory failed' }
```

### Collect and review

Use an authenticated GitHub CLI, the matching local tag and Rust documentation for the pinned compiler. The collector downloads the draft assets and published dependency sources and checks them against the manifest and registry. A failed check, missing `COPYRIGHT-library.html` or incomplete inventory blocks upload.

```powershell
$manifest = "./wasm/licenses/$tag.json"
if (-not (Test-Path -LiteralPath $manifest)) { throw 'Create the exact draft manifest first' }
rustup component add rust-docs --toolchain $toolchain
if ($LASTEXITCODE -ne 0) { throw 'Pinned Rust documentation unavailable' }
$work = Join-Path $env:TEMP ("snowball-$tag-" + [guid]::NewGuid().ToString("N"))
$bundle = Join-Path $work 'THIRD_PARTY_LICENSES.zip'
python ./wasm/tools/collect_notices.py --manifest $manifest --out $bundle
if ($LASTEXITCODE -ne 0) { throw 'Notice collection failed' }
Get-FileHash -LiteralPath $bundle -Algorithm SHA256
```

Review `BUILD-IDENTITY.json`, `DEPENDENCIES.json`, source archives, notices and pinned source references inside the ZIP. Keep the exact basename `THIRD_PARTY_LICENSES.zip`. After review, confirm the matching Stable release is still a draft and attach the ZIP once without overwriting existing assets.

```powershell
$draft = gh release view $tag --repo 01M/snowball-lab --json tagName,isDraft,isPrerelease | ConvertFrom-Json
if ($LASTEXITCODE -ne 0 -or $draft.tagName -cne $tag -or -not $draft.isDraft -or $draft.isPrerelease) { throw 'Expected Stable draft' }
gh release upload $tag $bundle --repo 01M/snowball-lab
if ($LASTEXITCODE -ne 0) { throw 'Draft notice upload failed' }
```

## Pre-publication verification

From the repository root, run the tooling tests and verify the three uploaded assets using the manifest above. The Stable verifier requires an unpublished draft.

```powershell
python ./wasm/tools/test_release_identity.py -v
if ($LASTEXITCODE -ne 0) { throw 'Release identity tests failed' }
python ./wasm/tools/test_verify_release.py -v
if ($LASTEXITCODE -ne 0) { throw 'Release verifier tests failed' }
python ./wasm/tools/verify_release.py --manifest $manifest
if ($LASTEXITCODE -ne 0) { throw 'Draft verification failed' }
```

The read-only verifier downloads all three draft assets and checks the tag and manifest identity, uploaded digests, component header, size and hash, checksum file, ZIP integrity, required notices and indexed dependency source checksums. It rechecks the draft for changes. Verify the uploaded ZIP digest against the reviewed local ZIP. Check the embedded Sunbird manifest separately as above. These checks cover artifact integrity. They cannot establish legal compliance or replace client acceptance and explicit publication approval.
