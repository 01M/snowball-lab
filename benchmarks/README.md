# Benchmarks

For current dev builds, run the two maintained Rust harnesses through [the build guide](../wasm/README.md#native-performance-harness). [PERFORMANCE.md](../wasm/PERFORMANCE.md) defines timing scope and the measured dev.30 baseline; [NEXT.md](../wasm/NEXT.md) identifies current CI. Do not compare historical RC timings with Phoenix guest or frame timings as a speedup claim.

## Historical RC 1 benchmark protocol

The RC 1 native prototype and matching historical JS benchmark runner are preserved together at the [archived source revision](https://github.com/01M/snowball-lab/tree/76019649c11702e00defca88e8db7a01a9366171). The [original benchmark protocol](https://github.com/01M/snowball-lab/blob/76019649c11702e00defca88e8db7a01a9366171/benchmarks/README.md) contains the exact commands, fixture limitations and runtime comparison instructions.

Run from the root of a separate checkout, not from current main:

```sh
git worktree add --detach ../snowball-lab-history 76019649c11702e00defca88e8db7a01a9366171
```

Follow the original protocol in that worktree. Do not install an old RC over current history.

Current maintained benchmarks remain in [wasm/bench.rs](../wasm/bench.rs) and [wasm/bench_planner.rs](../wasm/bench_planner.rs). See the [WASM build guide](../wasm/README.md#native-performance-harness) and [performance protocol](../wasm/PERFORMANCE.md). The legacy JS bundle and its independent regression and mock-executor tests also remain available from the current checkout.
