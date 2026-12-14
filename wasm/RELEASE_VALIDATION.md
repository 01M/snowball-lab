# 2.2.0 Road to MAX and Beyond — release validation record

For current 2.2.1 development acceptance and publication decisions, see [NEXT.md](NEXT.md). This record remains historical.

This is the closed 2.2.0 release record; historical candidate entries retain their contemporaneous status. Historical evidence remains in [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md), [ECONOMY_AUDIT.md](ECONOMY_AUDIT.md) and [CHANGELOG.md](../CHANGELOG.md). Do not treat implementation, native CI, guest timings and actual Phoenix acceptance as interchangeable. Published by the maintainer on 2026-12-06; see final publication entry below.

## Candidate status

| Item | Evidence |
| --- | --- |
| Stable | v2.2.0, published 2026-12-06 07:25:31 UTC; distribution ref 86ad8573adf2e2ee97a4f5f072d36e21b52f382d |
| Previous development build (rejected for host UI) | dev.17, source commit aea586e1c344e9697aa76df46f72a8b4cdbeac3a, [CI #97](https://github.com/01M/snowball-lab/actions/runs/47437577414), job 145406568079 |
| Native and WASM | 252/252, 1.42s; zero native/guest compiler warnings; both benchmark suites passed; 43/43 comparable Planner work counts unchanged from dev.16 |
| Exact dev.17 WASM (historical) | 398,894 bytes; SHA-256 `df87a5de79fadeebd87e0b1b6dc400fa1e8b408e49c46b7695a9be1b38839f6a` from build log |
| Historical dev.17 CI artifact | [snowball-wasm](https://github.com/01M/snowball-lab/actions/runs/47437577414/artifacts/15894424610); ZIP digest 236ace38c7857f5d8910462c76717013aa9ed8576ef6614eb368c46578c569c5; expires 2026-12-18T22:25:22Z. Local binary verification still required. |
| Previous tested host candidate | dev.18, source commit 7fdf3e4fee0e59c49e24f8843edaed7ea2d86ddd, [CI #98](https://github.com/01M/snowball-lab/actions/runs/47615498857), job 145974587121; 252/252 tests, 1.73s, both benchmark suites and component verification passed; zero compiler warnings. |
| Exact dev.18 WASM | 398,459 bytes; SHA-256 `2447684e8435f4aca01daF7403ff1738f89242f95bd58853235aeff6891aa51a` (case-insensitive) from CI log. |
| Historical dev.18 CI artifact | [snowball-wasm](https://github.com/01M/snowball-lab/actions/runs/47615498857/artifacts/15973745546); ZIP digest efd9cb10a3b2d426821649b8f33ca71bc4e056f63a593ad1102b475bf1b009d0; expires 2026-12-20T06:00:09Z. Local verification pending. |
| Current host evidence for 2.2.0 | H01–H04 dev.17 historical baseline and overlap blocker; H05–H16 dev.18 corrected sampled layouts, MAX analysis, guest performance and user-reported restart; H17 dev.19 targeted English smoke. No unresolved blocker observed in these samples. Explicit residual-risk review and final stable artifact acceptance remain open. |
| Previous tested candidate | dev.19 presentation-only polish, source commit 511d94f795b1b55e4170413061b9555089c99cf6; [CI #99](https://github.com/01M/snowball-lab/actions/runs/47618934512), job 145985370796, 252/252 native tests (2.31s), both benchmark suites and component verification passed. |
| Exact dev.19 WASM | 398,760 bytes; SHA-256 `07f4346da3559e5f0802c9d342f2ee28b2e6f07ba4100d3be9492632f3bd4b95` from build log. |
| Historical dev.19 CI artifact | [snowball-wasm](https://github.com/01M/snowball-lab/actions/runs/47618934512/artifacts/15974413896); ZIP digest dc031ca0f5ebab6a699adef66e3db5a2800c176f1df050fe6ba2a1af00f3491e; expires 2026-12-20T06:42:14Z. Short host smoke H17 passed for four sampled English views; local checksum and backup not independently confirmed. |
| Current release source | 2.2.0; author and package metadata only since dev.19, plus docs and release tooling. [CI #100](https://github.com/01M/snowball-lab/actions/runs/47620395122) passed at c489c59522ce63c99566a00d2b7440310d6f243f; job 145989937833, 252/252 tests (1.82s), both benchmark suites, metadata/source-copy checks, component verification. Artwork-only follow-up a9fd41c changes README.md and assets/social-preview.svg, verified by comparison. |
| Versioned push WASM | 398,703 bytes; SHA-256 `c8a8fd4aa59a67f38758910e7ecd8185392a34602cbf3bfd5a5640f0e9ed0ffa` from build log. [CI artifact](https://github.com/01M/snowball-lab/actions/runs/47620395122/artifacts/15974464381), ZIP digest 04253b781f89cc7210dca0bbe622cae74afc798bed1fa42146e2043ac49e2130, expires 2026-12-20T06:59:29Z. Tag build subsequently completed with a distinct hash; see final publication entry. |
| Runtime scope | Passive observer, gateway grant only; no new dependencies, storage format changes, gameplay requests or automated purchases. |

## Audit resolution and acceptance gates

| ID | Source / CI evidence | Remaining acceptance |
| --- | --- | --- |
| E01 | dev.11 #91, shop conflict latch | Verify compatible shop and ordinary drift on host; rare conflict fixture remains native unless safely reproducible. |
| E02 | dev.12 #92, bounded long horizons | Actual guest timing, reduced-profile UI, no implicit compute. |
| E03 | dev.13 #93, 24,948-case native matrix | Both policy controls and labels; legacy unchanged. |
| E04 | dev.11 #91, history availability metadata | Source labels and unavailable-history presentation; no destructive test. |
| E05 | dev.14 #94, partial/fallback and frozen forecast | Non-MAX current/frozen UI if genuine test account is available; native coverage otherwise remains a disclosed gap. |
| E06 | dev.11 #91, retention gap and coverage caveat | Personal Endgame with eligible MAX sample and honest unavailable states. |
| E07 | dev.15 #95 source/CI; H04 confirms a blocking host overlap | dev.18 H05 confirms visual correction at shown normal width in EN; control operation, RU/narrow/short layouts and other sections remain pending. |
| E08 | dev.16 #96 instrumentation; H10–H11 guest synthetic, cache and tree timings | H12 adds successful personal comparison timing and gateway revalidation; H13 verifies sampled personal comparison UI and arithmetic. External responsiveness, environment and measurement lifecycle remain pending. |
| E09 | dev.17 CI #97, 252/252, no compiler warnings, both harnesses, source review | Source/CI accepted; final host/release review remains. |
| E10 | Protocol below | Exact candidate, real host regression and release artifact acceptance. |

## Final iteration scope (2026-12-06)

User elected to stop extended repetitive manual testing after H16 and proceed with final review and a short dev.19 smoke. This reduces further manual scope, not the evidence standard: unchecked cases remain unverified, and explicit release approval is still required. Preserve dev.18 results under their own version. dev.19 only adjusts presentation and wording. Keep the known-good flat stepper structure; pinned SDK text/stack records expose no fixed label-width control and open-page takes title and root only, so the host-owned Close footer is not customizable through this API. Keep the shared neutral segmented SVG treatment rather than risking a renderer-specific color regression. Remaining targeted smoke: MAX forecast/payback, strategy footer, Russian collection policy, Performance explanation and normal opening. Non-MAX host UI, short/extreme narrow windows, full controls/boundaries, complete bilingual sweep, external frame/memory measurements, exact local digest/backup, both-channel regression and full numeric storage comparison are not established; user-reported restart H15 remains qualified. Review these explicit gaps before release; do not silently mark passed or publish. Final release binary identity/verification and authorization remain separate.

## A. Build and artifact identity (required before installation)

- [x] Record exact dev.19 candidate source commit, CI run/job, version and build-log component hash (above); pinned Rust nightly-2026-11-20, SDK 3c0869fec4353e1dd46355c78f9b515c9eb0ffda, Binaryen 133. CI #99: 252/252, both benchmark suites, WASM and checksum step passed. This is CI evidence, not a locally verified download.
- [ ] Download the **snowball-wasm** artifact from that exact successful CI run. Extract to a new directory. Compare SHA256SUMS.txt to Get-FileHash -Algorithm SHA256 on snowball-lab.wasm (not the uploaded ZIP digest). Record byte count. If mismatch, stop.
- [ ] Record Phoenix/Sunbird version, machine (PC/VM, CPU/RAM), window size and build hash. Close Phoenix normally; back up active plugin storage and keep the stable installer binary. Do not delete, reset or overwrite history as a test. Keep plugin identity snowball-lab. Install candidate locally, not from stable URL. Check header/version and Diagnostics; capture redacted counts and storage status before and after.
- [x] Confirm latest stable release and distribution are unchanged: GitHub API verified v2.1.2 and distribution head cb7e78e38d65389a71a96d1540a5d9d91d276330 after H17. No tag, draft, publish or stable URL update during candidate testing.

## B. First host smoke pass (required)

- [ ] Open from channel header; inspect five main screens, Refresh, close/reopen, normal restart. Historical data remains available and does not become live state until verified self /stats. Check no new UI or storage errors. Use the same account; no fake stats or injected events.
- [ ] Observe manual self /stats and supported normal gameplay in each of the two allowed game channels (collect, throw hit/miss as naturally observed, normal refusal when encountered; no forced repeated commands). Confirm one account and shared stats/boards; no duplicate journal entry when the same message is routed again. Do not force a purchase on an already MAX account.
- [ ] Overview: inventory, balance, counters, effects and accuracy. Leaderboard: Hits/Coins/Pelted, score/history/trends, chart modes, period and pagination, own rank labels. Session: review, analytics, journal filters, balance charts and paging; retained JSON/CSV export omits snowflakes. If SVG becomes blank use Text fallback, record behavior.
- [ ] Diagnostics Status/Storage/Settings: language, optional Composer/shortcut controls, aggregate copy and storage status. Verify toggling language does not reset unrelated game data. Avoid changing unrelated preferences solely for testing; restore any explicitly changed test preference.
- [ ] Ordinary reload: storage counts and recent entries preserved, no automatic game requests, queued writes not claimed durable. If regression or crash, stop, record and use preserved backup only with informed approval. Restoring backup loses later observations.

## C. Economy host acceptance (required; mark inapplicable separately)

- [ ] No fresh stats: reference Catalog and hypothetical Endgame remain available; account-dependent Planner and personal Endgame clearly unavailable. After verified self /stats and /upgrade: compare levels, known prices/effects, source and remaining cost, metadata and warnings; reference prices not purchase authority.
- [ ] All seven sections reachable (Shop, Planner, Endgame, Catalog, Comparison, Simulation, Timing); no clipping or stuck scroll in EN and RU, normal/narrow/short windows. Check both row groups and methodology, stepper boundaries, reset, controls with disabled actions. Inspect grouped catalog, quantile blocks and observed/model ratio.
- [ ] Actual MAX account: zero remaining cost, no eligible payback or unnecessary forecast; strategy no-buy/MAX-at-zero semantics. Endgame 1h/12h, inventory empty/full/copy current, both policies and cadence 3s/5s/60s. At 1h/3s/35 balls, AnySpace 1080 throws/360 collects; FullYield 1137/189. With no valid observation sample show reason; with >=10 accepted throws and >=60s eligible receipt span, inspect same-span model rates, counts, timestamp and coverage caveats.
- [ ] Genuine compatible non-MAX test account **only if available**: cold strategy for each objective, long horizon/reduced mode, current result reuse, change settings/policy and confirm outdated original snapshot, exact-key forecast, isolated payback, partial/no-completion states, balance/inventory drift -> separate frozen MAX, changed levels/settings -> block frozen request. Confirm new calculation replaces old slots. No fabricated live stats or storage edits. If no such account, record unavailable and review explicit acceptance/targeted read-only fixture before publishing; synthetic timing probes test computation, not non-MAX UI.
- [ ] Account change only if safely available; confirm no cross-account results, stale actions blocked, restored history never treated as fresh. Rare invalid-shop, rollback, neutral loss and partial responses have native fixtures. Do not manufacture real host corruption; record what was not exercised. A blocked or unverified case is not a pass.

## D. Performance and stability (required)

- [ ] Follow [PERFORMANCE.md](PERFORMANCE.md) protocol: enable/reset Performance, run separate synthetic 1h/12h Fastest MAX, fixed MAX and payback (three repetitions each), copy aggregate report. Inspect time, actions, cache batch and failed/clock-reversed counts; no synthetic changes to live journal/levels/balance. Probes may briefly block UI; stop on unresponsiveness.
- [ ] Measure ordinary Economy redraw/Endgame, retained-workspace gateway revalidation and cache reuse, repeat open/close in legacy screens. Compare actual frame responsiveness with guest tree times; record native/guest/frame results separately. Investigate repeated >16ms tree/revalidation or >250ms heavy guest sample, visible stalls, errors or memory growth across repeated idle comparisons. Targets provisional, not proven guarantees. No-snapshot gateway path is skipped, not timed.
- [ ] Disable measurements, confirm counts stop, reset clears; inspect redacted export and absence of raw data. Restart and confirm disabled. Record time resolution limitations (zero tick, wall clock), environment and any skipped checks.
- [ ] Verify ordinary history continuity and no increased UI errors after test session. Record pre/post counts, not raw storage or personal logs.

## E. Release decision (not authorized yet)

- [ ] Review all failures, exact candidate evidence and any explicitly accepted deferrals; close mandatory host gates or fix and rebuild. Repeat targeted checks after changes.
- [ ] Only after explicit authorization: prepare stable 2.2.0 metadata and release notes; CI, matching tag, draft build. Obtain exact draft WASM/checksum and test that binary, not a similar-size earlier candidate. Different binary digest requires separate evidence; do not assume reproducibility. Review actual guest package list and generate matching release-specific third-party notices and source ZIP. Keep existing stable version intact until publication approved.
- [ ] Explicit approval for final publication, then manual publish as Latest and verify distribution blob/asset checksum and stable URL. No auto-publication by development CI.

### Evidence to return after each test block

Record candidate version/commit/hash/run, environment, test IDs or sections, expected vs actual observations, pass/fail/unavailable/not run, redacted diagnostic report and screenshots of actual layout when useful. Never include private raw account storage or tokens. A host failure is a blocker to investigate, not an instruction to erase data. All unchecked items are open until actual evidence is recorded.

## Host evidence H01 — initial smoke, 2026-12-06

User-provided Overview, Diagnostics / Status and Storage screenshots show Snowball Lab 2.2.0-dev.17 in Sunbird host 2026.12.06.0103-54433f4 (WASM). Initial verified stats receipt 05:46:10 UTC. No personal IDs or raw storage retained here.

- Overview: accepted snapshot, all four upgrades MAX (35 capacity, 6 per collect, 90% listed chance, 10s collect cooldown); inventory full. Lifetime accuracy consistent with displayed counters. Current segment has no recorded throws.
- Diagnostics: one accepted response, zero rejected, duplicates and cooldowns, no parser warning, one verified stats owner, initial snapshot reconciliation, zero UI errors since load. Incoming gateway only. Shop validated, zero rejected leaderboard observations.
- Storage: archive 68/256; journal retained 1024/1024, cumulative 1282, evicted 258 (counter conservation holds); catalog 11/40; Hits/Coins/Pelted snapshots 657/140/158, ranks 23/15/15. Archive, journal and Pelted snapshots queued/unconfirmed; remaining displayed collections loaded. Full journal is normal bounded retention, not storage failure. These screenshots establish populated in-memory history, not exact pre/post preservation or disk durability.
- Result: version/header, initial verified stats, overview layout at shown size, diagnostics status/storage rendering and basic evidence accepted in this sample. No observed blocker. SHA-256 of installed file, backup confirmation, machine and Phoenix version, pre-update counts, reload persistence, other screens, both channels, language/width variations and performance remain unverified. No full checklist row marked complete yet.
- Next: sampled Leaderboard and Session views, including retained journal/analytics, then Economy. Keep this same candidate unless a defect requires a change.


## Host evidence H02 — sampled legacy UI, 2026-12-06

Five additional user screenshots from the same displayed dev.17 version: Hits Scores, Current segment, Hits Trends (Wide), Saved analytics summary and scrolled Text balance chart / retained accuracy table.

- Scores: rank #31, 961 hits agrees with H01; ten score rows and relative bars visible. Requested 1h versus actual 57h12m with older baseline and last-receipt caveat correctly labeled. Trends shows two observations, shared scale and five visible SVG paths; deltas match Scores for ranks 1/2/3/5/10. Small visible raster steps noted; long-session SVG durability, other boards/windows, Compact/Text trends and rank history not exercised.
- Current segment: no gameplay in current segment; 68 saved segments, page 1/7. Sampled archived rows (12/10, 549/479, 9/6, 90/75 throws/hits) have matching rounded accuracies and gross rewards 106/5000/69/795. Pagination controls visible, navigation not verified.
- Saved analytics: cumulative 986 throws, 820 hits, 8698 earned, 5581 spent, 3117 net; retained 838 throws, 712 hits, 7498 earned, 4829 spent, 2669 net. Both accuracy and reward identities agree; 1282 total, 1024 retained, 258 evicted as H01. Five accuracy groups sum to 838 throws and 712 hits. Displayed Wilson intervals contain listed chances, not a fairness proof. Text balance chart visible after scrolling, 19 plotted segments, retained span 77h15m, bounds 96–6301. Sparse observations across long gaps expected; no SVG balance chart evidence yet.
- Result: sampled legacy screens render and arithmetic is consistent; no blocker observed in these views. Event journal screenshot, alternate chart modes, actual pagination, exports, both channels, post-restart persistence and exact installed SHA remain open. No full checklist row marked complete. Next: Event journal and Wide balance chart, then Economy.

## Host evidence H03 — balance SVG and event journal, 2026-12-06

Two further user screenshots show dev.17 Saved analytics / Balance history / Wide and Event journal / All.

- Wide SVG balance chart visible, with same 1024 observations, 19 plotted segments, 96–6301 coin bounds and 77h15m span as H02 Text mode. Retained aggregate counters unchanged. Sparse traces and gaps consistent with prior Text sample. Plot appears to occupy only part of the available horizontal space; minor presentation observation, not a confirmed regression or blocker. Actual Compact mode and long-session SVG stability remain open.
- Event journal: 1024/1024 retained, page 1/103 with ten visible newest-first rows, filter and export controls present. New stats anchor 35/35 and 1890 coins at 05:46:10 UTC agrees with H01; preceding segment boundary visible. Sample transitions from miss (29 balls/1860 coins) to collect +6 (35/1860), then three hits (34/1870, 33/1880, 32/1890) preserve inventory and balance identities. Older visible rows also agree. No reconstruction across segment boundary. Export privacy and actual paging/filter operations not tested by screenshots.
- Result: all eight initially requested legacy/status screens sampled, including Text and Wide balance rendering; no blocking issue observed. Full legacy regression, exact installed hash, backup and restart preservation are not yet established. Next: Economy screens in English at current window size, starting with Shop, Planner and Endgame on MAX account, then remaining sections and narrower/bilingual layout. Keep same candidate.

## Host evidence H04 — Economy layout blocker, 2026-12-06

Three screenshots of dev.17: Shop, Planner (Strategy, default settings), Endgame (default settings). Shop reports 30/30 levels and MAX effects; no observed defect in this view. Planner: horizon label/controls overlap collection policy and explanatory text. Endgame: horizon and starting snowballs labels/buttons overlap. This occurs even at the shown normal width, not just a narrow window; controls are not reliably distinguishable. Release blocked on E07/E10. Endgame visible numbers agree with model (720 throws, 648 expected hits, 6696 expected gross coins, 360 collects, 719 gathered, ending 34 from 35). No evidence of numerical regression.

Source inspection isolates dev.15 scenario_stepper / scenario_controls nested wrapping rows and columns as the likely layout trigger; actual renderer internals not proven. dev.18 uses separate direct sibling rows with label/value/buttons, identical hooks and boundary predicates to the earlier flat pattern. Endgame inventory uses the same helper. Methodology joins the second navigation row to recover vertical space. Quantile event labels and grids become direct body siblings instead of nesting a Scroll grid in an extra column (preventive simplification; no observed quantile failure yet). No model, dispatch, cache, storage or permission changes. CI pending. Retest Planner and Endgame first, verify every stepper and reset, then Catalog and remaining Economy views. EN/RU and narrow window still required. Do not mark the host gate complete before real screenshots and operation checks. Retain H01–H03 as evidence of dev.17, not blanket acceptance of dev.18.

Dev.18 CI #98 passed; H04 remains a blocking host finding until actual Planner and Endgame retest. Install exact dev.18 artifact, not historical dev.17.

## Host evidence H05 — dev.18 layout retest, 2026-12-06

Two user screenshots show Snowball Lab 2.2.0-dev.18, Planner Strategy and Endgame in English at the default settings. Interval, horizon, inventory and collection policy controls are distinct and no longer overlap. Methodology now fits on the second Economy navigation row; all seven sections visible. The H04 overlap is resolved in the sampled layout. Minor cosmetic horizontal alignment differences between steppers due to label lengths remain; no blocker observed in these views. Planner shows MAX levels 10/5/10/5, 1890 coins and 35 balls, 5s/1h AnySpace. Endgame shows 720 throws, 648 expected hits, 6696 expected gross coins, 360 collects, 719 gathered, 34 ending balls, consistent with model and H04. No live calculation or stepper operation proven by static screenshots. Next: test Endgame 3s/1h/35 balls under both policies and reset, Planner explicit calculation and cache, remaining Economy views. Other sizes, RU, exact installed hash, backup and restart preservation still open. Keep dev.18 candidate; no source changes needed for this sampled defect.

## Host evidence H06 — Endgame policy controls, 2026-12-06

Two user screenshots of dev.18 Endgame at 3s throw interval, 1h horizon, 35/35 starting balls and reference MAX effects. Changing interval from H05 default 5s and switching AnySpace to FullYield visibly updates selection, explanation and projected totals without control overlap. AnySpace: 1080 throws, 972 expected hits, 10044 expected gross coins, 360 collects, 1078 gathered, 33 ending balls. FullYield: 1137 throws, 1023.3 expected hits, 10574.1 expected gross coins, 189 collects, 1134 gathered, 32 ending balls. Both match model fixtures and conserve inventory (35 + gathered - throws = ending). Expected coins improve 5.28%, collects fall 47.5% in this specific hypothetical scenario. Guest calculation and sampled control interaction confirmed; not observed actual gameplay throughput or performance timing. Reset, horizon and inventory controls, personal comparison, other layouts/languages and Planner calculation still pending. No source changes.

## Host evidence H07 — Planner MAX strategy, 2026-12-06

Two user screenshots show dev.18 Planner Strategy after explicit Maximum Hits calculation, including scrolled results. Original/current snapshot matches at last redraw: levels 10/5/10/5, 1890 coins, 35 balls, 5s cadence, 1h, AnySpace. Plan and no-purchase independent 16-run evaluation are identical: mean hits 650.8, mean ending coins 8605.7, MAX reached 16/16, mean remaining deficit 0.0. Empty plan, 0 of 0 remaining levels, listed cost zero; no purchases selected. Balance is consistent with 720 throws and mean hit count at displayed precision (1890 + 3*720 + 7*650.8125 = 8605.6875). Difference from analytical Endgame expected hits 648 is finite-seed variation, not numerical disagreement. Visible controls and scrolled result layout have no overlap. Minor cosmetic note: generic "Save for next purchase; no automatic actions." is unnecessary for already MAX; preserve no-automatic-actions meaning if later polishing. No source changes. Cache reuse, changed-input stale marking, MAX forecast and Payback unavailable states, non-MAX result UI, timing and other layouts still unverified. Next: inspect MAX forecast and Payback on actual MAX account, then remaining Economy sections.

## Host evidence H08 — Planner MAX forecast / Payback empty states, 2026-12-06

Two dev.18 screenshots show MAX forecast and Payback (Bigger Pockets selected), same current snapshot as H07: 10/5/10/5, 1890 coins, 35 balls, 5s/1h AnySpace. Forecast explicitly reports "Current account already MAX." and "Snapshot starts at MAX."; Payback reports "Selected upgrade already MAX." No fabricated upgrade result displayed. No visible overlap at the shown English window size. Both calculate buttons nevertheless have bright primary styling and appear actionable. Source checked at exact dev.18 build commit 7fdf3e4: planner_button sets Button.disabled; forecast passes disabled when remaining count is zero, and payback when selected level is maxed; planner_press independently returns to redraw before calculation for these cases. Disabled host rendering/input behavior not established from screenshots. Ask for one click each to confirm no forecast/payback computation/result, then inspect Catalog and other Economy sections. Cosmetic candidate for final polish: omit inapplicable calculate buttons in MAX states rather than relying on disabled primary styling; retain guards and stale-snapshot semantics. No source changes. Non-MAX forecasts, quantile layout, cache reuse, RU/narrow window and actual performance remain unverified.

## Host evidence H09 — remaining Economy screens, 2026-12-06

Four user screenshots show dev.18 Catalog, Comparison, Simulation and Timing in English at the shown normal width. Catalog: 30/30 levels completed; dated reference 2026-12-03, 19 reference / 11 observed entries. Visible Bigger Pockets levels 1–6 have correct prices/effects (20/5→8, 30/8→11, 45/11→14, 68/14→17, 101/17→20, 152/20→23); first five reference, sixth saved with timestamp 2026-12-03 20:18:34 UTC. Lower rows and other upgrade groups not visible. Comparison: 5/10/15s baseline hits 648/324/216 and gross coins 6696/3348/2232 match MAX analytical model; no next-level offers. Simulation: one candidate sequence, no purchases in all three scenarios, simulated and baseline hits agree (647.0/323.7/215.6), ending coins 8579.3/5235.9/4119.3; displayed differences zero. Finite-sample differences from analytical expectations are normal. Timing: observed throw 3s, collect 10s from stats, hypothetical 3–60s with 2s action gap and defaults 5/10/15s; controls visible, operation not yet tested. No observed overlap or blocker in these sampled views. All seven Economy sections have now been visually sampled (Shop on dev.17, remaining six on dev.18); no claim of complete functional, narrow/RU or non-MAX acceptance. H08 disabled-button clicks not reported, so behavior not independently confirmed. Next: opt-in Performance diagnostics, isolated probes first, then actual cache/redraw timings; retain dev.18. No source changes.

## Host evidence H10 — synthetic guest performance, 2026-12-06

User-provided dev.18 aggregate, host 2026.12.06.0103-54433f4, measurements enabled, nonmonotonic millisecond clock, guest only.

| Probe | n | Mean ms | Last ms | Max ms | Max actions | Zero samples |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Strategy 1h | 4 | 49.25 | 49 | 50 | 2110709 | 0 |
| Strategy 12h | 4 | 68.00 | 65 | 71 | 4290143 | 0 |
| Cached batch (1000 requests) | 8 | 0.00 | 0 | 0 | 0 | 8 |
| Fixed-plan MAX 12h | 3 | 15.33 | 15 | 17 | 1088930 | 0 |
| Shovel payback 12h | 3 | 8.67 | 8 | 9 | 460527 | 0 |

All 22 samples report zero reversed/unsuccessful. Zero means below resolution, not zero cost. Both strategy means and maxima meet provisional 100ms typical/250ms maximum targets numerically. Machine, exact digest, state preservation and external responsiveness unreported; full E08 remains open. No budget or algorithm change warranted.


## Host evidence H11 — live Economy guest timings, 2026-12-06

Same reported candidate and host, measurements enabled. Second aggregate contains live metrics only; reset/export scope not established, do not infer cumulative counts.

| Operation | n | Mean ms | Last ms | Max ms | Zero | Max actions | Unsuccessful |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Strategy cold | 1 | 0.00 | 0 | 0 | 1 | 21600 | 0 |
| Strategy cached | 1 | 0.00 | 0 | 0 | 1 | 0 | 0 |
| Economy tree construction | 22 | 0.27 | 1 | 2 | 17 | 0 | 0 |
| Endgame projection | 16 | 0.00 | 0 | 0 | 16 | 1080 | 0 |
| Endgame comparison | 0 | n/a | n/a | n/a | 0 | 0 | 16 |

No reversed samples. Cold/cache path distinguished; MAX-account cache hit performs no model actions. Tree maximum 2ms meets provisional 16ms investigation threshold numerically; excludes host mount/layout/paint. Personal comparison unavailable is counted unsuccessful by instrumentation (PERFORMANCE.md); exact reason not supplied, no eligible comparison timed. Confirm displayed reason, do not count as a successful comparison or infer a crash. Gateway revalidation not reported. User checked requested interaction steps; external responsiveness, machine and exact candidate digest not reported. Next: eligible natural personal comparison sample if available, gateway revalidation with retained Planner snapshot, opt-out/reset and restart checks. No source changes.

## Host evidence H12 — gateway and eligible comparison timing, 2026-12-06

User-provided dev.18 aggregate, host 2026.12.06.0103-54433f4, measurements enabled. Strategy cold unchanged (1 sample, 21600 actions), cached 2 samples (0 actions); all below timer resolution. Gateway planner revalidation: 13 samples, all below resolution, zero reversed/unsuccessful. Economy tree: 27 samples, mean 0.26ms, max 2ms, 21 zero. Endgame projection: 18 samples, all below resolution, max 1080 actions. Endgame comparison: 1 successful sample below resolution, 79 actions; 17 unavailable/unsuccessful attempts, zero reversed. No frame latency inferred. Guest revalidation and eligible comparison execution now evidenced, not correctness of personal comparison values or stale result presentation. Screenshot shows default English Endgame, hypothetical 5s/1h/35 balls AnySpace, 720 throws, 648 expected hits, 6696 gross coins, 360 collects, 719 gathered, ending 34; no overlap. Personal comparison is below the visible portion or otherwise not shown; request scrolled view to verify values and coverage. Machine, exact digest, external responsiveness, memory and measurement lifecycle remain open. No source changes.

## Host evidence H13 — personal Endgame comparison UI, 2026-12-06

User screenshot of scrolled dev.18 Endgame at normal English layout shows eligible MAX observation: displayed receipt span 4m20s, 10 throws, 12 retained events, 7 hits, 3 misses, 70.0% accuracy, 79 earned coins (7*10 + 3*3), 6 gathered in one collect. Observed hourly throws/hits/coins 138.3/96.8/1092.5 are consistent with an approximately 260.3-second receipt span (displayed span has second precision). Reference rates 731.0/657.9/6798.6 are consistent with 53 model throws over 261 seconds, 90% listed chance and expected 9.3 coins per throw; reference model starts with 35 balls, 5s cadence, AnySpace, cooldowns ready. Ratios 18.9%/14.7%/16.1% agree with displayed rates. Exact dev.18 endgame.rs independently normalizes observed millisecond duration and reference duration rounded up to seconds; short-window boundary effects explain difference from 720 throws/hour in full-hour projection. No overlap, coverage/receipt-span/network/expectation caveats and queued/unconfirmed journal status visible; no claim of disk durability or complete observation coverage. Sampled eligible personal comparison UI and arithmetic accepted; other policies, unavailable reasons, RU/narrow layout remain separate. Prior Performance screenshot also agrees with H12 report. Next: verify measurement opt-out, reset and restart, external responsiveness and memory separately. No source changes.

## Host evidence H14 — measurement opt-out and reset, 2026-12-06

User completed the four requested steps (disable measurements, redraw Endgame, confirm counters unchanged, reset). Final dev.18 Performance screenshot shows Enable measurements and No measurements yet, confirming disabled state and empty counters. Counter stability before reset is user-confirmed, not independently visible in final screenshot. No overlap observed in the sampled Performance layout. Restart default-disabled state, exact installed digest, environment, external frame responsiveness, memory and storage continuity remain pending. Next: capture pre-restart Storage, close Phoenix normally, reopen, compare Storage and verify Performance remains disabled/empty before fresh gameplay. No source changes.

## Host evidence H15 — normal restart, 2026-12-06

User reports the requested restart verification passed. Storage continuity and Performance remaining disabled/empty are user-reported; no pre/post screenshots, numeric counts or independent artifact identity verification supplied. Record as manual user attestation, not a fully evidenced storage durability test. No gameplay or storage manipulation requested during restart check. Next: EN/RU normal/narrow/short layout acceptance, remaining control checks and external responsiveness/memory measurements. No source changes.

## Host evidence H16 — sampled Russian and narrower layouts, 2026-12-06

Five user screenshots and completed checklist show dev.18 Planner and Endgame in Russian at ordinary and reduced window width, plus Catalog in Russian at reduced width. Narrower full-window screenshots are approximately 1081 and 1002 image pixels wide (not established logical DPI dimensions). No recurrence of H04 overlap, visible navigation and steppers remain distinguishable; Catalog retains aligned columns, 30/30 completion and 19 reference/11 observed entries. Bottom partial catalog row is at the scroll viewport boundary, not evidence of inaccessible content. Endgame default numerical projection unchanged (720/648/6696/360, gathered 719, ending 34); decimal comma and Russian duration labels visible. Planner shows MAX levels, balance 1969, inventory 31, consistent with prior 1890 + 79 earned and 35 + 6 - 10 balls; screenshots alone do not prove disk persistence or fresh-stat provenance. Cosmetic review candidates: variable stepper alignment, English Close footer in RU (ownership/customizability not established), subdued full completion indicator, possible natural-language refinement of collection-policy label. No blocking defect observed in these five sampled layouts. Short-height and further narrow wrapping, all sections in both languages, actual scroll reachability and control boundary behavior remain pending. Next: short-height layout and remaining Endgame/Planner controls, collect findings before any polish build. No source changes.

## Host evidence H17 — final dev.19 targeted smoke, 2026-12-06

Four user screenshots show 2.2.0-dev.19 in English: MAX forecast and selected MAX payback no longer show inapplicable calculate actions; the neutral no-automatic-actions footer appears in Forecast. Both views show levels 10/5/10/5, 1969 coins and 31 balls, consistent with H16. Default Endgame remains 720 throws, 648 expected hits, 6696 expected gross coins, 360 collects, 719 gathered and 34 ending balls; controls do not overlap. Performance shows the new explanation that unavailable personal comparisons count as unsuccessful, disabled measurements and no samples. No new blocking defect seen. Duplicate MAX explanatory text is nonblocking; no additional polish iteration planned. RU dev.19 wording, non-MAX host UI, exact local digest/backup, full manual matrix and external memory/frame metrics remain unverified; H01–H16 are earlier-build evidence. User previously requested ending repetitive manual tests; do not infer acceptance of every outstanding gate. Recommend no further feature changes, prepare release notes, and seek explicit authorization for stable metadata/tag/draft and named deferrals before publication. Stable v2.1.2 and distribution unchanged by API check. Final release binary and release-specific notices still require verification. No source changes.

## Release preparation — 2026-12-06

User approved author 01M, refreshed project presentation and release preparation. Stable source version 2.2.0 and SDK metadata are synchronized; package README is copied with the staged manifest. Runtime math, history, grants, SDK revision and plugin name unchanged. Distribution now verifies the exact notice ZIP asset and its embedded build identity before updating the stable branch. Existing dev.19 evidence remains candidate-specific. Final CI, tagged draft, release-specific package inventory, notices, exact stable binary local verification and explicit publication approval are still required. User has requested a short final smoke, not an exhaustive manual matrix. Remaining unverified items in H17 are not marked passed. No tag or publication in this commit.

## Versioned push CI #100 — 2026-12-06

CI #100 completed successfully on c489c59. Log confirms 252 native tests, both benchmarks, 19 copied source files plus Cargo.toml and package README, version 2.2.0 and final WASM/checksum step. No compiler warnings found in retrieved log. Follow-up artwork commit a9fd41c is documentation/assets only. User reports setting the new GitHub social preview; screenshot gallery upload remains separate. Current Latest remains v2.1.2. The tag and draft do not exist as part of this action; creation and exact artifact/notice verification are next, then explicit publication approval. Do not equate push-build hash with a future tag-build hash.

## Tagged release draft — 2026-12-06

Tag v2.2.0 at 1ebf61f84a22cae315aa234907fba98d7441e029; [Release draft workflow #3](https://github.com/01M/snowball-lab/actions/runs/47621111365) passed validation, build and draft creation. Build job 145992200384: 252/252 native tests (2.28s), both benchmarks, version/source-copy checks, component verification. Draft release ID 470977865; uploaded WASM asset ID 839896657 has size 398703 and SHA-256 `049136e8874c2f2026c86bf3f46eca7abaec9d733c387d72d13408bfa7c5bb14`, matching the tag build log. Push CI #100 has equal size but a different digest; do not substitute its bytes. Exact tagged build registry inventory (44 package/version pairs) matches v2.1.2; [v2.2.0 manifest](licenses/v2.2.0.json) generated from tagged build logs. License collector execution/upload, exact draft WASM local verification/smoke, explicit acceptance of residual gaps and publication approval remain pending. Tag and draft now exist; publication not performed.

## Final documentation and preflight

Added a user-facing guide, enhanced release notes (cover, workflow and modeled Endgame example), version-neutral README links and a read-only draft verifier with synthetic tests. The tag and binary are unchanged. The draft description needs a separate update from main; screenshot gallery upload remains separate. Tooling tests run independently of WASM CI; no test result claimed until observed. Full draft verification requires the actual uploaded companion notice archive. This is not a substitute for exact host smoke, explicit residual-risk acceptance and publication approval.

## Draft preflight passed — 2026-12-06

Release tooling checks [#1](https://github.com/01M/snowball-lab/actions/runs/47622210513), job 145995600564: 12/12 synthetic tests passed (0.020s). User ran the collector and uploaded THIRD_PARTY_LICENSES.zip, 4701679 bytes, SHA-256 `b6d4516c0dc9c5be6b0d55d7dacbd6f72de3d0fd7b50397193afa0c36d267ed6`, asset ID 839931336. User output from verify_release.py confirms PASS for v2.2.0, 398703 bytes, SHA-256 `049136e8874c2f2026c86bf3f46eca7abaec9d733c387d72d13408bfa7c5bb14`, and all 44 dependency entries plus companion notice archive. Independently checked release API: all three assets uploaded, matching sizes and digests, draft still unpublished, corrected Road to MAX release body present, distribution unchanged at cb7e78e38d65389a71a96d1540a5d9d91d276330. This verifies the actual downloaded bundle through the user-run verifier; it is not legal certification or a host test. Exact draft binary smoke, explicit residual-risk/publication approval and post-publication distribution check remain open. No tag or source changes. Screenshot gallery remains optional and not yet uploaded.

## Host evidence H18 — exact release smoke, 2026-12-06

Following successful draft preflight, the user confirms the requested final Phoenix smoke passed: the tagged draft WASM install/update, displayed version/author, retained history, fresh self stats, and Economy/Endgame opening. This is a user attestation of the requested check, not independently captured local hash, backup or screenshots. No new blocking issue reported. H17 residual gaps remain disclosed: non-MAX interactive host paths, full language/window matrix, external frame/memory measurements and exhaustive storage comparison were not verified. Release API confirms v2.2.0 is still a draft, with the three assets present; distribution ref cb7e78e38d65389a71a96d1540a5d9d91d276330. Technical release preparation complete subject to the stated evidence limits. Explicit approval of remaining deferrals and publication, then post-publication distribution verification, remain outstanding. No code, tag or release asset changes.

## Publication and stable distribution — 2026-12-06

Maintainer reports publication. GitHub API confirms [v2.2.0](https://github.com/01M/snowball-lab/releases/tag/v2.2.0) is Latest, non-draft, non-prerelease, published at 07:25:31 UTC, with all three assets unchanged from verified preflight. [Stable distribution #4](https://github.com/01M/snowball-lab/actions/runs/47622804741), job 145997452529, passed. Log confirms snowball-lab.wasm: OK and distribution commit 86ad8573adf2e2ee97a4f5f072d36e21b52f382d; independent Git tree check confirms the distribution WASM is 398703 bytes, blob f787829856aab8a4b6a4f4cb6ca2fa0687458087. Published WASM SHA-256 remains 049136e8874c2f2026c86bf3f46eca7abaec9d733c387d72d13408bfa7c5bb14. The workflow verified and synchronized the exact artifact; independent raw CDN byte retrieval was not available via the connector. H18 is user-confirmed, not an exhaustive manual matrix; non-MAX host interaction, full language/window matrix, external frame/memory measurements and exhaustive storage comparison remain limitations. Screenshot gallery optional and not uploaded. No further source, tag or distribution modifications in this documentation closeout.
