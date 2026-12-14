# Snowball Lab — historical refactoring and performance audit

**Archive, not an active task queue.** Earlier proposals, source inventories and measurements are retained below at their original baselines. Current dev.35 architecture is in [ARCHITECTURE.md](../ARCHITECTURE.md); active acceptance is in [NEXT.md](NEXT.md). Do not restart decomposition or historical performance gates solely because they appear below.

Date: 2026-12-07. Baseline: [dff5d1c](https://github.com/01M/snowball-lab/tree/dff5d1cdd55ce9780ee1d8fcad173eac9dbbc694), candidate 2.2.1-dev.1. Stable v2.2.0 is unchanged. This is a static source review and prioritization, not exhaustive profiling or a guarantee of no defects. Do not prepare a stable release as part of this work.

## Baseline inventory

19 Rust source files in wasm/src, 10,672 physical lines including tests, comments and blanks. 252 native tests; 12 embedded-manifest tests; 12 independent release-tooling tests previously passed. Active Rust, benchmarks, PowerShell build, Python tooling and four workflow files total 11,900 lines (excluding Cargo metadata, issue templates, legacy experiments, JS and automation branch). Root and WASM Markdown documentation: 2,464 lines. lib.rs: 2,970 lines (27.8% of Rust). Terminal test modules and test harness form a substantial part of this count; lines are not a performance metric.

## Baseline measurements

[CI #108](https://github.com/01M/snowball-lab/actions/runs/47852934852), job 146746129971, source 90f84af9dfaa9ea5507bfcdd78d384cc28ba3281, Windows runner, pinned SDK 9823d96, Rust nightly-2026-11-20, optimized native synthetic fixtures. 252/252 native tests, 12/12 manifest tests, both benchmark suites and actual embedded metadata passed. WASM 398900 bytes, SHA-256 7afda153b5e8a6e66f568b6653f614a371250c3e307e1a5bc8ada9222ffa886a. Candidate host screenshots confirm desktop badge removed, metadata and Gateway grant; maintainer reports history retained and normal operation. No independent exact local hash, host version or exhaustive restart test established.

| Native operation | Median ms | P95 ms |
| --- | ---: | ---: |
| Board encode 2048 | 1.0134 | 1.4605 |
| Board decode 2048 | 0.9800 | 1.0510 |
| Archive encode 256 | 0.2153 | 0.2451 |
| Archive decode 256 | 0.2104 | 0.2621 |
| Journal encode 1024 | 0.4342 | 0.6207 |
| Journal decode 1024 | 0.4380 | 0.4835 |
| History encode 40+128 | 0.0296 | 0.0316 |
| History decode 40+128 | 0.0291 | 0.0294 |
| Journal JSON export | 0.4428 | 0.4770 |
| Journal CSV export | 0.2496 | 0.2685 |
| Five trend paths Compact | 1.2290 | 1.5091 |
| Five trend paths Wide | 1.9097 | 1.9285 |
| Balance tiles Compact | 0.2962 | 0.3306 |
| Balance tiles Wide | 0.5295 | 0.5666 |
| Simulation uncached | 7.6544 | 14.0068 |
| Simulation same cache | 0.0002 | 0.0003 |
| Simulation one changed interval | 3.5943 | 3.7678 |

Encoded fixture bytes: board 213020, archive 28190, journal 73502, history 7206. Fastest MAX, initial levels 0/0/0/0, AnySpace: 15m/5s 3.4938 ms median (431304 actions); 1h/5s 20.8066 ms (2110709 actions); 12h/3s 31.7638 ms (4290143 actions). These are native timings, not guest/host FPS or memory. Compare repeated paired runs on the same machine before asserting a speedup; CI runner variance is expected.

## Review inventory and priorities

| Module | Lines | Finding / decision |
| --- | ---: | --- |
| lib.rs | 2970 | Split host glue, state, persistence, observer and UI; duplicate shop embed search and update JSON extraction; archive/quote/rank copies; repeated storage guards; no unmeasured blanket rewrite. |
| locale.rs | 1137 | Preserve canonical strings and Russian/English coverage; improve organization later, no translation changes in mechanical moves. |
| core.rs | 885 | Preserve ordering, ownership, deduplication and recovery; bounded seen map; small TrackerView does not copy map. |
| planner.rs | 733 | Existing snapshot/revalidation and cache work well; keep keys, limits, stale/frozen semantics. |
| journal.rs | 713 | Full encoding on accepted event; duplicate numeric parser; bounded retention and cumulative totals; consider repeated scans and allocation only with evidence. |
| progression.rs | 624 | Shared scheduler; preserve RNG, tie break, deadline and purchase order; no algorithm changes initially. |
| ui_state.rs | 558 | Already host-independent; preserve page recovery/account epoch/persistence guards. |
| endgame.rs | 553 | Preserve observed eligibility, gap and retention checks, reference projection. |
| optimizer.rs | 496 | Bounded candidate search; plan allocations are a possible later measured improvement. |
| board.rs | 404 | Shared numeric decoder candidate; dense-interior thinning is intentional, not FIFO; chart tile construction cost. |
| catalog.rs | 401 | No identified immediate issue; preserve source/conflict checks. |
| economy.rs | 292 | Legacy cached simulation; keep differential tests and seeds. |
| forecast.rs | 234 | No identified immediate issue; preserve censoring, sample count and paired payback. |
| performance.rs | 196 | Consider opt-in observer/storage measurement, distinguish guest from host. |
| history.rs | 190 | Shared numeric parser; rank/storage guards, bounded data. |
| archive.rs | 155 | Shared numeric parser; avoid whole-archive copy only when safe with host borrows. |
| chart_text.rs | 76 | Bounded text renderer; leave initially. |
| storage_codec.rs | 38 | Existing byte-compatible encoder; consolidate numeric array parsing before performance changes. |
| tests.rs | 17 | Native harness excludes host-dependent lib.rs; broaden differential tests and preserve host smoke for host changes. |

## Staged approach

1. Preserve baseline, add comparative regression tests. First low-risk change: common numeric parser with original per-format byte/token caps, checksum/schema/account/record validation untouched. Compare old/new parser across valid, malformed and boundary inputs. Existing full-capacity, corrupt-data and v3/v4 tests must pass.
2. Remove duplicate Upgrade Shop lookup and carefully reuse JSON fields, preserving routing/ownership/partial update semantics. Treat host-dependent changes separately; verify actual WASM and minimal host smoke.
3. Mechanically extract lib.rs modules in small commits: UI primitives first, screen modules next, navigation/lifecycle, persistence/observer/state last. Tentative structure: runtime_state.rs, observer.rs, persistence.rs, ui/{components,navigation,overview,leaderboard,session,economy,planner,endgame,diagnostics,settings}. Keep imports/visibility and macro/Hook ordering; update build/locale test paths where required. No logic change in move-only commits.
4. Measure full persistence serialization, host JSON calls, repeated rendering and archive copies. Optimize demonstrated costs first. Keep write frequency and exact stored format unless separately approved; do not remove uncertain-first-write guards. FIFO Vec::remove(0) is bounded; do not migrate to deque just to reduce asymptotic complexity. No board retention changes.
5. Consider optimizer allocations only if worthwhile. Same plan, action counts, scores, seeds, holdout and deterministic ordering required. Keep historical artifacts and tests.
6. Compare native fixtures, exact WASM size/manifest, opt-in guest measurements and focused host checks. Do not claim real CPU/RAM/frame improvements from native CI alone.

## Non-regression contract

No new permissions or outgoing game actions. Preserve identity, storage keys, schemas, checksums, serialization bytes, limits, cumulative totals, data protection and account isolation. Preserve message order, duplicate and edit handling, channel filters, response ownership and evidence freshness. Preserve all UI controls/Hook order, EN/RU labels, chart modes, fallback behavior and navigation. Deterministic model outputs and work budgets unchanged unless a separately approved behavior change. Each candidate gets a distinct development version when runtime code changes. Keep stable tag/assets/distribution untouched; no release prep without maintainer approval. Native tests do not independently prove host behavior.

## Work log

Baseline audit recorded; implementation changes follow separately.

### Step 1 — shared numeric parser (2.2.1-dev.2)

Consolidated only the decimal-array token loop in archive, board, history and journal into storage_codec::decode_numbers. Individual raw byte/account gates, exact token limits (including checksum), all checksums/schema/row/order validation and encoders are unchanged. Mechanical check: post-token-parsing tails match old source exactly in all four files. Added five tests including deterministic mutation comparison with the frozen original parser. Candidate CI pending; no performance gain asserted. No host routing, UI, SDK, retention, storage frequency or stable distribution changes. Dev version bumped to distinguish artifacts. Next step after CI: examine duplicate shop embed lookup separately.

#### Step 1 evidence — CI #109, 2026-12-07

[CI #109](https://github.com/01M/snowball-lab/actions/runs/47857988970), source 05cfb3ca3e22edaa1bedf04976b0097a7c59b311, job 146764055578: 257/257 native tests (1.75s), all five new numeric parser tests, including 75,264 differential comparisons (256 inputs × 49 cases × 6 caps), 12/12 manifest tests and both benchmark suites passed. No compiler warnings found in retrieved log. WASM 398134 bytes (766 fewer than dev.1), SHA-256 a8cca6c98d8b452794979d30b2b30ce4d891e7ec896b99fc411c177f7520c5b7; [artifact](https://github.com/01M/snowball-lab/actions/runs/47857988970/artifacts/16076901762), ZIP digest 1a5e7d79fdf0cb1ea2c0be01b8cb6be432071ed6b2c14cb92b4b7dd536e1abe1. Same fixture lengths (213020/28190/73502/7206 bytes), full object roundtrips passed. No claim of identical entire fixture bytes across CI based solely on lengths. Native Fastest MAX actions for the three baseline cases remain 431304/2110709/4290143.

| Operation | dev.2 median ms | dev.2 P95 ms |
| --- | ---: | ---: |
| Board encode | 0.7018 | 0.7836 |
| Board decode | 0.8043 | 0.8326 |
| Archive encode | 0.1691 | 0.2462 |
| Archive decode | 0.1707 | 0.1956 |
| Journal encode | 0.3092 | 0.4956 |
| Journal decode | 0.3148 | 0.3306 |
| History encode | 0.0218 | 0.0256 |
| History decode | 0.0243 | 0.0248 |
| Journal JSON export | 0.3649 | 0.3947 |
| Journal CSV export | 0.2978 | 0.3131 |
| Five trend paths Compact | 0.9334 | 0.9618 |
| Five trend paths Wide | 1.4371 | 1.4788 |
| Balance tiles Compact | 0.2151 | 0.2458 |
| Balance tiles Wide | 0.3993 | 0.4290 |
| Simulation uncached | 6.3372 | 6.6433 |
| Simulation same cache | 0.0002 | 0.0003 |
| Simulation one changed interval | 3.0214 | 3.0846 |

Unchanged operations also ran faster (CSV export slower); different runners and timing variance preclude attributing improvement to this patch. Host smoke not independently established for dev.2. Stable v2.2.0 and distribution unchanged.

### Step 2a — single shop lookup (2.2.1-dev.3)

In response(), the upgrade arm now binds the first matching shop embed once and falls back to the same content parser if absent. Existing embed selector is unchanged (first title containing Upgrade Shop), as are the stats arm, shop field/footer parsing, invalid-shop result and fallback. Removes an unnecessary repeat host lookup and expect; no asserted measured speedup. Mechanical check of the source after response() up to the plugin macro confirms other routing/UI functions unchanged. Native tests exercise the pure parsers but not this host-dependent branch. CI pending. Focused host smoke: fresh self /stats, /upgrade shop response, normal no-shop reply if naturally available, observed history intact. No purchase necessary, do not manufacture a refusal. No changes to gate_update(), account/owner checks, storage or UI. Dev version bumped; no stable release preparation.

#### Step 2a evidence — CI #110, 2026-12-07

[CI #110](https://github.com/01M/snowball-lab/actions/runs/47861771188), source 1bdf67463e264b1b00d8c323ad2976d3ba405c89, job 146777460232: 257/257 native tests (1.80s), 12/12 manifest tests and both benchmarks passed; no compiler warnings found in retrieved log. WASM 398065 bytes (-69 vs dev.2, -835 vs dev.1), SHA-256 6dded14e3447dcc4d3bd4462ebb99819897d8645f0be40dbbd72e47db749d178; [artifact](https://github.com/01M/snowball-lab/actions/runs/47861771188/artifacts/16077108915), ZIP digest 65e04e789e43ec399df9e76a5c7821fe84eba5928d445ade9b2671f30a99f8ea. Fixture lengths and roundtrips unchanged; baseline Fastest MAX action counts unchanged. Native median/P95 ms: board decode 0.8048/1.1666, journal decode 0.3124/0.3365, archive decode 0.1712/0.1835, history decode 0.0241/0.0242. No native timing measures host lookup. Targeted host smoke has not been reported for dev.3; accumulate it with the next Gateway candidate rather than claiming pass or demanding repeated installation. Stable v2.2.0 unchanged.

### Step 2b — testable update predicate (2.2.1-dev.4)

Extract MESSAGE_UPDATE command/body/context classification into core::UpdateFacts::decision, reusing classify_update. Early invalid-ID/unknown non-bot rejection, host metadata selection, caller and nonzero key extraction, body presence, decision counters, stale-state invalidation, and downstream observe remain unchanged. The content resource's text is obtained once for both presence and nonempty checks. Empty text is still eligible for collect/throw, upgrade requires nonempty text or embed presence, and public leaderboard needs no caller/key but must be unknown and non-ephemeral. No metadata sharing between gate and observer yet: defer until this comparison passes. Two tests: 7 command variants × 6 flag variants × 256 boolean combinations = 10752 comparisons against frozen predicate, plus direct boundary assertions. Mechanically verified the decision-action branches through the plugin macro are identical. These tests cover the pure predicate, not actual WIT resource extraction. Candidate CI pending; no measured speedup claimed. Focused combined host smoke for 2a/2b after a suitable candidate. No SDK, UI, storage or model changes; stable untouched.

#### Step 2b evidence — CI #111, 2026-12-07

[CI #111](https://github.com/01M/snowball-lab/actions/runs/47879982581), source bb9204a82a3e1f93e82d96f042570a993259a31d, job 146841784695: 259/259 native tests (1.36s), 10,752-case routing matrix and boundary test passed; 12/12 manifest tests and both benchmarks passed. No compiler warnings found in retrieved log. WASM 397944 bytes (-121 vs dev.3, -956 vs dev.1), SHA-256 936235fb7d7255b3e8f102eade2f2316944992d2c4a6655bd31bfb4991d94dae; [artifact](https://github.com/01M/snowball-lab/actions/runs/47879982581/artifacts/16086938389), ZIP digest 240188d8154b43aefd70d417ff76f14f680076bddca200ce1d3386ec0172c526. Fixture lengths and roundtrips unchanged; all three baseline Fastest MAX action counts unchanged. Native median/P95 ms: board decode 0.6079/0.6358, journal decode 0.2362/0.3621, archive decode 0.1310/0.1424, history decode 0.0188/0.0193. Unrelated paths also vary; no measured host speedup established. Combined host verification pending. Stable v2.2.0 and distribution unchanged.

### Step 2c — reuse routed metadata (2.2.1-dev.5)

Reviewed pinned upstream [JSON WIT](https://github.com/sunbird-tools/sunbird/blob/9823d96a4de863cc1286d87a01cf9675004e53af/wit/json.wit), [host JSON implementation](https://github.com/sunbird-tools/sunbird/blob/9823d96a4de863cc1286d87a01cf9675004e53af/crates/runtime/src/wasm/json.rs) and [Gateway WIT](https://github.com/sunbird-tools/sunbird/blob/9823d96a4de863cc1286d87a01cf9675004e53af/wit/gateway.wit): get returns a child resource, text returns an owned string; subscriber runs after Discord handler; observer does not mutate payload or await inside synchronous observe. Reuse resources only within the callback.

Extract select_interaction to core with lazy fallback and one primary name read. Preserve primary precedence on any textual name, including empty; absent/non-text falls back to legacy, whose metadata may exist without a name. Test all 25 combinations of absent/invalid/empty/stats/upgrade on primary and legacy against old selection, including actual callback counts. Gate still rejects invalid message ID and unknown non-bot before counting, uses the unchanged UpdateFacts predicate, updates counters and handles uncertain edits identically. Route returns selected meta, name, flags and identity; existing matrix additionally asserts Route implies bot author, present name/flags, and own caller/nonzero key for personal commands. Reuse on routed updates only. CREATE keeps early author rejection, normal flags and caller checks and missing interaction key fallback (present zero still passed to Tracker). Public leaderboard observer, independent stats-subject verification, response decoding and post-response code unchanged. Mechanical source check before gate and after response verifies other behavior untouched. No new SDK, storage, permissions, model or UI changes; version bumped. CI pending. Do not claim real host latency or full compatibility from pure tests. Combined host smoke of dev.5 after CI: self /stats, normal upgrade shop, ordinary gameplay event, leaderboard and history; no purchase required. No stable release preparation.

#### Step 2c evidence — CI #113, 2026-12-07

[CI #113](https://github.com/01M/snowball-lab/actions/runs/47900816580), manually dispatched on main after the automatic run did not appear; source 4092af5fa4326338ad2dd884f000ff288f66d8c5, job 146913865641: 260/260 native tests (1.26s), metadata selection test and both routing tests passed, including 25 selection combinations and 10,752 routing combinations. 12/12 manifest tests, both benchmark suites and component verification passed. No compiler warnings found in retrieved log. WASM 397986 bytes (+42 vs dev.4, -914 vs dev.1), SHA-256 a9c7cdd2bbbdcce47eb82388390bbf1aa73400cd2fa5ba0fb729db76226a7828; [artifact](https://github.com/01M/snowball-lab/actions/runs/47900816580/artifacts/16095188438), ZIP digest 07c269102d15c8734d16d5fbd473f820c45a4ddf7b5b8d0788bb3053b0a5ff4d. Actual manifest version 2.2.1-dev.5, author 01M, desktop, min-sunbird 0.6.9. Fixture lengths 213020/28190/73502/7206 bytes and full roundtrips unchanged; all three baseline Fastest MAX action counts unchanged (431304/2110709/4290143). Native median/P95 ms: board decode 0.5589/0.6230, journal decode 0.2155/0.3269, archive decode 0.1191/0.1441, history decode 0.0174/0.0180. No paired host measurements; do not attribute native timing variation to host metadata optimization. CI #112 belongs to experiment/automation and is unrelated. Cause of missing automatic CI for dev.5 not established. Stable v2.2.0 and distribution unchanged.

**Checkpoint before mechanical decomposition:** combined Phoenix smoke on the exact dev.5 artifact remains pending. Preserve existing storage, verify visible version, fresh self stats, shop response, normal accepted gameplay receipt, public leaderboard and retained history. On a maxed account, the valid all-maxed shop/response is sufficient; no purchase, forced refusal or artificial edit required. A naturally occurring update can be checked in diagnostics if available; ordinary smoke alone does not establish all host UPDATE paths. No new release or further runtime edits in this evidence commit.

#### Combined Gateway host checkpoint — 2026-12-08

Maintainer answered “Всё работает” after the dev.5 installation/smoke instructions (history retained, self /stats, /upgrade, normal gameplay and leaderboard). Record this as general maintainer-reported pass of the requested smoke; exact local SHA-256, Phoenix/Sunbird version, individual counters and screenshots were not supplied. All actual partial/edited MESSAGE_UPDATE combinations and a measured host speedup remain unverified. Proceed to mechanical UI decomposition; stable v2.2.0 untouched.

### Step 3a — shared UI components (2.2.1-dev.6)

Move 144 existing lines (two blocks, 29 functions/constants) from lib.rs into ui/components.rs and add ui/mod.rs. Only required crate-internal exports (25) gain visibility; four internal constants/helpers remain private. All moved function bodies and literals match the original byte-for-byte after removing the visibility prefix; inverse reconstruction of lib.rs restores the complete original byte-for-byte (reinstating the two blocks, old imports and version). lib.rs 2993 -> 2856 lines. No change to existing call sites, lf! macro definition, Hook discriminants/order, Page/state, host handler lifetimes, SDK or runtime rules. Verified build.ps1 recursively enumerates and copies source files and CI watches wasm/src/**, so no build workflow edits needed. locale.rs uses literal-label tests rather than include_str! against lib.rs; no translation tooling edits required for this move. Native harness does not compile host UI, so full WASM build required; no host layout or performance claim. CI pending. No new release preparation. Keep extraction stages separate from behavior/optimization changes.

#### Step 3a build correction — CI #127

[CI #127](https://github.com/01M/snowball-lab/actions/runs/47957537877), job 147111209288, source 9837acd0c11094ddab4efc20ffc84fbb2802f648: 260/260 native tests and both benchmark suites passed; WASM compilation failed with E0433 at ui/components.rs:4 (unresolved sunbird). Manifest/component verification and artifact upload skipped. The new child module must qualify bindings generated at crate root by the SDK plugin macro (confirmed pinned SDK macro calls wit_bindgen::generate! at invocation scope). Correct only the import to crate::sunbird::plugin; no helper body, version, runtime behavior or SDK change. Keep dev.6 because the failed candidate produced no artifact. Future extracted modules must import generated sunbird/exports bindings via crate::. Full WASM rebuild pending.

#### Step 3a evidence — CI #128, 2026-12-08

[CI #128](https://github.com/01M/snowball-lab/actions/runs/47958233786), source f4c705b0312dfb21e0b72aa97e40b3567e835f78, job 147113569482: 260/260 native tests (2.34s), 12/12 manifest tests, both benchmarks and component verification passed. No compiler warnings found in retrieved log. WASM 397986 bytes (same size as dev.5, different digest), SHA-256 c1bca34b7966d3c9ce40dad1161a20015f33d759512744cfe503e1f676d23821; [artifact](https://github.com/01M/snowball-lab/actions/runs/47958233786/artifacts/16122865646), ZIP digest 447575741030c339826b8b2bb3e03e563642c2917094996604c18eed400a537d. Fixture lengths and roundtrips unchanged, baseline Fastest MAX actions unchanged. Native median/P95 ms: board decode 0.9787/1.0166, archive decode 0.2036/0.2338, journal decode 0.3880/0.6539, history decode 0.0300/0.0307. Runner variation; no host performance claim. dev.6 host appearance not independently tested. Stable unchanged.

### Step 3b — leaderboard presentation (2.2.1-dev.7)

Extract 124 original lines: rank_history_view, personal_rank_view, board_methodology, board_view, retaining receipt_label at crate root because other screens use it. ui/leaderboard.rs uses explicit imports and crate::sunbird bindings; only board_view exported crate-internally. Inverse reconstruction matches the entire previous lib.rs byte-for-byte; extracted bodies unchanged except board_view visibility. lib.rs 2856 -> 2733 lines. Board metrics, pagination, state, observer, Rc ownership/borrow behavior, formatting, SVG and text fallback remain unchanged. No new native control use yet. CI pending; full WASM compilation required. Agreed five-stage SDK/native UI migration sequence and post-v0.8.0 upstream availability caveat recorded in ROADMAP.md. No version/pin update of Sunbird in this step.

#### Step 3b evidence — CI #131, 2026-12-08

[CI #131](https://github.com/01M/snowball-lab/actions/runs/48144881363), source 0c807fd9068fc319c945678505c51bb22f6e8bb2, job 147756053167: 260/260 native tests (1.25s), 12/12 manifest tests, both benchmarks and component verification passed; no compiler warnings found in retrieved log. WASM 397986 bytes (same size as dev.6), SHA-256 246d0da8ab3496b9812e8d02b880dc5bbcbeaab00fdf9171ba3e93a766af7eb4; [artifact](https://github.com/01M/snowball-lab/actions/runs/48144881363/artifacts/16207438515), ZIP digest be79de74e18f41f5dd882cd0ee8881ea8cafb13b644d1c8df17001b82183c430. Fixture lengths and baseline Fastest MAX actions unchanged. Native median/P95 ms: board decode 0.5515/0.5802, archive decode 0.1241/0.1316, journal decode 0.2257/0.2460, history decode 0.0174/0.0263. No host speedup inferred. dev.7 appearance not independently tested; combine screen smoke after further mechanical extraction.

### Step 3c — session presentation (2.2.1-dev.8)

Extract 259 original lines across journal, archive and Session review match arm to ui/session.rs. The four moved entry-point functions retain their exact bodies except crate visibility. The review arm is now session_review with borrowed Node, TrackerView, Stats and Option<&Archive>; its original inner closure and archive rendering sequence remain intact. Verified inverse reconstruction of both extracted bodies/review and entire previous lib.rs. Shared HistoryKind/pagination, journal filters/counts, state, account sync, export account/screen validation, historical snapshot selection, screen dispatch and observer unchanged. Explicit crate::sunbird imports, no SDK change. lib.rs 2733 -> 2475 lines; new module 279 lines. Native UI migration remains deferred until decomposition and separate SDK compatibility stage. Full WASM CI pending.

#### Step 3c build correction — CI #132

[CI #132](https://github.com/01M/snowball-lab/actions/runs/48145838617), source 3c9ae8df5aecff28e2aa7a022e5ae6db913ab65d, job 147759438304: 260/260 native tests (2.28s) and both benchmark stages passed, WASM build failed with E0382 at lib.rs:2051. Extracted session_review borrows TrackerView, but content previously moved Stats out of its state field. Borrow the existing snapshot with t.state.as_ref() instead; pass the resulting &Stats directly to overview_metrics, Shop::input and session_review. No additional clone, allocation, state change, or borrow of live TRACKER; TrackerView is already an owned snapshot. Only these four expressions within content change. Review/export bodies remain unchanged. Preserve dev.8 since no artifact was produced. Future screen extraction must check ownership of the entire view, not only mechanically compare bodies. Full WASM rebuild pending.

#### Step 3c evidence — CI #138, 2026-12-08 UTC

[CI #138](https://github.com/01M/snowball-lab/actions/runs/48185440266), source 6448febad1ed0b38166fec847c2c1c5b56a365b5, job 147899118577: 260/260 native tests (1.79s), 12/12 manifest tests, both benchmarks and component verification passed; no compiler warnings found in retrieved log. WASM 397917 bytes (-69 vs dev.7), SHA-256 35192cdfbb7ba652e637e5ae2078a35b2371bb16066a686828af14c8c7aadcb1; [artifact](https://github.com/01M/snowball-lab/actions/runs/48185440266/artifacts/16227453998), ZIP digest a0c23feebca88d0d91f6d9297a2dec6737b79d4602ec412395e24b48aea748b6. Fixture lengths 213020/28190/73502/7206 bytes and baseline Fastest MAX actions 431304/2110709/4290143 unchanged. Native median/P95 ms: board decode 0.8073/0.8843, archive decode 0.1719/0.1903, journal decode 0.3143/0.3370, history decode 0.0241/0.0247. No host performance claim. dev.8 host appearance and exports not independently tested; combine smoke after extraction.

### Step 3d — Economy, Planner and Endgame presentation (2.2.1-dev.9)

Partition the 902-line original economy block into contiguous, verified slices; keep 40 original lines for planner_context, perf_begin/end/task and planner_observe at crate root. Extract the remaining 862 lines into ui/economy/mod.rs, planner_ui.rs and endgame_ui.rs (346/413/151 physical lines including imports). Shared scenario controls and section guard stay together, used by both child modules; planner_reason is shared with Endgame. Export only economy_view, planner_button, planner_press and endgame_press to crate; sibling helpers are private or parent-visible. Explicit crate::sunbird imports, original Hook order, no new ownership boundaries or moved fields; every extracted function body unchanged except visibility. Entire previous lib.rs reconstructs byte-for-byte from slices and reversed import/version edits. All account guards, planner cache validation, bounded explicit calculations, reference/observed distinction, receipt spans, timings and UI labels remain as before. lib.rs 2475 -> 1614 lines. Native UI migration remains separate; no SDK bump, new grants, storage or release preparation. Full WASM build pending.

#### Step 3d evidence — CI #142, 2026-12-09 UTC

[CI #142](https://github.com/01M/snowball-lab/actions/runs/48200982620), source 54f12e451a5360de836eb1c78782b77080892dea, job 147952947027: 260/260 native tests (2.35s), 12/12 manifest tests, both benchmark suites and component verification passed; no compiler warnings found in retrieved log. WASM 397901 bytes (-16 vs dev.8), SHA-256 1c8f5889474bfb67c76015f2f17f21c581c875ff44fa3a118e7d84813644efbb; [artifact](https://github.com/01M/snowball-lab/actions/runs/48200982620/artifacts/16235082969), ZIP digest 9bbbd05673c774b131f588474cd147c984cc3ab509d23b7e814d52bf34f240ea. Fixture lengths and baseline Fastest MAX actions unchanged. Native median/P95 ms: board decode 0.9929/1.4859, archive decode 0.2049/0.2384, journal decode 0.3682/0.4053, history decode 0.0299/0.0313. No host speedup inferred. dev.9 runtime UI not independently tested.

### Step 3e — overview and diagnostics (2.2.1-dev.10)

Extract 304 original lines across Overview metrics/receipt helpers and match arm, and Diagnostics views/export/probe handler into ui/overview.rs and ui/diagnostics.rs. Shared freshness details remain accessible to Diagnostics. Overview arm receives existing borrowed TrackerView/Stats; no new clone or move. Inverse reconstruction verifies the original arm and entire lib.rs; moved bodies identical except visibility. Shared content routing, historical state selection, stale warnings, preference handlers, account guard, redacted report fields, timing and probe behavior, Hook order and SDK unchanged. lib.rs 1614 -> 1309 lines. Full WASM CI pending. No new release preparation.

#### Step 3e evidence — CI #143, 2026-12-09 UTC

[CI #143](https://github.com/01M/snowball-lab/actions/runs/48201862853), source e6d05cbaeecfdc9f3a7245f870ef05a1f72daecf, job 147955924624: 260/260 native tests (2.33s), 12/12 manifest tests, both benchmarks and component verification passed; no compiler warnings found in retrieved log. WASM 397748 bytes (-153 vs dev.9), SHA-256 0ab739b05577f2068d2812debf7c2c8c739dccf703ea23529a6e88dd5edb7126; [artifact](https://github.com/01M/snowball-lab/actions/runs/48201862853/artifacts/16237147120), ZIP digest ee6f8f8640194a371179a84411158c6bf8322a184eab012d85513b81000f5ba8. Fixture lengths 213020/28190/73502/7206 bytes and baseline Fastest MAX actions 431304/2110709/4290143 unchanged. Native median/P95 ms: board decode 0.9949/1.0332, archive decode 0.2041/0.2310, journal decode 0.3661/0.4102, history decode 0.0300/0.0367. No host speedup inferred. dev.10 host acceptance not independently tested.

### Step 3f — observer and persistence integration (2.2.1-dev.11)

Extract 473 original lines into observer.rs (295 lines including imports) and persistence.rs (227 lines including imports). Observer retains the existing public-board acceptance/write transaction intact, calling persistence for rank corrections and personal observation saves; no separate redesign of storage transactions. Account reset order, storage keys, original preservation checks, receipt boundaries, public/private routing, parser, cache invalidation and logging unchanged. Reconstruct entire previous lib.rs byte-for-byte; extracted bodies identical except visibility. No extra copies, state ownership changes or new grants. Root retains shared thread-local state, plugin macro and subscription registration, UI shell/dispatch, preference and shortcut lifecycles, and planner context/measurement coordination. lib.rs 1309 -> 840 lines. This is a practical stopping point for structural extraction, not a LOC target. Final structural CI and combined host smoke pending before selecting an SDK revision. Stable unchanged.

#### Step 3f evidence — CI #149, 2026-12-09 UTC

[CI #149](https://github.com/01M/snowball-lab/actions/runs/48247087351), source 75d84413893e47435472f35cb863e74d4424b1c6, job 148108130706: 260/260 native tests (1.21s), 12/12 manifest tests, both benchmark suites and component verification passed. No compiler warnings found in retrieved log. WASM 397745 bytes (-3 vs dev.10), SHA-256 cc9c111bc5a478d7d6c0d95a0b96f45a599a792105d3c2ce4607d96f1ee4052c; [artifact](https://github.com/01M/snowball-lab/actions/runs/48247087351/artifacts/16256504811), ZIP digest d01ab05b03279ca1e80051f61bd5bcfe7645e5f6f99132c78381ede30aa9a298. Synthetic fixture lengths 213020/28190/73502/7206 bytes and baseline Fastest MAX actions 431304/2110709/4290143 unchanged. Maintainer reported "Всё работает" on 2026-12-10 after requested combined host smoke (all screens, retained history, live stats, Planner and Endgame). General acceptance is user-reported; exact local digest, host versions, per-screen observations, account switch/reload, export and every partial UPDATE case were not independently recorded. This closes mechanical decomposition; stop further extraction solely for LOC. Root 2993 -> 840 lines (-71.9%) since dev.5, functionality moved rather than removed. No host speedup claimed. Continue separate SDK migration in SUNBIRD_INTEGRATION.md.
