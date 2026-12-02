# ❄️ Snowball Lab 2.1.1 — Reliability Update

A small follow-up to 2.1.0 that keeps your stats accurate when the game refuses a command.

## What's fixed

Previously, certain normal Snowball Bot responses could cause Snowball Lab to mark your stats as outdated and ask you to run `/stats` again, even though no snowballs or coins had changed.

This update recognizes five additional responses:

| Situation | What changes |
| :--- | :--- |
| Throwing at yourself | No hit, miss or snowball consumption is recorded. |
| Throwing at a bot | Bot immunity is treated as a normal refusal, not a parser error. |
| Collecting with full pockets | The reported inventory is checked against your current stats. |
| Buying a maxed upgrade | The known upgrade level is checked. |
| Not enough coins | Balance and missing coins are checked, along with the price when a matching shop quote is available. |

Consistent refusals no longer invalidate your verified stats or shop information. If a response genuinely contradicts your tracked state, Snowball Lab still asks for fresh stats instead of guessing.

These five refusals are not recorded as successful gameplay events or added to the Event Journal. Your accuracy, income, spending and cooldown counters remain unaffected.

## Updating

Install again using the stable Sunbird URL after the release has been distributed:

```text
https://raw.githubusercontent.com/01M/snowball-lab/distribution/snowball-lab.wasm
```

Alternatively, download `snowball-lab.wasm` from the release assets and install the local file.

The storage format and plugin identity are unchanged from 2.1.0. Back up your existing history before updating and install in place; there is no need to remove your data. Run `/stats` for yourself after updating.

[What's new in 2.1.0](https://github.com/01M/snowball-lab/releases/tag/v2.1.0) · [Full changelog](https://github.com/01M/snowball-lab/blob/main/CHANGELOG.md) · [License and third-party notices](https://github.com/01M/snowball-lab/blob/main/THIRD_PARTY_NOTICES.md) · [Report an issue](https://github.com/01M/snowball-lab/issues/new/choose)

Happy Snowsgiving! ☃️
