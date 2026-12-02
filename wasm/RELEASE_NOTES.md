# ❄️ Snowball Lab 2.1.0 — Beyond the Snowball

**More history. Deeper insights. A better way to play.**

Snowball Lab started as a simple way to keep track of your snowballs. With 2.1.0, it becomes a much more complete companion for the Snowsgiving snowball game.

Explore your performance over time, follow leaderboard changes, understand where your coins go, compare upgrade strategies, and keep a detailed record of your progress — all without leaving Discord Phoenix.

Nearly every part of Snowball Lab has been revisited, from the interface you interact with to the way your history is recorded and preserved.

## ✨ Update highlights

| Feature | What's new |
| :--- | :--- |
| 📊 **Event Journal** | A detailed history of up to 1,024 recorded game events |
| 🏆 **Expanded Leaderboards** | Hits, Coins and Pelted, with historical trends and personal rankings |
| 💰 **Economy Insights** | Improved upgrade comparisons, simulations and a saved price catalog |
| 📈 **Session Analytics** | Earnings, spending, accuracy, balance history and cumulative statistics |
| 🎨 **Refined Interface** | Redesigned layouts, improved navigation and flexible chart modes |
| 🌐 **Localization** | English and Russian interfaces |
| 📁 **Expanded History** | Eight times more saved segments and leaderboard snapshots per category |
| ⚡ **Under the Hood** | Improved reliability, optimized data processing and stronger validation |

---

## 🎯 A better Overview

Your most important statistics are now easier to read at a glance.

- Improved inventory and accuracy indicators.
- Clearer upgrade levels and their current effects.
- Separate account-wide and session statistics.
- More informative freshness indicators.
- Clear distinction between historical information and your latest verified game state.

Snowball Lab remembers your history without pretending that old information is still current.

## 🏆 Follow the leaderboard

Leaderboards are no longer limited to a single score category.

Explore **Hits, Coins and Pelted**, each with its own independently saved history.

- Up to **2,048 snapshots per category**.
- Time windows covering 15 minutes, 1 hour, 6 hours, 24 hours, or all retained history.
- Changes in top-ten scores over your selected period.
- Historical trend charts with a shared scale.
- Personal ranking history, including your last, best and worst observed positions.
- Rank changes between observations.

See how the competition develops rather than just where everyone stands right now. Trend charts follow leaderboard positions, not individual players.

## 📊 Your snowball journey, recorded

The new **Event Journal** keeps a detailed record of your observed gameplay.

Every accepted event can tell part of the story: collecting snowballs, hitting or missing a target, buying an upgrade, receiving a cooldown response, or checking your stats.

### More room for your history

| Storage | 2.0.0 | 2.1.0 |
| :--- | ---: | ---: |
| Saved segments | 32 | **256** |
| Leaderboard snapshots per category | 256 | **2,048** |
| Leaderboard categories | 1 | **3** |
| Event journal | — | **1,024** |
| Personal rank history | — | **128 per category** |
| Saved upgrade quotes | — | **40** |

Filter your journal by throws, collections, purchases or stats, and browse saved observations without scrolling through hundreds of Discord messages.

Cumulative journal statistics remain available even when older individual events are removed to make room for new ones.

### Understand your performance

The new Saved Analytics view brings together:

- Snowballs collected.
- Successful and missed throws.
- Observed accuracy.
- Coins earned and spent.
- Net observed coin flow.
- Verified purchases.
- Historical balance charts.

Accuracy analysis also includes statistical uncertainty intervals, helping put small samples and unusually lucky or unlucky streaks into perspective.

### Your data, your choice

Export your retained event journal as **JSON or CSV** for further analysis, spreadsheets or personal record-keeping.

Exports include gameplay observations without account IDs, message IDs or raw Discord messages.

---

## 🛒 Make more informed upgrades

The Economy section has been reorganized into five dedicated views.

| View | Purpose |
| :--- | :--- |
| **Shop** | Understand available upgrades, prices, effects and affordability. |
| **Comparison** | Compare the expected impact of individual upgrades. |
| **Simulation** | Explore possible purchase sequences and their expected outcomes. |
| **Timing** | Adjust the assumed interval between throws to better reflect your playstyle. |
| **Catalog** | Review previously observed upgrade prices and effects. |

