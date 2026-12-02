# Snowball Lab 2.0.0

The Rust/WebAssembly edition of Snowball Lab for Sunbird / Discord Phoenix.

- Native Overview, Leaderboard, Session, Economy and Diagnostics screens.
- Local personal archives and public leaderboard history.
- Reconciled session statistics and offline economy projections.
- Compact presentation snapshots from RC 1.
- Same plugin identity and archive schema as Beta 2–RC 1.

## Installation

Install the attached snowball-lab-beta2.wasm using the Sunbird local plugin installer. Despite the historical filename, the internal version is 2.0.0. Update the existing WASM plugin without removing storage. Run self /stats and /upgrade, then open Snowball Lab from the channel header.

JavaScript 1.2.1 remains available separately. Its history has not been migrated. The offline model uses hypothetical cooldowns and is not a live forecast.

## Validation

RC 1 passed 38 Rust tests and the Phoenix integration checklist on Windows. The 2.0.0 source adds one regression test and retains the same runtime behavior. The final binary should be published only after the 39-test suite, successful component packing and local smoke check. The checksum asset verifies the downloaded component's bytes.
