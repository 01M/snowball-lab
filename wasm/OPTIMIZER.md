# Bounded fixed-plan optimizer (2.2.0-dev.4)

## Search contract

Offline hypothetical model only. Use validated starts, the dated reference catalog, and the unchanged dev.3 action scheduler. A fixed sequence buys its next level when affordable, otherwise plays; it may end at any prefix. It cannot skip an unaffordable purchase, adapt the next choice to an individual RNG outcome, or change action scheduling. No outgoing calls.

- Hits: maximize sum of hits, then ending balance.
- Coins: maximize sum of ending balances after all spending, then hits.
- Fastest MAX: maximize number of actual completions within horizon, then minimize sum of completion times with horizon substituted for censored runs. This is a ranking statistic, not a mean completion time. Then minimize remaining funding deficit and remaining cost; ties prefer hits and balance. If no run completes, the result is a partial-plan fallback, not an estimated time to MAX.
- All ties: prefer shorter plans, then lexicographic upgrade indices (pockets, shovel, aim, mittens).

The no-purchase root is always eligible. Training scores are compared on the same four fixed seeds. Sixteen disjoint held-out seeds evaluate the selected plan and baseline, never select another plan. These are small fixed samples, not confidence intervals or guarantees. Held-out performance can be worse than the baseline and must be shown as such.

## Search and bounds

Breadth-by-purchase-count beam over ordered prefixes; no merging based on level tuple. For MAX only, ranking intermediate prefixes also considers the earliest modeled action-ready instant at which the entire prefix has been bought and the remaining catalog is affordable as one lump sum. This proxy helps avoid prioritizing purchases solely because they reduce nominal remaining cost. It is not a forecast of the actual time to MAX. Final plan ranking uses only actual completion, not the funding proxy.

With <=4 remaining levels, all valid prefixes are enumerated (at most 65, width 24). This is exact only for the finite training objective and fixed-plan model. Otherwise the width is bounded to 1–8 and scaled to the conservative action budget: each candidate takes at most ceil(horizon/2) actions per seed; at most 1+4*width*remaining candidates are scored. The width is reduced before searching, not via a wall-clock cutoff. The upper training limit is 24,000,000 actions per objective, plus at most 2*16*ceil(horizon/2) held-out actions. Search evaluates a maximum of 961 training candidates with the current width/caps; temporary frontier at most 32 entries for large tasks (96 allocated slots at most for exact tasks). No unbounded cache. Worst-case host latency is unmeasured; these are experimental core limits, not approved interactive UI defaults. UI integration must benchmark and choose limits/caching before use.

## Validation

Tests include independent depth-first enumeration and independent tuple scoring using the public evaluator for small cases, stop-investing cases, MAX already achieved vs horizon censoring, seeded determinism, disjoint held-out replay, training baseline comparisons, funding-proxy separation, and checking the conservative action bound across all supported horizons and remaining depths. dev.3 regression suite is retained. CI #84 passed 201/201 and WASM packaging. The exact small-case tests prove agreement for those cases, not global optimality for larger instances or for the true game distribution. Larger quality comparisons and native/host latency measurements remain open before UI defaults; stage 5 provides [forecast distributions and paired next-level payback](FORECAST.md) on a separate fixed sample without reusing held-out outcomes to tune the winner.

## dev.12 interactive profiles (E02)

The original search remains a regression reference. Interactive search uses the same fixed-plan evaluator, objectives, ranking, stop options, seeds and holdout procedure, with a tighter conservative work bound. Per run: min(ceil(horizon/GAP), ceil(horizon/interval) + min(ceil(horizon/minimum reference collect cooldown), ceil(horizon/interval)+MAX capacity) + remaining levels). Purchases add no balls; positive collections cannot exceed all consumed balls plus final inventory. Cooldown deadlines cannot be shortened retroactively. Candidate upper bound for a beam: 1 + width × sum over depths d=0..n-1 of min(4,n-d); exact small cases use ordered distinct-item prefixes. Multiply by training seed count and include two full 16-seed holdout evaluations. Keep original width/four seeds whenever this bound fits 8M; otherwise choose widest fitting beam with four seeds, only then first three fixed seeds at smaller width. Exact cases retain four seeds. No elapsed-time cutoff or partial-horizon scoring. Every candidate uses the entire requested horizon. Results and controls disclose reduced profile, width and sample count. Forecast uses unchanged 64-run set. Worst-case width-one, three-seed bound at 12h, 3s, n=30 is 7,068,750; exact cases <=65 candidates. All supported inputs fit a deterministic profile; fail closed if future unsupported inputs do not. No latency guarantee. CI/host pending.
