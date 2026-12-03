# 2.1 release evidence ledger

**Current status: v2.1.1 published as Latest; automatic distribution succeeded (2026-12-02).** This is a chronological evidence ledger, not an active backlog. Earlier unchecked items describe the state of their named development iteration; later evidence may supersede them. Genuine untested cases remain untested.

| Current release gate | Evidence |
| --- | --- |
| Native tests and WASM | 173/173; matching push and tag build digest (sections 25–26) |
| Third-party notices | Version-specific bundle generated, reviewed and attached; not legal certification (sections 27–28) |
| Publication and distribution | Latest release and automatic binary update verified (section 28) |
| Live host checks | Sampled 2.1.0 checks passed; repeat 2.1.1 smoke test omitted by user decision |
| Future release description | Duplicate title removed from published 2.1.1; workflow fix committed, CI #9 passed, next real draft not yet exercised |

See [ROADMAP.md](ROADMAP.md) for deferred work. Sections 1–3 refer to dev.23 unless stated otherwise. Historical development evidence and its uncertainties are retained below.

## 1. Build and static verification

- [x] Intended main checkout and exact dev.23 commit 2a180427f6694251e3bb15e67bc6c87ed9bc8820 verified; unrelated untracked companion lockfile left untouched.
- [x] Cargo/plugin metadata agree and gateway is the only explicit grant (source review).
- [x] 103/103 native tests passed on Windows in 0.07 s, no failures or skipped tests.
- [x] Fresh pinned SDK checkout and packing succeeded; ten source files plus Cargo.toml hash-verified. No warnings in supplied log. Component: 186,707 bytes; SHA-256: 669d506e6291a86372a16e9c8d7f24cd6a8e09638848bddca29382325bcac77d.
- [ ] Reuse safeguards have not been exercised; use fresh checkout for final validation.

## 2. Phoenix integration (manual commands only)

Tested host: 2026.12.01.1955-39ea140. Evidence: supplied build output, screenshots, matching JSON/CSV exports and user-reported UI/restart checks. No raw personal logs committed.

- [x] Dev.23 installed and five main tabs rendered. Self stats accepted, owner verified three times in observed run.
- [x] Collect, hit, miss, shop and Aim Training VI purchase accepted. Matched fresh stats preserved current segment, purchase and throw-weighted chance counters. No rejected personal responses or duplicates in observed positive run.
- [x] Journal analytics, retained export (20 matching JSON/CSV rows), segment separation and normal restart restoration checked. Eviction and invalid records covered by native tests; live eviction not exercised.
- [x] Hits, Coins and Pelted snapshots received; scores, trends, personal rank history and actual interval labels observed. Pelted checked in all three views.
- [x] Economy shop, comparison, simulation, change to scenario A timing in simulation and catalog rendered. User reported UI, Quick Actions and optional shortcut checks passed. Zero UI errors in supplied diagnostics.
- [x] User reported full normal-restart check passed, including no live-state restoration before fresh self stats and a new segment after it.
- [ ] Remaining negative cases: foreign-target stats, incomplete/ambiguous responses, cooldown/empty, stale recovery, delayed/duplicate edits and account switching where feasible. Native tests cover several of these; live failures were not induced. Verify or explicitly document limits before release.
- [ ] Comparison after a timing change was not independently evidenced; verify if needed. Forced UI error recovery was not exercised in Phoenix. Live storage failure/crash durability and real performance are not established.
- [ ] Earlier five retained v3 entries predate the tested segment; exact session origin not established. No legacy journal keys remain in the inspected store. Do not infer migration solely from older timestamps.

## 3. Mandatory temporary cleanup removal (release blocker)

- [x] Dev.23 physical storage inspection after normal close: valid JSON, no journal v1/v2 keys, schema 3 with 20 retained and 20 cumulative observations. Archive, category and legacy board keys, catalog and rank keys present. User reports restart restoration passed.
- [x] Dev.24 source removes both temporary storage::delete calls and cleanup log/comment from load_journal(). v3 load path unchanged; no migration added.
- [ ] Build/test the polished candidate; update without deleting storage, verify existing journal persists, fresh self stats and normal restart work. Review final sources for absence of temporary cleanup.

## 4. Release gate

- [ ] Resolve blocking defects or explicitly document remaining limitations. Do not claim unperformed runtime tests passed.
- [ ] Review final diff, test results, component size, hash, grants and source version.
- [ ] Prepare accurate release notes and rollback instructions; older builds do not read journal v3. No stable tag/release or download link change until explicitly approved.

## 5. Reopened pre-release polish and audit backlog

Do not treat dev.24 as the final release candidate. Cleanup is complete in source, but polish and the outstanding checks below must be addressed or explicitly deferred with a reason before final validation. Recovered from the dev.11 audit and dev.23 integration screenshots.

### P1 — correctness of presentation and usable navigation

- [x] Overview: label account-wide accuracy separately from active-segment accuracy; display age of last accepted observation and distinguish last /stats where necessary. Do not equate old observation age with a proven parser error. Implemented in dev.25; live verification pending.
- [x] Leaderboard: show last saved personal rank with explicit Historical label and receipt time when no current own footer exists; never imply that it belongs to a newer public snapshot. Implemented in dev.25; live verification pending.
- [x] Remove redundant Back to shop button in Catalog. Keep main navigation accessible on long pages. Investigate bounded body Scroll(max-height) with navigation outside it; the pinned SDK has no sticky-position or viewport-size API, so validate actual window behavior before claiming fixed navigation. Implemented in dev.26; fixed-height nested scroll is a host-dependent improvement, not a proven sticky header.
- [x] Improve Leaderboard and Balance history chart readability and utilization of available space. Desktop renders SVG icons at fixed 20 px; do not promise arbitrary responsive dimensions. Preserve elapsed-time scale, segment gaps, common scale, flat series and bounds; test seams and narrow windows in Phoenix. Implemented in dev.26 with 18×2 / 12×1 tile layouts and two-axis clipping; Phoenix visual and narrow-window verification pending.
- [x] Clarify storage absence/read-failure ambiguity in remaining status text. Do not interpret a missing SDK get result as proof of new or erased data. Implemented in dev.25 status labels and Diagnostics; underlying SDK limitation unchanged.

### P2 — complete originally proposed usability improvements

