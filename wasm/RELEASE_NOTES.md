# ❄️ Snowball Lab 2.2.1-rc.2 — A more refined experience

RC.2 builds on the redesign introduced in RC.1, with cleaner navigation, more consistent layouts, improved live updates and better-looking leaderboard charts.

## What's new since RC.1

- **Cleaner navigation.** Native tab and segmented controls now unify navigation, filters and chart settings across the plugin. Refresh sits alongside the main tabs.
- **A more consistent interface.** Refined spacing, shorter control labels in English and Russian, and clearer visual hierarchy across Overview, Leaderboard, Session, Economy and Diagnostics.
- **Improved live updates.** Overview updates its existing statistics and progress bars in place whenever possible, rather than rebuilding the entire screen for routine changes.
- **Clearer session analytics.** Recorded earnings, spending, net observed flow and purchases now have dedicated metrics. Chart and archive controls are easier to scan.
- **Refined leaderboard charts.** Fixed thick rectangular artifacts in Wide and Compact trend charts while retaining the bounded SVG renderer.
- **Polished economy screens.** More consistent balance and upgrade displays, with clearer Planner and Endgame scenario controls.

## Installation

> [!IMPORTANT]
> This is a prerelease for a compatible **Sunbird/Phoenix Prerelease** desktop build. Sunbird stable 0.8.2 does not support the required native shortcut API. Stable users should stay on [Snowball Lab 2.2.0](https://github.com/01M/snowball-lab/releases/tag/v2.2.0).

Use the plugin manager's **+ URL** option with the prerelease channel:

```text
https://raw.githubusercontent.com/01M/snowball-lab/distribution-prerelease/snowball-lab.wasm
```

Already using RC.1? Update the existing plugin in place to preserve your history. You can also [download the WASM directly](https://github.com/01M/snowball-lab/releases/download/v2.2.1-rc.2/snowball-lab.wasm).

## Good to know

- Existing history, storage format and economy calculations are unchanged. Snowball Lab remains a passive analytics plugin.
- Charts are approximate; if SVG charts become blank, switch to Text mode.
- Tested on Windows with Sunbird Prerelease. Linux and macOS have not been independently verified.

[User guide](https://github.com/01M/snowball-lab/blob/main/USER_GUIDE.md) · [Full changelog](https://github.com/01M/snowball-lab/blob/main/CHANGELOG.md) · [Report an issue](https://github.com/01M/snowball-lab/issues/new/choose)
