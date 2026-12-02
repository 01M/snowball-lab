# Snowball Lab

Local personal Snowball statistics observer for Sunbird / Discord Phoenix. Passive analytics only; no command execution, network requests or input automation. Modified clients may violate Discord rules.

## Installation

Use Sunbird's + URL with the pinned release:
https://raw.githubusercontent.com/01M/snowball-lab/37c5edc749b902b5a71be82cb606e11042ef0161/dist/snowball-lab-observer.js

Disable older copies first. Run `/stats` and `/upgrade` manually, then open Snowball Lab in the channel header.

## Status

Observer 1.0.0: bounded 20,000-entry deduplication window; a fresh manual stats snapshot recovers a full window without reloading. Historical observation segment is saved locally, never merged into a new session. Old storage records remain supported.

Native panel and storage were verified in earlier versions. 1.0.0 was tested against a mocked environment, not yet live in QuickJS. The offline model uses hypothetical throw cooldowns (5/10/15 seconds), independent cooldowns and a two-second action gap. No future prices are assumed.

## Local tests

```sh
node tests/observer-regression.mjs
node tests/mock-executor.mjs 60
```

The timed test runs at a target 100 synthetic events per second in Node.js. It does not measure native UI, actual storage, or prove absence of memory leaks. The workload ends with a deliberately malformed event; its reported truth refers to the last valid state.

See GAME_MECHANICS.md for confirmed facts and open questions.
