# Snowball Lab

Local personal Snowball statistics observer for Sunbird / Discord Phoenix. Passive analytics only; no command execution, network requests or input automation. Modified clients may violate Discord rules.

## Installation

Use Sunbird's + URL with `https://raw.githubusercontent.com/01M/snowball-lab/main/dist/snowball-lab-observer.js`. Disable older copies first. Run `/stats` and `/upgrade` manually, then open Snowball Lab in the channel header. URL-based automatic updates have not been verified.

## Status

Baseline 0.6.1. The native panel and storage were verified in earlier versions. The compact 0.6.1 panel still needs live testing. The offline model uses hypothetical throw cooldowns (5/10/15 seconds), independent cooldowns and a two-second action gap. No future prices are assumed.

See GAME_MECHANICS.md for confirmed facts and open questions.
