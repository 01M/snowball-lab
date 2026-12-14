# Snowball Bot — game mechanics

**Reference snapshot: 2026-12-03 · 30/30 upgrade levels documented.**

Observed rules and economy of the 2026 Snowsgiving snowball game. This is a reference for Snowball Lab, not an official server specification. Prices, effects and timing can change; fresh bot responses take precedence over this snapshot.

- [Core mechanics](#core-mechanics)
- [Upgrade catalog](#upgrade-catalog)
- [Commands and refusals](#commands-and-refusals)
- [Channels and leaderboards](#channels-and-leaderboards)
- [Model boundaries](#model-boundaries)
- [Observation log](#observation-log)

## Core mechanics

| Statistic | Starting value | Fully upgraded |
| --- | ---: | ---: |
| Inventory capacity | 5 | 35 |
| Snowballs per collect | 1 | 6 |
| Listed hit chance | 50% | 90% |
| Collect cooldown | 30s | 10s |

| Action or result | Observed rule |
| --- | --- |
| Collect | Adds up to the shovel's yield, limited by remaining capacity. |
| Accepted throw | Consumes one snowball, whether it hits or misses. |
| Hit | Earns 10 coins and increments the hit count. |
| Miss | Earns 3 coins and increments the miss count. |
| Cooldown rejection | Does not consume a snowball. |
| Repeat target | Multiple throws at the same target were accepted. |

A three-second throw cooldown and independent collect/throw cooldowns were manually observed on 2026-12-02. Neither was established by a precisely timed server trace.

For listed hit probability `p` expressed as a fraction, expected coins per accepted throw are `10p + 3(1 − p) = 3 + 7p`. This is 6.5 coins at the starting listed chance and 9.3 at maximum, assuming the listed chance represents the actual probability. It is an expectation, not a measured income rate.

## Upgrade catalog

Every cell below is **price of that level (coins) / effect after purchase**. Prices are incremental, not cumulative. A dash means no such level exists.

| Level | Bigger Pockets (capacity) | Snow Shovel (yield) | Aim Training (chance) | Warm Mittens (cooldown) |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 20 / 8 | 30 / 2 | 25 / 54% | 40 / 26s |
| 2 | 30 / 11 | 54 / 3 | 40 / 58% | 76 / 22s |
| 3 | 45 / 14 | 97 / 4 | 64 / 62% | 144 / 18s |
| 4 | 68 / 17 | 175 / 5 | 102 / 66% | 274 / 14s |
| 5 | 101 / 20 | 315 / 6 | 164 / 70% | 521 / 10s |
| 6 | 152 / 23 | — | 262 / 74% | — |
| 7 | 228 / 26 | — | 419 / 78% | — |
| 8 | 342 / 29 | — | 671 / 82% | — |
| 9 | 513 / 32 | — | 1074 / 86% | — |
| 10 | 769 / 35 | — | 1718 / 90% | — |
| **Total cost** | **2268** | **671** | **4539** | **1055** |

**Full upgrade cost: 8,533 coins from level zero (30 purchases).**

All 30 levels have observed effects and price evidence; the final shop explicitly marks every upgrade MAXED. Evidence is rendered shop, purchase and stats output, not raw server traces:

- Bigger Pockets I–VI: purchases observed, VI price also confirmed by a shop quote. VII–X prices come from consecutive balance differences (assuming no intervening coin changes).
- Snow Shovel I–V: all purchased; IV–V balances reconcile. III cost 97 is observed.
- Aim Training I–X: purchased levels observed or confirmed by stats; VIII cost comes from the preceding shop quote, IX from a shop quote plus later stats (no immediate purchase response). X price and balance reconcile.
- Warm Mittens I–V: purchases observed; the initial three and final two costs reconcile.

### Economy formulas

Let `n` be the level being purchased, starting at 1. These rounded exponential prices and linear effects fit the complete observed catalog.

| Upgrade | Price fit | Resulting effect | Level cap |
| --- | --- | --- | ---: |
| Bigger Pockets | round(20 × 1.5^(n − 1)) | 5 + 3n capacity | 10 |
| Snow Shovel | round(30 × 1.8^(n − 1)) | 1 + n per collect | 5 |
| Aim Training | round(25 × 1.6^(n − 1)) | (50 + 4n)% listed hit chance | 10 |
| Warm Mittens | round(40 × 1.9^(n − 1)) | (30 − 4n)s collect cooldown | 5 |

Rounding is to the nearest integer, with positive half-values rounded up. These are descriptive fits, not proof of the server's implementation. Do not extrapolate beyond the listed level caps. The documented price table is the reference; formulas are a cross-check.

## Commands and refusals

The observer recognizes bot responses to `/stats`, `/collect`, `/throw`, `/upgrade` and `/leaderboard`. A shop snapshot is informational; it is not evidence that an upgrade was bought.

Normal refusal examples observed on 2026-12-02:

| Situation | Rendered bot response |
| --- | --- |
| Throw at self | “You could throw a snowball at yourself, but that’s just sad.” |
| Throw at bot | “Bots are immune to snowballs.” |
| Inventory full | “Your pockets are full (20/20). Go `/throw` some, or upgrade Bigger Pockets.” |
| Maxed upgrade | “Snow Shovel is already maxed out!” |
| Insufficient coins | “Aim Training costs 419 🪙. You have 318, so you need 101 more. Go hit someone!” |

Self-target and bot-target refusals were reported to consume no snowball, count no hit/throw and trigger no throw cooldown. No independently captured before/after stats pair was supplied for those two refusals. The insufficient-coins example reconciles: 419 − 318 = 101.

Snowball Lab 2.1.1 and later treat these five consistent refusals as no-ops; contradictory evidence still requires fresh stats. See [architecture](ARCHITECTURE.md) for tracker validation rather than treating plugin policy as a server rule.

## Channels and leaderboards

Two game channels were observed by 2026-12-03:

| Channel | ID |
| --- | --- |
| snowball-bot | `1575194420809048094` |
| snowball-bot-2 | `1578079430520209449` |

The user confirmed that personal stats and public leaderboards match across both. The second channel had lower message traffic when introduced; this is not a permanent throughput guarantee. Snowball Lab 2.1.2 observes both channels using the same account state, existing bot/owner checks and storage keys. The earlier candidate worked in Phoenix; raw gateway traces were not independently inspected.

| Leaderboard option | Observed title | Metric |
| --- | --- | --- |
| Most hits | Top Snipers | Hits |
| Most coins | Richest Snowballers | Coins |
| Most pelted | Most Pelted | Times hit |

Raw JSON for the latter two categories was not supplied in the initial observation; their parser assumes the existing mention-shaped embed rows with the observed title and unit.

## Model boundaries

The following settings describe the **observed-offer model retained in 2.2.0 and current 2.2.1 development**, not game rules. See [economy.rs](wasm/src/economy.rs) for the actual model.

| Parameter | Current model |
| --- | --- |
| Throw intervals | 5 / 10 / 15s by default; independently adjustable from 3 to 60s |
| Action gap | 2s, assumed |
| Horizon | 1 hour |
| Upgrade scope | Each currently validated next-level offer at most once |
| Hit outcomes | Independent trials using listed probability |
| Simulation objective | Most simulated hits, then ending coins |

The three-second observed throw cooldown is not the same as the two-second assumed action gap. Slow mode, network delay and actual play cadence are not modeled. The legacy model uses only validated observed next-level offers. Published 2.2.0 adds the dated reference catalog and separate multi-level Planner. In dev.35 both models share gameplay scheduling and the hit-roll function, while retaining distinct purchase/input validation and evaluation contracts. No historical observations are imported as journal entries.

### Planner and Endgame (published 2.2.0; retained in 2.2.1)

| Parameter | Planner / Endgame |
| --- | --- |
| Throw interval | 3–60s; default 5s |
| UI horizon | 15m / 30m / 1h / 3h / 6h / 12h; default 1h |
| Starting cooldowns | Both assumed ready; no network delay modeled |
| Collection | AnySpace default; optional FullYield waits for min(current shovel yield, capacity) free slots |
| Strategy | Fixed ordered purchases, next when affordable; may stop before MAX |
| Search | Hits, ending balance after costs, or MAX completions/time; deterministic bounded heuristic (small exact cases only on finite seeds) |
| Samples | 4 training, or 3 for demanding reduced profiles; 16 separate holdout; 64 separate forecast |
| Work | 8 million conservative actions per explicit strategy including holdout; forecasts independently bounded |
| Endgame | Independent hypothetical MAX, optionally compared to validated retained receipt-span data |

FullYield is a model assumption, not a server requirement or automation. Reference prices never authorize real purchase reconciliation; conflicting observed evidence blocks or qualifies account-specific estimates. An unavailable or censored forecast is not a guaranteed time to MAX. See [Planner](wasm/PLANNER.md), [Optimizer](wasm/OPTIMIZER.md), [Forecast](wasm/FORECAST.md) and [Endgame](wasm/ENDGAME.md) for definitions. Current release status is in [NEXT.md](wasm/NEXT.md). In the 2.2.1 candidate, a compatible reference shovel effect may also be shown as a clearly labelled reference in Overview/Shop; matching observed effects take precedence. The reference snapshot date remains unchanged; model development is not new game observation.

Small samples cannot establish whether actual hit probability equals the listed chance. Session review uses Wilson intervals to express uncertainty. Simulation output is conditional on assumptions, not a guaranteed result.

## Observation log

Historical evidence for the catalog and tracker. Account snapshots are examples, not current live state.

### Full upgrade completion · 2026-12-03

Eight consecutive purchase responses, intermediate shops and a final all-MAXED shop were supplied.

| Purchase | Before (coins) | After (coins) | Cost |
| --- | ---: | ---: | ---: |
| Aim Training X | 6,301 | 4,583 | 1,718 |
| Warm Mittens IV | 4,583 | 4,309 | 274 |
| Warm Mittens V | 4,309 | 3,788 | 521 |
| Bigger Pockets VI | 3,788 | 3,636 | 152 |
| Bigger Pockets VII | 3,636 | 3,408 | 228 |
| Bigger Pockets VIII | 3,408 | 3,066 | 342 |
| Bigger Pockets IX | 3,066 | 2,553 | 513 |
| Bigger Pockets X | 2,553 | 1,784 | 769 |

The series reconciles to 4,517 coins spent (6,301 − 1,784), assuming no intervening balance changes. The final shop confirms levels 10/5/10/5, capacity 35, yield 6, listed chance 90%, collect cooldown 10s and 1,784 coins remaining. Final hit/miss totals, raw gateway traces and precise event timestamps were not supplied. The total catalog cost of 8,533 is a sum of documented prices, not an independently reconciled lifetime spending ledger.

### Earlier upgrade evidence · 2026-12-02–03

| Observation | Evidence |
| --- | --- |
| Warm Mittens I–III | 506 − 40 − 76 − 144 = 246 coins. |
| Aim Training II–IV | 305 − 40 − 64 − 102 = 99 coins. |
| Aim Training VI | Purchased for 262 coins in dev.23. |
| Snow Shovel IV–V | 808 − 175 = 633; 633 − 315 = 318 coins. |
| Aim Training VII | 1,046 − 419 = 627 coins. |
| Aim Training VIII | Quoted at 671; purchase left 184 coins. Intervening gameplay may have changed balance; immediate pre-purchase balance was not supplied. |
| Aim Training IX | Quoted at 1,074; subsequent stats confirm level IX and 86% listed chance. Immediate purchase response not supplied. |

After Aim Training VIII, the shop showed upgrade levels 5/5/8/3, capacity 20, yield 6, listed chance 82%, collect cooldown 18s and 184 coins. A later stats screenshot showed levels 5/5/9/3, 18/20 snowballs, 1,183 coins, 462 hits, 193 misses, 55 times hit, 670 collected, listed chance 86% and collect cooldown 18s.

### Reconciliation examples

| Observation | Balance | Inventory | Hits | Misses | Total collected |
| --- | --- | --- | --- | --- | --- |
| Beta 1.1 | 216 → 245 | 8 → 7 | 53 → 55 | 52 → 55 | 110 → 114 |
| Beta 2 | 245 → 271 | 15 → 15 | 55 → 57 | 55 → 57 | 122 → 126 |
| Aim Training series | 246 → 99 | 20 → 12 | 76 → 81 | 72 → 75 | 165 → 165 |

- Beta 1.1: one collection of four, two hits and three misses; matched.
- Beta 2: four throws and four collected snowballs; matched.
- Aim Training series: five hits and three misses imply 59 coins earned; three documented purchases cost 206. Final stats confirm Aim Training IV (66% listed chance) and Warm Mittens III (18s cooldown). Aggregate arithmetic matches; exact timing and individual outcomes were not supplied.
- Dev.23: ten accepted throws (four hits, six misses), one capacity-limited collect (+1), Aim Training VI purchase. Gross 58 coins, spent 262; fresh stats matched. Five throws at 70% and five at 74% produce a throw-weighted listed mean of 72%; observed accuracy 40% is descriptive, not evidence that the stated chance is incorrect.

Initial leaderboard samples on 2026-12-02: #44 (102 hits), #29 (351 coins), #1316 (2 times hit). No precise timestamps are inferred for these pasted snapshots.