- [x] Paginate all retained journal entries (128), all personal rank records (128/category), and consider navigation through the 32 saved segments instead of only latest rows. Clamp pages on account/category change and storage updates. Implemented in dev.27: 10 newest-first rows, Newest/Newer/Older/Oldest controls, bounded indices and separate page state; live verification pending.
- [x] Preserve selected tab/subview on reopen within the same account session; reset account-scoped state appropriately. Implemented in dev.28; account change resets all navigation, and explicit Open statistics still opens Overview.
- [x] Display quote receipt time in Catalog; distinguish observed prices from unobserved ones. Implemented in dev.28 using existing saved time and unit labels.
- [x] Add explicit user-triggered redacted Copy diagnostics; exclude account/message/target IDs, raw content, credentials and personal paths. Verify actual clipboard output. Implemented in dev.28 using typed aggregate counts, boolean flags and allowlisted status labels; actual clipboard verification pending.
- [x] Session: display observation span rather than claimed active play time; add per-listed-chance uncertainty intervals for retained groups with stated assumptions, not a pooled common-chance interval for mixed throws. Implemented in dev.29; accepted state receipt span, sticky clock-reversal guard and separate Wilson intervals. Live verification pending.
- [x] Source review of partial/invalid storage, empty screen messages, Refresh behavior and redundant controls. Dev.25/31 clarify statuses, dev.26 removes Back to shop, dev.32 fixes Refresh label redraw on language change. Live checks remain pending.

### Verification before final build/release

- [x] Dev.24–32 source regression review: SDK UI/storage contracts, preference schema/checksum, explicit export scope, epoch/account guards, bounded page/history state, model cache and graph clipping, receipt span and Wilson reference arithmetic. Fixed observed account/Composer dialog race and exact invalid-rank evidence in dev.33. No Rust execution claimed.
- [ ] Dev.33 live: dismiss/open Quick Actions while switching account, disabling/re-enabling Composer or changing language where feasible; old dialog must not act. Check account epoch guard and invalid latest own-rank behavior using isolated fixtures if live malformed responses cannot be produced. SDK supplies only a tag and place; same-tag queued events after redraw and unobserved account transitions remain limitations.
- [ ] Candidate build/test/benchmark on Windows; proceed in groups (build, normal update/persistence, UI/locale, manual gameplay/analytics, performance, negative scenarios). Do not corrupt real history, forge live gateway messages, or induce crashes merely for coverage. Record untested cases explicitly.

- [ ] Verify dev.31 language switching redraws all tabs and subviews, updates Composer labels and dialog, localizes dynamic values, status/empty/error cases and fits narrow windows. Normal restart restores language; reset restores English. Test schema 1 preference read and schema 2 explicit write. Compare JSON/CSV and canonical diagnostic exports across languages; unknown labels fall back to English.

- [ ] Verify dev.30 Composer disable/enable/retry, all shortcut presets with enable/disable, inactive preset changes only, callback routing, normal restart restores desired Composer visibility and preset but no active shortcut. Verify separate preferences key, invalid data preservation and explicit reset without modifying game history. Host conflict handling is not guaranteed.

- [ ] Verify dev.29 observation span starts at 0, grows only on accepted state receipts (including matching stats), freezes on stale, resets on recovery/mismatch/account change; clock rollback covered by native test. Verify retained group intervals against known counts, zero/one throw, mixed chances and absence of pooled interval. Check narrow-window table layout. No fairness claims.

- [ ] Verify dev.28 close/reopen via header/shortcut remembers current screen, subview and page; explicit Quick Actions Open statistics opens Overview. Account switch must reset selections and block old body actions. Check quote receipt UTC/units and actual Copy diagnostics clipboard against Diagnostics, including no identifiers, raw content, paths or arbitrary errors.

- [ ] Verify dev.27 journal, rank history (all categories) and archive paging: empty/single/multiple pages, boundary buttons, first/last rows, refresh with new observations, category/account reset and full exports from an older page. Verify controls and scrolling in Phoenix; native tests cover full retained limits.

- [ ] Verify dev.26 nested scrolling in Phoenix: top-level tabs and Refresh remain reachable at normal window size; scroll to bottom, switch tabs, refresh, recover from redraw errors. Try a short/narrow window and confirm compact charts fit. Verify tile seams, same-time balance changes, flat series and segment breaks visually. Compare render latency with dev.23.

- [ ] Verify dev.25 receipt ages, account vs segment accuracy, stale/empty states, and historical rank fallback after restart for all categories. Check live rank only after own response; public newer snapshots must not imply current own rank. Run all 155 expected native tests (update count if further added).

- [ ] Exercise remaining negative live scenarios listed in section 2 where practical, and compare both economy views after a timing change. Distinguish user report, screenshot, native test and untested behavior.
- [x] Static performance audit, bounded scenario cache, tile clipping fast rejection and synthetic native benchmark harness implemented in dev.32. See [PERFORMANCE.md](PERFORMANCE.md). No performance numbers asserted.
- [ ] Execute the native harness and full tests; measure repeated panel opening/closing in a controlled Phoenix test. Distinguish native timings from host measurements; check graph layout and memory at multiple window sizes. Performance validation remains open.
- [ ] Investigate the five pre-segment v3 records if feasible; their presence alone does not demonstrate migration. Preserve v3, do not reset it merely to explain provenance.
- [ ] Rebuild and revalidate the polished candidate; retain cleanup-removal check from section 3.

### Lower-priority scope decisions (not yet implemented)

- [x] Composer button opt-out and configurable shortcut presets, with installation-wide persistent UI preferences, implemented in dev.30. Shortcut activation remains session-only. Live checks pending.
- [x] Russian localization source implemented in dev.31 (English/Russian selector; static/dynamic presentation, event labels, preferences schema 2 backward reads schema 1). Canonical parser/export/log tokens unchanged. Unknown strings fall back to English; real-client translation and layout coverage pending.
- Large lib.rs module split was explicitly deferred to after stabilization to avoid unnecessary regressions. No broad refactor or automation-branch changes as part of this polish.


## 6. UI Polish 2.0 — actual dev.33 evidence and remaining work

### Dev.33 evidence (2026-12-02)

