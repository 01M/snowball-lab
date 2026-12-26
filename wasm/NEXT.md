# Current handoff for main

**2026-12-26 · Snowball Lab 2.2.1 prepared for Stable.** [2.2.0](https://github.com/01M/snowball-lab/releases/tag/v2.2.0) is still Latest. The [prerelease channel](prerelease-channel.json) serves [RC.2](https://github.com/01M/snowball-lab/releases/tag/v2.2.1-rc.2). No stable tag or publication has been authorized.

## Candidate

- Verify the new [main CI](https://github.com/01M/snowball-lab/actions/workflows/ci.yml) and its downloaded component before requesting approval for `v2.2.1`.
- Local Windows checks passed with the existing SDK pin `1bdb51fca03045775a9509744d8b0505ead288ba`, Rust `nightly-2026-11-20` and Binaryen 134.a. All 294 native, 14 manifest and 19 release tooling tests passed, along with both optimized benchmarks, component build, embedded manifest, header and SHA-256 checks.
- Sunbird Desktop 0.8.3 is the first compatible Stable. The loader compares build strings, so the floor is `2026.12.14.2141`. The built component passed WIT checks against the pin and 0.8.3–0.8.8. 0.8.2 lacks the settings interface required for shortcuts. See [integration](SUNBIRD_INTEGRATION.md).
- External synthetic checks matched 2.2.0 across 26,136 simulation cases, chart data, saved history and exports. A Wasmtime test host exercised both languages, navigation, empty views, clock rollback, shortcut registration, account changes, simulated Gateway events and explicit Planner calculations. Real Phoenix rendering, keyboard handling, disk persistence and live bot delivery remain unverified for this build.
- [Prior acceptance](https://github.com/01M/snowball-lab/blob/8c0dd0854efe78191bbdc03eda6d8e04ccac9df7/wasm/NEXT.md) covers the functional checks on [CI #190](https://github.com/01M/snowball-lab/actions/runs/49422005940) and the visual Trends correction on [CI #191](https://github.com/01M/snowball-lab/actions/runs/49423697644). Preserve that evidence for unchanged views. Tagged builds can differ from CI artifacts.

## Release sequence

1. After explicit tag approval, tag the verified `main` revision and monitor [Release draft](../.github/workflows/release.yml). Compare both draft files with the tagged run. Verify its actual component and embedded manifest.
2. Follow the [Stable notices procedure](README.md#stable-build-identity). Only RC builds get an automatic license bundle. Derive a new `licenses/v2.2.1.json` from the exact successful build job and WASM, run `collect_notices.py`, inspect and upload `THIRD_PARTY_LICENSES.zip` to the draft, then verify all three assets with `verify_release.py`. Never reuse RC identities or archives.
3. Run **one** owner check on current Sunbird Stable (0.8.8 as of this handoff) and supported Phoenix. Back up storage and settings with Phoenix closed. Update in place using the exact draft `snowball-lab.wasm`. Check opening, version, settings, history, navigation, one chart, empty-state help, shortcut on/off, restart and errors. Live and shortcut activation reset by design. With fresh stats, check Apply and deliberate Calculate. If the bot is unavailable, record live scenarios as untested.
4. Obtain **separate publication approval**. After publication check Latest, all three assets, [Stable distribution](../.github/workflows/distribution.yml), raw URL bytes and the unchanged [prerelease selection](prerelease-channel.json). Update channel labels, [changelog](../CHANGELOG.md) and this handoff.

## Source map

See [AGENTS.md](../AGENTS.md), [architecture](../ARCHITECTURE.md), [build and verification](README.md) and [roadmap](ROADMAP.md). Account and storage code lives in `src/{account,persistence,observer}.rs`. Screens live in `src/ui/`, with scenario state in `src/scenario.rs`. Keep observation passive, preserve keys and history, and leave experiments and upstream untouched. Use historical audits only for targeted evidence.
