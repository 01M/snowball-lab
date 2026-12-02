# Experimental integration baseline

- Stable baseline: main 016467f24812520c10a46acfc6056f88e7c475fb (Snowball Lab 2.1.0).
- Previous experiment: 12f96e67a62e265cdf61bc069326fac5e7c54e80 (Companion 0.6.0; older WASM auto.5).
- New experimental WASM: 2.1.1-dev.1.auto.6.
- Companion remains 0.6.0; native source is unchanged in this merge.

The stable main tree is the source of truth for Tracker, storage formats,
localization, UI, navigation, build, and CI. The diagnostic bridge is ported
onto the new Diagnostics > Status page and uses its account/valid-body guards.
The bridge payload remains v1; no automatic publishing or command endpoint.
The native plugin settings field is a separate local key, not a Discord token.

The old experimental WASM automation.rs (offline mock) and executor.rs
(legacy direct interaction transport) are retained in the previous commit's
history, not imported into the new active WASM or its test harness. They
are not silently restored over the released observer code. The Companion
directory retains the existing Windows tests and one-shot local receiver.

The stable release and distribution workflows are unchanged. Do not tag
or publish this experimental branch as a stable release. Main's existing CI
can be manually dispatched on this branch for WASM validation; it does not
test the native Companion. The additional HTTP grant is specific to the
experimental WASM. Build, live localhost support and settings are not
verified by the merge itself.