- [x] Exact main 21c406fa7d7d72c1e8d3f2831e686194273ce580; 138/138 native tests, 0.25 s, one unused shortcut label warning in native harness, successful clean pinned SDK pack with 11 src files plus Cargo.toml hash verification. No WASM warnings shown. 251028 bytes, SHA-256 827beb3d81dff5391245c729c7d8c9929f73028ae7c05fd24727a3304bca592d. Existing companion untracked directory not changed.
- [x] Synthetic optimized native harness, rustc 1.100.1, one run. All equality/round-trip assertions passed. Median/p95 ms: board encode 0.6235/0.6683, decode 0.6994/0.8694; archive encode 0.0217/0.0233, decode 0.0147/0.0238; journal encode 0.0270/0.0342, decode 0.0352/0.0366; history encode 0.0197/0.0240, decode 0.0264/0.0270; JSON 0.0280/0.0355, CSV 0.0213/0.0364; trend Compact 0.8495/0.8654, Wide 1.3281/1.4945; balance Compact 0.0825/0.1072, Wide 0.1228/0.1591; uncached model 5.5147/5.5834, same cache 0.0002/0.0002, changed interval 2.6768/3.0129. Encoded sizes 213020, 3549, 9135, 7206 bytes respectively. Not host/disk measurements.
- [x] Actual host 2026.12.01.1955-39ea140: Overview 606 coins, inventory 18/20 then 20/20, hits 162, misses 116, account accuracy 58.3%, chance 74%; English/Russian screenshots and translated navigation including Refresh. User reported pagination and navigation checks, settings/restart sequence. Post-restart screenshot confirms Russian and fresh stats; diagnostics confirm Composer registered, shortcut off, restored history. Exact selected preset not visible in submitted evidence. Normal restart supports persistence; latest writes queued, not disk confirmation.
- [x] Diagnostics export supplied; no identifiers/raw message/path in report. After restart and negative checks: 3 accepted, 1 cooldown, 2 verified own stats, 1 foreign, zero rejected/duplicate/UI errors, journal 93/93, 21 archive segments, 6 quotes. Saved analytics screenshot: 9 segments, 3/7 at 70% (42.9%, Wilson 15.8–75.0), 31/44 at 74% (70.5%, Wilson 55.8–81.8); net +129, one purchase; 61 collected. Foreign stats and cooldown positively evidenced. Ordinary throws in this particular post-restart segment are not evidenced (Overview says no accepted throws). Do not mark the remaining live negative cases complete.
- [ ] Still pending: direct comparison after timing change, rare malformed/partial/delayed cases, account/Composer epoch race, narrow-window and repeated-open memory/latency checks, physical storage inspection if needed. No forced corruption or live gateway injection.

### Visual backlog (user-approved plan)

- [x] Step 1, dev.35: compact Overview and grouped metrics, fractional accuracy bar, exact freshness details in Diagnostics. Native and host visual validation pending. Historical/unknown/stale states remain separate. Verify all numbers and partial fills, clock reversal and no-throws via native tests; compare English/Russian fresh and historical screenshots, normal and narrow windows.
- [x] Step 2a, dev.36: chart labels and endpoint markers, thicker strokes, no bridged gaps; inspected SDK image/icon paths and 1024 unique SVG registry limit. Existing tile count unchanged. Added local synthetic PNG probe; native and live checks pending.
- [x] Step 2b evidence: dev.36 ran in Phoenix; screenshot shows PNG node accepted but blank, zero UI errors, Wide/Compact Trends visible and 13 balance segments. Full compile/test log not supplied. Reject PNG path for this host pending SDK improvement.
- [x] Step 2c source, dev.37: account heading and compact metrics/upgrade layout, account counters separated from segment, routine storage footer removed, bounded progress palette; wide Trends two columns; optional bounded text charts, PNG probe removed. Native/WASM/host validation pending.
- [ ] Verify dev.37 actual normal/narrow UI, English/Russian spacing and labels, known/unknown shovel effect, bar fills and two-column Trends. Try text charts on both screens, check glyph alignment, visible gaps, singletons, full width, switch back to SVG. If font unsuitable, remove experiment. SVG cap/seams and render cost still require measurement.
- [x] Step 2d evidence: dev.37 screenshots show both renderers on same balance dataset (107 observations, 14 segments, 141–682 coins, 08:56:05–11:40:12 UTC) and Wide Trends. Overview 682 coins, 169 hits, 118 misses, 18/20. Text chart visible but sparse, last odd chart stretches; exact build/test log absent.
- [x] Step 3 source, dev.38: balance window selector (latest retained receipt, exact active segment), adjust text proportions and Wide grid, personal rank ahead of scores, current segment before archive, compact methodology with details on request. Native and host validation pending.
- [ ] Verify all dev.38 scopes (empty, one timestamp, active/stale, all, cutoff, restart/clock rollback), unchanged totals/exports, personal rank current/historical, archive pagination even stale/empty, details in both languages and both chart renderers. Confirm sixth cell stops odd plot stretching; narrow-window glyph and layout checks remain.
- [x] Step 4 source, dev.39: compact offer/catalog effects, numeric price header, comparison baseline and signed incremental deltas, largest positive changes at displayed precision (ties), simulation labels/color, timing controls and collapsible methodology. Model/purchase logic unchanged.
- [ ] Verify all five Economy screens EN/RU at normal/narrow width; quote matching, max/unaffordable, no offers, timestamp columns, compare and simulation values before/after one scenario timing change, ties/nonpositive deltas and 3/60s boundaries. No purchase actions added. Build pending.
- [x] Step 5 source, dev.40: Status/Storage/Settings subsections, grouped counters and eight storage statuses with unavailable counts, shared diagnostic status source, explicit settings-only action guards, unchanged v1 export and preferences codec.
- [ ] Verify all diagnostic subsections EN/RU, statuses (queued vs confirmed, unavailable vs zero), diagnostic copy before/after, language redraw, Composer toggle/retry, shortcut presets and explicit registration, reset and restart. Confirm stale body settings actions are ignored and no history changes. Native/WASM build pending.
- [x] Step 6 source, dev.41: source-level localization audit, compact wrapping controls, remove duplicate build strip, visible graph scope caveats, missing vs zero storage counts and empty/error states, disabled empty journal export. Added translation-label and count-availability tests.
- [x] Dev.41 Windows build attempt: exact 803e6d8, 153/153 native tests in 0.25 s, no warnings shown, pinned SDK 3c0869f, 12 source files plus Cargo.toml verified. WASM failed E0308 at lib.rs:1410; no successful packed component. Untracked companion/ preserved.
- [x] Dev.42 source fix: diagnostics_view returns Result<(), String>; propagate error and return Ok(root) from content. Other early view returns have matching types. Native harness does not compile SDK UI glue.
- [x] Dev.42 rebuild: 153/153 tests in 0.24 s, successful 281034-byte component, no warnings reported. All five main screens visually reviewed; not all functional cases verified.
- [x] Dev.43 source follow-up: secondary controls outside scroll, retention-aware analytics, empty Review, compact grids, event colors and within-page boundaries, fractional rank bars, precise span, Economy labels and ending-balance delta, catalog and storage layout, selected Russian decimal displays. Two new native tests.
- [ ] Dev.43: rebuild (155 tests), verify pinned secondary controls and no duplicate/stale actions, merged vs evicted analytics, narrow windows, comparison and simulation, all settings and diagnostics, both languages. Remaining enhancements: optional archive filter, distribution chart feasibility, full dynamic number localization and collapsible diagnostic details. Do not mark complete until tested.
- [ ] Grouped dev.38–42 host checks: all screens EN/RU at normal/narrow width; control wrapping and scroll position, balance scope/renderer changes, comparison/timing, diagnostics/settings, no data/account/stale states where naturally available; confirm unchanged exports and saved history. Host Close and fixed viewport are outside plugin control; no live corruption or account switching required. Full dynamic translations and rendering require visual inspection.
- [ ] Step 7: animations — dev.34 experiment isolated, first establish intermediate frame visibility and host cost, then decide whether to integrate. Do not merge blindly or change main history.
- [ ] Step 8: final build, host functional/visual/negative checks and measurement, release only on explicit approval.

