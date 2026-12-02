# Snowball Companion 0.6.0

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

Switch to Discord and focus the empty composer within five seconds.
The first valid snapshot must be empty and focused in the named composer.
Existing drafts, wrong composer labels, inconsistent readings, missing
snapshots, unexpected changes and refused actions disarm preparation for
the remainder of the run. There is no automatic restart after clearing
a draft. The observer remains active.

The typed state machine issues at most one command-name input, one
selection request if needed, and one Tab for the command menu, with
fresh observations in between. The two command-name/Tab paths were
observed working in v0.3 on Windows; the Select fallback is unverified.
The automated phases have an eight-second per-phase observation limit.
For throw, argument inspection is enabled automatically. After the
expected draft is observed the component only observes; select a target
manually and do not submit. It reports a mention-like draft after the
picker closes and composer regains focus, not a verified user identity
or valid interaction. For collect use --prepare collect instead. No
Enter, submission, target selection, command loop, automatic cleanup,
or retry. Clear the draft manually before another run.

The foreground window and exact composer label are checked before action;
these heuristics do not prove executable identity, channel authorization,
or application identity. SendInput is global foreground input; a focus
race remains possible. Switch windows to stop, or Ctrl+C. UIA calls are
synchronous and intervals/timeouts are not hard guarantees.
Optional --focus-test with --test-composer LABEL retains a one-shot focus
test; use it separately in a test channel. No text changes in that mode.
UI modes do not access the network, credentials, or persistent logs.
Windows dependency is pinned to 0.58.0; Cargo generates Cargo.lock.

## Explicit one-shot submission (experimental)

In an environment where account automation and game testing are permitted,
add `--send-once` to an existing `--prepare collect` or `--prepare throw`
invocation. Without that flag the previous draft-only behavior is unchanged.
For throw, manually select the intended target with Tab. Do not press Enter.
The program requires an observed argument picker and a closed picker with
a mention-like draft; accessible text is not proof of target identity.
It checks a second consistent snapshot, the exact draft, foreground window,
composer label, focus and closed suggestions before requesting Enter once.
The client may submit a command through its normal interface. The flag is
explicit consent for a real action, not a dry run. No automatic target
selection, loop, cooldown farming, or resubmission. If input is incomplete,
the window changes, the draft changes or clearance is not observed within
the phase timeout, the result may be unknown and will never be retried.
A cleared composer is only a local observation, not proof of a server or bot
acknowledgement. Verify the actual response separately. Windows SendInput
has a remaining foreground race and provider accessibility state can be
stale. Do not use the mode in channels or games that disallow automation.

## Local Tracker bridge (v1)

Standalone diagnostic mode, independent from UI modes. In PowerShell:

```powershell
$env:SNOWBALL_BRIDGE_KEY = [guid]::NewGuid().ToString("N")
$env:SNOWBALL_BRIDGE_KEY | Set-Clipboard
cargo run --manifest-path .\companion\Cargo.toml -- --bridge
```

Paste the generated key into the Snowball Lab plugin's Companion bridge key
setting (not a Discord token). In Diagnostics > Status press Send Tracker snapshot (Russian: Диагностика > Статус > Передать снимок Tracker).
Receiver binds only 127.0.0.1:48761, accepts one authenticated snapshot, then
exits; timeout 120 seconds. No UI input in this mode, no command endpoints,
no persistent storage. Clear the clipboard and key after testing. Do not share
the key in logs. The key is local authentication, not protection against
malicious software already running as the same Windows user. No account IDs,
raw bot text, target identities or Discord credentials are exchanged.
Snapshot is diagnostic only and never authorizes gameplay actions.
