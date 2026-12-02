# Snowball Companion 0.2.0

Independent Windows UI Automation diagnostic; no WASM or Sunbird changes.

```powershell
cargo test --manifest-path .\companion\Cargo.toml
cargo run --manifest-path .\companion\Cargo.toml -- --seconds 120 --show-draft
```

Switch to Discord within five seconds. Manually open slash suggestions, select
a test command, inspect its draft arguments, and cancel the draft without
submitting. The default probe is read-only and stops when the bound window
loses foreground status. Use Ctrl+C to stop it. Draft text is hidden unless
`--show-draft` is set; selected suggestion labels and container names are
printed locally. Avoid sharing private draft contents.

Version 0.2 distinguishes empty/text/slash/argument-like drafts, suggestions
with or without structural container evidence, and inconsistent text reads.
These are observations, not proof of valid command structure, app identity,
or readiness to submit. A matching selection container is a structural
heuristic, not guaranteed proof of the command menu. Poll timing defaults to
500 ms start-to-start when reads finish within that interval; use
`--interval-ms 250..2000`. Reports include observation timing and an
end-of-run sample summary. UIA calls are synchronous and can exceed the
requested interval or session duration.

Optional `--focus-test` is a one-shot SetFocus test in a private test
channel: click away from an empty composer, then observe the focus request
and next snapshot. No text changes, selection changes, key simulation, or
submission. The window title is only a heuristic; no executable identity
or channel authorization is verified by the probe.

Windows dependency remains pinned to 0.58.0. Cargo generates Cargo.lock on
first local build; review it after successful Windows compilation. No
network access at runtime, credentials, or persistent logs.
