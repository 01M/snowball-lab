# Architecture

Snowball Lab is a single passive Rust/WASM plugin for Sunbird on Discord Phoenix. This document describes the 2.2.1 source on `main`. See [NEXT.md](wasm/NEXT.md) for the exact build, host checks and release status.

## Design

```mermaid
flowchart TD
    Host["Sunbird / Phoenix"] --> Observer["Incoming observation"]
    Observer --> Tracker["Validated Tracker / typed Outcome"]
    Tracker --> Data["AccountData"]
    Observer --> Boards["PublicBoards"]
    Data --> Persist["Scoped persistence"]
    Boards --> Persist
    Persist --> Storage["Sunbird storage"]
    Data --> Models["Pure models / explicit Planner"]
    Data --> UI["Native page and scenario draft"]
    Boards --> UI
    Models --> UI
    Prefs["Installation preferences"] --> UI
    UI --> Host
```

The component uses `types`, `host`, `log`, `storage`, `settings`, `ui`, `json`, `entities` and `gateway` from `sunbird:plugin@0.1.0`. [Gateway](https://github.com/sunbird-tools/sunbird/blob/v0.8.8/crates/runtime/src/wasm/mod.rs#L167-L197) is the only declared grant. Startup mounts the header action and requires four subscriptions, one each for `MESSAGE_CREATE` and `MESSAGE_UPDATE` in each of two game channels. The bot can be offline. Snowball Lab never sends commands or requests remote history.

## State ownership

| Owner | Lifetime and responsibility |
| --- | --- |
| `AccountState` / `account::AccountData` | Current account, validated Tracker, private history, shop/evidence, model workspace/cache, timing counters and account-local view choices. One constructor replaces the entire state on account transition. |
| `PublicBoards` | Public position histories and their storage status; survive account changes. |
| `PreferenceState` | Installation-wide Composer/language and legacy shortcut default preference, plus load/write status. |
| `Page` | Mounted native page, shell and current body handles, navigation, scenario draft and associated generations. |
| `LiveRefresh` | Opt-in state and at most one pending redraw ticket for the current open page; reset on close/account change. |

Inner cells permit short independent synchronous borrows. No borrow is held across an await. Account and Composer epochs protect actions across lifecycle transitions; page and body generations protect callbacks from replaced nodes. Observed A→B→A transitions invalidate old account-scoped actions. Unobserved transitions cannot be independently established.

## Current Rust modules

All paths below are relative to [wasm/src](wasm/src).

| Module | Responsibility |
| --- | --- |
| `lib.rs` | SDK entrypoints, state owners, native page lifecycle, navigation, deferred refresh and native settings |
| `account.rs` | Testable account-owned data and defaults |
| `observer.rs`, `core.rs` | Incoming routing, subject and message validation, reconciliation, deduplication and typed outcomes |
| `persistence.rs`, `storage_codec.rs` | Account synchronization, scoped storage keys, numeric codecs and checked reads/writes |
| `archive.rs`, `journal.rs`, `history.rs`, `board.rs` | Bounded segments, cumulative journal, observed catalog, personal ranks and public position histories |
| `economy.rs`, `catalog.rs` | Observed offers, legacy model, dated reference validation and shared gameplay scheduling/RNG |
| `progression.rs`, `optimizer.rs`, `forecast.rs`, `planner.rs`, `endgame.rs` | Bounded evaluation, fixed-plan search, distributions, explicit workspace and independent MAX analytics |
| `scenario.rs`, `ui_state.rs` | Typed drafts, view/lifecycle transitions, storage decisions, navigation and diagnostics |
| `ui/`, `chart_text.rs`, `locale.rs` | Native screen rendering, reusable controls, text charts and EN/RU presentation |
| `performance.rs`, `tests.rs` | Fixed-slot guest measurements, synthetic probes and standalone native tests |

## Data lifecycle

1. The plugin resolves the active account with `host.current-user` and checks again on account changes. Personal records require a resolved account. Restored data is available in Session → Analytics and Journal, even without a new bot response. A verified self-stats response establishes live state after the observer validates the channel, bot, subject and message evidence.
2. Tracker reconciles inventory, rewards and observed purchase offers, and deduplicates messages (4,096 entries). Malformed, contradictory or incomplete known updates may mark state stale. Consistent refusal responses are unchanged events, not successful throws or purchases.
3. `core::Outcome` separates accepted stats/events, unchanged results, duplicates, old responses, shop observations and rejected reasons. Observer, journal, freshness, span and live-refresh decisions use typed outcomes; display text does not authorize actions.
4. Accepted state updates archive and journal where eligible. A valid matching stats snapshot preserves the active segment; mismatch or recovery starts a new one. Public boards and observed price/rank history have their own acceptance rules.
5. Rendering reads validated snapshots. Planner calculations are explicit, not performed by incoming events, navigation or redraw. A redraw may update visible values or an inexpensive independent Endgame projection; it never sends a game command.

Freshness tracks accepted state and verified stats receipt times (not server execution time); observation spans stop advancing when stale and detect backwards clock movement. Relative snapshot age is evaluated at redraw, not continuously. Cumulative journal totals cover accepted recorded events, not the entire lifetime account. Archive gross throw earnings are not a full expense ledger. Leaderboard plots track positions, not individual trajectories; own rank requires compatible evidence. Missing observations, incomplete edits and unknown retention gaps are not reconstructed.

## Storage

| Key | Scope / limit |
| --- | --- |
| `snowball-archive-v1-{account}` | Personal archive; 256 segments |
| `snowball-journal-v3-{account}` | Journal schema 4 (reads 3); 1,024 retained rows and cumulative counters |
| `snowball-board-hits-v2` | Public Hits; 2,048 snapshots |
| `snowball-board-coins-v2` | Public Coins; 2,048 snapshots |
| `snowball-board-pelted-v2` | Public Pelted; 2,048 snapshots |
| `snowball-observations-v1-{account}` | Personal catalog (40 quotes) and Hits ranks (128) |
| `snowball-rank-coins-v1-{account}`, `snowball-rank-pelted-v1-{account}` | Personal rank history; 128 rows per category |
| `snowball-ui-preferences-v1` | Installation preferences; schema 2 reads schema 1 |
| Native host setting `custom-open-shortcut` | Host-managed key choice; reuses the previous native text key |

Hits can read legacy `snowball-board-v1` if its category key is missing. Journal v4 reads v3 in place; no v1/v2 history import. Earlier deleted archives, separate JS/Beta/RC namespaces and missed events are not recovered. Downgrade may require a compatible backup and lose newer observations.

Checked codecs validate ordering, counts, account identity and checksums; checksums detect accidental corruption rather than authenticate data. A failed initial read cannot distinguish absence from a read error. Before the first write, recheck for an existing record; never overwrite invalid/unknown existing data. `StorageStatus` carries typed eligibility and display status. The common write decision preserves already loaded in-memory records on an update failure, but drops an unverified initial record on an ambiguous first-write failure. Separate archive/journal writes are not transactional.

[Sunbird Desktop 0.8.8](https://github.com/sunbird-tools/sunbird/blob/v0.8.8/crates/runtime/src/wasm/imports.rs#L251-L447) caches parsed storage across instances, coalesces pending writes and replaces the backing file asynchronously. `storage.set` cannot confirm disk durability. The newer valid archive or journal tail sets the saved-message boundary. Close Phoenix normally and back up storage and settings before updating in place. The [installer](https://github.com/sunbird-tools/sunbird/blob/v0.8.8/crates/runtime/src/installer.rs#L47-L176) derives plugin identity from the filename. Preserve `snowball-lab.wasm` across channels.

See [historical storage research](wasm/STORAGE_RESEARCH.md) and [inventory](wasm/STORAGE_INVENTORY.md) for the earlier evidence. Do not use their old retention limits as current requirements.

## Model and rendering

The legacy Comparison/Simulation/Timing paths use current observed offers and an explicit one-hour model. Planner/Forecast/Payback use the dated reference after compatibility checks and can model multiple levels. Both now share gameplay-action selection (throw first on equal deadlines) and seeded hit roll in `economy.rs`. They deliberately retain distinct input, purchase-validation and evaluation contracts. No reference price authorizes reconciliation of a real purchase.

Planner's in-memory workspace holds one validated input snapshot, at most three strategies, one MAX distribution and four paybacks. Scope includes account/epoch, levels, inventory, balance and applied settings. A current or outdated snapshot remains readable only under compatible context; outdated labels describe original inputs. Search uses the deterministic 8M conservative interactive action limit including holdout; no implicit search on settings edits. Forecast and payback have separate bounds. Endgame uses a lightweight independent reference projection and optional retained same-span comparison. See [Planner](wasm/PLANNER.md), [Optimizer](wasm/OPTIMIZER.md), [Forecast](wasm/FORECAST.md), [Endgame](wasm/ENDGAME.md) and [mechanics](GAME_MECHANICS.md).

### Native UI lifecycle

The page provides five destinations via a native segmented control with Refresh alongside it. Overview, Leaderboard, Session, Economy and Diagnostics share a shell outside a bounded 520px scroll body. Shorter windows may also scroll the host modal. Explicit redraw replaces the body and secondary navigation. After a failure, body actions are blocked while shell Refresh remains usable. Shell callbacks use the page generation, ordinary body callbacks use the body generation and scenario controls have specialized generations.

Planner and Endgame share a typed scenario draft. Sliders and choices change selected values. Refresh retains the draft within its section. Leaving it discards uncommitted changes. Only a changed, valid draft has an **Apply scenario values** primary action. [Sunbird 0.8.8 can invoke a lone enabled primary button on Enter](https://github.com/sunbird-tools/sunbird/blob/v0.8.8/crates/runtime-desktop/src/modal.rs#L2519-L2584). Planner keeps strategy, forecast and payback calculations secondary, including after Apply. Each requires explicit activation. Previews retain the inputs used for the calculation.

Live updates are off by default and reset on dismissal or account change. They apply only to Overview and the newest Session → Segments page. A deferred callback coalesces pending accepted changes and rechecks the account and page. Overview can update existing nodes in place and falls back to a full redraw if needed. Other pages and model editors remain manual.

Leaderboard Trends defaults to Wide SVG. After a clock rollback the All window uses the latest run of nondecreasing receipt times and reports the reduced coverage. Older snapshots remain stored within the usual retention limit. Balance history defaults to Text and Observations order, with Time also available. Both charts have independent Wide, Compact and Text settings. Trends uses at most 581 SVG bodies. The [host registry](https://github.com/sunbird-tools/sunbird/blob/v0.8.8/crates/runtime-desktop/src/icons.rs#L45-L74) is shared and holds 1,024 entries. Balance SVG lacks the same palette bound. Text avoids chart SVG allocation, though quantization can merge very small gaps. See [chart rendering](wasm/CHART_RENDERING.md).

Native slider endpoint clipping remains a known host limitation.

History lists are paginated newest first (10 rows per page); export contains all retained journal entries, not just the visible page. EN/RU changes presentation only, not parser, storage keys or numeric export semantics. Diagnostics exports fixed aggregate fields and sanitized statuses, not raw events, account IDs, paths or arbitrary host errors.

### Preferences and shortcuts

Composer Quick Actions copies literal commands or opens local statistics. The in-plugin UI supports English and Russian. Native Sunbird settings labels are in English. The shortcut starts disabled after every load. Enabling it requests registration via `settings.define-shortcuts` and exposes the host key editor. Sunbird retains the key choice and dispatches `settings-handler.on-press`. Registration returns no confirmation, so Diagnostics reports requested state and callback count. Disabling releases the shortcut. Reset restores English, Composer on and shortcut off while retaining history and the native key choice. The legacy preset supplies the default if no usable host choice exists.

## Build and validation

The [build guide](wasm/README.md) records the pinned SDK, Rust and Binaryen versions. SDK revision [1bdb51fca](https://github.com/sunbird-tools/sunbird/tree/1bdb51fca03045775a9509744d8b0505ead288ba) is labelled 0.8.2 and already includes the shortcut interface. Published Sunbird 0.8.2 lacks that import even when the shortcut is disabled. [Desktop 0.8.3](https://github.com/sunbird-tools/sunbird/blob/v0.8.3/wit/settings.wit#L50-L80) is the first compatible Stable by interface. The manifest uses the corresponding loader build prefix `2026.12.14.2141` for `min_sunbird`.

Native tests exercise the domain modules, account replacement, storage decisions and generation guards. CI compiles the complete WASM integration and validates its manifest and checksum. Only a client run can establish actual input handling, rendering and persisted data after restart. See [PERFORMANCE.md](wasm/PERFORMANCE.md) for historical dev.30 guest timing and preliminary memory evidence.

## Historical records

The [historical architecture document](https://github.com/01M/snowball-lab/blob/af5a98db9c1b5e05cb63b39643d6ae091e4bd76a/ARCHITECTURE.md) preserves earlier source layouts, routing and validation decisions and version-specific measurements. See [CHANGELOG.md](CHANGELOG.md) for the chronology and [NEXT.md](wasm/NEXT.md) for current work.

### Architecture implementation — 2.2.1-dev.35 (2026-12-14)

The original architecture changes in [246cf409](https://github.com/01M/snowball-lab/commit/246cf409ae60ed0aebca4a6e95fe35045d36d946) passed [CI #180](https://github.com/01M/snowball-lab/actions/runs/49243418155) with 289 native tests, 12 manifest tests, both synthetic benchmarks and optimized WASM. The account and storage design carried forward through both release candidates. The 2.2.1 changes preserve existing storage keys and formats.
