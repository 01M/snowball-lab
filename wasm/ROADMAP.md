# Roadmap

[Snowball Lab 2.2.1 Stable](https://github.com/01M/snowball-lab/releases/tag/v2.2.1) closed the 2026 season on December 26. The separate prerelease channel remains on [RC.2](https://github.com/01M/snowball-lab/releases/tag/v2.2.1-rc.2). See [NEXT.md](NEXT.md) for the published files and client coverage and [AGENTS.md](../AGENTS.md) for development instructions.

## Completed 2026 milestone

| Work | Status |
| --- | --- |
| Product and architecture | Native controls, compact navigation, account-owned state, explicit scenario calculations and live Overview updates are in place. |
| Prereleases | [RC.1](https://github.com/01M/snowball-lab/releases/tag/v2.2.1-rc.1) and RC.2 were published. The maintainer accepted the [functional checks](https://github.com/01M/snowball-lab/actions/runs/49422005940) and [targeted Trends correction](https://github.com/01M/snowball-lab/actions/runs/49423697644) on Prerelease builds. |
| Stable compatibility | [Sunbird Desktop 0.8.3](https://github.com/sunbird-tools/sunbird/releases/tag/v0.8.3) introduced the required shortcut interface on Stable. The published plugin passed interface checks through 0.8.8. The live client check used Sunbird Prerelease. |
| Final corrections | The manifest enforces the loader minimum. Planner calculations require explicit action. Both languages explain saved history and empty views. Leaderboard reports the actual interval after a clock rollback. |
| Release | All three public files matched the reviewed draft. [Stable distribution](https://github.com/01M/snowball-lab/actions/runs/51949608768) delivered the exact release WASM. |

## Next season

Check the then-current Sunbird and Phoenix releases, the bot's replies and observed game mechanics before choosing changes. If the bot is offline, saved history and synthetic replies still support testing. Preserve existing player records.

## Deferred options

| Area | Decision |
| --- | --- |
| T08 cache recovery / T09 local import | Deferred; no confirmed need or approved storage change |
| T11 persistent mini panel, native tabs, context menus and animation | Revisit only for a demonstrated use case. Newer host controls would raise the minimum and require fresh layout and lifecycle checks. |
| T13 upstream layout changes | Deferred; no upstream writes without separate authorization |
| SVG registry / native slider geometry | Known host limitations; keep existing fallback and range |
| Performance | Guest results do not justify speculative optimization; extended memory stress testing explicitly declined |
| Rare integration and localization cases | Targeted checks only when naturally available or relevant to a demonstrated defect |
| Dated economy reference | Revalidate prices and effects against observed changes next season. Keep existing history intact. |

Keep observation passive and preserve existing storage keys and formats. Stable distribution follows an approved Latest publication. The prerelease selection remains independent.

## Delivered milestones

- **2.1 series** introduced bounded storage, cumulative journal, local export, leaderboards, two-channel observation, bilingual presentation and verified release tooling.
- **2.2.0** added the dated catalog, multi-level Planner, MAX and payback distributions, independent Endgame, collection policies and performance diagnostics.
- **2.2.1** added native navigation and settings, draft and Apply controls, chart modes and axes, opt-in live updates, typed storage decisions and a shared scheduler.

Implementation is distinct from host acceptance. See [changelog](../CHANGELOG.md), [current architecture](../ARCHITECTURE.md), and the [historical roadmap](https://github.com/01M/snowball-lab/blob/af5a98db9c1b5e05cb63b39643d6ae091e4bd76a/wasm/ROADMAP.md) for detailed earlier stages and decisions. Old checkboxes are not active tasks.
