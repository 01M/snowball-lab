<div align="center">

# ❄️ Snowball Lab

**A little companion for the Snowsgiving snowball game.**

Track your snowballs, see how you're doing, and keep a history of your games — right inside Discord Phoenix.

[**Download Snowball Lab**](https://github.com/01M/snowball-lab/releases/download/v2.0.0/snowball-lab.wasm) · [Releases](https://github.com/01M/snowball-lab/releases) · [Report an issue](https://github.com/01M/snowball-lab/issues)

![Release](https://img.shields.io/badge/release-v2.0.0-6baed6)
![Built with Rust](https://img.shields.io/badge/Rust-WebAssembly-30363d?logo=rust)

</div>

---

## What is Snowball Lab?

Snowball Lab is a [Sunbird](https://github.com/sunbird-tools/sunbird) plugin for Discord Phoenix, built for the 2026 Snowsgiving Snowball Bot. Instead of scrolling back through bot messages to see your progress, you can open a dedicated panel with your stats, leaderboard history and upgrade information in one place.

It's written in Rust, runs as a small WebAssembly plugin and uses Phoenix's native interface.

## What's inside

| Screen | What you can see |
| :--- | :--- |
| 🎯 **Overview** | Snowball inventory, coins, hits, accuracy and current upgrades. |
| 🏆 **Leaderboard** | The top ten, your current position and charts of previous leaderboard snapshots. |
| 📊 **Session** | Hits, misses, coins earned, accuracy and a history of saved sessions. |
| 🛒 **Economy** | Current upgrade prices and effects, with offline what-if comparisons. |
| 🔍 **Diagnostics** | Data freshness, connection and parser status, and saved history. |

Your history is stored locally, so you can look back at previous sessions even after restarting the client. The economy estimates are hypothetical, not guaranteed game outcomes.

## Get started

**You'll need Discord Phoenix with Sunbird installed.**

1. Download [`snowball-lab.wasm`](https://github.com/01M/snowball-lab/releases/download/v2.0.0/snowball-lab.wasm) from the latest stable release.
2. Open Sunbird's plugin manager and install the local WASM file.
3. In the Snowball Bot channel, run `/stats` for yourself.
4. Open **Snowball Lab** from the channel header.

Run `/upgrade` to populate the shop and `/leaderboard` to capture a leaderboard snapshot. Press **Refresh** in the panel whenever you want to see the latest observations.

That's it. No Rust toolchain or separate application needed.

> If you're upgrading from an old beta or the JavaScript version, disable the old plugin first. Their existing history is separate from the stable WASM release.

## Under the hood

Snowball Lab is an independent community project, not an official Discord or Snowsgiving application. The current stable release is **2.0.0**. It has been tested on Windows with Phoenix. The main branch contains the prepared **2.1.0** sources; the final build passed; host smoke and publication remain pending. The stable download above remains v2.0.0 until publication. See the [2.1.0 release notes](wasm/RELEASE_NOTES.md) for the upcoming changes and upgrade precautions.

Curious about how it works, or want to build it yourself?

- [Build from source](wasm/README.md)
- [Game mechanics and observations](GAME_MECHANICS.md)
- [Architecture](ARCHITECTURE.md)
- [Changelog](CHANGELOG.md)

The original [JavaScript version](https://raw.githubusercontent.com/01M/snowball-lab/9e9a99048fbdead2f290a10dfc23f097fe51ba26/dist/snowball-lab-observer.js) is still available if you prefer it.

---

<div align="center">

Made for Snowsgiving 2026. ☃️

</div>
