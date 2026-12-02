# Snowball Lab

Local personal Snowball statistics observer for Sunbird / Discord Phoenix. Native statistics, public leaderboard history, session review and offline economy modeling.

## Current versions

| Implementation | Version | Status |
| --- | --- | --- |
| Rust / WebAssembly | 2.0.0 | Stable release; 39/39 tests passed, component built and Phoenix smoke check passed (user report). |
| JavaScript / QuickJS | 1.2.1 | Existing observer and comparison baseline; native panel and storage verified in Phoenix. |

The WASM build provides five native screens: **Overview**, **Leaderboard**, **Session**, **Economy**, and **Diagnostics**. Refresh redraws local observations. Leaderboard history and personal archives are stored separately. Historical values remain distinct from fresh statistics.

The main branch also contains **2.1.0-dev.1**, an unvalidated development build with shared Economy timing settings. The v2.0.0 release remains the stable download. See [WASM source notes](wasm/README.md) for development build instructions.

## Install WASM (Windows)

Download [snowball-lab.wasm](https://github.com/01M/snowball-lab/releases/download/v2.0.0/snowball-lab.wasm) from [v2.0.0](https://github.com/01M/snowball-lab/releases/tag/v2.0.0). The [SHA-256 checksum](https://github.com/01M/snowball-lab/releases/download/v2.0.0/SHA256SUMS.txt) is included in the release. Disable earlier observers and install the component through the Sunbird local plugin installer. No compiler is required for the released binary.

### Build the development version from source (optional)

Prerequisites: PowerShell 7, Git, Rust via rustup, Windows Rust linker (MSVC Build Tools where required), and Binaryen's wasm-opt on PATH. The build script pins Sunbird SDK revision 3c0869fec4353e1dd46355c78f9b515c9eb0ffda and Rust nightly-2026-11-20.

From a new checkout:

```powershell
git clone https://github.com/01M/snowball-lab.git
cd snowball-lab
```

From an existing synchronized checkout, run git pull --ff-only instead of cloning.

Run the core tests and build:

```powershell
$test = Join-Path $env:TEMP "snowball-dev1-tests.exe"
rustc --edition=2024 --test .\wasm\src\tests.rs -o $test
if ($LASTEXITCODE -ne 0) { throw "Test compilation failed" }
& $test
if ($LASTEXITCODE -ne 0) { throw "Tests failed" }

pwsh -File .\wasm\build.ps1 -OutputDir .\wasm\out\dev1
if ($LASTEXITCODE -ne 0) { throw "WASM build failed" }
explorer .\wasm\out\dev1
```

Install snowball-lab.wasm through the Sunbird local plugin installer. Version 2.0.0 introduced the stable identity snowball-lab and separate local storage from beta/RC. Development version 2.1.0-dev.1 keeps that identity and storage. Disable the previous beta/RC observer and retain its binary and storage for rollback. Old archives are not migrated or deleted. A dedicated SDK checkout at the pinned revision can be reused with -Reuse and -WorkDir; the build script refuses mismatched existing sources. If the output already exists, specify a new -OutputDir rather than overwriting it.

Run self /stats and /upgrade, then open Snowball Lab in the channel header. The JavaScript observer remains available as a separate fallback.

See [WASM source notes](wasm/README.md) for validation and [game mechanics](GAME_MECHANICS.md) for model assumptions.

## Install JavaScript (QuickJS)

Use Sunbird's + URL with this pinned v1.2.1 source:

```text
https://raw.githubusercontent.com/01M/snowball-lab/9e9a99048fbdead2f290a10dfc23f097fe51ba26/dist/snowball-lab-observer.js
```

Disable older copies first. Run /stats and /upgrade, then open Snowball Lab in the channel header. JS and WASM have separate storage; no history migration has been performed.

## Local tests

```sh
node tests/observer-regression.mjs
node tests/mock-executor.mjs 60
```

The timed Node.js test targets 100 synthetic events per second. It does not measure native UI, actual storage, or prove absence of memory leaks. The workload ends with a deliberately malformed event; its reported truth refers to the last valid state.

The Rust tests cover the parser, archive, leaderboard and economy, including numerical parity with the JS model on a fixed synthetic shop. The offline model defaults to hypothetical throw intervals (5/10/15 seconds), separate cooldowns and a two-second action gap assumption. Development version 2.1.0-dev.1 lets the user adjust the scenario intervals; the observed three-second throw cooldown is labeled separately.

## Project history

| Stage | Milestone | Validation |
| --- | --- | --- |
| [Alpha 1](experiments/wasm-ui/README.md) | Native WASM UI | Compiled and visually checked |
| [Alpha 2](experiments/wasm-ui-alpha2/README.md) | Grids and SVG/PNG probes | SVG and grids rendered; embedded PNG did not |
| [Alpha 3](experiments/wasm-ui-alpha3/README.md) | Aligned tables and SVG segments | Visually checked |
| [Alpha 4](experiments/wasm-ui-alpha4/README.md) | Composite SVG trends | Visually checked |
| [Beta 1](experiments/wasm-beta1/README.md) | Observer core | 7 tests passed; initial live stats format failed |
| [Beta 1.1](experiments/wasm-beta1-hotfix/README.md) | Parser hotfix | Live reconciliation passed |
| [Beta 2](experiments/wasm-beta2/README.md) | Persistent archives | Normal restart recovery passed |
| [Beta 3](experiments/wasm-beta3/README.md) | Leaderboard and history | User reported checklist passed |
| [Beta 4](experiments/wasm-beta4/README.md) | Economy and Monte Carlo | 37/37 core tests passed; Economy screen verified |
| [RC 1](experiments/wasm-rc1/README.md) | Lightweight UI snapshot and reproducible benchmarks | 38/38 tests, build and user integration checklist passed |
| [2.0.0](wasm/README.md) | Stable version | 39/39 tests passed; built, smoke-tested and published |

More: [Architecture](ARCHITECTURE.md) · [Changelog](CHANGELOG.md) · [Game mechanics](GAME_MECHANICS.md).

Do not commit personal logs, credentials or generated local binaries.

## Release candidate benchmarks

See [RC 1 benchmark protocol](benchmarks/README.md). RC 1 passed the integration checklist on Windows. Native measurements are historical; they are not QuickJS/WASM runtime benchmarks. Further performance work is optional if a practical issue arises.
