# Economy Update — dev.11 audit ledger

Audit date: 2026-12-04. Reviewed runtime baseline: main `4a7f2ccf8f6f9470c9790d3434ef78112ecf66e4` (2.2.0-dev.10), compared with tag v2.1.2. This is a source review and independent model cross-check, not a Phoenix acceptance test. Audit-only commit does not change runtime version or publish anything.

## Verified baseline

- CI #90, run 47256785274, job 144785942746: 229/229 native tests, 0 failures, 0.50s; optimized WASM 371,276 bytes; artifact upload succeeded. Zero WASM compiler warnings; native test harness emitted two unused-item warnings (REFERENCE_DATE, Start::balls/coins). No independent artifact download or live host execution in this audit.
- Git comparison: 17 commits ahead and zero behind v2.1.2 at reviewed baseline. Identical contents and blob SHAs for core.rs, archive.rs, journal.rs, history.rs, board.rs, storage_codec.rs and ui_state.rs. economy.rs differs by a regression test only; manifest change is version only. Host integration changed and still needs acceptance. No storage schema migration or new dependencies.
- All reference prices/effects/caps match GAME_MECHANICS.md: 30 levels, 8,533 total cost, MAX 35/6/90%/10s. Conditional expected reward at MAX 9.3 coins per accepted throw.
- Reviewed progression scheduling, full-path validation, exclusive horizon, purchase accounting, paired recovery merge, all-run censoring and conditional post-purchase duration, reference MAX expectations and observed rate denominator. No arithmetic defect identified in these reviewed paths; not a formal proof. Current simulator deliberately reproduces legacy collect-when-space scheduler.
- Reviewed workspace scope, account epoch, cache invalidation and original snapshot inputs. Heavy calculation call sites restricted to explicit planner button handler. Endgame uses bounded redraw only. No duplicate static translation keys or missing literal EN/RU labels found in the reviewed new Economy functions (dynamic/localized strings still need host checks).

## Numerical cross-checks (independent JS port, not executed Rust or host)

Reimplemented the reviewed fixed-plan scheduler, documented reference constants and exact training/held-out seeds in JS, including unsigned 32-bit LCG, ordered prefixes, comparator and tie-break. These are exploratory finite cases, not a complete quality proof or a new training set.

- At zero levels/balls/coins, 5s cadence, 1h: width 8 vs width 1 gives 505.25 vs 488.125 held-out mean hits (Hits objective), 4,224.5625 vs 4,058.1875 ending coins (Coins objective); baseline 60.9375 hits and 786.5625 coins. FastestMax width 8 completes 0/16 at 1h with a partial 20-purchase sequence. Mean remaining deficit 3,061.0625 coins, not a completion time.
- Compared width 8 to full valid-prefix enumeration (uncapped width in small cases) on 72 combinations: level vectors [8,4,8,4], [9,3,9,3], [8,5,8,4], [10,2,9,4]; inventory 5; coins 0 or 1000; cadence/horizon (3s,15m), (5s,1h), (15s,30m); all three objectives. No worse training winner found in this finite sample.
- Compared no-buy vs the one remaining upgrade in 1,296 objective cases: each upgrade one below cap, other upgrades MAX; horizons 15m/30m/1h; cadence 3/5/10/15/30/60s; inventory 0/5/30; balance 0, half next price (floored), or full next price; Hits/Coins. No selected plan with worse held-out primary objective found in this sample. This does not rule out overfitting; four training seeds and 16 holdout seeds are still small, and larger cross-state comparisons remain open.
- Prior historical account fixture [5,5,9,3], 18 balls, 6301 coins: FastestMax completes all 16 held-out runs at 14s (eight purchases spaced by assumed 2s gap). It is a historical input fixture, not current account data.

## Open findings and ordered resolution

