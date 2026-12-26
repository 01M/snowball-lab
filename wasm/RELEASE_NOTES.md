# ❄️ Snowball Lab 2.2.1 — Your season in review

**Look back at your throws, your upgrades and the race for first place.**

Snowball Lab 2.2.1 makes it easier to revisit Snowsgiving 2026. Even if the bot has stopped taking commands, open **Session → Analytics** to review your saved results or **Session → Journal** to export the events behind them.

Developed by [01M](https://github.com/01M).

## What's new since 2.2.0

- **Find your way around.** All five screens have a new layout with compact native controls, shorter English and Russian labels, and **Refresh** beside the main tabs.
- **Watch your progress.** Turn on **Live updates** in Overview or Session → Segments. Overview updates values and progress bars in place when possible. Live updates pause while you browse older segments and switch off when you close the panel.
- **Follow your coins.** See cumulative earnings, spending, net observed flow and purchases together. Space balance readings evenly or show the real time between them. Switch session timestamps between local time and UTC.
- **Read the leaderboard.** Wide and Compact trend charts now draw finer lines without the thick blocks that obscured some scores. Check how much time the available snapshots cover, even if your clock moved backwards.
- **Plan your next upgrade.** See known levels and effects before opening the shop, with reference estimates clearly marked. Adjust Planner and Endgame scenarios, then choose **Apply scenario values**. In Planner, choose **Calculate** separately to run a strategy, forecast or payback estimate.
- **Get back to your stats.** Open statistics or settings directly from Sunbird and customize the optional keyboard shortcut. Diagnostics makes it easier to check data freshness and storage. When current stats are missing, the panel points you to saved history.

## Installation

Use **Sunbird Desktop 0.8.3 or later** with a supported Discord Phoenix build. We recommend [Sunbird Stable 0.8.8](https://github.com/sunbird-tools/sunbird/releases/tag/v0.8.8).

**Updating from 2.2.0 or a release candidate?** Quit Phoenix normally, back up your plugin data and settings, then reopen Phoenix and update in place. Keep the exact filename `snowball-lab.wasm` so Sunbird uses your existing storage.

Once 2.2.1 reaches the stable channel, choose **Install from URL** in Sunbird's plugin manager and paste this link.

```text
https://raw.githubusercontent.com/01M/snowball-lab/distribution/snowball-lab.wasm
```

To install this exact version directly, download `snowball-lab.wasm` from the assets below and choose **Install from File**.

## Good to know

- Your existing history format, economy calculations and permissions stay the same. Snowball Lab only observes incoming game replies.
- Sign in with the account you used to play. Saved history remains separate from current stats, which require a fresh personal `/stats` reply after restarting Phoenix.
- Your shortcut keys are remembered. Enable the shortcut again after each plugin reload.
- If a chart goes blank, switch to **Text**.
- Linux and macOS have not been independently verified.

[User guide](https://github.com/01M/snowball-lab/blob/main/USER_GUIDE.md) · [Full changelog](https://github.com/01M/snowball-lab/blob/main/CHANGELOG.md) · [Report an issue](https://github.com/01M/snowball-lab/issues/new/choose)
