# Snowball Lab — Rust/WASM 2.0.0

Canonical source of the stable-version build, based on the verified RC 1. Changes are limited to version labels, the new stable identity, keeping test-only helpers out of the production component, and one additional regression test for shop quotes and display helpers.

The Cargo package and packer directory use the new stable identity snowball-lab. The output is snowball-lab.wasm. Local archive formats remain unchanged, but the new identity starts with separate storage. No migration or deletion of previous archives is performed. JavaScript and older experiments are retained unchanged.

## Build and validate

See the [main README](../README.md#install-wasm-windows). Run the 39 host-independent tests, build with the pinned SDK, and install as a new plugin with the old observer disabled. Confirm self stats, all five screens, Economy and newly saved history after a normal restart. Keep the prior binary and its storage for rollback.

RC 1 passed 38/38 tests, WASM packing and the user's Phoenix integration checklist. The 2.0.0 component was built, installed and smoke-tested successfully according to the user. The final suite contains 39 tests; its console result has not been recorded. No new runtime performance claims are made.

Release asset: out/snowball-lab.wasm. Publish with a SHA-256 checksum after validation. See [release notes](RELEASE_NOTES.md). Historical benchmark sources remain in experiments/wasm-rc1 and benchmarks.
