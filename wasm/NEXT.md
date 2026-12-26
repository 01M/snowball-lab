# Current handoff for main

**2026-12-26 · [Snowball Lab 2.2.1](https://github.com/01M/snowball-lab/tree/v2.2.1) is an unpublished Stable draft.** Tag creation was approved. Publication still needs separate, explicit owner approval after the client check. [2.2.0](https://github.com/01M/snowball-lab/releases/tag/v2.2.0) is Latest. The [prerelease channel](prerelease-channel.json) still serves [RC.2](https://github.com/01M/snowball-lab/releases/tag/v2.2.1-rc.2).

## Exact draft

- Annotated tag `v2.2.1` resolves to [78c73b9](https://github.com/01M/snowball-lab/commit/78c73b9d2bf6570fc86923e7e9b012021c539eab). [Release draft #6](https://github.com/01M/snowball-lab/actions/runs/51947503493) passed validation, [build](https://github.com/01M/snowball-lab/actions/runs/51947503493/job/160611710009) and draft creation. Draft ID `498390413`, prerelease flag off. Title and body match the [tagged release notes](https://github.com/01M/snowball-lab/blob/v2.2.1/wasm/RELEASE_NOTES.md).
- [Artifact 17911288526](https://github.com/01M/snowball-lab/actions/runs/51947503493/artifacts/17911288526) matched the downloaded WASM and checksum byte for byte. Verified ZIP SHA-256 `a41683fcb236aae10fc44617a6c66d916d4eeaeb3550149e07ac6e225d83e39c`. Both files and the separately uploaded license archive were downloaded again and verified with `verify_release.py`. The plugin manifest passed `check_manifest.py`.
- The [Stable manifest](licenses/v2.2.1.json) records the exact tagged build and 43 registry packages from its guest compiler log. `collect_notices.py` built a new archive. All 43 source archives, 137 extracted files, tagged notices, Rust notices and build identity passed review. Do not regenerate or replace the verified files for a documentation change.

| Draft asset | Bytes | SHA-256 |
| --- | ---: | --- |
| `snowball-lab.wasm` | 486805 | `d9a5c5512fa150ce6b418daa0d77ad2d27a2c6dafb06ed6fd84dcdb5aecdde94` |
| `SHA256SUMS.txt` | 85 | `01f7a0c6bbb9fc404206f74821357d34160e6717e506ba0f9c91590846d92168` |
| `THIRD_PARTY_LICENSES.zip` | 4446391 | `79a0b2a937e0e9a20cfdb8214c6ec9d5e6be6e33afe4fe0e43211bbc6e82a6d8` |

## Checks and boundaries

- [CI #192](https://github.com/01M/snowball-lab/actions/runs/51945346535) and [Release tooling #4](https://github.com/01M/snowball-lab/actions/runs/51945369379) passed on [286af7c](https://github.com/01M/snowball-lab/commit/286af7c3580069b249d65d89e51c3cb651663f37). The tag adds only the prior handoff. The tagged job passed 294 native tests, 14 manifest tests, both benchmarks and the optimized build. All 19 release tooling tests passed on the same tools. Keep SDK `1bdb51fca03045775a9509744d8b0505ead288ba`, Rust `nightly-2026-11-20` and Binaryen 134.a.
- The draft and CI #192 WASM hashes differ. All 714 defined functions matched after mapping function indices. Use only the **draft** file for acceptance. Its WIT passed on the SDK pin and Sunbird Desktop 0.8.3–0.8.8. 0.8.2 lacks the required shortcut interface. The loader floor is `2026.12.14.2141`. See [integration](SUNBIRD_INTEGRATION.md).
- The exact draft passed synthetic Wasmtime checks covering EN/RU navigation, saved history and exports, empty states, clock rollback, shortcut registration, account changes, Gateway fixtures and Planner. Separate source comparisons against 2.2.0 matched 26,136 simulations, chart data, history and exports. [Prior acceptance](https://github.com/01M/snowball-lab/blob/8c0dd0854efe78191bbdc03eda6d8e04ccac9df7/wasm/NEXT.md) covers the earlier functional checks and Trends correction. No full repeat needed.

## Client evidence and limits

The installed file matched the exact draft SHA-256. Owner screenshots on **Sunbird Prerelease** `2026.12.26.0243-ca1490b67-pre.1798253008` show all five sections, a verified personal stats reply, a recent leaderboard reply, saved segments, zero UI errors and no flagged storage records. The displayed window and score changes matched the retained snapshots. This confirms live stats and leaderboard ingestion on Prerelease only.

At MAX, the shovel effect was unknown. The exact WASM reproduced this with a shop reply before stats or with a different balance. A subsequent matching shop reply restored the observed effect in both synthetic cases. The original command order is unknown. No change to the tagged code.

The native plugin card shows 2.2.1, Gateway access and both settings actions. Wide Trends rendered for Hits, Coins and Pelted with All selected. Pelted also rendered in Text. All 15 displayed changes, three shared ranges and receipt spans matched the retained snapshots. A small change can appear flat on the common scale.

## Next steps

1. **Await the owner's decision on the existing draft.** The owner prefers to stay on Sunbird Prerelease. Stable compatibility was checked against WIT only. Direct Stable testing, client restart with the draft, physical shortcut activation and a live matching shop refresh remain unconfirmed. Keep those limits explicit. No repeat of the layout review is needed.
2. After owner acceptance and **separate publication approval**, recheck the draft against the [manifest](licenses/v2.2.1.json) using [the verifier](README.md#pre-publication-verification). Publish the existing draft only. Verify Latest, all three public assets, [Stable distribution](../.github/workflows/distribution.yml), raw URL bytes and the unchanged [prerelease selection](prerelease-channel.json). Update channel labels, [changelog](../CHANGELOG.md) and this handoff.

## Source map

See [AGENTS.md](../AGENTS.md), [architecture](../ARCHITECTURE.md), [build and verification](README.md) and [roadmap](ROADMAP.md). Account and storage code lives in `src/{account,persistence,observer}.rs`. Screens live in `src/ui/`, with scenario state in `src/scenario.rs`. Keep observation passive, preserve keys and history, and leave experiments and upstream untouched. Use historical audits only for targeted evidence.
