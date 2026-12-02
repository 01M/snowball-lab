# Snowball Lab — Rust/WASM development

The main branch is now 2.1.0-dev.1; the published v2.0.0 release is unchanged. The development build shares the same timing configuration across the Economy tables, labels manual cooldown observations, and supports adjustable scenario intervals (3–60 seconds, defaults 5/10/15). Settings reset on account switch or restart. The two added tests and updated UI need local validation.

For this development build, use a fresh SDK checkout and a separate output directory to avoid overwriting the stable binary:

```powershell
pwsh -File .\wasm\build.ps1 -OutputDir .\wasm\out\dev1
```

Keep the released binary for rollback. The plugin identity is still `snowball-lab`. The stable-release validation below applies to v2.0.0 only.

## Stable 2.0.0 baseline

Canonical source of the stable-version build, based on the verified RC 1. Changes are limited to version labels, the new stable identity, keeping test-only helpers out of the production component, and one additional regression test for shop quotes and display helpers.

The Cargo package and packer directory use the new stable identity snowball-lab. The output is snowball-lab.wasm. Local archive formats remain unchanged, but the new identity starts with separate storage. No migration or deletion of previous archives is performed. JavaScript and older experiments are retained unchanged.

## Build and validate

See the [main README](../README.md#install-wasm-windows). Run the 39 host-independent tests, build with the pinned SDK, and install as a new plugin with the old observer disabled. Confirm self stats, all five screens, Economy and newly saved history after a normal restart. Keep the prior binary and its storage for rollback.

RC 1 passed 38/38 tests, WASM packing and the user's Phoenix integration checklist. The 2.0.0 component was built, installed and smoke-tested successfully according to the user. All 39 tests passed in 0.03 seconds; the final build completed without warnings. No new runtime performance claims are made.

Release asset: [snowball-lab.wasm](https://github.com/01M/snowball-lab/releases/download/v2.0.0/snowball-lab.wasm) (121,775 bytes), with SHA-256 checksum on [GitHub Releases](https://github.com/01M/snowball-lab/releases/tag/v2.0.0). See [release notes](RELEASE_NOTES.md). Historical benchmark sources remain in experiments/wasm-rc1 and benchmarks.
