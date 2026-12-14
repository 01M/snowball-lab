# Current development handoff — main

**Updated 2026-12-14. Read this first.** Replace this short file when the candidate or next task changes. Historical notes are not a list of things to redo.

## 1. Goal and immediate next action

Finish the redesigned and architecturally simplified Snowball Lab 2.2.1, with current Sunbird/Phoenix. dev.34 product audit and dev.35 architecture batch are implemented. The exact dev.35 CI is GREEN. **No further feature or architecture work is necessary before the combined host acceptance.** Start by obtaining the owner's result on the exact artifact below, or if already supplied, act on it. If the owner requests a different concrete goal, follow it rather than repeating this plan.

Do not reopen redesign R1–R9, repeat old research, optimize RAM, add T08/T09/T11/T13, or rebuild unchanged code merely because a new session started. No intermediate installs. Fix only demonstrated regressions in one coherent batch. If no blocker remains, prepare the release decision (not automatic publication).

## 2. Exact baseline (verified from CI logs / artifact API)

| Item | Evidence |
| --- | --- |
| Published stable | v2.2.0; distribution unchanged |
| Candidate | 2.2.1-dev.35 |
| Code commit | [246cf409ae60ed0aebca4a6e95fe35045d36d946](https://github.com/01M/snowball-lab/commit/246cf409ae60ed0aebca4a6e95fe35045d36d946) |
| Full CI | [#180](https://github.com/01M/snowball-lab/actions/runs/49243418155), job 151495241107, success: 289/289 native (2.06s), 12/12 manifest, both synthetic benches, optimized WASM, component and checksum, artifact uploaded; no compiler warnings observed |
| Download | [snowball-wasm ZIP](https://github.com/01M/snowball-lab/actions/runs/49243418155/artifacts/16729524421), artifact 16729524421, expires 2026-12-28 08:25:01 UTC |
| WASM identity | 471,719 bytes; SHA-256 `e5a033cb5e7d8f24ac6c0181eaafe4cf1c0ac24a0e0d5091d0a5e9fcfc3a89c2` |
| ZIP digest (not WASM hash) | `c9ea0a6c0bcb60c5191027893da60201ddeda4499ac634a51cf9c6b6b33570e7` |
| SDK/toolchain | Sunbird pin `1bdb51fca03045775a9509744d8b0505ead288ba`, SDK 0.8.2; Rust nightly-2026-11-20; Binaryen 134.a |
| Actual host prerequisite | Rolling Prerelease exporting `settings.define-shortcuts` and current Phoenix. Published stable v0.8.2 lacks the import; min-sunbird 0.8.2 metadata is not proof of compatibility. Last observed user host was 2026.12.13.2208-6e2a14fcb-pre.1797199733 (dev.30); dev.35 has not been tested there. Verify the currently installed host rather than assume this old observation suffices. |
| Host acceptance | Pending for exact dev.35; previous visual/live/Apply evidence belongs to prior builds |

CI #176–179 were intermediate failures/iterations, superseded by #180. No further build is required merely to correct historical notes. A docs-only HEAD after 246cf409 is expected. Check live state each new session.

## 3. One combined host smoke

Before update, close Phoenix normally, preserve and back up current plugin storage. Update in place under the same plugin identity. Extract the CI ZIP and verify the WASM hash against the value above (not the ZIP digest). Record the actual Sunbird/Phoenix version. No destructive reset, synthetic real-account events or forced account switch.

| Group | Quick check | Success criterion |
| --- | --- | --- |
| A · Startup / observation / history | Open Overview, obtain ordinary fresh self stats and observe one normal game response if naturally available; inspect Session/Storage | Correct current values, existing history remains, no new UI/storage errors; a compatible reference shovel is clearly labelled; Shop known levels/MAX available without forcing a fresh quote |
| B · Navigation / Live | Switch between the five tabs; enable Live on Overview, observe an ordinary accepted change, move to a non-live page, return; close/reopen | Navigation works, supported page redraws, other pages aren't implicitly recalculated, opt-in resets after close, no stale action/blank page |
| C · Planner / Endgame | Select new scenario values, Refresh while dirty, Apply, inspect retained result and Endgame projection | Draft survives Refresh, results change only on Apply; Planner calculates explicitly, retained snapshot/old state labelled; policy and presets usable |
| D · Saved analytics | Open cumulative totals/chart, switch Observations/Time, examine retained history | Totals unchanged by chart axis; history and scope accurate; text renderer usable |
| E · Native settings / restart | Settings: enable shortcut, edit via Sunbird native editor, use combination, disable, restart once | Callback works only when opted in, native registration released on disable, off after reload, existing preferences/history intact |

If the user is MAX, do not demand a new account for non-MAX Planner strategies: native fixtures cover these; mark untested host cases. If actual account switch is not naturally available, record the gap rather than disrupt the account. Screenshots only for a new visual defect or when needed to establish an ambiguous result. One compact report of A–E (pass/fail/untested plus defect details) is enough. Prior memory stress test was declined; do not reopen it without new evidence.

## 4. Decision after acceptance

- If a defect: classify host limitation vs guest bug, inspect the smallest relevant path, batch fixes; preflight + full CI; ask only for targeted recheck.
- If smoke passes: report release-ready source and remaining compatibility decision. **Do not publish 2.2.1 or change distribution automatically.** Native shortcut import makes the candidate prerelease-dependent until a compatible stable Sunbird exists. Recheck upstream actual tagged WIT, not just version; explicit maintainer approval required for prerelease-only distribution. Prepare release-specific license/source notice bundle and use existing release tooling only after the release decision. Existing draft workflow and verifier target stable releases; a prerelease-only distribution requires a separate approved tooling path. Preserve v2.2.0 meanwhile.
- If user explicitly changes goal, update this handoff to reflect it.

## 5. Source map and boundaries

| Area | Read only these first |
| --- | --- |
| Account lifecycle, callbacks | `wasm/src/account.rs`, `lib.rs`, `persistence.rs`, `ui_state.rs`; [architecture](../ARCHITECTURE.md#architecture-implementation--221-dev35-2026-12-14) |
| Incoming observation and retention | `observer.rs`, `core.rs`, `journal.rs`, `archive.rs`, `history.rs`, `persistence.rs` |
| Screen issues | `wasm/src/ui/{overview,leaderboard,session,diagnostics,components}.rs`; Economy in `ui/economy/`; draft in `scenario.rs` |
| Offline model | `economy.rs` common scheduler/RNG + observed offers; `progression.rs`, `catalog.rs`, `planner.rs`, `optimizer.rs`, `forecast.rs`, `endgame.rs`; preserve distinct price/input contracts |
| Build / CI | [build guide](README.md), `build.ps1`, [CI workflow](../.github/workflows/ci.yml), [AGENTS.md](../AGENTS.md) preflight |
| History only | [redesign working notes](REDESIGN_WORKING_NOTES.md), [integration audit](SUNBIRD_INTEGRATION.md), [refactoring audit](REFACTORING_AUDIT.md), [old release record](RELEASE_VALIDATION.md) — targeted lookup only |

Known limitations, not new tasks: native slider endpoint clipping is host-owned; SVG fallback remains available; guest measurements are not host frame timings; queued storage is not confirmed durability. Current user prefers larger batches, practical outcomes and no redundant testing. Keep passive observer, existing schema/keys, stable release and automation branch untouched.
