# Snowball Lab 2.0 RC 1

Candidate based on the latest Beta 4 wording and code. Removes a full deduplication-map clone from UI rendering, replacing it with a compact owned view. Personal archive cloning is deferred until a screen needs it. The model, event routing, storage format, queue semantics, grants and plugin identity remain unchanged. No migration of JS history.

Build with a fresh SDK checkout (build.ps1), output snowball-lab-beta2.wasm. Internal version 2.0.0-rc.1. Update existing plugin without removing storage. Keep Beta 4 binary for rollback.

38 tests (37 previous + one view isolation regression). See [benchmark protocol](../../benchmarks/README.md). Native Rust benchmark is src/bench.rs; it uses actual candidate core functions and a known synthetic model fixture. It is not a measurement of WASM or Phoenix runtime. 38/38 tests passed on Windows, the component packed successfully (121,766 bytes), and the user reported the integration checklist passed. The first native benchmark run passed all fixtures. Direct QuickJS/WASM performance comparison was not performed. This checkpoint is superseded by the canonical [2.0.0 source](../../wasm/README.md).

Beta 4's live Economy screen was verified by the user; tab switching was reported instantaneous. This is a subjective result, not a latency measurement. The screenshot confirms the 152-coin Bigger Pockets VI quote. The screenshot used the pre-wording-change build.
