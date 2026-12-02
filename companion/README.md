# Snowball Companion 0.1.0

Independent Windows UI Automation diagnostic; no WASM or Sunbird changes.

## Run

From the repository root in PowerShell:

```powershell
cargo test --manifest-path .\companion\Cargo.toml
cargo run --manifest-path .\companion\Cargo.toml -- --seconds 45 --show-draft
```

Switch to a private Discord test channel within five seconds, then manually
try an empty composer, plain text, slash autocomplete, and a selected test
command with a draft argument. Do not send. The probe samples only the bound
foreground window and stops if focus leaves it. Ctrl+C also stops the probe.
The default output hides draft contents; `--show-draft` explicitly includes
them in the local console. No chat history, tokens, network traffic, persistent
logs, input injection, selection changes, or command submission.

The window-title suffix is a heuristic, not verified executable identity.
A slash draft is not proof of a structured or submittable interaction.
Suggestions are inferred from visible enabled slash-labelled list items with
SelectionItemPattern, not from a localized menu title. UIA can expose stale
or incomplete accessibility state, so this is a diagnostic only.

The Windows dependency is pinned to 0.58.0. Cargo resolves transitive
dependencies and generates Cargo.lock on first build; review and commit that
lockfile after the first successful local build. Windows compilation and
runtime behavior must be verified on a Windows machine.
