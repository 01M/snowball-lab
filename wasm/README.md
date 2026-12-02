# Snowball Lab — Rust/WASM 2.0.0

Canonical source of the stable-version build, based on the verified RC 1. Changes are limited to version labels, keeping test-only helpers out of the production component, and one additional regression test for shop quotes and display helpers.

The Cargo package, packer directory and resulting component filename remain snowball-lab-beta2. This preserves the existing Sunbird plugin identity and archive keys. JavaScript and older experiments are retained unchanged.

## Build and validate

See the [main README](../README.md#install-wasm-windows). Run the 39 host-independent tests, build with the pinned SDK, and update the existing plugin without removing storage. Confirm historical values, self stats, all five screens and Economy. Keep the prior binary for rollback.

RC 1 passed 38/38 tests, WASM packing and the user's Phoenix integration checklist. The 2.0.0 source contains one additional test and requires a final build/smoke check before publishing the binary. No new runtime performance claims are made.

Release asset: out/snowball-lab-beta2.wasm. Publish with a SHA-256 checksum after validation. See [release notes](RELEASE_NOTES.md). Historical benchmark sources remain in experiments/wasm-rc1 and benchmarks.
