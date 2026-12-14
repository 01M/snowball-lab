# Redesign evidence — historical record

**Closed as an implementation workstream.** The redesign and architecture changes are in the dev.35 candidate; exact host acceptance remains pending. See [NEXT.md](NEXT.md) for active work, [architecture](../ARCHITECTURE.md) for current implementation and [changelog](../CHANGELOG.md) for version history.

The original working document grew to more than 200 KB through multiple review and acceptance rounds. The [complete immutable historical record](https://github.com/01M/snowball-lab/blob/af5a98db9c1b5e05cb63b39643d6ae091e4bd76a/wasm/REDESIGN_WORKING_NOTES.md) retains all original findings, decisions, screenshot descriptions, CI links, measured values and untested cases. This index replaces the temporary task queue; no old evidence was discarded from Git.

## Evidence index

| Area | Historical record |
| --- | --- |
| SDK research, visual audit, R1–R9 | [Full working notes](https://github.com/01M/snowball-lab/blob/af5a98db9c1b5e05cb63b39643d6ae091e4bd76a/wasm/REDESIGN_WORKING_NOTES.md) |
| dev.30 guest performance | [R9.1](https://github.com/01M/snowball-lab/blob/af5a98db9c1b5e05cb63b39643d6ae091e4bd76a/wasm/REDESIGN_WORKING_NOTES.md#r91--dev30-guest-measurement-2026-12-14); current summary in [PERFORMANCE.md](PERFORMANCE.md) |
| dev.30 preliminary memory | [R9.2](https://github.com/01M/snowball-lab/blob/af5a98db9c1b5e05cb63b39643d6ae091e4bd76a/wasm/REDESIGN_WORKING_NOTES.md#r92--preliminary-process-memory-and-explicit-deferral) |
| Live redraw and native switch | [T06](https://github.com/01M/snowball-lab/blob/af5a98db9c1b5e05cb63b39643d6ae091e4bd76a/wasm/REDESIGN_WORKING_NOTES.md#t06--dev31-host-evidence-and-dev32-native-inline-switch) |
| Final product audit | [2.2.1 scope](https://github.com/01M/snowball-lab/blob/af5a98db9c1b5e05cb63b39643d6ae091e4bd76a/wasm/REDESIGN_WORKING_NOTES.md#final-product-audit--221-scope-2026-12-14) |
| Latest-SDK baseline and final polish | [dev.33](https://github.com/01M/snowball-lab/blob/af5a98db9c1b5e05cb63b39643d6ae091e4bd76a/wasm/REDESIGN_WORKING_NOTES.md#221-dev33--current-upstream-baseline-maintainer-request-2026-12-14), [dev.34](https://github.com/01M/snowball-lab/blob/af5a98db9c1b5e05cb63b39643d6ae091e4bd76a/wasm/REDESIGN_WORKING_NOTES.md#221-dev34--final-existing-product-polish) |

## Disposition

- Previous screenshots accepted specific layouts; dev.31 owner confirmed live redraw. dev.32 native switch and the complete dev.34–35 batch still need combined host acceptance.
- R9 guest timings were recorded on dev.30; long-term memory/frame behavior was not established and extra stress testing was explicitly declined.
- T08/T09/T11/T13 feature expansion was deferred. Do not restart these tasks from the historical notes.
- [CI #180](https://github.com/01M/snowball-lab/actions/runs/49243418155) passed for exact dev.35. Stable v2.2.0 remains unchanged.

For the next development session, read [AGENTS.md](../AGENTS.md) and [NEXT.md](NEXT.md), not the full historical log.
