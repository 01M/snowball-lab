# Roadmap

[2.2.1-rc.1](https://github.com/01M/snowball-lab/releases/tag/v2.2.1-rc.1) is published. The next milestone is stable 2.2.1 on a compatible stable Sunbird. Published stable remains [v2.2.0](https://github.com/01M/snowball-lab/releases/tag/v2.2.0). [NEXT.md](NEXT.md) is the single active handoff; [AGENTS.md](../AGENTS.md) defines the development workflow.

## Active milestone

| Work | Status |
| --- | --- |
| Redesign and existing-product polish (dev.19–34) | Implemented; prior builds partially accepted in Phoenix |
| Architecture simplification (dev.35) | Implemented; exact [CI #180](https://github.com/01M/snowball-lab/actions/runs/49243418155) passed |
| Combined host acceptance | Agreed dev.36 visual and functional smoke passed; exact RC launch not separately confirmed |
| Stable compatibility and release decision | Pending; published Sunbird 0.8.2 lacks the native shortcut import |
| RC notice bundle, draft verification, publication | Complete; all three assets verified, prerelease published |

Fix demonstrated regressions in one coherent batch. Do not restart completed stages, add functionality just because the SDK supports it, or repeat earlier tests without a reason.

## Deferred / optional (not part of the active milestone)

| Area | Decision |
| --- | --- |
| T08 cache recovery / T09 local import | Deferred; no confirmed need or approved storage change |
| T11 persistent mini panel | Deferred; no confirmed need |
| T13 upstream layout changes | Deferred; no upstream writes without separate authorization |
| SVG registry / native slider geometry | Known host limitations; keep existing fallback and range |
| Performance | Guest results do not justify speculative optimization; extended memory stress testing explicitly declined |
| Rare integration and localization cases | Targeted checks only when naturally available or relevant to a demonstrated defect |

Keep incoming observation passive, existing storage keys/formats intact and stable distribution unchanged until authorized. Automation is separate.

## Delivered milestones

- 2.1 series: bounded storage, cumulative journal, local export, leaderboards, two-channel observation, bilingual presentation and verified release/distribution tooling.
- 2.2.0: dated catalog, bounded multi-level Planner, MAX/payback distributions, independent Endgame, collection policies, performance diagnostics.
- 2.2.1 development: native controls and navigation, draft/Apply, chart modes and axes, opt-in live updates, updated SDK, product polish, account-owned state, typed outcomes/storage and shared scheduler.

Implementation is distinct from host acceptance. See [changelog](../CHANGELOG.md), [current architecture](../ARCHITECTURE.md), and the [historical roadmap](https://github.com/01M/snowball-lab/blob/af5a98db9c1b5e05cb63b39643d6ae091e4bd76a/wasm/ROADMAP.md) for detailed earlier stages and decisions. Old checkboxes are not active tasks.
