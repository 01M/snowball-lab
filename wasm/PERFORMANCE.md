# Performance validation and measurement protocol

Storage limits and the legacy one-step model contract remain unchanged from v2.1.2. dev.35 shares the scheduler and RNG without changing model contracts. Current candidate and active host gates: [NEXT.md](NEXT.md).

## Latest accepted measurements (dev.30, not dev.35)

Host reported by Diagnostics: 2026.12.13.2208-6e2a14fcb-pre.1797199733. Guest clock is host.now Unix milliseconds (nonmonotonic; zero below resolution). No reversed samples reported.

| Probe | Samples | Mean ms | Max ms |
| --- | ---: | ---: | ---: |
| Economy tree construction | 5 | 0.60 | 1 |
| Endgame projection | 5 | below resolution | 0 |
| Strategy 1h | 3 | 47.67 | 48 |
| Strategy 12h | 3 | 59.67 | 60 |
| Cached batch (1,000 requests) | 6 | 0.33 | 1 |
| Fixed-plan MAX 12h | 3 | 14.67 | 15 |
| Shovel payback 12h | 3 | 9.00 | 9 |

Endgame comparison: zero successful samples and five unsuccessful (reason not independently established). This does not by itself establish a computation fault. These are aggregate guest timings, not p95, UI paint or process-wide timings. Earlier dev.18 timing used a different host; no controlled speedup claim.

Preliminary Windows Discord process samples (PID 8436, crash handler excluded): baseline 273.56 / 439.38 MiB private/working set; after ten Overview cycles 277.75 / 441.79; after ten Trends cycles 281.44 / 442.57. Total +7.88 / +3.19 MiB. No allocation attribution, matched baseline, or steady-state plateau; neither establishes nor excludes a leak. Extended memory testing explicitly declined by maintainer. See [historical working notes](REDESIGN_WORKING_NOTES.md) for original evidence.

