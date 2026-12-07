# 2.2.1 — Sunbird integration audit

Stable v2.2.0 remains published and unchanged. Candidate: 2.2.1-dev.1.

## Findings and choices

- [DesktopCompat](https://github.com/sunbird-tools/sunbird/blob/03c21639e1be58a311e0561920a494cea2eee0d7/crates/runtime-desktop/src/gpui.rs#L2480-L2500) marks unrestricted plugins outside its static list Unverified; explicit supported platform is Full. This is not a signature, malware scan or developer endorsement.
- The [old macro](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/crates/sdk-macros/src/lib.rs) rejects platform. [9823d96](https://github.com/sunbird-tools/sunbird/commit/9823d96a4de863cc1286d87a01cf9675004e53af) adds support. Compared source trees: SDK/macro, workspace manifest/lock and additive UI WIT declarations changed; no need to pull newer native/slash-command interfaces. This is a source review, not proof of ABI compatibility. SDK workspace version changes 0.6.1 to 0.6.8; first published tag checked with platform support is v0.6.9 (v0.6.8 lacks it). Minimum 0.6.9 is a conservative candidate floor based on source, not a claim that the rebuilt plugin has been run on that host.
- Declare desktop (Windows/Linux/macOS), not mobile. Windows is the verified platform for the prior stable release; Linux/macOS candidate behavior untested. Platform metadata limits installation/activation on supported hosts; older hosts may ignore unknown fields. Verify exact candidate with desktop 0.6.9 if available and current stable host. Do not equate missing badge with host acceptance.
- Existing grant gateway only, default enabled, not unlisted, no warning and custom in-panel settings retained. Plugin package name snowball-lab and storage keys unchanged; no new dependencies in our Cargo manifest. New SDK's actual build inventory must be captured anew.
- Clarified description; CI checks actual embedded JSON for version, author, description, desktop, min-sunbird, and absence of unexpected fields. This is a bounded section parser, not a full WASM validator, and does not infer grants from imports. Native tests, existing benchmark checks and component verification remain.
- Screenshot gallery still optional and awaits real image upload. No fabricated screenshots.

## Acceptance

1. Candidate CI: native tests, both benchmarks, new manifest unit tests and actual built manifest; inspect SDK dependency changes and warnings.
2. Install exact CI WASM by file with backup; verify version/author, description, no Unverified label, gateway-only permissions, retained history, fresh stats, Economy/Endgame, restart and enabled state. Record actual Sunbird/Phoenix versions. Use a second compatible host if available for minimum-version claim; otherwise disclose untested floor. Mobile is deliberately outside candidate scope.
3. Review any SDK/WIT-related failures, avoid unrelated feature work. Confirm platform decision and minimum-version policy before tagging stable. Derive new manifest and notices from exact tagged build; run release preflight and short host smoke, then manual publication and stable distribution check.
4. Preserve v2.2.0 artifacts and historical validation. No tag or publication authorized by this dev commit.

## Candidate CI #108 — 2026-12-07

[CI #108](https://github.com/01M/snowball-lab/actions/runs/47852934852) on 90f84af9dfaa9ea5507bfcdd78d384cc28ba3281, build job 146746129971: 252/252 native tests (2.31s), both native benchmark suites, 12/12 manifest tests (0.002s), exact embedded manifest verified (author 01M, description Snowball game statistics, leaderboard history and upgrade planner, platform [desktop], min-sunbird 0.6.9, version 2.2.1-dev.1). SDK and macros compiled as 0.6.8 from the pinned platform declaration commit. No compiler warnings found in retrieved log. WASM 398900 bytes, SHA-256 `7afda153b5e8a6e66f568b6653f614a371250c3e307e1a5bc8ada9222ffa886a`; [artifact](https://github.com/01M/snowball-lab/actions/runs/47852934852/artifacts/16073987570), ZIP digest 2e30d1bc99f74cea03de82c9fc8ee98cb20ebcf8c70d7dd0bda2761f6e18ebc8, expires 2026-12-21T15:24:20Z. Guest registry compilation inventory: 43 package/version pairs; compared with stable v2.2.0, removed syn@2.0.119, added none. This is candidate evidence only; derive fresh manifest from eventual tagged build. Host acceptance, minimum host version and actual platform behavior pending. Stable remains v2.2.0, distribution ref 86ad8573adf2e2ee97a4f5f072d36e21b52f382d. No tag or publication.

## Host evidence — plugin manager, 2026-12-07

Two maintainer screenshots show enabled snowball-lab in the plugin manager and its About modal. The description matches the 2.2.1-dev.1 manifest, About displays v2.2.1-dev.1 by 01M and Reaches Gateway events, and neither Unverified nor Unverified on desktop is displayed. The visible metadata/desktop classification check passes. This is not a security certification or proof of complete runtime compatibility. Exact installed digest, Sunbird/Phoenix versions, retained history, fresh stats, Economy/Endgame and restart behavior are not established by these screenshots; minimum host, Linux/macOS and remaining acceptance checks stay open. Stable release unchanged.