## 7. Dev.43 visual evidence and master roadmap (2026-12-02)

- [x] Remote baseline verified at db1ff2b8be5e9be3cb33218c4cc0dda3d1aab61a, Cargo version 2.1.0-dev.43, build script pin 3c0869fec4353e1dd46355c78f9b515c9eb0ffda. Local checkout not inspected.
- [x] User supplied 17 screenshots of 15 subviews running dev.43 in Phoenix: Overview, Scores/Trends/My rank history, Current segment/Saved analytics/Event journal, Shop/Comparison/Simulation/Timing/Catalog, Status/Storage/Settings. Session scrolled screenshots show both navigation rows stay visible at tested size. No claim for narrow/short viewport.
- [x] Snapshot evidence: balance 745, inventory 13/20, hits 175, misses 119, displayed accuracy 59.5%, listed chance 74%; saved analytics 117 observations, 46 hits, 19 misses, 70 collected, earned 517, spent 262, net +255. Retention 117/128 and archive 28/32. Journal cumulative equals retained in this capture; post-eviction UI not verified. Diagnostic UI errors 0, rejected 0, uncertain updates 0; queued storage is not disk confirmation.
- [x] Economy visible Comparison baseline values agree with arithmetic (720/360/238 throws at 74%, 8.18 expected coins per throw); visible A/B simulation results and next offers reviewed. This is not a new Monte Carlo execution or comprehensive functional validation.
- [x] Consolidated visual/functional backlog in [ROADMAP.md](ROADMAP.md), retaining all earlier unchecked gates. Rank history summary, storage retention, model selection objective, sampling robustness, payback, chart readability, dynamic locale and settings are proposed improvements, not shipped features.
- [ ] Exact dev.43 native test output (155 expected), build log and component hash not supplied. Running UI confirms installation, not test execution. Active segment four-column metrics, lower Simulation C output, dev.43 Russian localization, normal restart, actual storage write durability, negative cases and host measurements remain open. No user-local files inspected or changed.

## 8. Storage research (roadmap 1.1)

- [x] Static review at pinned Sunbird 3c0869f: WIT, shared WASM write-behind map, full-file JSON serialization, atomic replacement, previous-failure reporting and memory/CPU configuration. No explicit byte/key quota in inspected storage paths. See [STORAGE_RESEARCH.md](STORAGE_RESEARCH.md).
- [ ] Empirical storage capacity, migration/rollback, expanded fixture benchmarks and normal restart verification remain open. No runtime changes or tests in this documentation commit.

- [x] Roadmap 1.2 static codec/call-site audit: [STORAGE_INVENTORY.md](STORAGE_INVENTORY.md). Identified v3 prefix/full-window migration blocker, independent byte/token limits, archive activity unknowns, old-reader behavior and ambiguous-read overwrite risk. User confirms old archives deleted; preserve current dev.43 formats, do not resurrect legacy archives.
- [ ] Resolve these dependencies in 1.3–1.9; no code or native/WASM tests changed/executed in this documentation commit.

## 9. Dev.44 storage expansion (source only)

- [x] Implement 1024 journal / 256 archive, v3 strict read and v4 write at existing journal key, compatible archive v1 layout, bounded decoding, exact journal eviction count, localized limits and conservative initial-write protection. No legacy archive import, no changes to grants or outgoing actions.
- [x] Add 5 native regression tests (expected 160); update full-capacity benchmark and pagination fixtures. Static review only, no successful compile claimed.
- [ ] Native tests, clean pinned SDK pack/hash, full-capacity native benchmark, actual non-destructive upgrade/restart in Phoenix, retained JSON/CSV and chart responsiveness. Before update make a read-only backup copy of the active storage file after normal client close; no deletion. Dev.43 cannot read v4 or archive >32. Do not silently downgrade or restore a stale backup. Actual disk durability and absence/read-error ambiguity remain host limitations.

## 10. Dev.45 practical analytics (source only)

- [x] Static review of model and independent JS reproduction of PRNG/scheduler/selection: 2 reference fixtures × 3 intervals plus 6 synthetic fixtures × 3 intervals = 24 scenario cases. Original 16-run winner agreed with independent 256-run reference winner in 23/24; 16-run top-eight shortlist (baseline forced in) followed by 64 fresh selection trials agreed in 24/24. Changed case [5,1,50,40], balls 0, coins 0, next [8,2,54,36], costs [30,40,50,60], 5s: reference mean 102.242 vs 102.414 hits/hour. No new Rust execution or measured speed; keep current 16/64 counts, avoid ~49% extra screening runs for limited observed benefit. 256-run reference is finite, not ground truth. Existing fixed golden results reproduced by JS. Model remains approximate and hits-first.
- [x] Source: event filters, throws-only archive filter, archive accuracy, retained rank summary/change, all-offer cost and model semantics; four new tests, 164 expected total. Filter page counts use the same predicates as render and full export remains unchanged. No v1 activity inference. No new storage schema or grants.
- [ ] Native tests, full dev.44/45 pack and host validation (including actual filter/pagination controls, empty states, account reset, export, storage backup/upgrade and restart); all previously open gates retained.

## 11. Dev.46 cross-screen polish (source only)

- [x] Targeted UI changes: plugin-owned spacing, leaderboard grouping/receipt scope, chart mode controls, journal summaries and export, compact empty segment, diagnostic details and capacity percentages, localized grouping and settings. Model, codecs, grants and existing export contract unchanged. One new formatting test (165 expected).
- [ ] Validate dev.44–46 together: all native tests, build/pack/hash, benchmark, backup and upgrade/restart, new filters/analytics, chart controls, compact layout, details and EN/RU in Phoenix. SDK fixed icon dimensions remain; no arbitrary-size SVG, animation or new chart renderer promised. Previous gates retained.

## 12. Dev.47 pre-validation review

