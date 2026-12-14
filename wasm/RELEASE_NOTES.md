# ❄️ Snowball Lab 2.2.1-rc.2 — Native live-update continuity

**Development candidate — not published.** RC.2 keeps the native Overview controls mounted during compatible live observations, updating changed values and progress through the existing node APIs. No guest frame timer, simulated number tween, whole-screen animation or new animation API. Actual host interpolation is not promised; targeted Phoenix acceptance is pending. The published RC.1 remains available. Stable [2.2.0](https://github.com/01M/snowball-lab/releases/tag/v2.2.0) and its installation URL remain unchanged. Use the verified RC.1 release until RC.2 is accepted.

- Redesigned desktop navigation, account overview, leaderboard tables, session history and economy screens. Native progress, sliders, dropdowns, switches and explicit scenario Apply.
- Overview and Shop show known upgrade effects and levels without requiring a current shop quote solely to display progress. An eligible reference shovel effect is labelled as such; observed offers still require matching evidence.
- Planner shows a compact preview of the retained calculation above the editor, including original inputs and outdated state. Calculate remains explicit. Endgame keeps its applied projection separate from draft settings.
- Saved analytics shows recorded financial totals above balance history, with independent chart period and axis choices; observation order is the default, elapsed time remains available. Cumulative totals are not lifetime history.
- Optional live updates on Overview and the latest Session Segments page, enabled through a native switch for the open panel (below Overview statistics, or after Session Review timezone controls). No polling, game commands or background heavy calculations.
- English/Russian presentation, native plugin settings and shortcut editor (session opt-in), local/UTC session timestamps and guest performance diagnostics.
- Account-owned state, typed observation/storage results, generation-scoped callbacks and shared pure gameplay scheduling across the two existing model contracts.

**Host requirement:** Current rolling Prerelease Sunbird/Phoenix desktop with native `settings.define-shortcuts`. Published stable v0.8.2 lacks this import; do not install this candidate on that host. Candidate uses the pinned SDK main revision `1bdb51fca03045775a9509744d8b0505ead288ba`, Rust nightly required by upstream and Binaryen 134.a. The version floor is metadata; RC.2 is a new candidate and its host acceptance is pending. Windows desktop is the tested development environment; Linux/macOS are not independently verified. Older host compatibility is not a goal.

The observer, account-scoped storage identity and economy model contracts are preserved. Update in place after closing Phoenix normally and backing up plugin storage. No automatic game actions, new grants, or history import. SVG limitations and the text fallback remain documented; slider endpoint clipping is host-owned. This prerelease does not update the stable installation URL.

See [current candidate handoff](https://github.com/01M/snowball-lab/blob/main/wasm/NEXT.md), [integration audit](https://github.com/01M/snowball-lab/blob/main/wasm/SUNBIRD_INTEGRATION.md) and [user guide](https://github.com/01M/snowball-lab/blob/main/USER_GUIDE.md) for details.
