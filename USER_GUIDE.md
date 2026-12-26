# Snowball Lab — user guide

**Snowsgiving 2026** · Developed by [01M](https://github.com/01M).

[Install the stable version](README.md#-get-started) · [Stable release notes](https://github.com/01M/snowball-lab/releases/tag/v2.2.0) · [Report a problem](https://github.com/01M/snowball-lab/issues/new/choose)

Snowball Lab records supported Snowball Bot replies in Discord Phoenix. You control every throw, collection and purchase. You can still review the observations saved on this device after the game ends.

## Choose your installation channel

- The [stable URL](README.md#option-1-install-via-url-recommended) serves **2.2.0**.
- The [prerelease URL](README.md#prerelease-channel) serves [**2.2.1-rc.2**](https://github.com/01M/snowball-lab/releases/tag/v2.2.1-rc.2). If you already use RC.2, wait for 2.2.1 to reach the stable channel before switching.
- [**2.2.1**](wasm/RELEASE_NOTES.md) is in preparation on `main`.

For 2.2.1 and its release candidates, use **Sunbird Desktop 0.8.3 or later** with a supported Phoenix build. We recommend [Sunbird Stable 0.8.8](https://github.com/sunbird-tools/sunbird/releases/tag/v0.8.8). Sunbird 0.8.2 lacks the native shortcut support needed to load these versions, even with shortcuts turned off.

### Update in place

1. Quit Phoenix normally. Back up your Sunbird plugin storage and settings before reopening the client.
2. In Sunbird's plugin manager, choose **Install from URL** and paste the raw URL for your channel. Repeat this step to pick up a newer release on that channel.
3. For a manual update, download the WASM from GitHub in your browser and choose **Install from File** instead. Keep the name **`snowball-lab.wasm`**. A name like `snowball-lab (1).wasm` gives the plugin a different storage location.
4. Open Snowball Lab with the same Discord account and check the version, settings and history. Keep one copy installed. Never clear your history to change channels.

## First use

Open **Snowball Lab** from the channel header. If the bot is available, run `/stats` for yourself in either supported game channel, `/upgrade` for current shop offers and `/leaderboard` for rankings. Play normally to build history.

**Refresh** redraws local observations without sending commands, fetching missed events or recalculating a plan. After restarting Phoenix, you need a fresh personal `/stats` reply for current figures and personalized planning.

### If the bot is unavailable

Sign in to the account you used to play. Personal history becomes available once Phoenix identifies the active account. These views work with saved observations alone.

| What you want to see | Stable 2.2.0 | RC.2 and 2.2.1 |
| --- | --- | --- |
| Saved sessions | Session → Current segment | Session → Segments |
| Recorded totals and balance history | Session → Saved analytics | Session → Analytics |
| Individual events and exports | Session → Event journal | Session → Journal |
| Public score trends | Leaderboard → Trends | Leaderboard → Trends |
| Your recorded rankings | Leaderboard → My rank history | Leaderboard → Rank |

Use **Copy JSON** or **Copy CSV** in the journal to export all retained events, including those hidden by a filter. The export omits account and message IDs but contains personal statistics and timestamps. Keep it private.

The journal retains up to 1,024 events. Cumulative totals can include older events that have left the journal, so they may exceed the sum of the exported rows. Up to 256 session segments and 2,048 public snapshots per leaderboard category are stored separately.

Even without saved history, you can browse **Economy → Catalog** and try the hypothetical MAX scenario in **Economy → Endgame**.

## Explore your statistics

| Screen | What to look for |
| --- | --- |
| Overview | Current observed balance, snowballs, levels, accuracy and upgrade effects. |
| Leaderboard | Hits, Coins and Pelted snapshots. Trends follow scores at each position. Different people may hold that position over time. |
| Session | Retained segments, accepted events, earnings, spending, accuracy and balance history. JSON/CSV export contains retained events only. |
| Economy | Shop, Planner, Endgame, Catalog, Comparison, Simulation and Timing. |
| Diagnostics | Freshness, storage, settings, redacted diagnostic copy and optional guest performance measurements. |

Use **Wide**, **Compact** or **Text** where available. If a chart goes blank during a long session, switch to Text or restart Phoenix. A gap means there are no observations for that interval. You may still have played during it.

## Economy: shop and catalog

The catalog covers 30 reference upgrade levels (pockets 10, shovel 5, aim 10, mittens 5). Dated reference prices and effects are separate from current matching shop offers and saved observations. Use a fresh `/stats` and `/upgrade` when possible. Remaining-cost estimates require compatible inputs. Check the current shop before buying.

## Plan your next upgrades

Open **Economy → Planner → Strategy**.

1. Choose **Maximum hits**, **Maximum coins** (ending balance), or **Fastest MAX**. RC.2 and 2.2.1 shorten these labels to **Hits**, **Coins** and **MAX**.
2. Set throw interval (3–60 seconds), horizon (15m, 30m, 1h, 3h, 6h or 12h) and collection policy.
3. In RC.2 and 2.2.1, press **Apply scenario values** after editing.
4. Press **Calculate strategy**. Compare the modeled plan with the no-purchase baseline, then read the planned purchase order.

**Any space** (**Any**) collects whenever there is room. **Full yield** (**Full**) waits until the shovel's full yield fits. The model starts with both cooldowns ready, assumes a two-second action gap and excludes network delay. The search may use a reduced set of options and can miss the optimal plan. Holdout results use a separate fixed set of model runs.

When inventory, balance, levels or settings change, check the snapshot label and recalculate as needed. Incompatible or stale account evidence may hide results.

### MAX forecast

For a compatible account below MAX, calculate **Fastest MAX** with the exact current settings first, then open **MAX forecast** (**Forecast**) and calculate. The selected plan is replayed over 64 model runs. P10/P50/P90 describe the distribution of outcomes. Runs that never reach MAX still count. Frozen forecasts describe the original snapshot. An already-MAX account has no remaining progression to forecast.

### Payback

Open **Payback**, select one upgrade with a next level available and calculate. This compares buying that next level when affordable against never purchasing, including cost and saving time. First recovery is when the modeled balance catches up after purchase. Sustained recovery lasts through the modeled horizon. Consider expected hits as well as coins. The model must buy the upgrade before it can count a recovery.

## Endgame: after MAX

Open **Economy → Endgame**. Set starting inventory, interval, horizon and collection policy. In RC.2 and 2.2.1, press **Apply scenario values** to use your edits. Copying current inventory requires verified compatible MAX stats. The reference is 35 balls, six per collect, 90% listed hit chance and a 10-second collect cooldown.

With full starting inventory, a 5-second interval, a 1-hour horizon and Any space, the model gives the following results.

| Modeled throws | Expected hits | Expected gross coins | Collects |
| ---: | ---: | ---: | ---: |
| 720 | 648 | 6696 | 360 |

Actual rewards may vary. The model excludes network delay.

Personal comparison needs compatible MAX stats and enough eligible retained observations (at least 10 accepted throws and a 60-second receipt span). Rates include pauses. The comparison uses a matching model span, so ratios can exceed 100%. If evidence is insufficient, the independent reference projection still works.

## Using RC.2 and 2.2.1

### Live updates

Turn on **Live updates** in **Overview** or **Session → Segments** to see new observations without pressing Refresh. Overview updates values and progress bars in place when possible. Live updates pause on older segment pages and switch off when you close the panel. Charts and economy editors still use manual refresh. The displayed age is measured at the last redraw.

### Read the charts

- In **Session → Analytics**, choose **Observations** to space balance readings evenly or **Time** to show the elapsed time between them. The chart period leaves cumulative earnings, spending, net observed flow and purchase counts unchanged. Missed events can leave a difference between observed flow and a balance change.
- Use **UTC** or **Local** for session timestamps. Exported times stay in milliseconds since the Unix epoch.
- In **Leaderboard → Trends**, check the actual time span. The window ends at the last saved observation. A missing baseline can shorten the span, or an earlier baseline can make it longer.

### Shop and scenario controls

Overview and Shop show known upgrade levels before you open the in-game shop. A shovel estimate marked as a reference uses dated game data. Current offers still require a matching `/upgrade` reply.

Planner and Endgame keep edits as a draft until you select **Apply scenario values**. Refresh keeps the draft within its section. Leaving that section discards unapplied edits. Check the snapshot label on any previous result before comparing it with a new scenario.

### Language and keyboard shortcut

1. In Sunbird's plugin settings, choose **Open Snowball Lab settings**, or open **Diagnostics → Settings** inside Snowball Lab. Choose English or Russian. Sunbird's native plugin entries and export fields use English.
2. Turn on **Enable keyboard shortcut**. In Sunbird's plugin settings, edit **Open Snowball Lab statistics**. Include Ctrl or Alt.
3. Try the shortcut with Phoenix in focus. You can also choose **Open statistics** from Sunbird's plugin settings.

Disabling the shortcut releases it. After reloading the plugin or restarting Phoenix, your key choice is saved and the shortcut starts off. Enable it again when you want to use it.

### Coming in 2.2.1

When current stats are missing, the panel points you to saved history. If the clock moves backwards, **All** on the leaderboard explains how far back the chart can go. The Planner stops treating Enter as a request to calculate. After applying edits, choose the calculation you want.

## Troubleshooting

- **Plugin fails to load.** Check the Sunbird and Phoenix versions, especially if you installed an RC on Sunbird 0.8.2. Update the host before installing 2.2.1.
- **History looks empty.** Check the active Discord account, the exact WASM filename and **Diagnostics → Storage** before changing anything. A second installation may be reading separate storage. Keep your original data. Restoring an older backup can replace newer observations.
- **Account data is stale.** Run your own `/stats`, then `/upgrade` if needed. If the bot is unavailable, [review saved observations](#if-the-bot-is-unavailable).
- **MAX forecast is unavailable.** Calculate Fastest MAX for the same inputs first, unless you're already at MAX.
- **A slider looks clipped at one end.** Check the displayed value. Clipping in the native control leaves the numeric range unchanged.
- **Performance measurements.** Opt in through **Diagnostics → Performance**. Zero can mean below clock resolution. Unavailable Endgame comparisons also count as unsuccessful. Timings exclude host layout and visible frame latency. Synthetic probes may briefly block the interface.
- **Reporting a problem.** Include plugin and host versions, steps, and redacted screenshots or diagnostics. Never share raw storage, tokens, private messages or account/message IDs.

For the modeling contracts, see [game mechanics](GAME_MECHANICS.md), [Planner](wasm/PLANNER.md), [Forecast](wasm/FORECAST.md) and [Endgame](wasm/ENDGAME.md).
