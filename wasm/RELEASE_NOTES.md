# ❄️ Snowball Lab 2.2.0 — Road to MAX and Beyond

<img src="https://raw.githubusercontent.com/01M/snowball-lab/v2.2.0/assets/social-preview.svg" width="880" alt="Snowball Lab 2.2.0 — Road to MAX and Beyond">

**Plan smarter. Upgrade faster. Go beyond MAX.**

Plan your next upgrade, explore the road to MAX, and understand what happens after your final upgrade — all inside Snowball Lab.

Developed by [01M](https://github.com/01M).

## What's new

- **Complete upgrade catalog:** all 30 upgrade levels, reference prices and effects, observed quotes, and estimated remaining cost. Reference values are dated and distinguished from observed shop data.
- **Strategy Planner:** compare modeled purchase sequences for maximum hits, maximum ending coins or fastest progression to MAX. Choose a throw interval, planning horizon and collection policy, then calculate explicitly.
- **MAX forecast:** explore time-to-MAX outcomes for a selected plan, including model quantiles and runs that do not reach MAX. Retained snapshots remain distinct from current account inputs.
- **Upgrade payback:** compare the next level of one upgrade with a no-purchase baseline, including first and sustained recovery through the selected horizon.
- **Endgame analytics:** project fully upgraded gameplay and, when enough compatible retained observations are available, compare your actual receipt-span rates with the same-span reference model.
- **Collection policies:** choose between collecting whenever space is available and waiting for the full shovel yield to fit in Planner and Endgame. Legacy Comparison and Simulation retain their original behavior.
- **Interface and diagnostics:** grouped Economy navigation and catalog, English/Russian labels, and optional local performance diagnostics with isolated synthetic probes.

## How to use it

Run `/stats` for yourself and open Snowball Lab. Use `/upgrade` to observe current shop offers. Open Economy to explore the catalog, Planner or Endgame. Calculations are local and hypothetical; Refresh does not send game commands or start heavy planning calculations.

For MAX forecast, first calculate **Fastest MAX** with the current Planner inputs. For Payback, select an upgrade with a next level available. Endgame also works as an independent hypothetical MAX scenario without live account data.

### Example: one hour at MAX

Full starting inventory, 5-second throw interval, Any space collection policy:

| Throws | Expected hits | Expected gross coins | Collects |
| ---: | ---: | ---: | ---: |
| 720 | 648 | 6696 | 360 |

Read the [user guide](https://github.com/01M/snowball-lab/blob/main/USER_GUIDE.md) for step-by-step instructions and interpretation.

Forecasts are estimates, not guaranteed rewards or globally optimal strategies. Personal comparisons include pauses and depend on retained observations, not necessarily complete activity. Some account-dependent calculations are unavailable without compatible fresh stats.

## Updating

Once stable distribution is complete, install again through the same Sunbird URL:

```text
https://raw.githubusercontent.com/01M/snowball-lab/distribution/snowball-lab.wasm
```

Or download the WASM from the release assets and verify its checksum. Close Phoenix normally, back up your existing plugin storage and update in place. The plugin identity and storage format are unchanged from v2.1.2. Run `/stats` for yourself after updating.

Snowball Lab remains a passive observer: no automated gameplay, purchases, additional permissions or external services.

## Validation and known limitations

The tagged 2.2.0 build passed 252 native regression tests, both native benchmark suites and WASM component verification. Development candidate dev.19 passed the sampled host smoke. Sampled Windows/Phoenix host checks covered MAX-account analytics, the main Economy views and guest performance. Non-MAX interactive host paths, the full window-size/language matrix and external frame/memory measurements were not exhaustively verified. Guest timings are not host frame latency. See the [validation ledger](https://github.com/01M/snowball-lab/blob/main/wasm/RELEASE_VALIDATION.md) for precise evidence and remaining gates.

[Previous release](https://github.com/01M/snowball-lab/releases/tag/v2.1.2) · [Full changelog](https://github.com/01M/snowball-lab/blob/main/CHANGELOG.md) · [Report an issue](https://github.com/01M/snowball-lab/issues/new/choose)
