# Game mechanics

Observations from Snowball Bot responses and shop snapshots, as of 2026-12-03. Values may change with the event or bot configuration.

## Confirmed baseline

Initial capacity 5, collection 1, collect cooldown 30 seconds, hit chance 50%; hit earns 10 coins, miss 3. Leaderboard counts hits. Collection is capped by available inventory. An accepted throw consumes one snowball; a cooldown rejection does not. Repeated throws at the same target were accepted. On 2026-12-02 the user manually observed a three-second throw cooldown and reported that collect and throw did not block each other. These are manual observations, not an official server specification or a precisely timed server trace.

## Observed upgrade levels and quotes

| Upgrade | Level reached / quoted | Effect | Cost (coins) | Evidence |
| --- | --- | --- | ---: | --- |
| Bigger Pockets | I | 5 → 8 capacity | 20 | Purchased |
| Bigger Pockets | II | 8 → 11 | 30 | Purchased |
| Bigger Pockets | III | 11 → 14 | 45 | Purchased |
| Bigger Pockets | IV | 14 → 17 | 68 | Purchased |
| Bigger Pockets | V | 17 → 20 | 101 | Purchased |
| Bigger Pockets | VI | 20 → 23 | 152 | Shop quote (Beta 4 Economy) |
| Snow Shovel | I | 1 → 2 per collect | 30 | Purchased |
| Snow Shovel | II | 2 → 3 | 54 | Purchased |
| Snow Shovel | III | 3 → 4 | 97 | Purchased |
| Snow Shovel | IV | 4 → 5 | 175 | Purchased |
| Snow Shovel | V | 5 → 6 | 315 | Purchased; maxed |
| Aim Training | I | 50% → 54% hit chance | 25 | Purchased |
| Aim Training | II | 54% → 58% | 40 | Purchased |
| Aim Training | III | 58% → 62% | 64 | Purchased |
| Aim Training | IV | 62% → 66% | 102 | Purchased |
| Aim Training | V | 66% → 70% | 164 | Purchased |
| Aim Training | VI | 70% → 74% | 262 | Purchased |
| Aim Training | VII | 74% → 78% | 419 | Purchased |
| Aim Training | VIII | 78% → 82% | 671 | Purchased; price observed in shop |
| Aim Training | IX | 82% → 86% | 1074 | Shop quote; level and effect confirmed by later stats |
| Warm Mittens | I | 30s → 26s cooldown | 40 | Purchased |
| Warm Mittens | II | 26s → 22s cooldown | 76 | Purchased |
| Warm Mittens | III | 22s → 18s cooldown | 144 | Purchased |
| Warm Mittens | IV | 18s → 14s cooldown | 274 | Shop quote |

Observed maximum levels: Bigger Pockets 10, Snow Shovel 5, Aim Training 10, Warm Mittens 5.

The observed capacity sequence matches 5 + 3 × level through level V. The observed Pockets prices match rounded 20 × 1.5^(level − 1) through level V; the 152-coin level VI extrapolation was subsequently confirmed by the Beta 4 shop screen. Observed Snow Shovel prices for levels I–V are 30, 54, 97, 175 and 315 coins, all purchased. They are consistent with rounded 30 × 1.8^(level − 1), but this is an observed fit, not a general server pricing specification. Snow Shovel V is the observed maximum. Other unobserved upgrade levels still require actual shop evidence.

Warm Mittens purchases on 2026-12-02 reconciled the observed balance: 506 − 40 − 76 − 144 = 246 coins. The observed effects through the level IV quote decrease the listed cooldown by four seconds per level. Prices 40, 76, 144 and 274 are consistent with rounding 40 × 1.9^(level − 1) to the nearest integer; later levels are unverified. The observed table now contains 24 of 30 upgrade levels, including unpurchased quotes.

Aim Training purchases on 2026-12-02 reconciled the observed balance: 305 − 40 − 64 − 102 = 99 coins. The observed effects through the level IX quote increase listed hit chance by four percentage points per level. Prices 25, 40, 64, 102, 164, 262, 419, 671 and 1074 are consistent with rounding 25 × 1.6^(level − 1) to the nearest integer; level X remains unverified. Level VI was purchased for 262 coins in dev.23. On 2026-12-03 shop and purchase responses confirm levels VII and VIII and the level IX quote. Level VII reconciles 1046 − 419 = 627 coins. Level VIII was quoted at 671 coins; its successful purchase left 184 coins. Gameplay may have occurred between the shop snapshot and purchase, so no intervening earnings are inferred as verified observations. The shop after the level VIII purchase shows Bigger Pockets V/10 (20 capacity), Snow Shovel V/5 (6 per collect, maxed), Aim Training VIII/10 (82% listed hit chance), Warm Mittens III/5 (18s collect cooldown), and 184 coins. A later stats screenshot on 2026-12-03 confirms Aim Training IX/10 and 86% listed hit chance. The 1074-coin price was observed in the earlier shop; the actual level IX purchase response and immediate balance transition were not supplied. Evidence is rendered shop, purchase and stats output supplied by the user, not imported journal entries.

