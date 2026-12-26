# Third-party notices and licensing scope

The original Snowball Lab source and documentation, to the extent the project contributors have the rights to license them, are offered under the [MIT License](LICENSE). This does not relicense third-party code, dependencies, trademarks or assets. Any third-party material remains subject to its own terms.

## Sunbird SDK

The 2.2.1 source and both published release candidates pin [Sunbird SDK 0.8.2, revision 1bdb51fca](https://github.com/sunbird-tools/sunbird/tree/1bdb51fca03045775a9509744d8b0505ead288ba). Its [workspace manifest](https://github.com/sunbird-tools/sunbird/blob/1bdb51fca03045775a9509744d8b0505ead288ba/Cargo.toml) declares EUPL-1.2. The [license at that revision](https://github.com/sunbird-tools/sunbird/blob/1bdb51fca03045775a9509744d8b0505ead288ba/LICENSE) applies to that SDK. The first compatible desktop host on Stable is Sunbird 0.8.3.

## 2.2.1 release evidence and scope

The published prereleases have independent guest build inventories and notice archives. The [RC.1 workflow](https://github.com/01M/snowball-lab/actions/runs/49387562402) prepared the [RC.1 bundle](https://github.com/01M/snowball-lab/releases/download/v2.2.1-rc.1/THIRD_PARTY_LICENSES.zip). The [RC.2 workflow](https://github.com/01M/snowball-lab/actions/runs/49425562609) prepared the [RC.2 bundle](https://github.com/01M/snowball-lab/releases/download/v2.2.1-rc.2/THIRD_PARTY_LICENSES.zip). The [prerelease selection](wasm/prerelease-channel.json) records the current RC tag, source commit and hashes.

The [Stable 2.2.1 archive](https://github.com/01M/snowball-lab/releases/download/v2.2.1/THIRD_PARTY_LICENSES.zip) was collected separately from the [tagged build](https://github.com/01M/snowball-lab/actions/runs/51947503493/job/160611710009). The [Stable manifest](wasm/licenses/v2.2.1.json) identifies the released WASM and the 43 registry packages compiled during the guest build, including build dependencies. The archive contains their source packages and notices, the tagged project notices and the pinned Rust toolchain notices.

See the [collection and verification procedure](wasm/README.md#release-specific-notices) and [published file hashes](wasm/NEXT.md#published-files).

## Earlier SDK revisions

Snowball Lab's Rust/WASM plugin uses the Sunbird SDK, its macros and generated interfaces from [sunbird-tools/sunbird](https://github.com/sunbird-tools/sunbird). The build scripts for v2.1.0, v2.1.1, v2.1.2 and v2.2.0 pinned upstream revision [3c0869fec4353e1dd46355c78f9b515c9eb0ffda](https://github.com/sunbird-tools/sunbird/tree/3c0869fec4353e1dd46355c78f9b515c9eb0ffda). The upstream workspace declares EUPL-1.2.

- [Upstream source and copyright/license notices](https://github.com/sunbird-tools/sunbird/tree/3c0869fec4353e1dd46355c78f9b515c9eb0ffda)
- [Upstream license at the pinned revision](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/LICENSE)
- [Verbatim copy of the upstream EUPL-1.2 license](licenses/EUPL-1.2.txt)
- [Snowball Lab v2.1.1 source](https://github.com/01M/snowball-lab/tree/v2.1.1), [v2.1.0 source](https://github.com/01M/snowball-lab/tree/v2.1.0) and [build instructions](wasm/README.md)

SDK components incorporated into the compiled WASM retain their applicable upstream terms. Do not interpret the MIT notice for original Snowball Lab source as an MIT-only license for the combined binary. The EUPL's interoperability and derivative-work provisions, as applicable, must be respected.

The SDK also has transitive dependencies (including talc and wit-bindgen); their respective license and attribution requirements remain applicable. This notice is not an exhaustive dependency attribution inventory or legal determination of the combined binary's licensing. Before distributing future builds, review the resolved dependency graph and required notices, and include applicable license texts and source-access information with the distribution.

The project is independent of Discord and Sunbird. Their names identify the supported environment and do not imply endorsement.

## 2.1.1 dependency review

Evidence: [versioned CI run 46919348914](https://github.com/01M/snowball-lab/actions/runs/46919348914), job 143596144755. The guest build compiles sunbird-sdk and sunbird-sdk-macros 0.6.1 (pinned upstream EUPL-1.2), talc 5.1.1, allocator-api2 0.4.0, lock_api 0.4.14, scopeguard 1.2.0 and wit-bindgen 0.63.0; the latter declares Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT in its published Cargo manifest. Rust's rebuilt standard library and its dependencies are also present. The SDK macro expands guest WIT bindings and initializes the Talc allocator. Host-side packer and proc-macro dependencies must be distinguished from actual embedded runtime code: compilation logs alone do not prove which bytes survive linking/optimization.

The European Commission's [EUPL guidance](https://interoperable-europe.ec.europa.eu/collection/eupl/how-use-eupl) distinguishes interoperability linking of independent works from creation of a derivative work and permits combining permissively licensed code with EUPL-covered material under applicable terms. No blanket MIT-only binary claim or legal conclusion about derivative status is made here.

For future binaries, repeat the version-specific dependency review and collection before publication. The 2.1.1 bundle described below includes the collected guest dependency and Rust toolchain notices, SDK EUPL text and pinned source information. The inventory does not establish full legal compliance or a combined-binary license conclusion. No relicensing of original Snowball Lab source is proposed.

### Release-specific evidence and notice bundle

The v2.1.1 draft build reproduced the previous candidate WASM byte-for-byte. The [build-derived manifest](wasm/licenses/v2.1.1.json) records the exact guest compilation package versions, SDK/Rust revisions and WASM hash. Use [the collector](wasm/tools/collect_notices.py) to retrieve the original published crate notices and source archives, pinned Rust standard-library copyright information, and tagged project/SDK licenses into a companion ZIP. It does not rebuild or publish. See the [build guide](wasm/README.md) for the command. The inventory intentionally includes guest build-time dependencies and is not an exhaustive linked-symbol analysis or certification of legal compliance.

The published [v2.1.1 release](https://github.com/01M/snowball-lab/releases/tag/v2.1.1) includes [THIRD_PARTY_LICENSES.zip](https://github.com/01M/snowball-lab/releases/download/v2.1.1/THIRD_PARTY_LICENSES.zip), containing version-specific notices and registry source archives. SHA-256: `3f503387365b8f5b67c5846a0ef7a95b4d59320804eea9ce10648c4048da4157`. The matching tagged source and SDK revision remain accessible. This package does not certify the legal status of the combined binary.

## 2.1.2 release evidence

The tag-build guest registry package inventory matches v2.1.1 (44 package/version pairs). The [v2.1.2 manifest](wasm/licenses/v2.1.2.json) identifies the actual published WASM digest, SDK and Rust revisions. The user successfully ran the collector and uploaded [THIRD_PARTY_LICENSES.zip](https://github.com/01M/snowball-lab/releases/download/v2.1.2/THIRD_PARTY_LICENSES.zip), 4701082 bytes, SHA-256 `ebd96642f218332e9a22c259f78c4cc4271d1b28ad3e5552d8f2cf9392128e4c`, confirmed via published asset metadata. Contents were not independently inspected here; this is not legal certification.

## 2.2.0 — Road to MAX and Beyond (published)

The original source package declared MIT and author 01M, consistent with the existing copyright notice. This declaration covers the original source only. Dev.19 CI #99 (job 145985370796) confirmed SDK and macros 0.6.1 at the same pin, Rust nightly-2026-11-20 (6905905bb), talc 5.1.1 and wit-bindgen 0.63.0. No new direct dependencies were introduced.

Tagged v2.2.0 build evidence: [Release draft #3](https://github.com/01M/snowball-lab/actions/runs/47621111365), job 145992200384. The 44 guest registry compilation package/version pairs match v2.1.2; the [new build-derived manifest](wasm/licenses/v2.2.0.json) records the exact tag commit, compiler/SDK revisions, size and digest of the draft WASM. The [published companion archive](https://github.com/01M/snowball-lab/releases/download/v2.2.0/THIRD_PARTY_LICENSES.zip) is 4,701,679 bytes, SHA-256 `b6d4516c0dc9c5be6b0d55d7dacbd6f72de3d0fd7b50397193afa0c36d267ed6`. User-run preflight verified all 44 entries and the exact WASM identity; stable distribution verified the released assets and archive identity. Compilation inventory is not a linked-symbol analysis or certification of compliance.
