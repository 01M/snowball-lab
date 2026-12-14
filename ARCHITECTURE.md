# Architecture

The maintained product is a single passive Rust/WASM Sunbird plugin for Discord Phoenix. This document describes the current `main` implementation, not a series of future refactors. For exact build status and remaining acceptance see [NEXT.md](wasm/NEXT.md); the stable release remains v2.2.0.

## Architecture implementation — 2.2.1-dev.35 (2026-12-14)

[Code 246cf409](https://github.com/01M/snowball-lab/commit/246cf409ae60ed0aebca4a6e95fe35045d36d946) passed [CI #180](https://github.com/01M/snowball-lab/actions/runs/49243418155): 289 native tests, 12 manifest tests, both synthetic benchmarks and optimized WASM. Exact candidate host acceptance remains pending. Earlier architectural proposals and implementation milestones are preserved in the [historical architecture record](https://github.com/01M/snowball-lab/blob/af5a98db9c1b5e05cb63b39643d6ae091e4bd76a/ARCHITECTURE.md). No storage format or key migration was introduced in dev.35.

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

The gateway is the only declared grant. Incoming observations, local model requests and local UI actions are the only supported paths. No automated game commands, network fetch of history, separate runtime, database or event bus.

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

1. The observer routes recognized responses from the two supported game channels and validates bot, subject and message evidence. An independently verified self-stats response establishes live state; a restored record cannot do so.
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

The pinned Sunbird host caches parsed storage, coalesces pending writes and atomically replaces its backing file. `storage.set` does not confirm disk durability; guest-side validation remains necessary. The saved-message boundary uses the newer valid archive/journal tail, not historical stats as live state. Back up storage before updating and close Phoenix normally. No extra DB or guest writer queue.

See [historical storage research](wasm/STORAGE_RESEARCH.md) and [inventory](wasm/STORAGE_INVENTORY.md) for the earlier evidence. Do not use their old retention limits as current requirements.

## Model and rendering

The legacy Comparison/Simulation/Timing paths use current observed offers and an explicit one-hour model. Planner/Forecast/Payback use the dated reference after compatibility checks and can model multiple levels. Both now share gameplay-action selection (throw first on equal deadlines) and seeded hit roll in `economy.rs`. They deliberately retain distinct input, purchase-validation and evaluation contracts. No reference price authorizes reconciliation of a real purchase.

Planner's in-memory workspace holds one validated input snapshot, at most three strategies, one MAX distribution and four paybacks. Scope includes account/epoch, levels, inventory, balance and applied settings. A current or outdated snapshot remains readable only under compatible context; outdated labels describe original inputs. Search uses the deterministic 8M conservative interactive action limit including holdout; no implicit search on settings edits. Forecast and payback have separate bounds. Endgame uses a lightweight independent reference projection and optional retained same-span comparison. See [Planner](wasm/PLANNER.md), [Optimizer](wasm/OPTIMIZER.md), [Forecast](wasm/FORECAST.md), [Endgame](wasm/ENDGAME.md) and [mechanics](GAME_MECHANICS.md).

### Native UI lifecycle

Five persistent destinations: Overview, Leaderboard, Session, Economy and Diagnostics. Navigation is outside a bounded 520px scroll body; shorter windows may also scroll the host modal. Body and secondary navigation are replaced on explicit redraw; failed body actions are blocked while shell Refresh remains usable. Shell callbacks use the page generation; ordinary body callbacks use the body generation; scenario controls retain specialized generations. No generic diff engine.

Planner and Endgame share a typed scenario draft. Sliders/choices change selected values, while Apply commits the full scenario. Refresh retains the draft within its section; leaving it discards uncommitted changes. Result previews use the original applied calculation. Live updates are off by default, per open page, only Overview and latest Session Segments; old pages and model editors remain manual. One deferred callback coalesces pending accepted changes; no polling or time-based rate limit.

Leaderboard Trends defaults to Wide SVG, Balance history to Text and Observations order; Time remains available. Independent Wide/Compact/Text settings, separate runs and receipt scopes remain. The bounded Trends palette has at most 581 SVG bodies; the host registry is shared (1,024 entries in inspected code). Balance SVG is not bounded the same way. Text fallback avoids chart SVG allocation; quantization can merge very small gaps. Native slider endpoint clipping is a known host limitation. See [chart rendering](wasm/CHART_RENDERING.md).

History lists are paginated newest first (10 rows per page); export contains all retained journal entries, not just the visible page. EN/RU changes presentation only, not parser, storage keys or numeric export semantics. Diagnostics exports fixed aggregate fields and sanitized statuses, not raw events, account IDs, paths or arbitrary host errors.

### Preferences and shortcuts

Composer Quick Actions only copies literal commands or opens local statistics. The keyboard shortcut is disabled after reload; enable it for this load in Snowball Lab settings and edit the key in Sunbird's native plugin settings. Native registration returns no confirmation; diagnostics report requested state and callback count. Disable releases it. Reset restores English, Composer on and shortcut off without deleting history or the native key choice. Legacy preset remains the fallback for an absent/unreadable host choice; the old preference schema is preserved. No silent enabling or migration.

## Build and validation

The current SDK pin and CI artifact are recorded in [NEXT.md](wasm/NEXT.md); [build guide](wasm/README.md) documents reproducible commands. dev.35 uses SDK 0.8.2 at `1bdb51fca03045775a9509744d8b0505ead288ba`, Rust nightly-2026-11-20 and Binaryen 134.a. It requires the actual `settings.define-shortcuts` import in current Prerelease; published stable Sunbird v0.8.2 lacks it. Metadata floor 0.8.2 is not an ABI guarantee.

Native tests exercise pure domain modules, account replacement, typed outcomes, storage decisions and generation guards. CI compiles the complete WASM integration and validates its manifest and checksum; it does not emulate Phoenix or establish disk durability. Actual dev.30 guest timing and preliminary memory evidence are in [PERFORMANCE.md](wasm/PERFORMANCE.md); no paired host-frame or steady-state memory claim. Exact dev.35 host acceptance and release decision remain open.

## Historical records

The previous [full architecture document](https://github.com/01M/snowball-lab/blob/af5a98db9c1b5e05cb63b39643d6ae091e4bd76a/ARCHITECTURE.md) preserves all earlier source layouts, detailed routing/validation rationale, milestones and version-specific measurements. For the chronology see [CHANGELOG.md](CHANGELOG.md); for current work see [NEXT.md](wasm/NEXT.md). Historical pending tasks do not become active again automatically.