## Reconciled examples

- Beta 1.1: 216 → 245 coins, 8 → 7 snowballs, 53 → 55 hits, 52 → 55 misses, 110 → 114 collected. One collection of four, two hits and three misses; matched.
- Beta 2: 245 → 271 coins, 15 → 15 snowballs, 55 → 57 hits, 55 → 57 misses, 122 → 126 collected. Four throws and four collected snowballs; matched.

- Aim Training series: 246 → 99 coins, 20 → 12 snowballs, 76 → 81 hits, 72 → 75 misses, collected unchanged at 165. Five hits and three misses imply 59 coins earned; three documented purchases cost 206. Final stats confirm Aim Training IV (66% listed chance), Warm Mittens III (18s cooldown). Aggregate arithmetic matches; exact timing and individual throw outcomes were not supplied.

- Dev.23 integration: 10 accepted throws (4 hits, 6 misses), one capacity-limited collect (+1), and Aim Training VI purchase. Gross 58 coins, spent 262; fresh stats matched. Five throws at 70% and five at 74% produce a throw-weighted listed mean of 72%; observed accuracy 40% is descriptive, not evidence that the stated chance is incorrect.

## Model assumptions and unknowns

Throw intervals of 5/10/15 seconds in v2.0.0 are hypothetical scenarios, not measured cooldowns. The released 2.1 series retains these defaults but allows each hypothetical interval to be adjusted from 3 to 60 seconds. Both offline tables share the same timing settings. The observed three-second throw cooldown and observed separation of collect/throw cooldowns are distinct from the assumed two-second interaction gap. Channel slow mode interaction and network delay remain unknown. The simulation assumes independent hit outcomes, uses a one-hour horizon, and evaluates each currently observed offer at most once. It does not establish future prices or guaranteed outcomes.

Small samples cannot establish whether the listed hit chance is accurate; session review uses a Wilson interval to show uncertainty.

### Additional leaderboard categories (observed rendered output, 2026-12-02)

`/leaderboard by:Most hits` → Top Snipers (hits); `by:Most coins` → Richest Snowballers (coins); `by:Most pelted` → Most Pelted (times hit). Observed personal outputs: #44 (102 hits), #29 (351 coins), #1316 (2 times hit). Raw JSON for the latter two categories has not been supplied; the parser assumes the existing mention-shaped embed rows with the observed title and unit. No timestamp inferred for these pasted snapshots; they are not imported as archived observations.

## Normal command refusals (observed 2026-12-02)

- /throw at self: “You could throw a snowball at yourself, but that’s just sad.” /throw at a bot: “Bots are immune to snowballs.” Both were reported by the user to consume no snowball, count no hit/throw and trigger no throw cooldown. Rendered screenshots, not raw gateway traces; no independently captured before/after stats pair.
- /collect at capacity: “Your pockets are full (20/20). Go /throw some, or upgrade Bigger Pockets.”
- /upgrade Snow Shovel at level V: “Snow Shovel is already maxed out!”
- /upgrade Aim Training with 318 coins: “Aim Training costs 419 🪙. You have 318, so you need 101 more. Go hit someone!” Deficit arithmetic verified.
- Snow Shovel IV and V purchases reconcile 808 − 175 = 633 and 633 − 315 = 318 coins. The final shop displays level 5/5, 6 per collect, MAXED. Level III price remains the previously verified 97, not a rounded estimate.

## Additional game channel (2026-12-03)

The user reported a second snowball channel, `snowball-bot-2` (ID 1578079430520209449), with lower message traffic at the time of observation. The existing stable observer is restricted to the original channel ID 1575194420809048094. A supplied stats screenshot shows 18/20 snowballs, 1183 coins, 462 hits, 193 misses, 55 times hit, 670 collected, 86% listed chance, 18s cooldown and upgrades V/V/IX/III. The user subsequently confirmed matching personal stats in both channels. The 2.1.2 candidate adds exact subscriptions and routing for both IDs with the existing bot/owner checks and shared account state. The user subsequently reported successful candidate operation in Phoenix and explicitly confirmed equal public leaderboards across both channels. This supports shared observation state; raw gateway traces were not independently inspected.
