# Performance validation and measurement protocol

Current limits reflect the 2.1.1 source. Historical dev.33/dev.47 measurements below retain their original fixture sizes and are not measurements of 2.1.1 or Phoenix.

## Static review

- Persistence is bounded: 2,048 public snapshots per category, 256 saved segments, 1,024 journal rows, 128 rank rows per category, up to 40 catalog offers, and 4,096 dedup entries. A full board write serializes 24,578 numeric payload fields plus checksum. The host queues writes; no disk acknowledgment. Retain immediate queueing rather than introducing a debounce that could lose additional observations.
- Full retained boards are shared by Rc for view rendering. Archive clone is at most 256 rows; rank lists may be cloned before pagination, and displayed pages contain at most ten rows. No full tracker dedup map cloned for display.
- Wide charts have 36 SVG icons per plot, 180 for five leaderboard plots versus 60 in compact mode. This is a node count, not measured memory or GPU cost. Integer disjoint rejection avoids unnecessary floating-point clipping but leaves the same output geometry. The host still renders each tile.
- Simulation uses 65 candidate sequences for four offers, 16 screening and 64 held-out runs for selected and baseline sequences per scenario. The cache holds only one complete input and three scenarios. Repeated validated identical offers need not invalidate the cache; actual changed inputs miss. No changes to trials, seeds, or selection rules.
- Page, shortcut and Composer handles are owned resources. Dropping handles and detaching prior bodies is visible in source, not proof the host releases all resources. Do not claim leak-free behavior without measurement.

## Native measurement

From the repository root run `rustc --edition=2024 -O .\wasm\bench.rs -o $env:TEMP\snowball-native-bench.exe` and execute that binary (see README for guarded commands). Run three times with the same power state and idle background; retain output, compiler version, commit and CPU. Fixtures are synthetic, at the retained limits, validated by round-trip assertions. The 40-quote fixture stresses codec capacity, not actual observed game levels. Median and nearest-rank p95 represent single operations after three warmups; no performance acceptance threshold is assumed. Native timings are not WASM/host/disk timings.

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