- [x] Static review of dev.44–46 codec/retention bounds, new test fixtures, model invariants, pagination, rank summaries, UI event guards, literal localization and version declarations. Correct ambiguous initial-read status loss on rejected mutations; extend positive key/value preflight and uncertain-first-write blocking to historical records. Negative get/keys results remain ambiguous and non-transactional. Preferences semantics unchanged. Correct cumulative/retained explanation and unknown empty state; localize session decimals. One additional test, 166 expected.
- [x] Combined native suite, optimized benchmark and pinned SDK pack passed on dev.47, see section 13. This validates current source, not historical dev.44–46 binaries individually.
- [ ] Back up actual storage after normal close, install without deletion, compare before/after counts, observe fresh self stats/collect/throw and verify normal restart, filters/export/EN-RU/charts/diagnostics. Do not silently downgrade after v4 writes.

## 13. Dev.47 actual native/build evidence (2026-12-02)

- [x] User PowerShell transcript: fast-forward db1ff2b -> c118579cdcb193653c9c117b7f0d26bbd012519c on main. Untracked companion/ present before pull, no cleanup performed. Native rustc --edition=2024 --test: 166 passed, 0 failed/ignored/measured/filtered, 0.24 s. Expanded max-width, v3 partial/evicted migration, totals, filters and storage-status tests passed.
- [x] Optimized native benchmark executed once; all synthetic round-trip and simulation equality assertions passed. Median/p95 ms: board encode 0.6363/0.7663, decode 0.6816/0.8139; archive encode 0.1629/0.1839, decode 0.1485/0.1779; journal encode 0.2545/0.3140, decode 0.2719/0.3573; history encode 0.0238/0.0243, decode 0.0277/0.0304; JSON 0.2176/0.2911, CSV 0.1692/0.2077; trend Compact 0.8412/1.0447, Wide 1.2967/1.3888; balance Compact 0.2015/0.2876, Wide 0.3805/0.4364; uncached model 5.2448/6.2390, same cache 0.0002/0.0002, changed interval 2.5298/3.0418. Encoded sizes (B): board 213020, archive 28190, journal 73502, history 7206. Compiler version and power state not included in this transcript. Native measurements exclude SDK ABI, host UI and disk I/O.
- [x] Fresh pinned SDK checkout 3c0869fec4353e1dd46355c78f9b515c9eb0ffda, 12 source files plus Cargo.toml verified; clean plugin-pack and optimized WASM build succeeded, no warnings shown. Manifest 2.1.0-dev.47, snowball-lab, 302941 bytes. Reported SHA-256: 1c0a5c1e9c6a74e0d9cf66e268a1e959c79dc2437dd05f4678962fc46f3b34e1. Artifact hash recorded from user log, binary not independently inspected.
- [ ] Actual host update and normal restart, historical data continuity, manual smoke test including filters, charts, diagnostics and RU; compare practical responsiveness. Keep pre-upgrade backup. Stable release not authorized yet. No user storage file or local checkout accessed by documentation update.

## 14. Dev.47 Phoenix upgrade and restart evidence (2026-12-02)

- [x] Running dev.47 shown in user screenshots after updating in place. All nine displayed storage counts preserved or increased vs dev.43: archive 28->29, journal 117->123, catalog 6->6, Hits ranks 12->14, Hits board 216->235, Coins board 53->60, Pelted board 47->54, Coins/Pelted ranks 9->11 each. Limits 256/1024, correct rounded fill percentages. All statuses queued/unconfirmed before normal restart. This is aggregate continuity evidence, not a byte-for-byte comparison.
- [x] Saved analytics 123 retained/cumulative, 17 retained segments, 67 throws/48 hits/19 misses (71.6%), collected 78, earned 537, spent 262, net +275, one purchase; Wilson 3/7 (15.8–75.0%) and 45/60 (62.8–84.2%) consistent. Relative to dev.43 two added hits, eight collected and +20 coins. Rank history Hits 14 observations, latest #40, best #36, worst #42, latest change 0; visible consecutive row changes consistent. No independent proof of unseen page rows.
- [x] After normal Phoenix restart: all nine storage rows Loaded, archive 30/256, journal 125/1024 cumulative=retained, evicted=0, catalog 6, Hits ranks 14, boards 235/60/54, other ranks 11/11. Balance chart retained 125 observations/18 segments. Normal restart continuity passed; not proof of crash durability. Backup prior to update not established.
- [ ] SVG rendering defect: Wide nearly blank and Compact blank before full restart; Text works on same 125 observations, 18 segments, 141–765 coins, 4h50m. Wide restored after restart. Pinned Sunbird desktop icons.rs register() uses process-global static content-hashed SVG map, MAX_ICONS=1024, no removal in this module, returns None for new assets when full. Exact runtime occupancy not measured; saturation is strongly supported hypothesis, not confirmed instrumentation. Existing asset dedup helps identical tiles only. Guest cannot query occupancy or force clear. Text fallback verified; consider making Text default and documenting SVG limitation, avoid speculative new renderer. Compact after restart, Trends and repeated rendering still open. Source: https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/crates/runtime-desktop/src/icons.rs#L36-L69 .
- [ ] Remaining targeted host checks: journal and archive filters/page boundaries/full export, other views incl Economy and Diagnostics Status, RU, chart fallback. Do not treat successful restart as proof of all host gates. No code change in this evidence entry.

## 15. Dev.47 final sampled UI evidence and dev.48 mitigation

- [x] Screenshots: journal Throws 72/125 retained, page 1/8, latest visible rows are throws; count includes cooldown/empty attempts by design. Saved segments With throws 17/30, page 1/2; All 30/30, page 1/3. Ten visible filtered archive rows have correct accuracy and gross throw earnings; zero-throw rows show undefined accuracy. Sticky navigation visible on scroll. Page count confirmed; actual last-page navigation and clipboard output not supplied.
- [x] Post-restart Current segment shows historical data and fresh self /stats requirement, not resumed live state. Subsequent RU Overview shows fresh data 765 coins, 177 hits, 119 misses, 59.8% with comma decimal, 20/20 inventory and translated plugin labels. Host Close remains English; this is one localized view, not complete RU coverage.
- [x] Dev.48 source mitigation: default Text on initialization/account change, SVG Wide/Compact remain selectable with visible fallback hint, hide out-of-range page controls and ignore no-op page requests, clarify filter semantics. No changes to codecs, model or grants. Does not fix host registry or guarantee static SVG icons when globally exhausted. Native test count unchanged (166).
- [ ] Dev.48 native/build/hash and short host smoke: default Text in Balance and Trends, optional SVG selection and fallback, boundary pagination and full retained JSON/CSV even with filter, current stats/shop and Diagnostics, locale check. Prior unverified negative scenarios remain documented, not claimed passed. Stable release only with explicit approval.