| ID | Priority | Finding | Required resolution/evidence |
| --- | --- | --- | --- |
| E01 | High | In lib.rs observe(), an own parsed shop that disagrees with stats is discarded (SHOP=None), and workspace cleared. planner_context(), remaining_view() and endgame_observation() then accept the lack of a shop as optional, so the very next redraw/press can again estimate from reference despite the explicit mismatch. | Keep an account-scoped evidence gate distinguishing absent optional shop from known mismatch; clear only on defined fresh compatible evidence/account lifecycle. Distinguish stale price/effect conflict from balance-only mismatch. Exercise conflicting-shop -> redraw -> calculate -> recovery, no changes to purchase reconciliation or storage formats. Independent hypothetical Endgame must remain available. |
| E02 | High | 8M synchronous gate plus preselected search width makes long-horizon FastestMax unavailable for most level tuples. MAX forecast needs exact matching strategy, so an early player can have no actionable long-horizon forecast. | Evaluate conservative tighter bounds, explicit lower-cost search profiles and/or supported incremental execution. Maintain deterministic quality disclosure, action ceiling and independently held-out evaluation. Do not silently truncate or remove guard. Host latency gate required. |
| E03 | Medium | Legacy scheduler collects with any free capacity. At MAX, 3s requested cadence, 35 initial balls and 1h, reference gives 1080 throws/360 collects; a hypothetical full-yield-only collection rule gives 1137/189. At 5s, throws stay 720 while collects fall from 360 to 120. | Label actual scheduling assumption in UI. Compare alternative policies offline if justified; do not silently replace established 2.1.2 scheduler or claim global optimum. Changing model policy requires explicit review, conservation and cross-stage regression. |
| E04 | Medium | Planner passes empty saved quote slice when history unavailable, but unlike Road to MAX/catalog, snapshot does not disclose unavailable historical evidence. | Carry availability metadata with original input snapshot and current rendering; missing history is not proof of no conflicts. Keep reference estimate qualified, not fabricate history or claim durable writes. |
| E05 | Medium | FastestMax UI exposes completion count but not actual time ranking until separate forecast; partial result can be interpreted as a complete recommended purchase sequence. Current exact-key prerequisite means balance drift blocks a follow-up forecast until strategy rerun. | Clearly describe partial fallback and objective (ending balance vs gross coins), separate model assumptions, show available next steps; consider explicit forecast of frozen same-account compatible snapshot only if semantics and invalidation are preserved. No implicit calculation. |
| E06 | Medium | Endgame checks transitions, tail and upper segment counters, not complete server or journal coverage. A state-neutral missing receipt cannot be detected from coins/inventory. Current UI may hide retained-only caveat behind methodology. | Always show retained receipt span/coverage limitations; distinguish journal unavailable/rejected vs short sample as supported by existing status. Consider rejection/loss coverage tests; no reconstructed history or active-time claim. |
| E07 | Medium | Current UI has 7 Economy tabs plus methodology, 5-column forecast/catalog tables, 4-column comparison and long RU labels. Narrow-window layout unverified. Shared cache discards all old results on new valid input calculation by design; explain replacement. | Review grouping, labels, compact layouts and navigation; verify both languages in Phoenix, no invented screenshots. Make cache replacement understandable. |
| E08 | High | No measured WASM/Phoenix latency for the newly wired UI. Native CI timings vary; 8M is not an empirically validated frame-time ceiling. Gateway context revalidation when cache exists has not been measured. | Add redacted explicit task timings/work counts and controlled host test plan for hot path, cold/cache lookup, redraw, 12h Endgame and permitted expensive strategy. Keep native and host evidence separate. Do not assume SDK supports worker/timer slicing before checking. |
| E09 | Low | Docs describe dev.1-era model in GAME_MECHANICS, earlier release checklist status is historical, native two unused-item warnings, duplicated/long host presentation logic. | Update current-vs-historical docs, narrow cleanup without global warning suppression, improve host-independent presentation tests where useful. |
| E10 | High release gate | New functionality has not been exercised in Phoenix; user's account is already MAX, so non-MAX interactive cases require a safe separate synthetic fixture/test setup, not fabricated live account state. | Verify actual artifact identity, installation, no-data/current/MAX/non-MAX cases, stale/changed account, both channels, legacy screens, EN/RU, reload, repeat calculations, storage preservation and UI latency. No publish without explicit approval. |