Compare upgrades across different playstyles, estimate potential earnings, and see how a purchase might affect your performance over the next hour.

The simulation considers affordability, purchase costs, collection cooldowns, inventory capacity and hit probability. It also shows a range of possible outcomes rather than presenting a single number as a certainty.

All calculations run locally. No commands are sent, and no upgrades are purchased automatically.

## 🎨 A more polished experience

Snowball Lab 2.1.0 introduces a broad visual refresh across all five main screens.

- More consistent spacing, typography and visual hierarchy.
- Cleaner navigation and dedicated subsections.
- Improved tables, numerical formatting and progress indicators.
- Compact summaries and more useful empty states.
- Paginated history with dedicated filters.
- Expandable explanations for advanced statistics.
- Independent Wide, Compact and Text chart modes.

The goal is simple: make everyday information easy to find, while keeping more detailed analysis available when you need it.

## ⚡ Quick Actions

Access Snowball Lab directly from the message composer with the optional Quick Actions button.

Quickly copy `/collect` or `/throw`, or open your statistics panel.

Prefer keyboard shortcuts? Enable a local shortcut using **Ctrl + Alt + 7, 8 or 9**.

Both features are optional. Quick Actions never sends commands on your behalf, and keyboard interception is disabled after restarting the plugin.

## 🌐 Now available in English and Russian

Switch your interface language directly from Settings.

The localization covers the main screens, navigation, statistics, settings and numerical presentation.

Your language, Composer preference and shortcut preset are saved locally.

## 🛡️ Reliability, privacy and performance

A considerable amount of work went into the parts of Snowball Lab you don't normally see.

- Stronger verification of personal game statistics.
- Improved handling of duplicate, delayed and incomplete responses.
- Better recovery when observed game state becomes inconsistent.
- More conservative storage handling to help protect existing history.
- Optimized serialization, chart calculations and simulation caching.
- Expanded diagnostics with storage usage, observation status and a redacted diagnostic export.

Snowball Lab remains a **local, observer-only plugin**. No external account, separate application or telemetry service is required. It does not automate gameplay.

### Built with Rust. Validated with care.

| Technical details | Specification |
| :--- | :--- |
| Native regression tests | **166 passed** |
| Optimized WASM component | **296 KiB** |
| Runtime | Sunbird / Discord Phoenix |
| Explicit permissions | Gateway only |

---

## 📥 Installation and updating

**Install via URL (recommended):** Open Sunbird's plugin manager, choose **+ URL** and paste:

```text
https://raw.githubusercontent.com/01M/snowball-lab/distribution/snowball-lab.wasm
```

The URL points to the stable distribution build. Reinstall from the same URL to update once a newer stable build is distributed.

**Manual installation:** Download `snowball-lab.wasm` from the release assets and install it through Sunbird's local plugin installer.

After installation, run `/stats` for yourself in the Snowball Bot channel and open **Snowball Lab** from the channel header.

Run `/upgrade` and `/leaderboard` to populate the Economy and Leaderboard sections.

No Rust installation or separate application is needed.

> **Updating from a previous version?**
>
> Close Phoenix normally and back up your existing plugin storage before updating. Install the new version without deleting your history. Older versions may not be able to read data written by 2.1.0. History from separate JavaScript and older beta installations is not imported.

## 📌 A few things to know

- Statistics reflect observed game responses, not necessarily your complete account history.
- Economy simulations are estimates based on observed upgrade prices and assumed timing.
- Sunbird currently has a limited SVG asset registry. If a chart becomes incomplete during a long session, switch to Text mode or restart Phoenix.
- This release has primarily been tested on Windows. Local storage writes may be queued; normal restart recovery was tested, but abrupt shutdown durability is not guaranteed.

---

**Snowball Lab 2.1.0 is about making every snowball count.**

Whether you're casually collecting snowballs or chasing the leaderboard, you now have more ways to understand your progress.

Happy Snowsgiving! ☃️

[Full changelog](https://github.com/01M/snowball-lab/blob/main/CHANGELOG.md) · [Report an issue](https://github.com/01M/snowball-lab/issues) · [Source code](https://github.com/01M/snowball-lab)
