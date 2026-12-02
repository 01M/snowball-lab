# Building Snowball Lab

The recommended installation is the ready-made [stable WASM release](https://github.com/01M/snowball-lab/releases/tag/v2.0.0). This guide is for development and building from source.

## Development status

The main branch contains **2.1.0-dev.20**. Dev.20 shares immutable leaderboard render snapshots via Rc and uses a common numeric encoder without per-number String allocations. Storage formats, checksum, retention and save cadence are unchanged. No runtime performance measurements yet. Dev.9–20 await combined validation. Dev.19 rejects duplicate player IDs in top-ten rows and checks own footer rank against exact transient membership. Same-message rank corrections use the original receipt time; unsupported ranks on processed latest responses are cleared. Window labels expose older baselines and snapshot age. Existing saved ranks are not retroactively verified. Dev.9–19 await combined validation. Dev.18 temporarily requests deletion of only the active account's obsolete journal v1/v2 keys on account load. The v3 key and all other storage are untouched. The pinned SDK delete operation returns no result; disk durability is not confirmed. Remove this cleanup after live validation. Dev.9–18 await combined validation. Dev.17 starts a fresh cumulative journal at a separate v3 storage key, with no legacy reads or migration. The decoder accepts schema 3 only. Dev.17 initially left old v1/v2 keys untouched; dev.18 supersedes that behavior. Existing archive and other storage are unchanged; rollback does not import the new journal. Retained graphs and exports are unchanged. Host writes are still queued, not confirmed durable. Dev.9–17 await combined validation. Dev.15 restores the newer valid archive/journal message boundary without restoring live stats. Old personal responses at or below it are ignored for the account session; Diagnostics counts skipped responses. Separate writes remain asynchronous and not atomic; missing history cannot establish a boundary. Dev.9–15 await combined validation. Dev.14 was the previous revision. Dev.14 requires an exact numeric subject mention in the stats embed description and checks non-null target metadata for agreement. Run plain self /stats; check Stats owner counts in Diagnostics. The raw description was redacted in the previous probe, so live mention-format compatibility is not yet confirmed. Existing history is not retroactively verified. Dev.9–14 await combined validation. Dev.13 separates partial MESSAGE_UPDATE patches from complete response observations. A body-bearing incomplete edit to a known personal response pauses the tracker until fresh stats; other incomplete updates are ignored. Diagnostics counts update routing separately from accepted results. No storage format changes. Dev.9–13 await combined validation. Dev.12 hardens bounded deduplication and recovery ordering: rejected newer responses advance the observed message boundary; rotating a full window retains a conservative key watermark. Delayed responses with retired-range keys may require fresh stats. No storage format changes. Dev.9–12 await combined validation. Dev.11 separates leaderboard and session subviews, widens trend graphs, shows the host version and adds an optional Ctrl+Alt+9 panel shortcut. Enable in Diagnostics, close the panel, press the shortcut in the focused client, then check the callback count. Disable it and confirm no callback. Off after reload; registration does not prove delivery. Dev.9–11 await combined validation. Dev.10 adds local journal export in JSON and CSV; see Journal export below. Dev.9 and dev.10 await combined validation. Dev.9 adds retained journal totals, balance history with segment breaks, descriptive accuracy by listed chance, and the last rejection in Diagnostics. Storage keys and schemas are unchanged. Dev.8 passed 58 native tests and WASM packing; live screenshots confirmed the purchase journal and subsequent matching stats values. An intervening rejection was observed, but its reason remains unknown. Dev.9 awaits validation. Dev.8 accepts observed purchases only when a validated shop quote matches the confirmation and the balance. Used quotes are cleared; unknown responses still require fresh stats. Journal v2 reads legacy v1 without replacing its key. Session shows verified spending for the active segment. Quick Actions adds an optional composer button with a native dialog for explicit literal command copying and local statistics. Test dismissal, each copy by pasting into a local editor, and the original header entry. No outgoing requests or composer insertion. Dev.6 was skipped to avoid confusion with a separate experimental build. Dev.5 separates all three leaderboard categories and uses actual elapsed-time windows instead of adjacent snapshots; the original Hits archive is preserved. New parser fixtures are synthetic mention-shaped rows based on observed rendered text; live Coins/Pelted acceptance was confirmed by dev.8 Diagnostics. Dev.1 timing controls and table updates were reported working in Phoenix. Dev.2 separates the shop, comparisons, simulation and timing settings into dedicated subviews. Dev.3 adds a saved upgrade catalog and personal rank history. Dev.4 adds an optional persistent event journal. Dev.8 screenshots confirmed the primary tabs, restored archive and shop/comparison views; remaining runtime checks are pending. Stable v2.0.0 remains unchanged.

## Experimental branch · 2.1.0-dev.20.auto.4.1

Merged main dev.20 with auto.4 and its follow-up fixes. Main's Gateway update classification, stats subject verification, saved boundary, journal v3, leaderboard and storage/rendering changes are retained. The mock executor and existing explicitly armed one-shot transport experiment remain unchanged; explicit LOADING placeholders are ignored before update classification. No continuous loop. Only use in an authorized test environment. Build script also stages the new storage_codec module. Native suite expected: 111 tests (95 main + 16 experiment). The merge has not yet been compiled or validated in Phoenix. Main's temporary deletion of obsolete journal v1/v2 keys on account load is inherited; v3 is retained.

Auto.4.1 separates request callback, bot gateway event and Tracker observation counts; shows only fixed diagnostic reasons and Tracker outcomes (no raw request/response, nonce, session ID or target). Same-action Arm is idempotent while the attempt remains valid. Automation updates on relevant gateway events; Refresh remains available. The static manual instruction is replaced by phase-specific text. Arm only one command at a time; switching to another action replaces the current attempt. Native tests expected: 113; neither compilation nor Phoenix delivery has been verified for this follow-up.

## Pre-release blocking checklist

- [ ] In Phoenix, run dev.18 or later and verify obsolete account journal v1/v2 keys are gone while v3 and other storage remain intact. Then REMOVE both temporary `storage::delete` calls and their cleanup log/comment from `load_journal()` in `wasm/src/lib.rs` BEFORE the stable release. Do not remove the v3 journal. Rebuild and re-test the final binary.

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
$test = Join-Path $env:TEMP "snowball-dev20-auto41-tests.exe"
rustc --edition=2024 --test .\wasm\src\tests.rs -o $test
if ($LASTEXITCODE -ne 0) { throw "Test compilation failed" }
& $test
if ($LASTEXITCODE -ne 0) { throw "Tests failed" }

pwsh -File .\wasm\build.ps1 -OutputDir .\wasm\out\dev20-auto41
if ($LASTEXITCODE -ne 0) { throw "WASM build failed" }
explorer .\wasm\out\dev20-auto41
```

The development suite contains 113 expected tests in this branch. Install the output `snowball-lab.wasm` via Sunbird's local installer. The stable identity is still `snowball-lab`; update without deleting storage. Keep the stable binary for rollback. Use a fresh SDK checkout for changed source; `-Reuse -WorkDir` is suitable only for a dedicated compatible checkout. The script refuses conflicting existing sources or output files.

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

### Experimental Companion bridge (auto.5)

Requires the additional Sunbird HTTP grant. Set the Companion bridge key in
plugin settings and press Send Tracker snapshot in Automation while the
standalone Companion bridge is listening. The fixed loopback endpoint receives
only the diagnostic v1 state and counters, once per explicit press. No
automatic publishing, command dispatch, or control endpoint is added.
See ../companion/README.md.