## 16. Dev.48 updated host and dev.49 chart defaults

- [x] User reports dev.48 installed; screenshots show host 2026.12.02.1126-eee357b, WASM, one accepted/verified self stats, no rejected/duplicates/cooldowns, five routed updates, zero ignored/uncertain, zero UI errors and 0/8 storage statuses to inspect. This is sampled runtime evidence, not the native/build log or proof of disk durability.
- [x] Balance Text shows 127 observations/20 plotted segments, 141–765 coins, 4h59m, cumulative 537 earned / 262 spent / +275 net, 67 throws / 48 hits / 71.6%, 79 collected. Trends Text renders visible positions #1/#2 with shared scale 0–877 hits, 37 observations in actual 1h0m window; user dislikes vertical footprint and requests SVG default for Trends. Journal All 127/127, first page 1/13, only Older/Oldest visible. Last page, full clipboard export, current shop and remaining RU views not evidenced.
- [x] Dev.49 source separates TREND_CHART (Wide SVG default) and BALANCE_CHART (Text default); both reset on account change/reload, each handler changes only active chart state. Existing fallback hint retained. No storage/schema/model/renderer changes. User accepts visual trade-off of SVG Trends; host registry limitation not resolved. Latest upstream main 26e838c inspected previously still has 1024 limit. Do not equate that source revision with installed host eee357b.
- [ ] Dev.49 build/hash and 166 native tests; smoke check independent modes, last-page navigation and full export, no errors. No release without explicit approval. Historical dev.47 native and upgrade evidence remains valid for that build.

## 17. Final 2.1.0 source preparation

- [x] Verify baseline dev.49 8117a8aba8f5e95c0cfe81fb060abe5092b2513b, compare manifest with v2.0.0, sole gateway grant unchanged, stable identity, only sunbird-sdk dependency, pinned build inputs under wasm/src, no storage::delete or outgoing game-request API in current lib.rs. User-visible copies are explicit. Verify 166 test declarations in current native modules, archive v1 field layout/validation unchanged relative to stable. This is static review, not final execution.
- [x] Change Cargo and all lib.rs version strings to 2.1.0; runtime source otherwise identical to dev.49. Consolidate release notes, README and changelog, preserve historical validation. Stable download/tag unchanged until publication. No binary uploaded or local storage accessed.
- [x] Final native suite and clean corrected pinned SDK pack; exact source and artifact metadata recorded in sections 18–19.
- [ ] Verify installed version and SVG Trends default with Text fallback available. No repeated broad screenshot or benchmark cycle required unless regression. Existing unverified cases (last-page/clipboard parity in host, complete RU and rare account/event cases, long-run host performance and crash durability) remain documented, not certified.
- [ ] Publish stable v2.1.0 only after user approval, attach matching component and checksum. Update stable download links only upon publication.

## 18. Final source first build and chart-handler correction

- [x] User PowerShell transcript for exact 7c176e9224872aad359f718f14ddb8c1dae5b434: fast-forward from 97fedb4, unrelated untracked companion/ left untouched; 166 native tests passed, zero failed/ignored/measured/filtered, 0.23 s. Fresh pinned SDK checkout 3c0869f, 12 source files plus Cargo.toml verified; plugin-pack v0.6.1 built.
- [ ] Final WASM compilation failed with E0308 in ui_event at lib.rs:2057: return Ok(()) attempted to return Result from a unit-returning async function. No packed final artifact or SHA-256 established. Corrected chart handler to a single guarded match returning Result to the existing common error handler; inactive views return Ok(()) as a match value, not a function return. Removed unnecessary expect. Chart choices, defaults, storage, permissions, native test modules and model unchanged. Static audit of remaining ui_event branches found no other return Ok/Err from the unit callback. Rebuild and targeted host smoke pending; no stable tag/release created.

## 19. Final 2.1.0 successful WASM pack (2026-12-02)

