# Snowball Lab 2.1.0

**Final source prepared; publication pending.** The current downloadable stable release remains v2.0.0.

A Rust/WebAssembly observer for the Snowsgiving snowball game in Sunbird / Discord Phoenix.

## What's new

- **Overview:** clearer inventory, account/segment statistics, observed upgrade effects and freshness.
- **Leaderboard:** Hits, Coins and Pelted history, observed personal rank changes, time windows and charts of top-ten positions.
- **Session:** 256 saved segments, 1024 retained journal events, cumulative observed totals, accuracy intervals, filters, pagination and JSON/CSV export.
- **Economy:** validated current offers, observed price catalog, one-hour offline comparison and simulation, configurable throw timing. These estimates are hypothetical, not live forecasts.
- **Diagnostics and settings:** storage fill/status, redacted aggregate copy, English/Russian interface, optional Composer quick actions and desktop shortcut.

The plugin only observes incoming game messages. Refresh redraws local data; Quick Actions copies literal commands, it does not send them. The only explicit SDK grant is gateway. No external service, telemetry or automation companion is required.

## Installation and upgrade

Install the released snowball-lab.wasm via Sunbird's local plugin installer once published. If updating v2.0.0 or a 2.1 development build, close Phoenix normally, back up the active storage file and update in place without deleting it. Keep plugin identity snowball-lab. Disable any other JS/beta observer. Their separate history is not imported.

Run self /stats to establish current state; /upgrade and /leaderboard supply shop and leaderboard observations. Open Snowball Lab from the channel header. Older historical state is not resumed as live state.

## Known limitations

- Journal v4 reads valid v3 data at the same key; v1 archive layout is retained with a larger limit. Older builds may reject expanded archives or v4 journal data. Do not silently downgrade. A compatible pre-upgrade backup is needed for rollback, and restoring it loses later observations.
- History is bounded and observation-based; it cannot reconstruct missed events. The archive does not establish full collection/purchase activity. Cumulative journal totals are not lifetime game totals. The local JSON storage may include account/message IDs; keep backups private. Exports omit these IDs but contain personal timestamps and gameplay statistics.
- Queued writes are not disk confirmation; host read failure and absence are ambiguous, and multiple key writes are not transactional. Normal restart was checked, not crash/power-loss durability.
- Sunbird desktop has a shared limit of 1024 unique SVG assets in the inspected source. Trends defaults to Wide SVG; Balance history defaults to Text. If SVG charts disappear or are incomplete, switch to Text or restart Phoenix. Text has approximate resolution. The host restriction remains; these are mitigations.
- Leaderboard curves represent positions, not individual players. Receipt ages and chart windows do not guarantee live freshness. Wilson intervals assume independent throws, not proof of game fairness. Economy models use observed prices and assumed timing.
- Host layout, clipboard behavior, shortcut conflicts and all rare account/event transitions are not guaranteed. Tested principally on Windows; other platforms and all dynamic Russian strings have not been comprehensively verified.

## Validation

Dev.47 passed 166/166 native tests, optimized native benchmark and pinned SDK packaging, and showed in-place history continuity and normal restart in Phoenix. Dev.48 was observed on Sunbird host 2026.12.02.1126-eee357b with zero UI errors and 0/8 storage warnings, Text chart rendering and first-page controls. Dev.49 separates chart modes based on user feedback. Final source passed 166/166 native tests in 0.23 s on 7c176e9. A chart UI callback compilation error was corrected without changing native test inputs; clean pinned SDK packaging passed on 006424a209ed3d1f5b84f92a6fe2334a4f7af4c7. The local component is 303305 bytes, reported SHA-256 `10716b807bd9bd5c49bbfbd1c45cd946fd06f3e010bc53e1d13ac287d4ccc6d2`. Final host smoke and publication remain pending. See [release checklist](RELEASE_CHECKLIST.md) for the detailed evidence ledger and remaining cases. Native timings are not host/disk measurements.

Previous release notes remain available at [v2.0.0](https://github.com/01M/snowball-lab/blob/v2.0.0/wasm/RELEASE_NOTES.md).
