# Current handoff for main

**2026-12-26 · [Snowball Lab 2.2.1 Stable](https://github.com/01M/snowball-lab/releases/tag/v2.2.1) is Latest.** Published at 12:45 UTC with owner approval. The 2026 season is closed. The [README](../README.md) and [installation guide](../USER_GUIDE.md#install-snowball-lab) now direct users only to Stable. No release tasks remain.

## Published files

- Annotated tag `v2.2.1` resolves to [78c73b9](https://github.com/01M/snowball-lab/commit/78c73b9d2bf6570fc86923e7e9b012021c539eab). [Release draft #6](https://github.com/01M/snowball-lab/actions/runs/51947503493) produced the WASM and checksum. Later commits on `main` only record the inventory and documentation. The [tagged release notes](https://github.com/01M/snowball-lab/blob/v2.2.1/wasm/RELEASE_NOTES.md) match the published title and body.
- The [Stable manifest](licenses/v2.2.1.json) records the [tagged build](https://github.com/01M/snowball-lab/actions/runs/51947503493/job/160611710009). `collect_notices.py` built a separate archive. All 43 registry source packages, 137 extracted files, project notices, Rust notices and build identity passed review. `verify_release.py` verified the three draft assets and `check_manifest.py` verified the embedded manifest. Public downloads matched the reviewed files byte for byte.

| Release asset | Bytes | SHA-256 |
| --- | ---: | --- |
| `snowball-lab.wasm` | 486805 | `d9a5c5512fa150ce6b418daa0d77ad2d27a2c6dafb06ed6fd84dcdb5aecdde94` |
| `SHA256SUMS.txt` | 85 | `01f7a0c6bbb9fc404206f74821357d34160e6717e506ba0f9c91590846d92168` |
| `THIRD_PARTY_LICENSES.zip` | 4446391 | `79a0b2a937e0e9a20cfdb8214c6ec9d5e6be6e33afe4fe0e43211bbc6e82a6d8` |

- [Stable distribution #7](https://github.com/01M/snowball-lab/actions/runs/51949608768) updated only the WASM in [47c6ae6](https://github.com/01M/snowball-lab/commit/47c6ae66fe1fd104dcb99b813f3632d051f4929b). The [Stable URL](https://raw.githubusercontent.com/01M/snowball-lab/distribution/snowball-lab.wasm) and [Latest download](https://github.com/01M/snowball-lab/releases/latest/download/snowball-lab.wasm) returned the exact release bytes.
- The [prerelease URL](https://raw.githubusercontent.com/01M/snowball-lab/distribution-prerelease/snowball-lab.wasm) still serves [RC.2](https://github.com/01M/snowball-lab/releases/tag/v2.2.1-rc.2) at [cddd6da](https://github.com/01M/snowball-lab/commit/cddd6daa86686acac23018abd5c790cc0bac7b42). The WASM and published notice archive digests match the [unchanged selection](prerelease-channel.json).

## Build and compatibility

- [CI #192](https://github.com/01M/snowball-lab/actions/runs/51945346535) and [Release tooling #4](https://github.com/01M/snowball-lab/actions/runs/51945369379) passed on [286af7c](https://github.com/01M/snowball-lab/commit/286af7c3580069b249d65d89e51c3cb651663f37), the last code change. The tag adds only the prior handoff. The tagged job passed 294 native tests, 14 manifest tests, both benchmarks and the optimized build. All 19 release tooling tests passed on the same tools.
- Keep SDK `1bdb51fca03045775a9509744d8b0505ead288ba`, Rust `nightly-2026-11-20` and Binaryen 134.a. The CI and tagged builds have distinct hashes. All 714 defined functions matched after mapping function indices. Use the published component for exact comparisons.
- The released component passed WIT checks against the SDK pin and Sunbird Desktop 0.8.3–0.8.8. 0.8.2 lacks `settings.define-shortcuts`. The loader floor is `2026.12.14.2141`. See [integration](SUNBIRD_INTEGRATION.md).
- Synthetic Wasmtime checks on that file covered EN/RU navigation, saved history, exports, empty states, clock rollback, shortcut registration, account changes, Gateway fixtures and Planner. Source comparisons with 2.2.0 matched 26,136 simulations, chart data, history and exports.

## Client evidence and limits

The installed WASM matched the public SHA-256. Screenshots from **Sunbird Prerelease** `2026.12.26.0243-ca1490b67-pre.1798253008` showed the native plugin card, both settings actions, all five sections, saved segments, verified personal stats, leaderboard replies, zero UI errors and no flagged storage records. Wide Trends rendered for all three metrics and Text for Pelted. All 15 displayed changes, shared ranges and receipt spans matched retained observations. See [earlier acceptance](https://github.com/01M/snowball-lab/blob/8c0dd0854efe78191bbdc03eda6d8e04ccac9df7/wasm/NEXT.md) for the RC layout review.

Direct Sunbird Stable use, a full client restart with this exact file, physical shortcut activation and a matching live shop refresh remain unconfirmed. The MAX shovel showed an unknown effect. Synthetic checks reproduced this when shop data preceded stats or had a different balance. A subsequent matching shop reply restored the effect in both cases. The original command order is unknown.

## Returning next season

Read [AGENTS.md](../AGENTS.md), then check the current host, Phoenix and bot behavior before revisiting the [roadmap](ROADMAP.md). Preserve passive observation, filenames, account keys and history. No need to repeat accepted checks on unchanged screens. See [architecture](../ARCHITECTURE.md) and [build and verification](README.md). Account and storage code lives in `src/{account,persistence,observer}.rs`. Screens live in `src/ui/`, with scenario state in `src/scenario.rs`. Leave experiments and upstream untouched.
