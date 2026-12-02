# Architecture

The single-file Sunbird JavaScript bundle observes incoming local events, filters to the game channel and personal interactions, parses snapshots and incremental results, stores historical statistics locally, and renders a native page or sheet. Unknown or inconsistent data requires a fresh stats snapshot. Offline projections are hypothetical, not live forecasts.

The current Rust/WASM development implementation lives in [wasm](wasm), based on stable v2.0.0. Earlier experiments preserve development checkpoints.

```text
Incoming gateway events
  |-- account-scoped response validation --> Tracker --> personal archive
  |-- public leaderboard validation ------> Board ----> leaderboard archive
  |-- validated shop quote + fresh stats --> Economy --> local model cache
  +---------------------------------------------------> Native UI on Refresh
```

## Rust modules

| Module | Responsibility |
| --- | --- |
| src/lib.rs | Sunbird integration, gateway routing, current-account lookup, storage adapters, native UI and model cache |
| src/core.rs | Stats, collect and throw parsing, bounded deduplication (4,096 entries), reconciliation, observation segments |
| src/archive.rs | Account-scoped snapshots, up to 32 segments, schema v1, checksummed numeric encoding |
| src/board.rs | Public top-10 position totals, up to 256 snapshots, validation, UTC formatting and graph geometry |
| src/economy.rs | Shop parsing, quote validation, deterministic one-step projection and seeded Monte Carlo |
| src/tests.rs | Host-independent test entry point |

The WASM observer and JS request the gateway grant. The prototype UI stages use no grants. Refresh redraws local data.

## Data lifecycle

- Self stats establishes an observed state. Incoming collect and throw responses must reconcile with inventory and rewards; unknown or inconsistent responses mark state stale.
- A fresh stats snapshot reconciles the tracker. Historical archives are not resumed as live sessions. The current account is obtained from the SDK; slash options may be absent from response metadata, so use stats without a target.
- Accepted updates save the latest observation segment. Invalid stored records block writes. Checksums detect accidental corruption, not intentional modification.
- Leaderboard stores position totals, not player IDs or individual trajectories. Personal rank comes from the current account's own leaderboard response and is session-only. History graphs use equal snapshot spacing rather than elapsed-time spacing.
- Shop quotes are session-only. New purchases require fresh stats and a matching shop quote. Model inputs use the latest accepted balance and inventory; cache entries are keyed by inputs.

## Storage and upgrade compatibility

| Implementation | Key | Scope |
| --- | --- | --- |
| JS | last-personal-snapshot-v1 | Historical personal snapshot |
| JS | leaderboard-aggregate-v1 | Public history |
| WASM | snowball-archive-v1-{account} | Personal archive |
| WASM | snowball-board-v1 | Public history |

Beta 2, 3, 4 and RC 1 shared the package and directory identity snowball-lab-beta2. Version 2.0.0 uses the separate stable identity snowball-lab. Archive schemas and keys are unchanged, but the host storage namespace changes; history from beta/RC or JS is not migrated. Earlier storage is not deleted by the new plugin. Sunbird writes are queued by the host; success is not a guarantee of disk durability after an abrupt exit.

## Model and rendering

The model evaluates a one-hour hypothetical activity window using only the currently observed offers. It uses separate cooldowns and an assumed two-second interaction gap. Default hypothetical throw intervals are 5, 10 and 15 seconds. In 2.1.0-dev.1 both tables consume the same timing configuration, each interval adjustable within 3–60 seconds; the cache key includes the configuration. The three-second cooldown and separation of collect/throw are user-reported manual observations, not an official specification. Timing settings are session-local and reset on account change or restart. Multi-step screening uses 16 runs per candidate and 64 held-out runs for the selected candidate, up to 65 ordered subsets of four offers. See [game mechanics](GAME_MECHANICS.md) for observations versus assumptions.

The pinned GPUI renderer uses fixed font and icon sizes. Inline SVG icons, segmented progress and composed SVG trends were visually validated; embedded PNG data URIs did not render. UI updates rebuild the active content tree while retaining navigation.

## Validation and next work

37 host-independent Rust tests passed on Windows in Beta 4 before the latest text-only update. Beta 3's integration checklist was reported passed. Beta 4 Economy rendered actual shop and model results in Phoenix; tab switching was reported instantaneous. RC 1 replaces full tracker clones with an owned presentation snapshot; 38/38 Rust tests, packing and the user integration checklist passed. The 2.0.0 source preserves that behavior and adds a test for shop quotes and display helpers. The 2.0.0 component was built and its Phoenix smoke check was reported successful. All 39 host-independent tests passed on Windows in 0.03 seconds. The release component (121,775 bytes) was built without warnings and published as v2.0.0. Native Rust/Node benchmarks are not QuickJS/WASM runtime measurements; further profiling is optional.

Future refactoring should preserve the tested baseline and separate parsing, state, storage, and offline modeling. Never commit personal logs or credentials.