**Disposition:** no measured guest bottleneck warrants optimization. dev.35 [CI #180](https://github.com/01M/snowball-lab/actions/runs/49243418155) passed both native benchmark suites. No new dev.35 Phoenix performance measurements or frame claims. The optional protocol below is for investigating actual regressions, not a standing requirement before each release.

## Static review

- Persistence is bounded: 2,048 public snapshots per category, 256 saved segments, 1,024 journal rows, 128 rank rows per category, up to 40 catalog offers, and 4,096 dedup entries. A full board write serializes 24,578 numeric payload fields plus checksum. The host queues writes; no disk acknowledgment. Retain immediate queueing rather than introducing a debounce that could lose additional observations.
- Full retained boards are shared by Rc for view rendering. Archive clone is at most 256 rows; rank lists may be cloned before pagination, and displayed pages contain at most ten rows. No full tracker dedup map cloned for display.
- Wide charts have 36 SVG icons per plot, 180 for five leaderboard plots versus 60 in compact mode. This is a node count, not measured memory or GPU cost. Integer disjoint rejection avoids unnecessary floating-point clipping but leaves the same output geometry. The host still renders each tile. dev.23 Trends bounds asset identity to 581 possible bodies; the native benchmark reports both historical exact paths and bounded trends on the same fixture. Quantization/complex masks change geometry, so do not equate the new renderer's CPU timing with identical visual quality. Host memory/paint acceptance remains separate.
- Simulation uses 65 candidate sequences for four offers, 16 screening and 64 held-out runs for selected and baseline sequences per scenario. The cache holds only one complete input and three scenarios. Repeated validated identical offers need not invalidate the cache; actual changed inputs miss. No changes to trials, seeds, or selection rules.
- Page and Composer handles are owned resources; dev.35 delegates shortcut registration to native settings. Dropping handles, releasing native shortcuts and detaching prior bodies are visible in source, not proof the host releases all resources. Do not claim leak-free behavior without measurement.

## Native measurement

From the repository root run `rustc +nightly-2026-11-20 --edition=2024 -O .\wasm\bench.rs -o $env:TEMP\snowball-native-bench.exe` and execute that binary (see README for guarded commands). Run three times with the same power state and idle background; retain output, compiler version, commit and CPU. Fixtures are synthetic, at the retained limits, validated by round-trip assertions. The 40-quote fixture stresses codec capacity, not actual observed game levels. Median and nearest-rank p95 represent single operations after three warmups; no performance acceptance threshold is assumed. Native timings are not WASM/host/disk timings.

## Phoenix measurement (manual, after build)

Use same host version, machine, channel and window size; no automated commands or input. Record exact plugin build/hash. Compare exact tagged builds only if feasible without changing or deleting history; otherwise document the difference in stored rows and test the current build alone.

1. With Phoenix normally restarted, close panel, wait for idle. Record Phoenix process private memory and working set (include relevant processes consistently), CPU and current Diagnostics.
2. Open/close panel manually 20 times on Overview. Repeat in groups of 10 on Leaderboard Trends (Wide and Compact) and Session Saved analytics. Record memory after each group with panel closed and after an idle period, not only peak. Record visible glitches/errors. Keep channel activity and other applications stable; note if they change.
3. For each chart size, record approximate open/redraw latency from screen recording if available; state method and resolution. Compare narrow and normal windows. Repeat a few times to distinguish cold and warm redraws.
4. Open Simulation with validated shop; repeat Refresh, change only interval A, open Simulation again. Compare Comparison and Simulation B/C outputs before/after. Record responsiveness and native benchmark output; do not infer host timings from it.
5. Check Diagnostics for errors and normal restart persistence. Growing working set alone is not proof of a leak; repeat cycles and compare private memory after idle. Do not force GC, delete cache, kill process or change settings merely to improve measurements.

Dev.33 synthetic optimized native measurements were executed and recorded in [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md), section 6 (one run, rustc 1.100.1). Full-record encoded sizes: board 213020 B, archive 3549 B, journal 9135 B, history 7206 B. These are fixture sizes, not host limits or disk durability. Dev.47 repeated the optimized native harness successfully (one run, 2026-12-02; compiler version not included in log). Full-record encoded sizes: board 213020 B, archive 28190 B, journal 73502 B, history 7206 B. Archive/journal increased capacity 8x; median encode/decode 0.1629/0.1485 ms and 0.2545/0.2719 ms respectively. Full simulation median/p95 5.2448/6.2390 ms; same cache 0.0002/0.0002 ms. See release checklist section 13 for full timings. No need for speculative optimization based on this native run. Controlled Phoenix performance measurements remain deferred; see [ROADMAP.md](ROADMAP.md).

## 2.2.0 planner integration measurements

Dev.7 adds a separate synthetic optimized native harness, compiled with the pinned Rust compiler in CI. From repository root: `rustc --edition=2024 -O ./wasm/bench_planner.rs -o <temporary executable>` and run it. Three cold explicit requests per task/case (median and maximum, not p95), exact cache reuse checks and 1,000 repeated cached requests. Cases include new account at 15m/1h/12h, intermediate, near MAX and MAX; all three objectives, selected-plan MAX forecast and one eligible shovel payback. MAX forecast timing excludes the prerequisite search. Action counts are reported; timings are not assertions. CI #87 passed 223/223 and optimized native harness. No WASM/host latency inference or automatic budget relaxation. See [PLANNER.md](PLANNER.md) for integration gates.

CI #87 (2026-12-04): new account 15m median 2.87–2.96 ms, 1h 12.63–15.88 ms, 12h 64.02–68.05 ms; largest measured cold run 74.6627 ms (11,762,915 actions). Intermediate 1h 1.46–2.00 ms; near MAX 12h 23.27–23.39 ms; MAX 12h 1.56–1.59 ms. MAX forecast median 0.11–5.33 ms, shovel payback 0.08–12.83 ms. Cached 1,000 calls 0.009–0.013 ms on synthetic native benchmark. Provisional dev.8 UI limit 8M conservative actions including holdout; no latency guarantee. Measure Phoenix explicitly, including longest permitted scenarios, before relaxing or finalizing this gate.

CI #88: 225/225, WASM 338,651 bytes (+6.74%). Repeated native action counts equal #87 for all scenarios; timings vary between runners, largest measured 89.7595 ms, new account 1h median 16.60–20.50 ms. Forecast median 0.14–6.42 ms, shovel payback 0.14–16.61 ms. No controlled latency regression claim. Dev.9 forecast and single payback maximum conservative actions 1,382,400 and 2,764,800, independently gated; host timings pending.

CI #89: 227/227, WASM 353,640 bytes. Repeated native action counts equal #87/#88; maximum measured cold run 61.8657 ms, new account 1h strategy medians 10.68–11.78 ms. MAX forecast median 0.09–4.41 ms, shovel payback 0.09–10.79 ms. Dev.10 Endgame redraw bound 21,600 projection + 1,800 comparison actions and 1,024 retained rows. Host measurements pending; no claim of measured latency.

CI #90: 229/229, WASM 371,276 bytes, zero WASM warnings. Native two unused-item warnings. New-account 1h search medians 12.54–16.82 ms; 12h max measured 74.8275 ms; action counts unchanged vs #87–89. Endgame host latency unmeasured. Audit gate coverage and required latency evidence: [ECONOMY_AUDIT.md](ECONOMY_AUDIT.md).

CI #91: 233/233, WASM 373,690 bytes, zero WASM warnings. Dev.12 keeps 8M action ceiling; tighter bound includes training and two held-out paths. Native harness now asserts actual work <= task bound, logs selected profile and includes 12h zero-start 3s/5s/60s. This is native evidence, not Phoenix latency. Historical benchmarks used original search; reduced-profile action counts intentionally change, so timing comparisons must identify profile. CI pending.

CI #92: 236/236, WASM 375,604 bytes, zero WASM warnings. Dev.13 adds a full-yield comparison benchmark at zero-start/3s/12h with the existing 8M guard. No new automatic heavy computation. Policy changes may alter action counts and timings; distinguish policy in benchmark output. Host latency pending.

CI #93: 243/243, WASM 377,868 bytes, zero WASM warnings. Dev.14 frozen MAX task retains existing forecast bound (1,382,400 actions maximum); no additional search or automatic computation. Host latency pending.

CI #94: 246/246, WASM 386,576 bytes, zero WASM warnings. Dev.15 layout-only changes preserve model work bounds. Host latency and real rendering remain unmeasured.

## dev.16 guest performance instrumentation (E08)

CI #95: 247/247, WASM 387,176 bytes, zero WASM warnings. The pinned SDK WIT provides host.now in Unix milliseconds, not a monotonic timer. Guest-side results include host calls inside the measured scope; no paint/layout completion signal. Clock rollback is discarded, zero means below resolution (not zero cost); forward jumps are indistinguishable. Averages are descriptive; no p95 from aggregate-only data. Timing includes two clock calls and measurement overhead, not separately subtracted. Failed/unavailable requests counted separately, not included in timing means; gateway revalidation including invalidation is completed work. Endgame comparison unavailable is counted unsuccessful. Tree construction covers content + secondary navigation, excludes mount/attach and host visual frame. No instrumentation clock calls when disabled; lightweight flag checks remain. No automatic synthetic work. No storage, IDs, account balances, levels, timestamps or raw events in performance export. Counters fixed at 17 slots, resettable; opt-in is session-only and reset on account transition.

### Phoenix test protocol (partially executed on dev.18; H10–H16)

1. Install the exact current CI candidate identified in NEXT.md; record WASM SHA256 (not artifact ZIP digest), host version, CPU/VM configuration, window size, and whether running on main PC or VM. Open Diagnostics > Performance, enable and reset. First capture a cold 1h and 12h strategy, then repeat each three times (separate clicks); each also measures a 1000-cache-request batch. Run fixed MAX and shovel payback probes three times each. Copy diagnostics from Performance. Synthetic fixture is always zero levels/balls/coins, AnySpace, never actual account; long case uses 3s, 12h; 1h uses 5s. No commands are sent. Probe can briefly block UI; stop if host becomes unresponsive.
2. Open Planner, calculate one allowed actual strategy and repeat exact inputs without gameplay if possible, then MAX forecast/payback if eligible. Already MAX means those paths may be unavailable; do not alter real data to exercise them. Switch to Endgame, 12h and both policies; refresh three times, switch to Catalog, return. Record screen recording/frame latency separately; the tree metric is not a frame metric. Copy performance report again.
3. With a Planner snapshot retained, use normal manual gameplay or naturally arriving own responses (no new automation), refresh Diagnostics after a few observations and copy. Record revalidation sample counts and max/mean; with no snapshot this path is skipped, so no-snapshot is an absence-of-samples check, not a timed comparison. Switch off measurements and verify counters stop increasing; reset clears them. Verify no game state or storage changes from synthetic probes. Test EN/RU and narrow window alongside E07.
4. Provisional review targets (not measured guarantees): cold synthetic guest strategy <=100 ms typical and <=250 ms observed max on reference PC; investigate >250 ms, any visible multi-frame stall or errors, and >16 ms repeated Economy tree build or gateway revalidation. Use external frame capture for actual UI; repeat and record environment before changing budget. VM performance assessed separately. Do not remove work guard. If clock samples all zero, report below resolution; do not infer microseconds. If rollback or large unexplained forward jump, repeat. Native CI remains a separate reference. E08 cannot close on CI alone.

CI #96: dev.16 250/250, optimized WASM 398,894 bytes, zero guest warnings; timing aggregates still unmeasured in Phoenix. Dev.17 retains the same instrumentation and fixture/budget, sanitizes exported host version using the existing allowlist, adds the legacy optimized native harness to CI alongside Planner and denies native test warnings. CI pending. Keep actual frame latency, guest timing, native timings and process memory as separate observations.

CI #97 (dev.17): native 252/252, both benchmark assertions passed, 43 comparable action counts unchanged from dev.16. Zero compiler warnings; WASM 398,894 bytes. New-player 12h/3s AnySpace native medians Hits/Coins/FastestMax 22.76/23.32/21.54ms; FullYield 20.52/21.80/19.45ms. These are CI measurements only. Historical guest candidate and host checks are in [RELEASE_VALIDATION.md](RELEASE_VALIDATION.md).

Dev.18 measured guest synthetic strategy means 49.25/68.00ms (1h/12h), worst 71ms; actual Economy tree mean 0.26ms, max 2ms, 13 gateway revalidation samples below resolution and one successful personal comparison. See H10–H13 for full counts and limits. H14 opt-out/reset and H15 user-reported restart; external frame/memory and environment remain unmeasured. Dev.19 adds a UI explanation of the existing unsuccessful counter without changing its semantics or export format. Do not equate unavailable personal history with a computational fault.

### dev.23 CI #162 — paired native trend generation

Same optimized native benchmark invocation/fixture, 50 samples per case. [CI #162](https://github.com/01M/snowball-lab/actions/runs/49213735244):

| Mode | Exact median / p95 (ms) | Bounded median / p95 (ms) | Median ratio |
|---|---:|---:|---:|
| Compact, five plots | 1.2557 / 1.2790 | 0.2013 / 0.2313 | 6.24× |
| Wide, five plots | 2.0754 / 3.1756 | 0.3249 / 0.3901 | 6.39× |

This measures generation, not identical geometry, WASM/host latency, registry occupancy, CPU/GPU usage or frame rate. Tile counts unchanged. Subsequent sampled visual acceptance and the deferred paired Phoenix measurement decision are in the historical working notes; they are not new mandatory R8/R9 gates. No performance claim for dev.24 Session changes yet.
