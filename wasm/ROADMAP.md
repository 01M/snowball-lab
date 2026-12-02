# Snowball Lab — 2.1.0 master roadmap

Approved development direction, 2026-12-02. Baseline code: dev.43, db1ff2b8be5e9be3cb33218c4cc0dda3d1aab61a. SDK pin: 3c0869fec4353e1dd46355c78f9b515c9eb0ffda. Stable v2.1.0 was published on 2026-12-02; v2.0.0 remains available as a historical release.

This is the implementation backlog; [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md) remains the evidence ledger and release gate. Historical checkmarks apply only to the versions identified there. New features are proposals subject to feasibility, correctness and measured cost; explicitly document deferrals. Keep main observer-only and separate from automation experiments. Never delete existing history to pass a test, claim disk confirmation from a queued write, fabricate observations, or publish a stable release without explicit approval.

## Current release scope (simplified, user-approved)

The detailed sections below remain a technical reference, not a mandatory list of release features. Work in five cohesive blocks; avoid documentation-only micro-iterations.
1. Storage: expand journal/archive, preserve current data, test compatibility and cost.
2. Analytics: dev.45 source adds practical filters/rank summary/model explanation; synthetic JS sensitivity check complete, native/host validation pending. Keep more ambitious model features optional.
3. UI: dev.46 source implements targeted screenshot-driven polish, direct chart modes, compact summaries and diagnostics; native/host verification pending. Defer speculative renderer, full animation and further features.
4. Validation: dev.47 native/build/benchmark, normal upgrade/restart, sampled filters and RU Overview passed. Dev.48 Text charts and first-page pagination confirmed on updated host. Dev.49 restores Wide SVG Trends and separates chart choices on user feedback; final corrected build passed and user confirmed it works. Remaining rare-state checks are documented, not claimed passed.
5. Release: final 2.1.0 source and documentation prepared; native suite and corrected WASM build passed, user confirms final version works; public release notes agreed and binary digest independently verified. Publication verified: v2.1.0 is the latest stable release, with both assets and matching digests. Development of 2.1.0 is closed. Detailed deferred features and historical evidence are not new release requirements.

Defer multi-level economy, optional optimization objectives/horizons, ambitious animation/renderer work and broad refactors unless cheap and demonstrably useful. Retain the release evidence gates. Existing data and observer-only scope are non-negotiable.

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
Gate: no unresolved blockers, approved release; stable v2.0.0 remains unchanged until then.

## Working method
One coherent block at a time: inspect -> research -> implement -> tests -> self-review -> fix -> commit -> update evidence -> targeted build/host validation. Do not equate implementation with test completion. Recheck main before each change, keep automation branch and user-local files untouched. Do not accumulate many unverified builds.
