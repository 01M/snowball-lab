# Local snowball sandbox

A small, deterministic mechanics test stand. Run from the repository root:

```sh
node experiments/local-sandbox/replay.mjs
```

The runner automatically replays three fixed synthetic scenarios using a virtual clock. It checks inventory bounds, independent cooldown rejection, hits/misses, full and empty inventory, and conservation of coins and snowballs. Hit outcomes are supplied by fixtures; it does not infer a random-number generator.

The 3-second throw and 18-/30-second collect cooldowns are based on reported observations, not a verified server specification. Exact boundary and rejected-action behavior are assumptions of this mock. The third scenario reproduces aggregate reported totals before purchases; its order and timestamps are synthetic, not an actual event trace.

The stand is independent of the WASM plugin. It contains no Discord integration, credentials, command transmission, live scheduler or upgrade purchases. It runs once and exits. The tests validate the mock's behavior, not the live bot.
