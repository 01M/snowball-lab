# Current development handoff — main

**Updated 2026-12-15. Read this first.** Replace this short file when the candidate or next task changes. Historical notes are not a list of things to redo.

## 1. Goal and immediate next action

**RC.2 published (2026-12-15):** final candidate [b99e247](https://github.com/01M/snowball-lab/commit/b99e24779f1af2b3000ec72cd10114881b32e594), [CI #191](https://github.com/01M/snowball-lab/actions/runs/49423697644), job 152130411443: 293 native tests, 12 manifest tests, both benchmarks, optimized component and checksum passed. [Accepted ZIP artifact 16826875178](https://github.com/01M/snowball-lab/actions/runs/49423697644/artifacts/16826875178), WASM 484,722 bytes; ZIP SHA-256 `90e657b476fed5e883bddce388d411f7aad3433edf7ac9e66df7e35ddaa2e8b5` (not WASM hash). Base [CI #190](https://github.com/01M/snowball-lab/actions/runs/49422005940) at b12ee073d9ab7956744ffeb15f6a2dff075d2877 passed six visual screenshots (Overview, Scores, Segments, both ends of Analytics and Shop), plus unchanged Planner/Endgame/Diagnostics Status layout from #189; maintainer explicitly confirmed all seven agreed functional checks, including Russian labels, navigation, filters/timezone/pagination/scroll, chart axes/periods/modes, Live, Reset/Apply and no new UI errors. Subsequent Trends screenshots exposed rectangular raster fragments; #191 changes only chart_text.rs and documentation. Three final screenshots (Wide 24h, Wide All, Compact All) show previous thick rectangles gone and visually continuous thin lines, with small seam variations remaining. All modes displayed the expected scope labels; Wide and Compact All displayed identical values and scale on 177 observations. Targeted visual correction accepted; #190 acceptance stands for unchanged paths. No full repeat required. #189 host 2026.12.14.1351-3317fb429-pre.1797256318; exact #190/#191 host not independently restated. No confirmed animation, arbitrary chart resolution, or long-session SVG registry guarantee; unshown states/platforms not exhaustively tested. **Published [v2.2.1-rc.2](https://github.com/01M/snowball-lab/releases/tag/v2.2.1-rc.2) on 2026-12-15 00:24:03 UTC** after explicit maintainer approval. Tag 14f926371a46c2d63afd9c1f02603c42bcbd8f04 differs from accepted code only in documentation. [Release draft #5](https://github.com/01M/snowball-lab/actions/runs/49425562609) passed validate, build and draft, including authenticated verification of all three assets (job 152138862209). Published API confirms draft=false, prerelease=true; WASM 484,724 bytes, SHA-256 `6667f1d3373a9da197f353acc3f486105dd093acb2ff04cbe13f4bed0ddc3788`; notices 4,446,326 bytes, SHA-256 `799eb7e8e1c40eed8e4ecbfa6361f8ee6964a974bef63ec7386b588c05898739`; SHA256SUMS.txt 85 bytes, digest `f346e55eef53dc80dc1bf127722b388c9641dd86488dae4aa9bc15792b87b20a`. Fresh tagged binary differs by two bytes in size from accepted CI #191; exact release binary not separately host-tested. Opt-in prerelease channel now serves RC.2: [distribution workflow](https://github.com/01M/snowball-lab/actions/runs/49428784538) passed; branch cddd6daa86686acac23018abd5c790cc0bac7b42 and its SHA256SUMS.txt match the published WASM. User-facing release notes rewritten; the live GitHub release description requires an explicit gh release edit (connector cannot edit releases). Stable Latest v2.2.0 and distribution ref 86ad8573adf2e2ee97a4f5f072d36e21b52f382d confirmed unchanged at publication. Next: synchronize the rewritten GitHub release description; optional startup smoke on published RC.2, not repeat acceptance. Then compatible stable host and explicit stable promotion decision. Automation branch unchanged.

**Historical RC.1 milestone (superseded by RC.2).** [v2.2.1-rc.1](https://github.com/01M/snowball-lab/releases/tag/v2.2.1-rc.1) was published 2026-12-14 21:51:31 UTC (15 December MSK). GitHub API confirms draft=false, prerelease=true, all three uploaded asset digests match verified release evidence; Latest remains v2.2.0 and distribution ref remains 86ad8573adf2e2ee97a4f5f072d36e21b52f382d. dev.36 passed agreed visual and four functional checks; RC application code differs only by version. RC tag f030ba39ae956c41c4441f9777062dbead0a248b passed CI #184 and all three [release workflow](https://github.com/01M/snowball-lab/actions/runs/49387562402) jobs. No immediate application development or publication task remains. The opt-in prerelease installation channel was first synchronized to RC.1 at `https://raw.githubusercontent.com/01M/snowball-lab/distribution-prerelease/snowball-lab.wasm` (workflow [49402827237](https://github.com/01M/snowball-lab/actions/runs/49402827237), branch commit 6e67dbde54a45b4cdfd0e9d4d5e74816ff0a2e9f). Stable distribution remains unchanged. The channel has since been updated to RC.2 (see current status above); exact URL installation on a real host remains untested. Future RC selection is explicit in prerelease-channel.json; no automatic stable promotion. Exact RC host launch has not separately been confirmed; optional startup smoke on current Prerelease, not a repeat of full acceptance. Next milestone: compatible stable Sunbird with native shortcut import, then explicit stable release decision.

Do not reopen redesign R1–R9, repeat old research, optimize RAM, add T08/T09/T11/T13, or rebuild unchanged code merely because a new session started. No intermediate installs. Fix only demonstrated regressions in one coherent batch. If no blocker remains, prepare the release decision (not automatic publication).

## Published RC identity (verified 2026-12-14 UTC)

- [Published prerelease](https://github.com/01M/snowball-lab/releases/tag/v2.2.1-rc.1); authenticated draft job 152005561737 passed the matching prerelease channel and all three asset checks.
- WASM: 471,592 bytes, SHA-256 `57e0df272f91fc77726976d4ad4e073fb45ad37d13f3e15186592d96896df002`.
- THIRD_PARTY_LICENSES.zip: 4,446,329 bytes, SHA-256 `7adb651b931a01bc5d522a2623db2b1c2a578a8d8db3529ab686edae6ea37066`; 43 guest registry packages inventoried.
- 289 native tests, 12 manifest tests, both benchmarks and component verified. RC binary has not separately been host-tested; source differs from accepted dev.36 only by version. Latest published stable API confirms v2.2.0.

## 2. Accepted dev.36 baseline (verified from CI logs / artifact API)

| Item | Evidence |
| --- | --- |
| Published stable | v2.2.0; distribution unchanged |
| Candidate | 2.2.1-dev.36 |
| Code commit | [5a6639be](https://github.com/01M/snowball-lab/commit/5a6639be0f003c5c893dcf7fb593f481a60e4809) |
| Full CI | [#182](https://github.com/01M/snowball-lab/actions/runs/49382079387), job 151983158968, success: 289/289 native, 12/12 manifest, both benchmarks, optimized WASM, component and checksum |
| Download | [snowball-wasm ZIP](https://github.com/01M/snowball-lab/actions/runs/49382079387/artifacts/16803004681), artifact 16803004681, expires 2026-12-28 20:16:55 UTC |
| ZIP digest (not WASM hash) | `2ac9d681e1032b0ab8db233b9739e6c0d1e0bcfb177e128df87f00d30c2c4b73` |
| WASM identity | 471,604 bytes; SHA-256 `0ad2c6792522d8e84e487d98183732d54548f74714c3ecffdc52f13502af1929` (build log) |
| SDK/toolchain | Existing SDK pin `1bdb51fca03045775a9509744d8b0505ead288ba`, SDK 0.8.2; Rust nightly-2026-11-20; Binaryen 134.a |
| Actual host prerequisite | Current rolling Prerelease [3317fb429](https://github.com/sunbird-tools/sunbird/releases/tag/prerelease-build) (observed 2026-12-14 16:32 UTC) or newer with settings.define-shortcuts. Published stable v0.8.2 lacks the import. New host corrects front-account detection; UI and settings WIT and native switch rendering unchanged versus previous prerelease. No SDK bump solely for this host update. |
| Host acceptance | dev.36 visual smoke passed for six sampled views on reported host `2026.12.13.2307-7c56b1d0`. Not the newer rolling build 3317fb429. Maintainer subsequently confirmed the four agreed functional checks passed; exact host for that subsequent report was not restated. |

Historical dev.35 CI #180 and documentation-only CI #181 are green but superseded for installation. No new code change is justified by current screenshots.

## 3. Completed host smoke and evidence

Before update, close Phoenix normally, preserve and back up current plugin storage. Update in place under the same plugin identity. Extract the verified dev.36 CI ZIP and verify its WASM hash against its own SHA256SUMS.txt (not the historical dev.35 digest or ZIP digest). Record the actual Sunbird/Phoenix version. No destructive reset, synthetic real-account events or forced account switch.

| Group | Quick check | Success criterion |
| --- | --- | --- |
| A · Startup / observation / history | Open Overview, obtain ordinary fresh self stats and observe one normal game response if naturally available; inspect Session/Storage | Correct current values, existing history remains, no new UI/storage errors; a compatible reference shovel is clearly labelled; Shop known levels/MAX available without forcing a fresh quote |
| B · Navigation / Live | Switch between the five tabs; enable Live on Overview, observe an ordinary accepted change, move to a non-live page, return; close/reopen | Overview status and metrics have no overlap; native switch below metrics, Session Review switch separate from timezone row; navigation works, supported page redraws, other pages aren't implicitly recalculated, opt-in resets after close, no stale action/blank page |
| C · Planner / Endgame | Select new scenario values, Refresh while dirty, Apply, inspect retained result and Endgame projection | Draft survives Refresh, results change only on Apply; Planner calculates explicitly, retained snapshot/old state labelled; policy and presets usable |
| D · Saved analytics | Open cumulative totals/chart, switch Observations/Time, examine retained history | Totals unchanged by chart axis; history and scope accurate; text renderer usable |
| E · Native settings / restart | Settings: enable shortcut, edit via Sunbird native editor, use combination, disable, restart once | Callback works only when opted in, native registration released on disable, off after reload, existing preferences/history intact |

### Recorded dev.36 evidence (2026-12-14)

- Overview and Segments: standalone Switch no longer overlaps text; both shown off. Balance 533,861; hits 52,431; inventory 35/35; displayed shovel effect 6. Segments shows 20 retained segments and local UTC+03:00 timestamps. No claim of complete retention or verified live callback.
- Scores: all ten rows visible, own rank #8; requested 24h / actual 50h39m20s explicitly warned. Saved analytics: 17,762 cumulative observations, +138,018 earned, zero spent/purchases, 1,024 retained observations, 11 plotted segments, Text/Observations. No axis-switch test inferred.
- Shop: all 30 levels completed. Diagnostics: 0 UI errors since load, 0/8 storage records to inspect, 1 accepted and verified self stats, zero rejected/duplicates/cooldowns; reported host above. These are sampled indicators, not durable-storage proof.
- Maintainer explicitly confirmed all four requested functional checks passed: Live updates without Refresh and disable; Endgame parameter edits and Apply; Time/Observations axis switching; shortcut enable/use/disable. This closes the agreed acceptance checklist. Native editor key editing, restart-specific retention, non-MAX Planner calculations, real account switching and the newest rolling host were not separately confirmed. Do not demand redundant tests or infer exhaustive acceptance.

If the user is MAX, do not demand a new account for non-MAX Planner strategies: native fixtures cover these; mark untested host cases. If actual account switch is not naturally available, record the gap rather than disrupt the account. Screenshots only for a new visual defect or when needed to establish an ambiguous result. One compact report of A–E (pass/fail/untested plus defect details) is enough. Prior memory stress test was declined; do not reopen it without new evidence.

## 4. Decision after acceptance

- If a defect: classify host limitation vs guest bug, inspect the smallest relevant path, batch fixes; preflight + full CI; ask only for targeted recheck.
- Agreed smoke passed. Maintainer approved RC publication only. Latest published Sunbird is still v0.8.2 (checked 2026-12-14); it lacks the native shortcut import. RC publication completed as prerelease, not Latest. No stable publication until a compatible stable Sunbird exists. **Do not publish 2.2.1 or change distribution automatically.** Native shortcut import makes the candidate prerelease-dependent until a compatible stable Sunbird exists. Recheck upstream actual tagged WIT, not just version; Maintainer has approved this RC publication; the release-specific license/source notice bundle is verified. The release workflow and verifier accept RC tags with explicit prerelease flags; the distribution workflow still accepts only stable versions. Preserve v2.2.0 meanwhile.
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
