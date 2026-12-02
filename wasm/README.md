# Building Snowball Lab

The recommended installation is the ready-made [stable WASM release](https://github.com/01M/snowball-lab/releases/tag/v2.0.0). This guide is for development and building from source.

## Development status

The main branch contains **2.1.0-dev.8**. Dev.8 accepts observed purchases only when a validated shop quote matches the confirmation and the balance. Used quotes are cleared; unknown responses still require fresh stats. Journal v2 reads legacy v1 without replacing its key. Session shows verified spending for the active segment. Quick Actions adds an optional composer button with a native dialog for explicit literal command copying and local statistics. Test dismissal, each copy by pasting into a local editor, and the original header entry. No outgoing requests or composer insertion. Dev.6 was skipped to avoid confusion with a separate experimental build. Dev.5 separates all three leaderboard categories and uses actual elapsed-time windows instead of adjacent snapshots; the original Hits archive is preserved. New parser fixtures are synthetic mention-shaped rows based on observed rendered text; live raw Coins/Pelted payloads still need verification. Dev.1 timing controls and table updates were reported working in Phoenix. Dev.2 separates the shop, comparisons, simulation and timing settings into dedicated subviews. Dev.3 adds a saved upgrade catalog and personal rank history. Dev.4 adds an optional persistent event journal. Dev.2 through dev.4 await combined validation. Stable v2.0.0 remains unchanged.

## Experimental automation branch

This branch adds an offline Automation tab and five host-independent tests. The 60-second virtual timeline uses a fresh self stats snapshot and a matching shop quote (or baseline shovel). It assumes both cooldowns are initially ready and uses the first Economy timing scenario. No outgoing requests, credentials, background scheduler, or upgrades are performed. The branch does not change the plugin identity or existing storage schemas. Keep the stable binary for rollback. This experiment has not yet been compiled or smoke-tested in Phoenix.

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
$test = Join-Path $env:TEMP "snowball-dev8-tests.exe"
rustc --edition=2024 --test .\wasm\src\tests.rs -o $test
if ($LASTEXITCODE -ne 0) { throw "Test compilation failed" }
& $test
if ($LASTEXITCODE -ne 0) { throw "Tests failed" }

pwsh -File .\wasm\build.ps1 -OutputDir .\wasm\out\dev8
if ($LASTEXITCODE -ne 0) { throw "WASM build failed" }
explorer .\wasm\out\dev8
```

The development suite contains 63 expected tests. Install the output `snowball-lab.wasm` via Sunbird's local installer. The stable identity is still `snowball-lab`; update without deleting storage. Keep the stable binary for rollback. Use a fresh SDK checkout for changed source; `-Reuse -WorkDir` is suitable only for a dedicated compatible checkout. The script refuses conflicting existing sources or output files.

To build the released 2.0.0 source rather than development main, check out tag `v2.0.0` in a separate checkout and follow its build instructions.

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
