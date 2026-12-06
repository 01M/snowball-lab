# MAX forecast and next-level payback

Current presentation and frozen request semantics are described below; see [RELEASE_VALIDATION.md](RELEASE_VALIDATION.md) for validation status.

## Fixed-plan MAX timing

Use the supplied valid hypothetical plan unchanged, typically the selected dev.4 Fastest MAX plan. A plan that does not contain every remaining level is structurally unable to finish (unless already MAX); distinguish this from a complete plan with insufficient time or earnings. No automatic extension or reselection. An already-maxed account completes at second zero. The horizon is exclusive: an action at its endpoint does not occur.

64 fixed forecast seeds are distinct from all four original search seeds (three may be used in a reduced profile) and sixteen holdout seeds. Seeds are a fixed deterministic sample generated from counters using a bijective integer avalanche; they are not fitted to outcomes. Same listed hit chance and selected collection policy as the strategy or isolated payback scenario. The distribution includes all 64 runs. Sort completed times before unresolved ones; P10/P50/P90 use nearest rank (ranks 7, 32, 58). If that rank is unresolved, report "not reached within horizon" (or "plan cannot reach MAX" for a structurally partial plan), never substitute the horizon as an actual completion. Reached count / sample count is an empirical model fraction, not a calibrated real-world probability. These are outcome quantiles, not confidence intervals. No claim about rank, real network timing or exact game RNG.

## Single next-level upgrade payback

For each available next level, compare two trajectories from the same validated start, interval, horizon and seed:
- Save until this upgrade is affordable, buy it at the next modeled action, then make no further purchases.
- Never purchase anything.

The two paths use the same RNG stream by accepted throw ordinal, not time; prices and purchase action gap are included. Merge action timestamps in increasing order and apply both paths' events at the same instant before comparing. Define delta as purchased-path balance minus baseline balance, including the upgrade price. Before a purchase, equal balances are not payback. First recovery is the first nonnegative delta after a purchase. Sustained recovery is the beginning of the final nonnegative interval through the horizon; a later negative delta resets it. Neither guarantees future recovery beyond the modeled window. A purchase that never occurs is not a loss or a recovery; its two paths are equal. Report purchase/first/sustained distributions from scenario start over all samples, conditional sums of elapsed seconds after purchase among recovered samples, ending balance and hit deltas, and positive/tied/negative counts. Conditional means must be explicitly labeled and never divide by unrecovered samples. Round sensibly for UI; don't display a nonexistent quantile as zero. Per-upgrade payback is isolated, not marginal attribution inside a multi-level plan; returns depend on cadence, inventory, cooldown and interactions. More hits can justify a purchase even if coins do not recover.

## Limits and tests

64 runs for MAX; two paired runs per seed for each queried upgrade. Each run has at most ceil(horizon/2) actions. At 12h: 1,382,400 actions for a MAX distribution and 2,764,800 for a single payback, at most 12,441,600 if evaluating MAX plus all four next upgrades. Only two next-action events are buffered per pair, plus fixed arrays of 64 times. This is a deterministic core work bound, not a measured UI latency. Current Planner gates each explicit task independently at 8M and caches one input snapshot. No host calls, new dependencies or storage changes.

Eight new native tests: censor-aware quantiles; partial, complete, already-maxed and invalid plans; selected-plan replay; seed separation (extension to existing optimizer test); no purchase vs loss vs recovery; paired aggregates; independent per-second replay of both paths across four cases/three seeds; first vs sustained recovery; purchase boundaries. The existing dev.3 differential tests remain in the suite. CI #85 passed 209/209 and WASM packaging. Native/host performance and real gameplay assumptions remain open. Dev.9 exposes the forecasts in Planner, with explicit single-task requests, all-run counts and quantiles, signed mean differences, conditional post-purchase recovery means, and labels distinguishing unreached, partial plans and already MAX. CI #89 passed 227/227; host validation pending.

Dev.13: the selected collection policy in Scenario applies unchanged to the fixed MAX plan and both paired payback paths; no cross-policy comparisons disguised as isolated upgrade effects. Planner snapshot labels the policy. AnySpace default retains prior results. CI #93 passed 243/243.

Dev.14: a separate explicit frozen MAX request evaluates the retained original Start/plan/Scenario only when current validated same-account and same-epoch context has unchanged levels/settings and differs by balance/inventory. Current forecast exact-key prerequisite unchanged. Changed settings/levels or invalid evidence cannot authorize frozen calculation. No reselection, no rebasing, and no new seed set. Current and frozen results retain their labels and source metadata. CI #94 passed 246/246.

Dev.15 presentation only: per-event label and reached count above three quantile columns; dash indicates not reached by horizon, all runs count, and zero seconds remains distinct. No change to distribution or samples. CI #95 passed 247/247; host pending.
