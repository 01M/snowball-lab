# Snowball Lab — user guide

**Road to MAX and Beyond (2.2.0)** · Developed by [01M](https://github.com/01M).

[Install the stable version](README.md#-get-started) · [Stable release notes](https://github.com/01M/snowball-lab/releases/tag/v2.2.0) · [Report a problem](https://github.com/01M/snowball-lab/issues/new/choose)

This guide covers the published 2.2.0 release first, with the differences for the published 2.2.1-rc.1 prerelease in a separate section. Install the stable version unless intentionally testing the [prerelease](https://github.com/01M/snowball-lab/releases/tag/v2.2.1-rc.1). Snowball Lab observes the game; it does not play or buy upgrades for you.

## Choose your installation channel

- Stable: use the [stable URL](README.md#option-1-install-via-url-recommended).
- Current compatible Sunbird Prerelease: install the published RC via **+ URL** using the [separate prerelease URL](README.md#prerelease-channel). The channel mirrors the published release without rebuilding. Do not install two copies simultaneously or delete history to change channels.

## First use

1. Install Snowball Lab through Sunbird. When updating, close Phoenix normally, back up plugin storage and install in place; do not delete history.
2. Run `/stats` for yourself in either supported Snowball Bot channel. Open Snowball Lab from the channel header.
3. Run `/upgrade` to observe current shop offers, and `/leaderboard` to observe rankings. Play normally to build a history.

Refresh redraws local information. It does not send game commands, fetch missed history or automatically start a heavy Planner calculation. Saved observations are not proof of fresh account state.

## Explore your statistics

| Screen | What to look for |
| --- | --- |
| Overview | Current observed balance, snowballs, levels, accuracy and upgrade effects. |
| Leaderboard | Hits, Coins and Pelted snapshots; position trends and your own observed rank history. Position trends are not individual player trajectories. |
| Session | Retained segments, accepted events, earnings, spending, accuracy and balance history. JSON/CSV export contains retained events only. |
| Economy | Shop, Planner, Endgame, Catalog, Comparison, Simulation and Timing. |
| Diagnostics | Freshness, storage, settings, redacted diagnostic copy and optional guest performance measurements. |

Use the chart modes (Wide, Compact or Text) where available. If an SVG becomes blank during a long session, switch to Text or restart Phoenix. Missing or evicted observations are not reconstructed; do not interpret a gap as zero activity.

## Economy: shop and catalog

The catalog covers 30 reference upgrade levels (pockets 10, shovel 5, aim 10, mittens 5). Dated reference prices and effects are separate from current matching shop offers and saved observations. Use a fresh `/stats` and `/upgrade` when possible. Remaining-cost estimates are withheld when compatible inputs cannot be established; a reference price is not proof of a current purchase price.

## Plan your next upgrades

Open **Economy → Planner → Strategy**.

1. Choose **Maximum hits**, **Maximum coins** (ending balance), or **Fastest MAX**.
2. Set throw interval (3–60 seconds), horizon (15m, 30m, 1h, 3h, 6h or 12h) and collection policy.
3. Press **Calculate strategy**. Compare the modeled plan with the no-purchase baseline, then read the planned purchase order. You may manually choose whether to follow it.

**Any space** collects whenever there is room; **Full yield** waits until the shovel's full yield fits. Both initial cooldowns are ready in the model; the assumed two-second action gap applies and network delays are excluded. Search is bounded and may use a reduced profile, so results are not guaranteed globally optimal. Holdout results use a separate fixed set of model runs.

When inventory, balance, levels or settings change, check the snapshot label. Refresh does not recalculate; calculate again when appropriate. Incompatible or stale account evidence may hide results.

### MAX forecast

For a compatible non-MAX account, calculate **Fastest MAX** with the exact current settings first, then open **MAX forecast** and calculate. The selected fixed plan is replayed over 64 model runs. P10/P50/P90 are outcome quantiles, not confidence intervals. Unreached outcomes remain in the denominator; a partial plan may never reach MAX. Frozen forecasts, when offered, describe the original snapshot, not updated account inputs. An already-MAX account has no remaining progression to forecast.

### Payback

Open **Payback**, select one upgrade with a next level available and calculate. This compares buying that next level when affordable against never purchasing, including cost and saving time. First recovery means the modeled balance difference first becomes nonnegative after purchase; sustained recovery lasts through the modeled horizon, not forever. Consider expected hits as well as coins. A never-purchased upgrade is not a successful recovery.

## Endgame: after MAX

Open **Economy → Endgame**. A hypothetical fully upgraded scenario is available even without a current account. Set starting inventory, interval, horizon and collection policy; copying current inventory requires verified compatible MAX stats. The reference is 35 balls, six per collect, 90% listed hit chance and 10s collect cooldown.

Example: full starting inventory, 5-second interval, 1 hour, Any space:

| Modeled throws | Expected hits | Expected gross coins | Collects |
| ---: | ---: | ---: | ---: |
| 720 | 648 | 6696 | 360 |

These are expected results, not guaranteed game rewards. The model excludes network delay.

Personal comparison needs compatible MAX stats and enough eligible retained observations (at least 10 accepted throws and a 60-second receipt span). Rates include pauses. The comparison uses a matching model span; ratios may exceed 100% and are not hard limits. If evidence is insufficient, read the unavailable reason; the independent reference projection still works.

## 2.2.1-rc.1 prerelease

The stable instructions above describe 2.2.0. The published [2.2.1-rc.1 prerelease](https://github.com/01M/snowball-lab/releases/tag/v2.2.1-rc.1) passed full release CI and package verification, following agreed dev.36 host acceptance. Install via the [prerelease URL](README.md#prerelease-channel) or download snowball-lab.wasm from the release assets and update in place. Exact RC launch has not separately been confirmed; see [NEXT.md](wasm/NEXT.md). It requires current Sunbird/Phoenix desktop Prerelease with native `settings.define-shortcuts`; published Sunbird stable 0.8.2 lacks that import. Do not install the candidate on that host.

- Overview and Session → Segments: use the **Live updates** switch to redraw accepted local observations without pressing Refresh. It is off by default, resets when the panel closes, pauses on older segment pages and does not update graphs or economy editors automatically. Snapshot age is evaluated at redraw, not continuously.
- Overview and Shop: verified shop effects take precedence. A compatible dated shovel estimate is labelled reference; conflicting evidence remains unavailable. Shop displays known levels without a shop response; current purchase offers still need a matching shop.
- Planner and Endgame: change settings, then press **Apply scenario values**. Unapplied selections do not change results. Refresh preserves the draft within its section; leaving it discards unapplied edits. Planner calculation remains explicit. Its preview describes the retained snapshot, not the uncommitted selections.
- Saved analytics: recorded financial totals are cumulative across accepted journal events, independent of the chart period. Observations compress time gaps; Time preserves elapsed receipt spacing. Neither reconstructs missing activity.
- Native plugin settings provide shortcuts to Snowball Lab settings and statistics. Enable the keyboard shortcut for this session in Snowball Lab settings, then edit its keys using Sunbird's native shortcut control. Ctrl or Alt required. Disabling releases the binding; reload starts with it off. Existing valid saved key choices are retained. Session timestamps can display UTC or local time; exports retain receipt milliseconds.
- If an SVG is blank, use Text. Endpoint clipping on native sliders is a known host limitation, not a change to the numeric range.

## Troubleshooting

- Missing or stale account data: run your own /stats, then /upgrade if needed. Refresh only redraws local observations.
- MAX forecast unavailable: calculate the exact Fastest MAX strategy first, unless already MAX.
- Performance measurements: opt in through Diagnostics → Performance. Zero can mean below clock resolution; unavailable Endgame comparisons also count as unsuccessful. Guest timing excludes host layout and visible frame latency. Synthetic probes may briefly block UI.
- Candidate fails to load: confirm the installed Sunbird build supports the required import; the minimum version shown in plugin metadata does not establish this. Use the stable Snowball Lab release for published stable hosts.
- History: do not delete storage to troubleshoot. Restore backups only with awareness that later observations may be lost.
- Reports: include plugin/host versions, steps, and redacted screenshots or diagnostics. Never share raw storage, tokens, private messages or account/message IDs.

For the modeling contracts, see [game mechanics](GAME_MECHANICS.md), [Planner](wasm/PLANNER.md), [Forecast](wasm/FORECAST.md) and [Endgame](wasm/ENDGAME.md). English and Russian UI labels are available.