### Coverage of current 8M gate

Enumerated all 4,356 valid level tuples, using the exact conservative action-bound formula from optimizer.rs (independent JS). This gate depends on remaining levels and horizon, not balance, balls or cadence.

| Horizon | Allowed tuples | Fraction |
| --- | ---: | ---: |
| 15m / 30m / 1h (each) | 4356 | 100% |
| 3h | 1111 | 25.5% |
| 6h | 126 | 2.9% |
| 12h | 70 | 1.6% |

All-zero account at 12h: 21,513,600 conservative actions, over 8M. At 1h it is 6,976,800. Do not treat tuple coverage as a distribution of real players. Payback and independent Endgame are not blocked by search gate.

### Next iterations

1. Evidence correctness (E01/E04/E06), focused regression tests and CI.
2. Model/search quality and resource policy (E02/E03/E05/E08). Preserve old simulation; benchmark candidate profiles on fixed and new independent cases. Decide whether model-policy changes are warranted before changing them.
3. UX, bilingual polish and documentation (E05/E07/E09), regression review.
4. Actual Phoenix verification and release evidence (E08/E10), including non-MAX test path and exact artifact identity. No publish until explicit approval.

No production code changed by the audit itself. No additional permissions, transport, persistence schema, stable release/distribution or automation-branch changes are proposed.

## dev.11 evidence hardening

E01/E04/E06 source fixes (CI #91 passed 233/233; host acceptance pending): account-local ShopEvidence latch blocks reference-based account estimates after explicitly incompatible or unverified shop; distinguish balance mismatch from reference effect/price/cap conflicts. Only a later observed compatible shop or account reset clears it; dropping legacy quote, ordinary stats refresh, or cache invalidation does not. Existing purchase quote and Tracker paths unchanged. Planner snapshot stores history availability separately from numeric identity, uses fresh metadata for current and frozen metadata for outdated results. Endgame Coverage latch records failure to retain an accepted journal entry in current segment; success does not erase it. A new verified segment/account starts independently. Storage write failure with retained in-memory row is not a missing receipt; storage status is visible and no durability claim. Always disclose incomplete coverage. Four new tests; no storage migration. Remaining findings E02/E03/E05/E07–E10 open. Runtime version dev.11.

## dev.12 E02 resource policy

CI #91: 233/233, WASM 373,690 bytes, zero WASM warnings. E02 source fix: retain the original search if its tighter work bound fits 8M; otherwise choose a deterministic narrower beam, retaining four training seeds whenever possible and first three only in the most demanding cases. Holdout 16 and forecast 64 unchanged. All 1,515,888 combinations of reference level tuple, interval 3–60s and six presets were checked using the independent JS profile formula: all fit; maximum bound 7,999,632; 57,987 combinations use a narrower beam and 70 require three seeds (not player-frequency statistics). Native tests cover remaining depth, cadence and presets, exact/unchanged equivalence, actual full-horizon bounded replay and cached MAX forecast. Independent exploratory JS comparison: rejected grouped/shortlist variant lost ~10.7% ending coins at zero start/60s/12h; selected adaptive beam on six states/cadences, three objectives, independent 32 evaluation seeds (not used for plan selection). Observed primary objective hit/coin changes vs original beam ranged -1.36% to 0%; completed MAX mean time changes +0.43% to +1.05% or unchanged, with all 32 reaching MAX in those completing cases. 60s/12h unchanged and censored for MAX. This finite, post-development comparison is not a quality guarantee or independent preregistered validation. Original comparator, scheduler and baseline retained. No actual gameplay or model collection-policy change. Native CI and Phoenix latency/quality acceptance pending; E08/E10 remain open. E03 is next; E05/E07/E09 still open.
