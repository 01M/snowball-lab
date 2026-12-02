# Snowball Companion 0.3.0

Independent Windows UI Automation diagnostic; no WASM or Sunbird changes.

From the repository root:

```powershell
cargo test --manifest-path .\companion\Cargo.toml
cargo run --manifest-path .\companion\Cargo.toml -- --seconds 120 --inspect-arguments --show-draft
```

Default mode is read-only. Argument inspection reports counts of non-slash
selection items grouped by their accessible container label, not confirmed
user pickers or user IDs. Drafts and container labels are opt-in. Redact
personal information before sharing logs.

## One-shot draft preparation

In a channel where you are permitted to test, clear the composer and run:

```powershell
$label = "Написать #⛄-snowball-bot"
cargo run --manifest-path .\companion\Cargo.toml -- --seconds 45 --prepare throw --test-composer $label --inspect-arguments --show-draft
```

Switch to Discord within five seconds and focus the empty composer. Keep
hands off the keyboard while the preparation runs. It types only /throw
(or /collect for --prepare collect), checks the accessible command and
Snowball Bot label, optionally requests Select once, then uses Tab once
only when the expected suggestion is observed selected. It checks the
observed draft text, which is not proof of actual structured interaction.
The process continues as an observer. For /throw, choose the target
manually and cancel without submitting. Clear the draft before another run.

No Enter, submission, target selection, command loop, automatic cleanup,
or retry. The selection and Tab behavior of the provider are unverified.
The foreground window and exact composer label are checked before action;
these heuristics do not prove executable identity, channel authorization,
or application identity. SendInput is global foreground input; a focus
race remains possible. Switch windows to stop, or Ctrl+C. UIA calls are
synchronous and intervals/timeouts are not hard guarantees.

Optional --focus-test with --test-composer LABEL retains a one-shot focus
test; use it separately in a test channel. No text changes in that mode.
No network access at runtime, credentials, or persistent logs.
Windows dependency is pinned to 0.58.0; Cargo generates Cargo.lock.
