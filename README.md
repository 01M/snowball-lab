# Snowball Lab

Local personal Snowball statistics observer for Sunbird / Discord Phoenix. Native statistics, public leaderboard history, session review and offline economy modeling.

## Current versions

| Implementation | Version | Status |
| --- | --- | --- |
| Rust / WebAssembly | 2.0.0-beta.4 | Current development build; 37/37 host-independent Rust tests passed on Windows. Phoenix Economy screen verified; RC 1 under validation. |
| JavaScript / QuickJS | 1.2.1 | Existing observer and comparison baseline; native panel and storage verified in Phoenix. |

The WASM build provides five native screens: **Overview**, **Leaderboard**, **Session**, **Economy**, and **Diagnostics**. Refresh redraws local observations. Leaderboard history and personal archives are stored separately. Historical values remain distinct from fresh statistics.

## Install WASM (Windows)

Prerequisites: PowerShell 7, Git, Rust via rustup, Windows Rust linker (MSVC Build Tools where required), and Binaryen's wasm-opt on PATH. The build script pins Sunbird SDK revision 3c0869fec4353e1dd46355c78f9b515c9eb0ffda and Rust nightly-2026-11-20.

From a new checkout:

```powershell
git clone https://github.com/01M/snowball-lab.git
cd snowball-lab
```

From an existing synchronized checkout, run git pull --ff-only instead of cloning.

Run the core tests and build:

```powershell
$test = Join-Path $env:TEMP "snowball-beta4-tests.exe"
rustc --edition=2024 --test .\experiments\wasm-beta4\src\tests.rs -o $test
if ($LASTEXITCODE -ne 0) { throw "Test compilation failed" }
& $test
if ($LASTEXITCODE -ne 0) { throw "Tests failed" }

pwsh -File .\experiments\wasm-beta4\build.ps1
if ($LASTEXITCODE -ne 0) { throw "WASM build failed" }
explorer .\experiments\wasm-beta4\out
```

Install snowball-lab-beta2.wasm through the Sunbird local plugin installer. The filename is intentional: Beta 2–4 share a plugin identity so existing archives remain available. The internal version is 2.0.0-beta.4. Update the existing WASM plugin without removing its storage; retain the earlier binary for rollback. Use a fresh SDK checkout for each different version. If the output already exists, specify a new -OutputDir rather than overwriting it.

Run self /stats and /upgrade, then open Snowball Lab in the channel header. Keep the JavaScript observer as a comparison baseline.

See [Beta 4 notes](experiments/wasm-beta4/README.md) for model assumptions and validation.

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

The Rust tests cover the parser, archive, leaderboard and economy, including numerical parity with the JS model on a fixed synthetic shop. The offline model uses hypothetical throw intervals (5/10/15 seconds), independent cooldowns and a two-second action gap.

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
| [RC 1](experiments/wasm-rc1/README.md) | Lightweight UI snapshot and reproducible benchmarks | Candidate; validation pending |

More: [Architecture](ARCHITECTURE.md) · [Changelog](CHANGELOG.md) · [Game mechanics](GAME_MECHANICS.md).

Do not commit personal logs, credentials or generated local binaries.

## Release candidate benchmarks

See [RC 1 benchmark protocol](benchmarks/README.md). Beta 4 remains the verified baseline; RC 1 is a separate candidate and has not yet been built in Phoenix.
