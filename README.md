<div align="center">

<img src="assets/snowball-mark.svg" width="96" height="96" alt="Snowball Lab logo">

# Snowball Lab

**More history. Deeper insights. A better way to play.**

Your snowball stats, leaderboard trends and upgrade strategies — right inside Discord Phoenix.

Developed by [**01M**](https://github.com/01M) · Built with Rust and WebAssembly.

[**Install Stable**](#option-1-install-via-url-recommended) · [Download WASM](https://github.com/01M/snowball-lab/releases/latest/download/snowball-lab.wasm) · [What's new](https://github.com/01M/snowball-lab/releases/latest) · [Report an issue](https://github.com/01M/snowball-lab/issues/new/choose)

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

Open a native panel to follow your progress, explore leaderboard trends and decide which upgrade to save up for next. Even after the bot stops taking commands, you can revisit saved sessions, export your journal and try a fully upgraded build in Endgame.

[**Snowball Lab 2.2.1 Stable**](https://github.com/01M/snowball-lab/releases/tag/v2.2.1) is the final release for Snowsgiving 2026.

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

## ❄️ Your season in review — 2.2.1

Sign in with the Discord account you used to play. Once Phoenix identifies your account, you can explore your saved history without a fresh bot reply.

- **Session → Analytics** shows what you earned, what you spent and how your balance changed over time.
- **Session → Journal** lets you export your retained events as JSON or CSV.
- **Leaderboard → Trends** shows how scores changed at each position and how much time your observations cover.
- **Economy → Endgame** lets you try a fully upgraded build even if you never reached MAX.

See the [user guide](USER_GUIDE.md) for chart controls, upgrade strategies and a worked MAX example.

## 📥 Get started

Snowball Lab 2.2.1 requires **Sunbird Desktop 0.8.3 or later** with a supported Discord Phoenix build. We recommend [Sunbird Stable 0.8.8](https://github.com/sunbird-tools/sunbird/releases/tag/v0.8.8). If you use Sunbird 0.8.2, update Sunbird first.

> **Already installed?** Quit Phoenix normally, back up your Sunbird plugin data and settings, then reopen Phoenix and update in place. Keep the exact name `snowball-lab.wasm`. Sunbird gives a file like `snowball-lab (1).wasm` separate storage. Keep your existing history and install only one copy.

### Option 1: Install via URL (recommended)

In Sunbird's plugin manager, choose **Install from URL** (**+ URL**) and paste the stable link.

```text
https://raw.githubusercontent.com/01M/snowball-lab/distribution/snowball-lab.wasm
```

Use the same URL for updates. Open Snowball Lab and check that the title shows **2.2.1**.

### Option 2: Download and install manually

Download [`snowball-lab.wasm`](https://github.com/01M/snowball-lab/releases/latest/download/snowball-lab.wasm) in your browser and choose **Install from File** in Sunbird. Use the raw URL above for URL installation. You can verify the download against [SHA256SUMS.txt](https://github.com/01M/snowball-lab/releases/latest/download/SHA256SUMS.txt).

### Open your stats

Open **Snowball Lab** from the channel header or choose **Open statistics** in Sunbird's plugin settings. To use a [keyboard shortcut](USER_GUIDE.md#language-and-keyboard-shortcut), enable it in **Diagnostics → Settings** after each plugin load.

If Snowball Bot is still available, run the commands yourself in a supported game channel.

| Command | What it provides |
| :--- | :--- |
| `/stats` | Your verified game state |
| `/upgrade` | Current shop offers |
| `/leaderboard` | A leaderboard observation |

Play normally and Snowball Lab records the supported responses it observes. **Refresh** redraws local information. After a restart, a fresh personal `/stats` reply is required for current account figures.

No Rust toolchain, separate application or external service is required.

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
| Validation and release | [Performance](wasm/PERFORMANCE.md), [release notes](wasm/RELEASE_NOTES.md), [third-party notices](THIRD_PARTY_NOTICES.md) |
| Project direction | [Roadmap](wasm/ROADMAP.md), [changelog](CHANGELOG.md) |
| Historical evidence | [Release records](wasm/RELEASE_VALIDATION.md), [redesign log](wasm/REDESIGN_WORKING_NOTES.md), [experiments](experiments/README.md), [benchmarks](benchmarks/README.md) |

If you're migrating from the old JavaScript plugin (`snowball-lab-observer.js`) or a standalone beta, disable it first. Its separate history stays with the old plugin.

## License

Original Snowball Lab source is available under the [MIT License](LICENSE). The Sunbird SDK is licensed under EUPL-1.2; third-party components retain their applicable licenses. See [Third-party notices](THIRD_PARTY_NOTICES.md) for scope and upstream source information. Release-specific notices and dependency sources accompany supported stable binaries on [GitHub Releases](https://github.com/01M/snowball-lab/releases).

Snowball Lab is an independent community project, not an official Discord or Snowsgiving application.

---

<div align="center">

**Make every snowball count.**

Made for Snowsgiving 2026. ☃️

</div>
