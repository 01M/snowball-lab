# Historical experiments

Earlier UI Alpha, WASM Beta, hotfix and RC prototypes and the local synthetic sandbox have been removed from the current development checkout. They remain intact at the [archived source revision](https://github.com/01M/snowball-lab/tree/76019649c11702e00defca88e8db7a01a9366171/experiments). Their source, build instructions and version numbers are historical, not maintained alternatives to the current release.

To reproduce an experiment, use a separate checkout from the repository root:

```sh
git worktree add --detach ../snowball-lab-history 76019649c11702e00defca88e8db7a01a9366171
```

Open the matching experiment README inside that worktree. The pinned revision also contains the matching historical RC 1 benchmark and JS reference. Do not install an experimental binary over current stable history. No automatic migration from the old JS/Alpha/Beta/RC namespaces is promised.

- Current installation: [project README](../README.md).
- Current Rust/WASM implementation and build guide: [wasm](../wasm/README.md).
- Chronology: [CHANGELOG](../CHANGELOG.md).
- Historical RC 1 comparison: [benchmarks](../benchmarks/README.md).
- [Archived local sandbox](https://github.com/01M/snowball-lab/tree/76019649c11702e00defca88e8db7a01a9366171/experiments/local-sandbox).

The separate automation experiment is not part of the stable observer release or current main development. See [current handoff](../wasm/NEXT.md) for maintained work.
