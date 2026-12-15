<div align="center">

<img src="assets/snowball-mark.svg" width="96" height="96" alt="Snowball Lab logo">

# Snowball Lab

**More history. Deeper insights. A better way to play.**

Your snowball stats, leaderboard trends and upgrade strategies — right inside Discord Phoenix.

Developed by [**01M**](https://github.com/01M) · Built with Rust and WebAssembly.

[**Install stable**](#option-1-install-via-url-recommended) · [**Install prerelease**](#prerelease-channel) · [Download WASM](https://github.com/01M/snowball-lab/releases/latest/download/snowball-lab.wasm) · [What's new](https://github.com/01M/snowball-lab/releases/latest) · [Report an issue](https://github.com/01M/snowball-lab/issues/new/choose)

![Release](https://img.shields.io/github/v/release/01M/snowball-lab?color=6baed6)
[![CI](https://github.com/01M/snowball-lab/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/01M/snowball-lab/actions/workflows/ci.yml)
![Built with Rust](https://img.shields.io/badge/Rust-WebAssembly-30363d?logo=rust)
![Languages](https://img.shields.io/badge/languages-EN%20%2F%20RU-6baed6)
[![License: MIT](https://img.shields.io/badge/license-MIT-6baed6)](LICENSE)
[![WASM release downloads](https://img.shields.io/github/downloads/01M/snowball-lab/snowball-lab.wasm?displayAssetName=false&label=WASM%20downloads&color=6baed6)](https://github.com/01M/snowball-lab/releases)

</div>

---

## What is Snowball Lab?

Snowball Lab is a [Sunbird](https://github.com/sunbird-tools/sunbird) plugin for Discord Phoenix, built for the 2026 Snowsgiving snowball game.

Instead of scrolling through bot messages to see how you're doing, open a native panel to follow your progress, explore historical statistics and decide which upgrade to save up for next.

Whether you're casually collecting snowballs or chasing the leaderboard, Snowball Lab makes your progress easier to understand.

## ✨ What's inside

| Screen | Explore |
| :--- | :--- |
| **🎯&nbsp;Overview** | Inventory, coins, hits, accuracy, upgrade levels and their current effects. |
| **🏆&nbsp;Leaderboard** | Hits, Coins and Pelted rankings, historical trends, time windows and personal rank history. |
| **📊&nbsp;Session** | Saved segments, an event journal, balance charts, earnings, spending and accuracy analysis. |
| **🛒&nbsp;Economy** | Current shop offers, upgrade comparisons, offline simulations, timing controls and a saved price catalog. |
| **🔍&nbsp;Diagnostics** | Observation freshness, storage usage, redacted diagnostic export and plugin settings. |

**Keep your progress.** Save up to 1,024 journal events, 256 session segments and 2,048 leaderboard snapshots per category. Cumulative journal statistics remain available as older entries are evicted. Export your retained events as JSON or CSV.

**Make informed decisions.** Compare upgrade effects and estimated outcomes using your observed shop prices and configurable playstyle assumptions.

**Make it yours.** Switch between English and Russian, choose independent chart modes, or enable optional Composer Quick Actions and a keyboard shortcut to open your stats.

## ❄️ Road to MAX and Beyond — 2.2.0

<img src="assets/social-preview.svg" alt="Snowball Lab 2.2.0 — Road to MAX and Beyond" width="880">

**Plan smarter. Upgrade faster. Go beyond MAX.**

Version 2.2.0 introduces a complete economy toolkit. Check the [latest published release](https://github.com/01M/snowball-lab/releases/latest) for availability; the stable installation URL is updated after release verification and distribution.

| Feature | Explore |
| :--- | :--- |
| **Upgrade catalog** | All 30 levels, dated reference prices, observed quotes and remaining cost. |
| **Strategy Planner** | Model purchase sequences for hits, ending coins or fastest progression to MAX. |
| **MAX forecast & payback** | Explore model quantiles, incomplete runs and next-level cost recovery. |
| **Endgame insights** | Project MAX gameplay and compare eligible retained observations with a same-span model. |
| **Collection policies** | Any space or full shovel yield, with explicit interval and horizon controls. |
| **Performance** | Opt-in local guest timings and isolated synthetic probes. |

Start with the [user guide](USER_GUIDE.md), [2.2.0 release notes](https://github.com/01M/snowball-lab/releases/tag/v2.2.0) and [validation status](wasm/RELEASE_VALIDATION.md). All calculations are hypothetical and local; no automatic game actions.

## 📥 Get started

**You'll need Discord Phoenix with Sunbird installed.**

### Option 1: Install via URL (recommended)

Open Sunbird's plugin manager, choose **+ URL** and paste:

```text
https://raw.githubusercontent.com/01M/snowball-lab/distribution/snowball-lab.wasm
```

This link serves the stable WASM from the distribution branch. To update, install again using the same link after a new stable build is distributed.

### Option 2: Download and install manually

Download [`snowball-lab.wasm`](https://github.com/01M/snowball-lab/releases/latest/download/snowball-lab.wasm) and install it through Sunbird's local plugin installer. Release assets and their checksums remain available on [GitHub Releases](https://github.com/01M/snowball-lab/releases).

### Prerelease channel

For users on current compatible Sunbird/Phoenix **Prerelease**, Snowball Lab [2.2.1-rc.2](https://github.com/01M/snowball-lab/releases/tag/v2.2.1-rc.2) is the selected release for the separate **+ URL** channel (see [NEXT.md](wasm/NEXT.md) for synchronization status):

```text
https://raw.githubusercontent.com/01M/snowball-lab/distribution-prerelease/snowball-lab.wasm
```

This separate channel mirrors the exact verified, published RC binary; no rebuild is performed. Choose one channel and update the existing plugin in place, preserving history. Reinstall using the same chosen URL to obtain a subsequently distributed release. Published Sunbird stable 0.8.2 lacks the RC's native shortcut API; use the stable link above on that host. Direct [WASM download](https://github.com/01M/snowball-lab/releases/download/v2.2.1-rc.2/snowball-lab.wasm) remains available for manual file installation.

### Start playing

1. In the Snowball Bot channel, run `/stats` for yourself.
2. Open **Snowball Lab** from the channel header.

| Command | What it provides |
| :--- | :--- |
| `/stats` | Your verified game state |
| `/upgrade` | Current shop offers |
| `/leaderboard` | A leaderboard observation |

Play normally and Snowball Lab records the supported responses it observes. **Refresh** redraws the latest local information; it does not send game commands.

No Rust toolchain, separate application or external service is required.

> **Updating from a previous version?**
>
> Close Phoenix normally and back up your existing plugin storage before installing the update in place. Do not delete your history. Older versions may not be able to read newer storage formats. If you're switching from the JavaScript version or an old beta, disable the old plugin first; its separate history is not imported.

## 🔒 Local by design

Snowball Lab is written in Rust, runs as a WebAssembly plugin and uses Phoenix's native interface. It observes incoming game messages and stores history locally. It does not automate gameplay or send commands on your behalf.

The optional Quick Actions menu copies literal commands or opens the statistics panel. Journal exports omit account and message IDs, but still contain personal gameplay statistics.

Statistics reflect observed responses, not necessarily your complete account history. Economy simulations are estimates, not guaranteed game outcomes. Leaderboard trends track positions rather than individual players.

If SVG charts become incomplete during a long session, switch to Text mode or restart Phoenix. Snowball Lab has primarily been tested on Windows.

## 🛠️ Under the hood

Want to explore the source, build the plugin yourself or understand how its numbers are calculated?

| Start here | Documentation |
| --- | --- |
| Using the plugin | [User guide](USER_GUIDE.md), [published release notes](https://github.com/01M/snowball-lab/releases/latest) |
| Contributing | [Agent/development instructions](AGENTS.md), [current handoff](wasm/NEXT.md), [build and release guide](wasm/README.md) |
| Understanding the implementation | [Architecture](ARCHITECTURE.md), [game mechanics](GAME_MECHANICS.md), [storage](ARCHITECTURE.md#storage), [chart rendering](wasm/CHART_RENDERING.md) |
| Understanding estimates | [Planner](wasm/PLANNER.md), [Optimizer](wasm/OPTIMIZER.md), [Forecast and payback](wasm/FORECAST.md), [Endgame](wasm/ENDGAME.md) |
| Validation and release | [Performance](wasm/PERFORMANCE.md), [development release notes](wasm/RELEASE_NOTES.md), [third-party notices](THIRD_PARTY_NOTICES.md) |
| Project direction | [Roadmap](wasm/ROADMAP.md), [changelog](CHANGELOG.md) |
| Historical evidence | [Release records](wasm/RELEASE_VALIDATION.md), [redesign log](wasm/REDESIGN_WORKING_NOTES.md), [experiments](experiments/README.md), [benchmarks](benchmarks/README.md) |

> **Stable vs development:** [v2.2.0](https://github.com/01M/snowball-lab/releases/tag/v2.2.0) is the published stable release. The published [2.2.1-rc.2 prerelease](https://github.com/01M/snowball-lab/releases/tag/v2.2.1-rc.2) introduces redesigned screens, explicit scenario Apply, optional live updates and a simplified architecture. Its current artifact, test evidence and host requirements are in [NEXT.md](wasm/NEXT.md). In particular, 2.2.1-rc.2 needs Sunbird Prerelease with the native shortcut import; the published Sunbird 0.8.2 is not sufficient. The stable URL remains unchanged; the separate [Prerelease channel](#prerelease-channel) serves the verified RC.

The historical, unmaintained [JavaScript version](https://raw.githubusercontent.com/01M/snowball-lab/9e9a99048fbdead2f290a10dfc23f097fe51ba26/dist/snowball-lab-observer.js) is still available as a separate legacy implementation.

## License

Original Snowball Lab source is available under the [MIT License](LICENSE). The Sunbird SDK is licensed under EUPL-1.2; third-party components retain their applicable licenses. See [Third-party notices](THIRD_PARTY_NOTICES.md) for scope and upstream source information. Release-specific notices and dependency sources accompany supported stable binaries on [GitHub Releases](https://github.com/01M/snowball-lab/releases).

Snowball Lab is an independent community project, not an official Discord or Snowsgiving application.

---

<div align="center">

**Make every snowball count.**

Made for Snowsgiving 2026. ☃️

</div>
