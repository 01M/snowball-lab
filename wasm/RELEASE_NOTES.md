# Snowball Lab 2.0.0

The Rust/WebAssembly edition of Snowball Lab for Sunbird / Discord Phoenix.

- Native Overview, Leaderboard, Session, Economy and Diagnostics screens.
- Local personal archives and public leaderboard history.
- Reconciled session statistics and offline economy projections.
- Compact presentation snapshots from RC 1.
- Clean stable plugin identity snowball-lab, with unchanged archive schema and separate storage.

## Installation

Install the attached snowball-lab.wasm using the Sunbird local plugin installer. Disable the previous beta/RC observer. The new identity starts with fresh local storage; previous archives are not migrated or deleted. Run self /stats and /upgrade, then open Snowball Lab from the channel header.

JavaScript 1.2.1 remains available separately. Its history has not been migrated. The offline model uses hypothetical cooldowns and is not a live forecast.

## Validation

RC 1 passed 38 Rust tests and the Phoenix integration checklist on Windows. The 2.0.0 source adds one regression test and retains the same runtime behavior. The 2.0.0 component build, installation and Phoenix smoke check were reported successful on Windows. All 39 tests passed in 0.03 seconds, and the final component was built without warnings. Published component: 121,775 bytes. The checksum asset verifies the downloaded component's bytes.