- [x] User PowerShell transcript confirms fast-forward 7c176e9 -> 006424a209ed3d1f5b84f92a6fe2334a4f7af4c7 on main, clean dedicated pinned Sunbird 3c0869fec4353e1dd46355c78f9b515c9eb0ffda checkout, 12 source files plus Cargo.toml verified, plugin-pack v0.6.1 and optimized snowball-lab v2.1.0 compiled with no warnings shown. Previous E0308 resolved. Manifest name snowball-lab, version 2.1.0, author Snowball Lab.
- [x] Component snowball-lab.wasm, 303305 bytes; SHA-256 10716b807bd9bd5c49bbfbd1c45cd946fd06f3e010bc53e1d13ac287d4ccc6d2 (reported by user's build script, not independently hashed here). Native suite 166/166 in 0.23 s on 7c176e9; native test inputs unchanged by 006424a, suite not rerun on latter commit. No repeat benchmark required for chart-handler-only correction.
- [ ] Install the exact final component, verify launch and default Wide SVG Trends, optionally toggle modes; obtain user approval for publication. Binary is on user's local machine, not yet available to the assistant or attached to a release. Verify bytes against the recorded digest before uploading; attach WASM and SHA256SUMS.txt. Tag the exact build source 006424a (or verify any documentation-only descendant has identical build inputs). v2.0.0 remains the published stable release. No claim of final host test or publication yet.

## 20. Final component acceptance and publication handoff

- [x] User confirms final 2.1.0 works in Phoenix and supplies snowball-lab.wasm. Uploaded bytes independently verified: 303305 bytes; SHA-256 10716b807bd9bd5c49bbfbd1c45cd946fd06f3e010bc53e1d13ac287d4ccc6d2, identical to the final build transcript. User report confirms launch/functionality; no separate final Trends screenshot or per-control verification supplied. Existing sampled dev.47/dev.48 evidence remains version-specific.
- [x] Public-facing release notes approved in conversation; screenshots deferred by user. Preserve internal validation/technical history in this ledger, architecture and changelog. No runtime source, build script, SDK pin or Cargo changes in this publication-preparation commit.
- [ ] Publish v2.1.0 with the verified WASM and matching SHA256SUMS.txt. GitHub connector cannot create release or upload assets; use local GitHub CLI or GitHub Releases UI. Tag the documentation-only descendant after checking build inputs are unchanged from 006424a209ed3d1f5b84f92a6fe2334a4f7af4c7. Confirm actual release and asset digest before marking published. No tag or release created by this commit.

## 21. Stable v2.1.0 published (2026-12-02)

- [x] User published [Snowball Lab 2.1.0 — Beyond the Snowball](https://github.com/01M/snowball-lab/releases/tag/v2.1.0). GitHub API confirms published at 14:13:26 UTC, draft=false, prerelease=false, latest=v2.1.0. Tag resolves to a3ba1f97e34dd02fd9dc386a3d93a6645b983ec4, previously verified identical to the successful build across all 14 build inputs.
- [x] GitHub reports both assets uploaded. snowball-lab.wasm: 303305 bytes; SHA-256 10716b807bd9bd5c49bbfbd1c45cd946fd06f3e010bc53e1d13ac287d4ccc6d2, matching independently hashed user attachment and successful build log. SHA256SUMS.txt: 85 bytes; GitHub digest 214f28c2cc91538b61ed6261e591a64ec2724c2799a15308a85ec262e0faca4e matches locally reconstructed expected ASCII checksum line with CRLF. Remote bytes were not separately downloaded; verification uses GitHub asset digests.
- [x] Release development closed. Screenshots may be added later without rebuilding; remaining rare-state, long-run and host-specific limitations remain documented, not certified. No code change or tag movement in this evidence update.

## 22. Stable URL distribution (2026-12-02)

- [x] Created distribution branch from stable v2.1.0; user uploaded snowball-lab.wasm and confirms installation through Sunbird's URL installer works. Branch commit 79fd742de9cefd763f837280a81a927576bf392e contains 303305-byte blob 0bfdfa2364eaa434d4a1e57319f4ae2a7b96252d. Independently computed git hash-object for the original supplied artifact matches this blob exactly; its SHA-256 also matches the published release digest. No rebuild or tag change.
- [x] Document stable URL https://raw.githubusercontent.com/01M/snowball-lab/distribution/snowball-lab.wasm as recommended installation, retain manual release asset path. The mutable distribution URL is manually maintained; do not imply automatic updates. For future releases verify the new artifact against its release checksum before updating the distribution branch. Main remains source-only. Published release description must be edited separately if desired.

## 23. Release infrastructure validation (2026-12-02)

- [x] CI workflow at 6fdff1b631b72e6da392d6ffc94611d9d80549ad passed on its first main push run (#1, 3m 8s), according to the user's GitHub Actions screenshot. Native tests, pinned tooling, optimized component packaging, checksum generation and artifact upload are required by this workflow. Individual log contents and artifact bytes were not independently inspected.
- [x] Stable distribution manual run #1 on main succeeded in 16s, according to the user's screenshot. Independently checked the distribution branch head afterward: 79fd742de9cefd763f837280a81a927576bf392e; unchanged from before the run, confirming no distribution commit was needed. Latest release: v2.1.0.
- [ ] Release draft workflow remains unexecuted; validate with the next real release. Distribution's actual write path and automatic published-event trigger have not yet been exercised. No artificial tag, test release, or change to the stable binary is required for this initial check.

## 24. 2.1.1 reliability candidate

- [x] Five rendered refusal examples supplied by user; self/bot refusal reportedly has no snowball consumption, hit, throw or cooldown. Exact raw gateway payloads not captured.
- [x] Initial patch commit 787bf8153120ec6c7b40c4fa91a25b2808c4f6f4 CI #5 passed (3m 14s) per user screenshot. Native suite expected 173 tests; individual log and artifact bytes not inspected independently.
- [x] Reviewed response grammar, identity gates, deduplication and ordering, state/quote comparisons, stale recovery, journal and freshness path. Tightened exact target matching and added underscore-italic variant to existing test. New refusals excluded from persistent journal by design. Existing conservative ordering/window/partial-edit gates still apply.
- [ ] Final versioned candidate CI; build metadata and draft release asset checks.
- [ ] Install the exact draft artifact in place after backup, verify all available refusal cases, a successful normal action, fresh stats reconciliation and history retention. No full benchmark/retest of unchanged features required.
- [ ] Review third-party distribution obligations before publication; root MIT applies only to original source, SDK EUPL-1.2 and other dependency terms remain applicable. Existing notice is not an exhaustive audit.
- [ ] Explicit approval and manual publication as Latest, verify automatic distribution writes the same binary. No stable asset replaced or tag created in candidate-preparation commit.

## 25. Versioned candidate CI and licensing review (2026-12-02)

- [x] Independently inspected GitHub Actions run [46919348914](https://github.com/01M/snowball-lab/actions/runs/46919348914), job 143596144755, on 2d528f078448b59e0aedf20c31d1f5871ca375f2: all steps successful. 173 passed, 0 failed/ignored/measured/filtered, 0.48s. Rust nightly 2026-11-20 (1.102.0-nightly, 6905905bb), Binaryen 133, 12 source files plus Cargo.toml verified; package and manifest both version 2.1.1. WASM 306440 bytes; build log SHA-256 de89035e3c15023f3a27643529daf48c227b413fa721d9096721c4343b8cd830. Artifact snowball-wasm ID 15625382316, uploaded ZIP digest c02ff4cf3bcbacb4ad4b75d343adfac245ab5f5752a727df9d03078e95d4849a (not the WASM digest). Artifact bytes not independently downloaded. This is the push CI artifact, not necessarily the byte-identical future tag build.
- [x] Confirmed stable v2.1.0 and distribution head 79fd742de9cefd763f837280a81a927576bf392e unchanged before handoff.
- [x] Reviewed upstream SDK and SDK macro, confirmed SDK EUPL-1.2 and actual compiled allocator/guest bindings; recorded observed dependency versions and licensing scope in THIRD_PARTY_NOTICES.md. This is a preliminary inventory, not a complete license clearance. Original source remains MIT.
- [ ] Create draft from the versioned candidate (or documentation-only descendant with identical build inputs), verify the actual release artifact, and test that exact binary in Phoenix. Complete dependency attribution/license bundle before publishing; do not claim MIT-only binary or treat the draft as a stable release.

## 26. First automatic draft, v2.1.1 (2026-12-02)

- [x] Tag v2.1.1 resolves to b6678cbdae834008619aa63dd9fb782dc2cf50fe. Release draft run [46957171586](https://github.com/01M/snowball-lab/actions/runs/46957171586) completed successfully, including validate, build and draft jobs. 173 passed, 0 failed/ignored/measured/filtered, 0.35s. Manifest 2.1.1, 306440 bytes; SHA-256 de89035e3c15023f3a27643529daf48c227b413fa721d9096721c4343b8cd830, identical to prior push CI. Draft job verified checksum and reported draft URL https://github.com/01M/snowball-lab/releases/tag/untagged-7330195ef4dfa7236e46. Public-only release lookup by tag does not expose draft assets; no independent download performed here.
- [x] User opted to omit repeated host smoke tests for this narrow patch. Exact rendered-response delivery and in-place host behavior remain unverified for 2.1.1, not claimed passed.
- [x] Extracted 44 exact registry package versions from guest build compilation logs (includes build-time dependencies); Rust source commit resolved. Added manifest and a local notice collector that validates draft bytes and gathers original notices and checksum-verified crate source archives without rebuilding. Collector has not been run against the network in this environment.
- [ ] Generate/review notice ZIP and attach to draft; verify applicable license scope and remaining obligations before publication. User must publish manually, then verify distribution; stable v2.1.0 remains untouched.

## 27. v2.1.1 notice bundle verification

- [x] User ran notice collector successfully and supplied the resulting THIRD_PARTY_LICENSES.zip: 4700615 bytes, SHA-256 3f503387365b8f5b67c5846a0ef7a95b4d59320804eea9ce10648c4048da4157. Independently checked uploaded archive bytes, ZIP integrity, exact inventory of 44 compiled registry package versions, all 44 crate archive SHA-256 values against the included registry checksum index, and all 140 extracted files against their crate source archives. 195 files total, project MIT, SDK EUPL-1.2, Rust standard-library copyright HTML and Rust license files present. Build identity matches v2.1.1 tag and the verified WASM hash. Registry checksums were not independently re-fetched; no linked-symbol analysis or legal certification is claimed.
- [x] Superseded by section 28: exact companion archive attached and release API digest verified; publication and distribution confirmed. Source/notice links retained in README and third-party notices.

## 28. v2.1.1 publication and automatic distribution (2026-12-02)

- [x] Latest API confirms v2.1.1 published at 20:08:33 UTC, not draft/prerelease; tag remains b6678cbdae834008619aa63dd9fb782dc2cf50fe. Published WASM 306440 bytes, SHA-256 de89035e3c15023f3a27643529daf48c227b413fa721d9096721c4343b8cd830; checksum file 85 bytes, digest 1db9ff049fa12dcb09fd9436f2a210bd1e7191d979872bf95ddfa6cfc76d4707; notice ZIP 4700615 bytes, digest 3f503387365b8f5b67c5846a0ef7a95b4d59320804eea9ce10648c4048da4157. Release asset API digests match prior build and uploaded notice evidence.
- [x] Automatic [Stable distribution #2](https://github.com/01M/snowball-lab/actions/runs/46959979921) triggered by publication, completed successfully. Job 143744932555 logs confirm checksum OK and new commit cc8f5766af2548589bc0339f65e6c37773490120. Independently checked distribution ref, parent 79fd742de9cefd763f837280a81a927576bf392e, and blob 09ab7591e3ee39213aa7a6a882c8dd47ffaf905e (306440 bytes). Workflow verified the uploaded blob; raw CDN download not independently tested here.
- [x] CI, draft workflow and actual automatic stable write path verified end to end. Development/release of this patch closed; no tag movement, code changes or new build in this documentation update. Host smoke test deliberately skipped; live v2.1.1 behavior remains unverified. Full legal certification is outside this review.

## 29. Release presentation and documentation closure

- [x] User screenshot confirms duplicate H1 removed from the published v2.1.1 release description. Workflow commit 4bf753c2d2bc7f27a2d71a9140d40b8866d4a7de separates the title and body for future drafts and validates a nonempty body. [CI #9](https://github.com/01M/snowball-lab/actions/runs/46960790462) succeeded. The new draft path has not yet been executed; no new tag required for documentation cleanup.

## 30. v2.1.2 channel-support candidate (2026-12-03)

- [x] User supplied second channel ID 1578079430520209449 and confirmed matching personal stats across channels. Inspected pinned Sunbird gateway WIT and host imports.rs: independent subscription IDs, exact channel matching and dispatch to matching tags; no need for broader subscriptions or new grants.
- [x] Candidate source uses one exact two-channel allowlist, four subscriptions and unchanged identity/order/dedup/storage paths. Added three synthetic native tests (allowlist, alternating shared tracker and duplicates, late response and recovery). They do not exercise live host routing.
- [x] Push CI [47165907659](https://github.com/01M/snowball-lab/actions/runs/47165907659), job 144465814939, completed successfully: 176 passed, 0 failed, all three new tests passed. Manifest 2.1.2; 306732-byte optimized WASM, SHA-256 0f5a7030dd28fc9751fcfbe28fba5fabab1de782d961a53bce86d58067529c39; artifact 15755687622. Build log inspected, artifact not independently downloaded here.
- [x] User reports the candidate works in Phoenix after the requested two-channel smoke check. User subsequently explicitly confirmed equal public leaderboards and personal stats in both channels. Individual event traces and exact installed digest were not supplied; do not claim those were independently verified.
- [x] Release draft [47167563712](https://github.com/01M/snowball-lab/actions/runs/47167563712) succeeded in validate, build and draft. Tag v2.1.2 points to e3fcb4e946d2572c429f5e5611cbe2c2b4e8d200. Build job 144471807110 passed 176/176; release API reports draft 468135907, WASM 306732 bytes, SHA-256 8fe86f60b6db5451d608ef048877ad0c6bf1caf55efae441e7e946eba5bdbf0c, matching the tag build log but differing from the earlier CI digest despite identical size/source. Cause not established; no claim of bit reproducibility. Release title/body separation verified through draft API. Guest registry package set matches previous release (44 name/version pairs).
- [x] Version-specific manifest derived from tag-build log and draft asset metadata.
- [x] User ran the notice collector successfully, reporting 44 packages and a 4701082-byte ZIP, SHA-256 ebd96642f218332e9a22c259f78c4cc4271d1b28ad3e5552d8f2cf9392128e4c. Published asset metadata matches; archive contents not independently inspected here.
- [x] User explicitly elected to omit repeat live testing of the exact draft WASM despite its different digest. Earlier CI candidate worked in Phoenix; exact published binary live behavior is unverified.
- [x] v2.1.2 published as Latest at 2026-12-03T18:02:09Z, release ID 468135907. Three assets verified by API: WASM 306732 bytes, digest 8fe86f60b6db5451d608ef048877ad0c6bf1caf55efae441e7e946eba5bdbf0c; SHA256SUMS.txt 85 bytes, digest 574dda822457f8514ea1cbb30f65d0548a68517393914b29ae7333cdcbb59756; notice ZIP as above.
- [x] [Stable distribution run 47169191369](https://github.com/01M/snowball-lab/actions/runs/47169191369), job 144477560459, succeeded with checksum OK. Distribution ref independently checked at cb7e78e38d65389a71a96d1540a5d9d91d276330, parent cc8f5766af2548589bc0339f65e6c37773490120, WASM blob c86d4d6487e70763bd2dd86ef5d1215fe2e922c9 (306732 bytes). Raw CDN download not independently checked. Release closed; no further source changes or tag movement. Bit reproducibility investigation is optional follow-up, not a passed check.
