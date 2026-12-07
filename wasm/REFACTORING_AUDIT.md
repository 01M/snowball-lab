# Snowball Lab — refactoring and performance audit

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
