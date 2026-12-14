# Snowball Lab — roadmap and deferred work

**Current work:** [NEXT.md](NEXT.md) is the active handoff for dev.35. The entries below document past plans and deferred work, not additional immediate tasks. Do not restart completed stages.

**Status: v2.2.0 — Road to MAX and Beyond published and distributed on 2026-12-06.** See [release validation](RELEASE_VALIDATION.md) for evidence and remaining limitations. The 2.1.0 milestone and its reliability and channel-support follow-ups are closed. The observer remains passive, and the automation experiment is separate from main. [Latest stable release](https://github.com/01M/snowball-lab/releases/latest) · [Release evidence](RELEASE_CHECKLIST.md) · [Architecture](../ARCHITECTURE.md).

## Active 2.2.1 integration follow-up

See [Sunbird integration audit](SUNBIRD_INTEGRATION.md). Candidate metadata, pinned SDK and artifact validation; exact candidate smoke and fresh release-specific license manifest required. No stable change until publication.

## Active refactoring and performance work

[Refactoring audit and baseline](REFACTORING_AUDIT.md): staged cleanup with compatibility and measurement gates. Stable release preparation paused by maintainer; no new feature work implied.

## Native UI migration — agreed 2026-12-08

Follow this order, without mixing SDK migration, mechanical extraction and UI redesign:

1. Finish useful decomposition of lib.rs on the existing pinned SDK; keep moves mechanical, with explicit dependency imports and full WASM CI. dev.11 separates all five screens, shared controls, observer and persistence; CI #149 passed and maintainer reported the combined host smoke working on 2026-12-10. Structural stage closed with stated verification limits. Root composition/lifecycle stays together; do not split further solely to reach a line-count target.
2. SDK migration complete for the tested candidate: dev.12 pins `0e2b1077617cff69ef165750b1cf8b7be0001222`, identified by the official [rolling prerelease](https://github.com/sunbird-tools/sunbird/releases/tag/prerelease-build) on 2026-12-09 UTC. UI/grants unchanged; candidate minimum metadata 0.8.0. CI #150 and maintainer-reported host smoke passed. Exact host revision and published minimum remain unverified; published v0.8.0 cannot be assumed to provide the post-release control methods.
3. dev.12 automated checks and general host smoke passed; proceed with development controls. Exact host revision, digest, per-channel/account/reload coverage and published minimum remain unverified; see integration audit. Preserve stable installation.
4. Native controls in progress: dev.13 adopts progress bars (CI #152 passed after SDK refresh; native progress screenshots accepted on Prerelease 0223a64ab / Phoenix 2.0.100825; Stable 0.8.0 cannot link the new UI import). dev.14 implements interval/inventory sliders with explicit Apply, CI #153 passed; host screenshots show endpoint input working but clipped thumbs, Apply/calculation unverified. dev.15 adds native horizon select with the same Apply behavior; CI #154 passed, host validation pending. dev.16 adds segmented strategy goals and collection policies, CI #155 passed, host pending. dev.17 adds language radio and Composer/Performance checkboxes, CI #156 passed, host pending. dev.18 adds Economy status badges with text fallback; CI #157 passed, host screenshot audit found defects (see [temporary working audit](REDESIGN_WORKING_NOTES.md)). dev.19 R1 intentionally replaces broken segmented controls with compact buttons, fixes success badge fill and probe availability presentation; CI #158 passed, seven screenshots show partial host acceptance. dev.20 R2 separates persistent destinations from filters/actions, combining seven Economy sections in one wrapping row; CI/host pending. Preserve all exact scenario values, EN/RU labels, explicit Planner calculations and existing SVG/text chart fallback. Handle unsupported controls locally where possible; older hosts may fail to instantiate newer imports even with a runtime fallback, so declare and test actual minimum version. Extend existing stale-body/account guards to Input/Toggled; avoid full rerenders or expensive searches on each drag event. Keep read-only game observer and no extra grants.
5. Redesign the complete interface following the [temporary working audit and R1–R9 plan](REDESIGN_WORKING_NOTES.md) before final comparison. Use actual host screenshots: simplify navigation hierarchy, align and compact metric groups, preserve readable progress lengths, compact the upgrade catalog, standardize number formatting and status presentation, and verify EN/RU and narrow windows. Do not change data semantics or remove information merely for aesthetics.
6. Compare paired measurements on the same host/build and equivalent scenario: resource/node counts, render/update latency, artifact size, and host CPU/RAM/frame behavior where measurable. No claim of speedup from different CI runners.

Upstream [v0.8.0](https://github.com/sunbird-tools/sunbird/releases/tag/v0.8.0) published 2026-12-08 13:16 UTC; native UI methods landed later in [91705fc](https://github.com/sunbird-tools/sunbird/commit/91705fcea2e60ca9d70b6059f5556a178d384590) at 13:42 UTC. [UI WIT](https://github.com/sunbird-tools/sunbird/blob/91705fcea2e60ca9d70b6059f5556a178d384590/wit/ui.wit) adds native select/segmented/progress/slider/radio/checkbox/badge and dialogs. Exact v0.8.0 tag lacks these methods; do not treat it as sufficient. Availability on Phoenix build 2498 and actual minimum compatible Sunbird release not yet verified. No SDK bump or native-control change during stage 1.

## Delivered in the 2.1 series

- Expanded retention, v3 journal compatibility, cumulative statistics and conservative initial-write protection.
- Three leaderboard categories, practical filters, observed rank summaries, chart modes, retained exports, offline economy simulation and compact bilingual UI.
- 2.1.1: normal command refusals recognized without invalidating consistent state. No storage schema change.
- 2.1.2: both game channels observed automatically; user confirmed shared stats and leaderboards. Push and tag CI passed 176/176; candidate worked in Phoenix. Repeat live testing of the published WASM omitted by user decision; its digest differs from the push candidate.
- CI, draft creation, manual publication and automatic stable URL distribution verified end to end; release-specific license/source notice bundle published.

Native CI passed 173/173 for 2.1.1. The preceding 2.1.0 had sampled Phoenix upgrade/restart and UI validation. Repeated host smoke checks for the narrow 2.1.1 patch were deliberately omitted, not passed.

## Delivered 2.2.0 milestone — Road to MAX and Beyond

Stage rows 1–6 below are historical implementation milestones; deferred UI entries describe their named dev builds. All planned functionality has UI source as of dev.10. Current acceptance status is tracked separately in RELEASE_VALIDATION.md.

The complete [reference economy](../GAME_MECHANICS.md) now supports multi-level planning. Keep reference data, account observations and hypothetical simulations distinct. No new grants, outgoing actions, storage schema changes or automatic purchases.

| Stage | Scope | Status |
| --- | --- | --- |
| 1 | Dated 30-level reference, source-aware catalog, conflict indication | dev.1 CI passed 180/180 and WASM; host validation pending |
| 2 | Remaining levels, cost and affordability; validate current effects/caps; explicitly block or qualify estimates on conflicts | dev.2 CI passed 185/185 and WASM; host validation pending |
| 3 | Bounded multi-level model and configurable horizon; explicit timing and conservation checks | dev.3 CI #82 passed 195/195 and WASM; horizon controls deferred to UI integration |
| 4 | Search policies for hits, ending balance and time to MAX; stop-investing option, independent validation against exhaustive small cases and held-out seeds | dev.4 CI #84 passed 201/201 and WASM; native/host latency and wider search-quality assessment pending |
| 5 | Time-to-MAX distributions and upgrade payback; no false precision or guaranteed rank forecast | dev.5 CI #85 passed 209/209 and WASM; UI deferred |
| 6 | Endgame estimates and actual observed rate comparison | dev.6 CI #86 passed 217/217 and WASM |
| 7 | Bilingual UI integration, cache/performance limits, regression/host/release validation | In progress: dev.7 CI #87 passed 223/223 and native timing; dev.8 CI #88 passed 225/225 and WASM; dev.9 CI #89 passed 227/227; dev.10 CI #90 passed 229/229; dev.11 audit ledger recorded; E01/E04/E06 CI #91 passed 233/233; dev.12 E02 CI #92 passed 236/236; dev.13 E03 CI #93 passed 243/243; dev.14 E05 CI #94 passed 246/246; dev.15 E07 CI #95 passed 247/247; dev.16 E08 CI #96 passed 250/250; dev.17 E09 CI #97 passed 252/252; E10 host acceptance pending |

### Stage 7 integration sequence

- dev.7: host-independent controls, scope-aware snapshot cache, explicit calculation requests and native timing evidence. No new UI call sites yet.
- dev.8: bilingual Planner UI, explicit strategy task, frozen input snapshot, provisional 8M simulated-action synchronous gate, account/evidence invalidation. Host measurements pending.
- dev.9: MAX forecast and isolated next-level payback panes, shared settings/cache, explicit separately gated tasks, censor-aware display.
- dev.10: independent Endgame reference controls, receipt-span comparison with explicit evidence limits; no heavy automatic tasks.
- dev.11 audit: [Economy audit ledger](ECONOMY_AUDIT.md), open findings ordered by evidence correctness, resource policy, UX and host/release gates. Audit only; runtime remains dev.10.
- dev.12: E02 deterministic tighter bound and reduced search profile, all supported horizons fit 8M; CI #92 passed 236/236.
- dev.13: E03 explicitly selectable hypothetical collection rule; legacy default retained, both new model families use selected rule consistently. CI #93 passed 243/243.
- dev.14: E05 explicit goal/fallback/plan coverage, conditional completion mean and distinct frozen MAX request for same-level/settings balance/inventory drift; CI #94 passed 246/246.
- dev.15: E07 grouped navigation, compact scenario controls, narrow catalog/forecast/Endgame layouts. CI #95 passed 247/247; actual bilingual Phoenix layout acceptance pending.
- dev.16: E08 opt-in guest timing aggregates and isolated synthetic probes, CI #96 passed 250/250; measured Phoenix acceptance pending.
- dev.17: E09 current documentation, build metadata, native warning gate, reference-table regression, export hygiene, unified acceptance protocol; CI #97 passed 252/252; host pending.
- Then: host acceptance (E10), including E07/E08; further targeted fixes only as needed. [Current checklist](RELEASE_VALIDATION.md). Do not tag or publish without approval. See [integration contract](PLANNER.md).

There are only 4,356 level combinations but many distinct paths, balances, inventories and cooldown states. A level tuple alone is not a sufficient simulation state. Do not enumerate all purchase permutations or label a bounded heuristic globally optimal. Keep the existing 2.1.2 one-step simulator as a regression baseline. Select deterministic limits and compare search quality before choosing UI defaults. Reference prices never become valid purchase evidence; observed changes must not silently extrapolate into future levels. Update in place; stable release/distribution stay untouched during development.

## Deferred / optional (not part of the active milestone)

| Area | Remaining work if justified |
| --- | --- |
| Reliability | Targeted real-host verification of rare response/edit/account transitions; measure host storage capacity and durability without destructive testing. |
| Analytics | Archive activity filters only with explicit unknown-history semantics; richer rank and uncertainty views when useful. |
| Economy | Alternative objectives, horizons, payback and multi-level plans only with validated prices and bounded computation; further seed sensitivity if relevant. |
| UI / localization | Narrow/short-window checks, full bilingual coverage, accessible layouts; animations or new rendering only with measured host benefit. |
| Performance | Controlled Phoenix memory/redraw/soak measurements; defer broad refactors until evidence supports them. |
| Release tooling | Verify title/body separation on the next real draft; repeat dependency review for each release, generate matching notices and preserve exact artifact identity. |

Only the active milestone above is approved; other features remain deferred. Prioritize observed problems and user-approved work. Maintain storage compatibility and observer-only scope; do not delete existing data, fabricate evidence, treat queued writes as durable or publish without explicit approval.

## Historical 2.1.0 planning record (dev.43)

The original detailed checklist is preserved below for provenance. Its checkboxes, pending labels and gates reflect the planning snapshot, not today's remaining tasks or current release blockers. For completed work and version-specific evidence consult the release checklist and changelog. Do not mark an unverified historical test passed merely because a later release shipped.

Baseline code db1ff2b8be5e9be3cb33218c4cc0dda3d1aab61a, SDK pin 3c0869fec4353e1dd46355c78f9b515c9eb0ffda.

## 0. Baseline and evidence
- [x] 0.1 Verify remote main, version and pinned SDK declaration. Local Windows checkout not inspected.
- [ ] 0.2 Obtain exact dev.43 native test/build log and component hash (155 expected; screenshots demonstrate running dev.43, not test count).
- [x] 0.3 Record screenshot evidence and preserve existing release gates.
- [x] 0.4 Consolidate previous backlog and dev.43 findings in this roadmap.
Gate: reproducible baseline and evidence ledger; missing log remains open, not a reason to erase existing state.

## 1. Storage and reliability
- [x] 1.1 Inspect pinned Sunbird storage contract, desktop host limits, queue semantics and possible record/total quotas; distinguish source facts from empirical limits. Static findings: [STORAGE_RESEARCH.md](STORAGE_RESEARCH.md); empirical capacity and durability remain open.
- [x] 1.2 Inventory codecs, keys, size bounds, memory/copy costs and existing fixtures. [STORAGE_INVENTORY.md](STORAGE_INVENTORY.md); legacy archives deleted per user, preserve current dev.43 formats only.
- [x] 1.3 Implement bounded 1024-row journal, same key, v3 strict read / v4 write; source complete, execution pending.
- [x] 1.4 Implement 256-row archive, same v1 encoding; other limits unchanged; execution pending.
- [ ] 1.5 Upgrade code and fixtures implemented; verify native/WASM and real history continuity. No old deleted archive import. Downgrade to dev.43 after v4 write unsupported without a compatible backup.
- [ ] 1.6 Exact journal eviction count shown; archive past eviction count unknown. Additional range metadata optional; runtime verify.
- [ ] 1.7 Verify cumulative totals before/after eviction and account boundaries.
- [ ] 1.8 Audit deduplication, malformed data, restoration and queued writes.
- [ ] 1.9 Benchmark full records and validate normal restart; synthetic fixtures rather than corrupting live data.
Gate: safe retention strategy, tested compatibility and measured cost. Unknown host durability remains explicit.

## 2. Economy model correctness
- [ ] 2.1 Audit deterministic Comparison arithmetic and scheduling.
- [ ] 2.2 Audit Monte Carlo PRNG, sampling and quantiles.
- [ ] 2.3 Measure selection stability across independent seed sets.
- [ ] 2.4 Determine sample sizes and measure performance; avoid winner-selection bias.
- [ ] 2.5 Verify cooldowns, action gap, purchase timing, affordability and conservation.
- [ ] 2.6 Explain deterministic upfront purchase versus simulated purchase-action gap.
- [ ] 2.7 Verify means, rounding, P10/P90 (outcome quantiles, not confidence interval of mean).
- [ ] 2.8 Expose hits-first, coins-second, shorter-sequence tie-break and next-known-offer limits.
Gate: reproducible calculations, explicit assumptions and bounded workload.

## 3. Economy features (subject to feasibility)
- [ ] 3.1 Objective selection: hits, coins, trade-offs.
- [ ] 3.2 Configurable analysis horizon with bounded computation.
- [ ] 3.3 Payback estimates; distinguish approximation, nonpayback and horizon effects.
- [ ] 3.4 Compare strategy uncertainty and baseline.
- [ ] 3.5 Timing usability, +/-5 or supported controls, observed vs assumed timing, evaluate persistence.
- [ ] 3.6 Shop relative effects and total current offer costs; individual vs combined affordability.
- [ ] 3.7 Quote age and catalog coverage; label target levels and unknowns.
- [ ] 3.8 Investigate multi-level plans only for validated known offers; no invented prices.
Gate: correct results, cache keys include all parameters, no outgoing gameplay actions.

## 4. History and statistics
- [ ] 4.1 Archive filters: all / activity / throws; preserve zero-throw collect/purchase segments.
- [ ] 4.2 Saved segment accuracy and useful fields; undefined for zero throws.
- [ ] 4.3 Compact active/empty segment UI; distinguish idle observation span from play time.
- [ ] 4.4 Remove repeated journal counts without conflating cumulative and retained totals after eviction.
- [ ] 4.5 Event journal filters (all, throws, collects, purchases, stats).
- [ ] 4.6 Clarify boundaries, event colors, incomplete observation vs retention and export scope.
- [ ] 4.7 Personal rank title, last/best/worst observed rank.
- [ ] 4.8 Rank changes and period filters; no inferred continuous rank.
- [ ] 4.9 Compact actual leaderboard window; exact receipt/baseline metadata remains accessible; public positions are not player trajectories.
- [ ] 4.10 Pagination/filter reset, boundary controls, account scopes and full retained exports.
Gate: presentation filters never modify history; no false freshness or identity claims.

## 5. Charts
- [ ] 5.1 Reinspect pinned SDK/GPUI primitives and host behavior.
- [ ] 5.2 Evaluate tile size, text and alternatives; fixed 20px icons, 1024 SVG registry limit and blank dev.36 PNG are prior evidence, not reasons to retry blindly.
- [ ] 5.3 Balance history size, axes, elapsed-time scale, segment gaps/singletons.
- [ ] 5.4 Trends readability, common scale, chart scope and flat series.
- [ ] 5.5 Optional combined positional comparison chart if supported.
- [ ] 5.6 Personal rank chart with inverted axis and observed points.
- [ ] 5.7 P10–P90 distribution display.
- [ ] 5.8 Wilson interval visualization with sample sizes and independent-throw caveat; no fairness claims.
- [ ] 5.9 Unified Wide / Compact / Text controls; evaluate font suitability.
- [ ] 5.10 Test seams, clipping, scales, narrow windows, redraw cost and registry growth.
Gate: truthful and readable charts in actual Phoenix, or documented fallback.

## 6. Design system
- [ ] 6.1 Vertical rhythm, header spacing, avoid redundant top gaps where host permits.
- [ ] 6.2 Consistent headings, metrics and dividers.
- [ ] 6.3 Distinguish category/view/time navigation; preserve fixed tabs.
- [ ] 6.4 Semantic colors for positive/negative/unknown values and event kinds.
- [ ] 6.5 Progress and relative score indicators within bounded asset palette.
- [ ] 6.6 Tables and numeric alignment.
- [ ] 6.7 Locale-aware numbers/dates/units, zero delta, compact receipt timestamps with UTC clarity.
- [ ] 6.8 User-facing empty states and terminology (times hit by others, throws recorded).
- [ ] 6.9 Compact explanations with methodology details available; keep safety-critical caveats visible.
- [ ] 6.10 Normal/narrow/short layouts and wrapping; host header/Close may be outside plugin control.
Gate: consistent screens and usable navigation, no hidden necessary context.

## 7. Diagnostics and settings
- [ ] 7.1 Compact Runtime/Parser/Message updates/owner checks; label dedup count and last result.
- [ ] 7.2 Collapsible technical details and copy scope.
- [ ] 7.3 Storage fill, retention/eviction and shared-record semantics.
- [ ] 7.4 Preserve loaded/queued/unknown distinction; no false disk acknowledgment.
- [ ] 7.5 Settings design with supported controls, explicit current vs desired registration state.
- [ ] 7.6 Composer/shortcut presets, retry, registration and stale callbacks.
- [ ] 7.7 Preference persistence/reset; history untouched; shortcut interception remains opt-in after reload.
- [ ] 7.8 Redacted diagnostic copy, canonical exports and no IDs/raw messages/paths.
Gate: predictable settings and honest diagnostics.

## 8. Localization, accessibility and animation
- [ ] 8.1 Audit English text.
- [ ] 8.2 Audit Russian terminology.
- [ ] 8.3 Dynamic text, plurals, numbers and dates; canonical parser/export tokens unchanged.
- [ ] 8.4 Long labels/wrapping and language redraw across screens.
- [ ] 8.5 Contrast, readable state indicators, not color-only.
- [ ] 8.6 Inspect isolated dev.34 animation experiment for intermediate-frame visibility and cost.
- [ ] 8.7 Integrate only supported, useful animations or explicitly defer.
Gate: both locales verified; animations optional, no stability regression.

## 9. Performance and architecture
- [ ] 9.1 Allocations and copying audit.
- [ ] 9.2 Serialization cost at expanded limits.
- [ ] 9.3 Cache invalidation and repeated computation.
- [ ] 9.4 Simulation workload and latency.
- [ ] 9.5 Chart workload and SVG registry.
- [ ] 9.6 Repeated panel open/close, idle memory, redraw.
- [ ] 9.7 Repeat native median/p95 benchmarks with documented machine/compiler/fixtures.
- [ ] 9.8 Measure real Phoenix/WASM behavior separately from native.
- [ ] 9.9 Targeted code structure review; defer broad lib.rs split until stabilization.
Gate: documented measurements and bounded resource use; no unsupported leak-free claim.

## 10. Regression and integration
- [ ] 10.1 Full native tests.
- [ ] 10.2 Clean pinned SDK build (native tests do not compile host UI glue).
- [ ] 10.3 Non-destructive upgrade and v3 history continuity, absence of temporary cleanup.
- [ ] 10.4 All screens, scrolling, filters, controls and paging.
- [ ] 10.5 Manual stats/collect/hit/miss/upgrade observation.
- [ ] 10.6 Cooldown, empty, foreign stats, stale recovery.
- [ ] 10.7 Partial/delayed/duplicate response fixtures and clock rollback.
- [ ] 10.8 Account epoch, old dialogs, stale UI events; document host limitations.
- [ ] 10.9 Normal restart, fresh self stats, no restored live state, preserved preference/history.
- [ ] 10.10 Full JSON/CSV/diagnostic export and model/timing invariants.
- [ ] 10.11 EN/RU normal/narrow UI, charts and empty states.
- [ ] 10.12 Retention stress and repeated use; do not induce live corruption/crashes.
Gate: release checklist evidence updated, unresolved limitations documented.

## 11. RC and release
- [ ] 11.1 Final review and self-review; independent review only if actually available.
- [ ] 11.2 Grants, privacy, dependency and scope review.
- [ ] 11.3 Metadata, version, component size and SHA-256.
- [ ] 11.4 README, CHANGELOG, release notes and documentation.
- [ ] 11.5 Known limitations and rollback instructions.
- [ ] 11.6 Build release candidate.
- [ ] 11.7 Final Phoenix validation and explicit accepted deferrals.
- [ ] 11.8 Publish only after explicit user approval.
Historical gate at the dev.43 planning stage: no unresolved blockers, approved release; v2.0.0 remained stable at that time.

## Working method
One coherent block at a time: inspect -> research -> implement -> tests -> self-review -> fix -> commit -> update evidence -> targeted build/host validation. Do not equate implementation with test completion. Recheck main before each change, keep automation branch and user-local files untouched. Do not accumulate many unverified builds.

- dev.18: H04 overlap corrected in sampled host layouts H05–H16; CI #98 passed 252 tests, both benchmarks and WASM.
- dev.19: targeted presentation polish; CI #99 passed 252 tests and H17 sampled English smoke passed. Feature development complete for this release; exact final binary, notices and publication gates remain open. See RELEASE_VALIDATION.md.

### R3 dev.21 — scenario interaction

Typed selected scenario values, same-account/epoch/section retention, local component updates, scoped events and native footer candidate implemented; all model settings commit together on Apply. Existing explicit calculation and budget gates remain. CI and combined R2/R3 host acceptance pending. All 13 researched capabilities are tracked in the temporary working audit; R4–R7 and later adoption stages retain their scope and compatibility gates.

R4 dev.22: shared Overview/Shop upgrade summary, direct KPI row, compact segment, offer-first Shop with remaining estimate preserved, compact Catalog cells and grouped model display figures. dev.21 CI #160 passed (269 native / 12 manifest tests); R2–R4 host acceptance pending. No changes to models or persistence.

R5 dev.23: visible actual coverage, compact three-column score table, clarified position-score changes/historical personal ranks, grouped scales and bounded SVG trend candidate (581 maximum unique bodies; Text fallback). dev.22 CI #161 passed; combined host acceptance pending. T12 is implemented for Trends only; Session balance migration and measured quality remain open.

R6 dev.24: compact segments/archive/journal, grouped exact wide flow values and Session UTC/local receipt display (T10, existing local-offset API). Raw data, filters, pagination, exports and balance chart behavior retained. dev.23 CI #162 passed (273 native / 12 manifest); paired synthetic trend generation ~6.24× Compact and ~6.39× Wide, not a UI speedup. Host R2–R6 pending.

R7 dev.25: concise Status/storage, results-first Performance, native settings page and validated custom shortcut using existing settings text + add-shortcut (T07). Legacy UI preferences preserved; native key assignment remains explicit, focused-client and host-capability dependent. No SDK bump; native key capture on newer SDK still open. dev.24 CI #163 passed; dev.25 CI/host acceptance pending.

R8 dev.26: dev.25 CI #164 passed 276 native tests and 12 manifest tests; source review corrects prerelease diagnostic identity and protects uncertain first UI preference writes. Combined host protocol in REDESIGN_WORKING_NOTES.md. Actual Phoenix acceptance remains open; no stable release.

R8.1 dev.27: correct Scores cell composition using the Session dense-cell helper; compact two-column SVG trends, readable observation context, personal rank labeling and shared distinct/grouped pagination. CI and targeted Phoenix acceptance pending. R8.2 Planner/Endgame and R8.3 shared polish remain next.

R8.2 dev.28: state-dependent Apply footer (dirty only), explicit clean body calculation and guarded disabled dirty actions, compact status and MAX Planner results, results-first Endgame. dev.27 CI #166 passed; dynamic footer, scenario interactions and layout require real host acceptance. No model or SDK changes.

R8.3 dev.29: shared KPI hierarchy, compact verified MAX summary, signed flow and actual chart dates, explicit observation-order balance axis, top diagnostic actions and concise settings/status. dev.28 CI #167 passed; targeted R8.4 and performance comparison remain. No release or storage schema change.
