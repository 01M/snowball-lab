# Building Snowball Lab

The recommended installation is the ready-made [stable WASM release](https://github.com/01M/snowball-lab/releases/tag/v2.0.0). This guide is for development and building from source.

## Development status

The main branch contains **2.1.0-dev.10**. Dev.10 adds local journal export in JSON and CSV; see Journal export below. Dev.9 and dev.10 await combined validation. Dev.9 adds retained journal totals, balance history with segment breaks, descriptive accuracy by listed chance, and the last rejection in Diagnostics. Storage keys and schemas are unchanged. Dev.8 passed 58 native tests and WASM packing; live screenshots confirmed the purchase journal and subsequent matching stats values. An intervening rejection was observed, but its reason remains unknown. Dev.9 awaits validation. Dev.8 accepts observed purchases only when a validated shop quote matches the confirmation and the balance. Used quotes are cleared; unknown responses still require fresh stats. Journal v2 reads legacy v1 without replacing its key. Session shows verified spending for the active segment. Quick Actions adds an optional composer button with a native dialog for explicit literal command copying and local statistics. Test dismissal, each copy by pasting into a local editor, and the original header entry. No outgoing requests or composer insertion. Dev.6 was skipped to avoid confusion with a separate experimental build. Dev.5 separates all three leaderboard categories and uses actual elapsed-time windows instead of adjacent snapshots; the original Hits archive is preserved. New parser fixtures are synthetic mention-shaped rows based on observed rendered text; live Coins/Pelted acceptance was confirmed by dev.8 Diagnostics. Dev.1 timing controls and table updates were reported working in Phoenix. Dev.2 separates the shop, comparisons, simulation and timing settings into dedicated subviews. Dev.3 adds a saved upgrade catalog and personal rank history. Dev.4 adds an optional persistent event journal. Dev.8 screenshots confirmed the primary tabs, restored archive and shop/comparison views; remaining runtime checks are pending. Stable v2.0.0 remains unchanged.

## Experimental branch · 2.1.0-dev.10.auto.4

Includes main dev.10 and the manually stepped offline mock executor from auto.2 (not yet validated). Auto.3 adds a Run offline checks button with five bounded synthetic scenarios, including a parser + isolated Tracker roundtrip. Source changes, including timing or shovel quote changes, invalidate an active mock. The suite does not access or modify live state, storage or outgoing requests. Expected tests: 78 (65 main, 13 automation). Dev.1 passed 63 native tests, packing and the Automation UI rendering check; auto.2 and auto.3 await compilation and runtime validation. Use a fresh SDK checkout and output directory.

Auto.4 adds an explicitly armed one-shot transport experiment for /collect and /throw. Only use in an authorized test environment; Discord prohibits ordinary user-account automation outside its permitted API. The new discord-write grant is required. Arm the desired command after fresh self stats, manually invoke it once, Refresh, wait the displayed cooldown, and press Send captured once. This attempts one JSON request using locally captured command metadata and a fresh nonce. Throw repeats the manually selected target. Templates expire after two minutes, are consumed on send, and are never logged or persisted. An HTTP success and a matching accepted Tracker update are shown separately; exact nonce correlation is not established. No automatic retries or continuous loop. Unsupported request shapes are not captured. This build has not yet been compiled or run in Phoenix.

Auto.4 follow-up: ignore explicit Discord LOADING placeholders before parsing. Manual cooldown/empty outcomes no longer force a fresh stats snapshot when Tracker remains valid. Transport status reports the precise Tracker outcome and identifies a manual response seen without a captured template. This is a targeted fix, not a full port of main's MESSAGE_UPDATE handling. Expected native tests: 81; follow-up not yet built or validated in Phoenix.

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
$test = Join-Path $env:TEMP "snowball-automation-dev4-tests.exe"
rustc --edition=2024 --test .\wasm\src\tests.rs -o $test
if ($LASTEXITCODE -ne 0) { throw "Test compilation failed" }
& $test
if ($LASTEXITCODE -ne 0) { throw "Tests failed" }

pwsh -File .\wasm\build.ps1 -OutputDir .\wasm\out\automation-dev4
if ($LASTEXITCODE -ne 0) { throw "WASM build failed" }
explorer .\wasm\out\automation-dev4
```

The development suite contains 81 expected tests in this branch. Install the output `snowball-lab.wasm` via Sunbird's local installer. The stable identity is still `snowball-lab`; update without deleting storage. Keep the stable binary for rollback. Use a fresh SDK checkout for changed source; `-Reuse -WorkDir` is suitable only for a dedicated compatible checkout. The script refuses conflicting existing sources or output files.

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
