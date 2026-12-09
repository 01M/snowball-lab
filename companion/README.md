# Snowball Companion 0.8.0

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

## Local Tracker bridge (v2)

Start the independent, receive-only diagnostic session from PowerShell:

```powershell
$env:SNOWBALL_BRIDGE_KEY = [guid]::NewGuid().ToString("N")
$env:SNOWBALL_BRIDGE_KEY | Set-Clipboard
cargo run --manifest-path .\companion\Cargo.toml -- --bridge
```

Set the key in Sunbird's Snowball Lab plugin settings (never use a Discord
token). Open Diagnostics > Status and select Start diagnostic stream.
The initial snapshot is followed by observed personal Tracker events and
changes in its diagnostic state, including stale/missing snapshots. Send
Tracker snapshot sends an explicit update. Stop diagnostic stream sends an
end marker without inventory and closes the receiver. Ctrl+C also stops the
receiver. The session is limited to 30 minutes and has no periodic heartbeat.

The receiver checks authentication, schema, version and strict sequence.
Each frame has a matching acknowledgement. The publisher uses a bounded
queue, stops on transport errors, account/key changes, malformed acknowledgements
or overflow, and never retries unknown delivery. If stopped abnormally,
restart the native receiver with a fresh key before starting another stream.
No identifiers, raw messages, target data or Discord credentials are exchanged.
The displayed state describes observed events only, not current server truth
or attribution to a specific local action. After 60 seconds without frames
the receiver warns that the last snapshot may be stale. Refresh in the plugin
redraws the last acknowledgement status without checking connectivity.
The stream is off after plugin reload and survives ordinary panel dismissal
until explicitly stopped, a failure is observed, or the plugin unloads.
Clear the clipboard and key after testing; do not share the key in logs.

Protocol v2 is incompatible with v1. Use the paired experimental WASM build
and Companion 0.7.0. No control endpoint, automated target choice or command
submission is added by the bridge. UI modes are separate from bridge mode.

## Explicit bounded test plan (0.8.0)

The existing v2 WASM is compatible; no plugin reinstall is required.
Use only in a test environment whose rules permit automated input and
with consenting participants. Start a new receiver using a fresh key
and the native plan mode instead of --bridge:

```powershell
$env:SNOWBALL_BRIDGE_KEY = [guid]::NewGuid().ToString("N")
$env:SNOWBALL_BRIDGE_KEY | Set-Clipboard
.\snowball-companion.exe --run-plan collect,throw --allow-submit --test-composer 'Написать #test-channel' --self-display 'Own display name' --target-display 'Consenting test participant'
```

Set the key in Sunbird, start the diagnostic stream, close the panel and
manually request self /stats. The receiver waits for verified stats (up
to 120s) and then provides five seconds to focus the empty composer.
For each throw, select the configured participant manually with Tab.
The extra display-label guard is not ID verification; ensure the actual
selected participant is correct. The plan performs only explicitly
listed actions (1–8), one at a time, and verifies a subsequent matching
Tracker event and expected counter/inventory changes. The default gap
is five seconds; --gap-seconds sets an explicit fixed gap (1–60).
No command-selection by the bridge, no retry after cooldown, refusal,
unverified result, timeout, focus loss or unexpected events. Do not
perform other commands during the plan; correlation is observational,
not proven by an interaction ID. Ctrl+C or switching windows stops
further input. There is a remaining foreground race and an already
requested Enter cannot be revoked. The plan is bounded to 180s after
setup. At the end, stop the plugin stream; the local receiver exits
when the plan exits. A new plan requires a fresh key and stream.

### Windows launcher

The Companion CI artifact now includes launcher.ps1 next to the executable.
Open it using PowerShell 7:

```powershell
pwsh -NoProfile -File .\launcher.ps1
```

It offers diagnostic or explicit test-plan mode, a generated pairing key
and copy button, exact composer and target label inputs, a fixed delay,
an explicit submission consent checkbox, and a live process log. Stop
terminates the local process; it cannot revoke input already submitted.
No GUI runtime test is implied by the CI syntax check.

### Companion 0.8.1

The launcher copies the pairing key on Start and captures the unique focused
empty composer after verified /stats. The operator must focus the authorized
test channel; the captured label is retained for all subsequent guards.

In an authorized test environment where all selectable participants are
approved, leave Target blank for dynamic test selection. Supply your exact
own display label. The picker may contain a changing subset of participants.
Companion checks one visible Members / Участники picker, skips the configured
own label and ambiguous duplicate labels, prefers an eligible highlighted
item, or requests one SelectionItem.Select and verifies the next observation
before Tab. It never uses index zero as proof of identity. The draft must
exactly match the selected accessible label and differ from self before Enter.
When no eligible candidate appears it waits for the picker to change within
the existing bounded timeout, then stops without submitting. It leaves
the draft untouched on refusal. A fixed target remains optional.
UIA accessible names can be composite or stale; this is not account-ID
verification. Dynamic selection is untested with the real provider.
No automatic action on a manually changed target in dynamic mode.
Existing protocol v2 and installed WASM remain compatible.

### Companion 0.8.2: bot refusal and member metadata

Snowball Lab 2.1.1-dev.3.auto.9 recognizes the exact "Bots are immune to
snowballs." response as a rejection and marks inventory stale pending
fresh stats. Protocol v2 intentionally sends the existing rejected
result, not a new token that would break older strict decoders.
The automatic dynamic target mode is disabled pending reliable identity
and bot-type verification; absence of a bot marker in UIA is not proof
of a human. The fixed, manually verified human test target remains available.

For read-only inspection (no simulated input or submission), run
`snowball-companion.exe --seconds 60 --inspect-member-metadata`,
focus the authorized test channel and manually open the /throw target
picker. The probe reports whether type/status/help metadata is populated.
Add --show-draft only if you explicitly want local accessible labels and
metadata printed; redact participant information before sharing.

### Companion 0.9.0 — copied throw templates

In an authorized test environment, manually prepare a throw with a verified
human participant and copy the full draft. In launcher select Import throw.
Up to 16 unique participant templates are held in memory (not saved to disk).
Select one template, fill in your own display label and the expected target
display label, and start an explicit test plan containing throw. Paste the
pairing key into Sunbird settings first, then click Stage template in the
launcher, start the diagnostic stream, manually run /stats and focus the
empty composer. The staging action explicitly replaces the clipboard; do
not copy anything afterward. The native process reads and verifies the
three clipboard formats and sends Ctrl+V once, only into the bound empty
composer. It checks the resulting accessible draft and requires the human
operator to inspect the structured command and press Enter. Tracker verifies
the matching throw response and inventory/reward changes. Collect behavior
is unchanged. There is no automated Enter for pasted throws in this version.
The copied GPUI hash remains opaque and the metadata is never synthesized.
The launcher stores original format bytes in memory, not a generic clipboard
backup: staging and pairing replace clipboard contents by explicit action,
and no automatic clipboard restoration is attempted. Clipboard and foreground
can still change between verification and paste; no input is retried.
A selected template is reused for the bounded plan, not randomized.
No new WASM permissions or bridge protocol changes. Phoenix restart
compatibility and Windows runtime behavior are not yet established.

### Companion 0.10.0: bounded cooldown test cycle

Requires the matched 2.1.1-dev.4.auto.10 WASM and protocol v3; old v2
receivers and senders are deliberately incompatible. The read-only snapshot
now includes collect cooldown from /stats and a refill threshold. Shovel
levels 0–4 use the documented level+1 batch; unverified level V conservatively
uses capacity as threshold. Unknown initial server cooldown is handled by
waiting one full interval after fresh stats and channel binding.
Choose Bounded cooldown test cycle, import one verified human participant
template, specify your own and expected target display names, and enter
a limit of 1–16 actions (default 8). Pair and stage the template as before.
Cycle uses the confirmed collect cooldown + 1 second and a 3000–3200 ms
throw interval (user-verified 3-second cooldown plus a positive 0–200 ms
timing margin). The margin is sampled once per interval, never reduces the
base cooldown, and does not change collect timing. Command preparation adds
its own delay. The cooldown clock
uses local acceptance of Enter, not the later Tracker confirmation; a
matching observation and the cleared composer still gate every next step.
Local input acceptance is not proof of server receipt. The one-second
post-result gap remains. The Activity log records the selected next throw
interval. Offline fixtures exercise both variable confirmation latency and the
bounds of the positive timing margin.
It collects only if a full batch fits, otherwise throws when ready or waits.
A one-second inter-action gap applies independently. No automatic retry or
unbounded background operation. Each pasted throw is
checked twice before the guarded Enter request and each resulting event
must match the Tracker delta. Stop on focus loss, unexpected event, stale
inventory, cooldown refusal, altered clipboard, or the 180-second limit.
The explicit plan mode retains manual Enter for clipboard throws.

### Companion 0.10.1 — verified refill threshold
The matching 2.1.1-dev.5.auto.11 WASM keeps protocol v3 but sends timing
only from a shop quote validated against current stats. After /stats,
if setup requests a quote, manually run /upgrade without arguments
(no purchase). The cycle starts only after the observed shop frame
has unchanged inventory/counters and valid timing. No guessed batch.
Save templates and Load templates are explicit local JSON file actions.
The file contains original GPUI bytes and participant IDs; keep private.
No automatic clipboard restoration, unbounded cycle, or new permissions.

### Companion 0.10.2 — WPF shell
Native WPF dark UI uses per-monitor DPI context before creating the window,
device-independent layout, session status and inventory/progress indicators.
The Windows user-local pairing key is protected by DPAPI and reused across
launcher starts and upgrades. Copy the key once into Sunbird, then use
Start session without re-copying it. Rotate explicitly when needed.
The selected template is staged by Start; previous plain text or valid
GPUI throw contents are restored when the worker exits if the clipboard
sequence is unchanged. Other clipboard formats are refused rather than
overwritten; this is not a general clipboard backup. User copying during
the session is preserved. Templates still use explicit Save / Load.
CI loads WPF XAML in STA as a smoke test, without opening a session.
The bounded cycle and WASM protocol v3 are unchanged from 0.10.1.

### Avalonia desktop migration (preview 0.11.0)
A separate C#/.NET 10 Avalonia desktop application lives in
`companion/desktop`. The initial preview is a diagnostic frontend, not
a replacement for the existing authorized test-cycle WPF launcher.
Both artifacts remain available. No Rust or WASM behavior changes.

### Avalonia 0.11.1
The desktop app now includes the existing bounded test-plan and cycle
controls, encrypted local template library, persisted session settings,
and clipboard staging/restoration. Authorization is never persisted and
is cleared on configuration changes. The WPF launcher remains available.

### Avalonia 0.11.2
The desktop frontend now has overview/activity navigation, shared styles,
connection indicators, bounded observation graphs, progress meters and
an actual RenderScaling readout. Run CI for the first complete build.
Visual correctness, scaling across monitors, clipboard round-trip and
mixed bounded-session behavior require Windows integration tests.

### Unlimited authorized test cycle (Avalonia)

Select Unlimited test cycle to omit the fixed action and elapsed-time budgets.
The native worker accepts `--cycle-unlimited` instead of `--cycle-steps` for
an explicitly authorized template cycle with automatic setup and exact test
composer label. The loopback receiver is continuous only for this mode.
Standalone diagnostics and finite plans retain their original bounds. All
per-action timeouts, cooldowns, exact composer/participant and Tracker guards
remain; the user can stop the session and no automatic restart is provided.

### Read-only background window inspection

This standalone diagnostic compares the same initially selected window while
foreground, covered by another app, and minimized. It never activates a window,
changes the clipboard, calls a UIA action pattern or sends input. The original
exact composer label is required and a changed window identity or detected
composer label ends inspection. Output contains only boolean read status and
aggregate counts, not drafts, labels, or account details. A sample whose window
state changes during the read is discarded. UIA calls are synchronous, so the
requested duration is not a guaranteed hard wall-clock deadline.

```powershell
.\snowball-companion.exe --inspect-background --test-composer "EXACT TEST COMPOSER LABEL" --seconds 30
```

Open the authorized empty test composer within five seconds. Leave it active
briefly, switch to another application without minimizing Discord, minimize it,
then restore it manually. Compare the three summary rows. Availability of a UIA
read is not evidence that a command can be sent in the background. The active
executor and all focus checks remain unchanged.

### Isolated local UIA fixture

```powershell
pwsh -NoProfile -STA -File .\companion\tests\local-uia-fixture.ps1
```

This launches a disposable WPF window owned by the test. Follow the three
console prompts (foreground, background, minimized). Each phase runs two
independent operations after 1.5 seconds of stable sampled window state.
Keep the state unchanged until both results appear; if it changes, restore
the requested state manually for the next operation. The driver checks
ValuePattern readback and InvokePattern receipt on its own child process only.
It does not accept an external target, use SendInput, interact with Discord,
modify the clipboard, or access the network. The focus check compares the
foreground window immediately before the call, after the call, and after
readback. This is sampled evidence, not a continuous focus trace. Invoke uses
the current local text, regardless of the previous SetValue result. No action
is retried after a call; a changed state before a call leaves it untested.
A passed fixture test only establishes behavior of standard WPF controls.
CI parses the script; interactive execution must be verified locally.

### Phoenix single unsent draft probe

```powershell
pwsh -NoProfile -STA -File .\companion\tests\phoenix-draft-probe.ps1 -ComposerLabel "EXACT TEST COMPOSER LABEL" -State background
```

This combines a composer pattern inventory with a single real ValuePattern
write of a harmless plain-text marker. It binds the initially selected window,
requires a unique matching empty composer and a stable requested window state,
and independently reads ValuePattern and TextPattern. It reports the call
result, exact readback and sampled foreground state. It never submits a
message, uses SendInput, changes the clipboard, or invokes other controls.
Clear the test draft manually if present. Foreground and minimized states can
be tested separately. The existing active executor remains unchanged.

### Late observation handling

Once a cycle action has been submitted and its draft has cleared, the worker
may wait for the same original Tracker observation for up to 120 seconds
from local input acceptance. A separate late-wait status begins after 30s
(template throw) or 8s (other cycle action). No new input or retry is issued
in that state. Only the original matching sequence and validated delta can
settle the action; focus, composer and overall session deadlines still apply.
A missing result remains unknown, not proof of a server-side refusal.

### Unlimited cycle service recovery

For an accepted and cleared gameplay action with no result after 30 seconds,
Unlimited enters read-only recovery within the same bridge session. It waits
15, 30, 60 and then 120 seconds between stats probes (each probe waits up to
30 seconds after draft clearance). Only a fresh sequence-checked stats
snapshot with unchanged timing/capacity and a plausible state difference, or
a verified original event, permits gameplay to continue. Stats-only recovery
never counts as a confirmed gameplay step. Cooldown clocks restart from the
verified state. Focus/composer and integrity checks still stop input. Bounded
and explicit plan modes retain their prior limits. No blind gameplay retry.

### Unlimited focus pause

Focus loss during the active cycle, post-submit wait, inter-action gap or
service recovery suspends input without closing the existing bridge. Resume
requires two consecutive foreground samples of the original window identity,
exact channel and empty focused composer. No window activation is performed.
For an exact known unsent draft from accepted paste/typing, two matching
samples permit one cleanup attempt. Full selection must be confirmed by
TextPattern before Backspace. Unknown, changed, or already-submitted drafts
are left untouched. If selection is unavailable, manual clearing is required.
An interrupted unsent attempt is not counted. Buffered observations are still checked before
new input. An accepted in-flight result may be settled after focus returns.
Unexpected observations, a destroyed/replaced window and partially accepted
input still fail closed. Setup and bounded modes retain their existing rules.

The foreground pause guard is phase-aware during command preparation: a
verified slash picker may legitimately report the edit control unfocused.
The argument-free post-Tab draft may wait for focus to return. The foreground
window, channel, menu validation and independent pre-Enter focus checks are
unchanged. Regression coverage includes collect, stats and shop preparation.

### Phoenix accessibility crash isolation (read-only)

Stop the active Companion and other external UIA probes. Keep the same
Phoenix/Sunbird configuration for comparison. Start with WindowOnly (Win32
control, no UIA), then Focused/Identity, then Focused/Value and Focused/Text
only if the preceding run did not reproduce a crash. Targeted is an optional
separate comparison using an AutomationId condition; the provider can still
traverse descendants internally. No unfiltered tree enumeration is included.
Use the same duration, sampling delay and apartment for comparisons.

```powershell
pwsh -NoProfile -STA -File .\companion\tests\phoenix-read-trace.ps1 -Mode WindowOnly
pwsh -NoProfile -STA -File .\companion\tests\phoenix-read-trace.ps1 -Mode Focused -ReadLevel Identity -ComposerLabel "EXACT TEST COMPOSER LABEL"
```

The standalone script writes per-call begin/end/error records with UTC and
elapsed time under `%LOCALAPPDATA%\SnowballLab\Companion\diagnostics`.
No raw values, labels, IDs, exception messages or pairing data are written.
No input, activation, plugin connection or clipboard operations are present.
A lost foreground, changed element or provider error stops sampling, with
no retry. If Phoenix shows its crash screen, stop the diagnostic and retain
both Phoenix logs and the JSONL file. A provider call can block beyond the
nominal duration; the script cannot guarantee an in-flight call deadline.
An unmatched begin record is a correlation clue, not proof of causation.
Identity mode does not read draft contents; Value/Text require an empty
composer. Use `-SelfTest` to validate trace ordering and redaction without UIA.
CI runs this offline self-test and parses the script; it does not run Phoenix.

### Local changing-tree read fixture

```powershell
pwsh -NoProfile -STA -File .\companion\tests\local-uia-read-fixture.ps1
```

This separate local WPF process replaces an edit control and a list every
400 ms. The driver binds only the child PID, generated window title and HWND,
then reads exact fixture IDs. Generation markers bracket independent value
reads; transitions and provider errors are not accepted as stable data.
The test records counts, not content, and terminates only its own child.
The interactive fixture requires a Windows desktop. CI parses the script
and executes the offline classifier test; it does not exercise the live
WPF tree or Phoenix. A pass cannot establish compatibility with AccessKit.

### Native focused read diagnostic

The Rust executable provides an isolated STA reader using the same Windows
UIA bindings as the worker, but no FindAll, tree walker, retained cross-sample
element, bridge, clipboard or input operations. It binds the original
foreground window and validates process, AutomationId, label, type, focus,
visibility and enabled state. Identity is the default level; Value and Text
add empty-draft checks. All calls are bracketed by window checks and flushed
JSONL begin/end/error records on stdout (status messages go to stderr).

```powershell
.\companion\target\release\snowball-companion.exe --read-focused --test-composer "EXACT TEST COMPOSER LABEL" --level identity --seconds 60 |
    Tee-Object -FilePath .\native-focused-trace.jsonl
```

Stop the active Companion first. Run the existing WindowOnly control before
this diagnostic. Do not use any command execution mode for this comparison.
A UIA provider can block beyond the nominal run duration or crash internally;
a successful native read does not prove that the provider is safe. This
reader is not wired into the live executor. Tests cover strict options,
identity checks and empty text consistency; live provider tests remain manual.

### Native focused menu diagnostic

```powershell
.\companion\target\release\snowball-companion.exe --read-menu --menu-label "EXACT ACCESSIBLE MENU LABEL" --seconds 30 |
    Tee-Object -FilePath .\native-menu-trace.jsonl
```

This separate read-only diagnostic shares the native window guard and trace
writer. It inspects only the focused list item, its SelectionItem pattern
and the exact named SelectionContainer. It rechecks element and container
identity, selection and focus. It never enumerates descendants, reads item
names, activates windows, selects items or submits input. It reports a
stable selected/not_selected observation or stops on a failed guard. This
is not an inventory of menu entries and does not establish channel identity.
If Phoenix keeps accessibility focus in the composer rather than the list,
the diagnostic stops; it does not fall back to a tree search. Run only after
the control and focused composer diagnostics; retain crash logs if a
provider call fails. The live executor remains unchanged.

### Manual draft read comparison

Add `--manual-draft` to the native focused diagnostic with `--level text`.
Use the same window and exact composer label, with other probes and the
executor stopped. Manually type and erase harmless plain text, never submit
or open slash-command menus. The one-second sampling interval is unchanged.
The trace records stable_empty, stable_nonempty, transition (the two value
reads differ), or inconsistent (equal values but different document text).
Neither transition nor inconsistent certifies an actual stable draft.
These are observations, not proof of atomicity; equal endpoints can hide
intermediate changes. The test stops on provider errors or guard failure.
No input, clipboard, text logging, enumeration or automatic focus recovery
is added. The original empty-only mode is unchanged. This experiment
covers editing, not command pickers, message submission or all tree updates.

### Explicit full-tree enumeration comparison (crash reproduction)

With other probes and the executor stopped, save work and use the exact
test composer label. Add `--compare-tree` to `--read-focused --level text
--seconds 120`. This adds one instrumented ElementFromHandle,
CreateTrueCondition, FindAll(TreeScope_Descendants) and array length read
after each successful focused sample. The original one-second sleep remains.
No descendant iteration, names, contents, input or clipboard operations are
added. The array is released each sample. Stop on provider or window errors;
do not retry a crash. This is a read-only comparison of enumeration itself,
not the full legacy snapshot, and may reproduce an application panic.
First leave the composer empty; only if that completes without errors,
repeat separately with `--manual-draft` using ordinary unsent text.
A clean run does not exclude other enumeration-related faults or higher
sampling rates. Preserve the trace and Phoenix logs before restarting
if the crash occurs. No changes to the live executor.

### Explicit descendant control-type comparison

Add `--compare-elements` to the existing `--compare-tree` diagnostic.
Each array entry is retrieved once with GetElement and its CurrentControlType
is read once, with separate begin/end/error records and a bracket around the
whole loop. No descendant names, text, IDs, selection or values are read or
logged. The diagnostic stops on the first failure or when the array exceeds
4096 entries; it does not skip failed entries or retry. Each reference is
released immediately. The one-second sleep between samples is unchanged;
the added calls may lengthen samples, and the deadline cannot interrupt a
blocked provider call. This is intentionally only the control-type part of
the old snapshot, not its complete behavior.

Save the trace directly to a file rather than copying the console scrollback:

```powershell
.\companion\target\release\snowball-companion.exe --read-focused --test-composer "EXACT TEST COMPOSER LABEL" --level text --seconds 120 --compare-tree --compare-elements --manual-draft > .\native-elements-dynamic.jsonl
```

With other probes and the executor stopped, manually edit harmless unsent
plain text as in the earlier dynamic comparison. Save work beforehand.
If Phoenix crashes, preserve the trace and application logs and do not retry.
A completed diagnostic is not evidence that the full executor is stable.

### Numeric UIA error context (trace schema 2)

The existing read-only diagnostics now include the exact hexadecimal HRESULT
on failed instrumented calls, without provider-supplied messages or user text.
The `error_class` field labels known codes, including 0x80040201
(element_not_available); unknown codes remain intact with class other.
The descendant comparison logs the zero-based `element_index` and
`array_length` for GetElement and CurrentControlType and the array length
on loop boundaries. Non-applicable fields are null. A numeric error is
flushed before returning from the call, even if window focus has changed.
No retries, additional provider queries or changes to the live executor.
Repeat the same bounded diagnostic with a new output filename; a returned
HRESULT does not by itself establish the cause of the Phoenix panic.

### UIA stability overhaul — stage 1: targeted composer lookup

The worker's snapshot and guarded composer lookup share an AutomationId
property condition for chat-composer. Both retain the unique visible Edit
requirement; candidate property errors are propagated, not treated as absence.
The existing foreground and exact-name checks remain. Unlike a focused-only
lookup this also covers a composer whose picker owns keyboard focus.
Snapshots query list items by ControlType only when the observed draft
starts with slash, preserving the existing menu evidence and draft recheck.
The filtered array is enumerated without swallowing GetElement or
CurrentControlType errors. Other existing menu property handling is unchanged.
There is no broad-search fallback for these two paths. This reduces unrelated
client property reads but does not prevent internal provider traversal or
guarantee against stale elements or Phoenix panics. The diagnostic modes
remain available; three other broad enumeration sites (member metadata,
explicit command selection and highlighted target confirmation) are not
changed in this stage. No changes to input requests, timers or recovery.

### UIA stability overhaul — stage 2: remaining filtered lookups

The remaining broad enumeration sites (member metadata, command selection
and highlighted target confirmation) now use the same list-item condition.
Every returned entry is independently checked for its control type; an
unavailable entry propagates an error and a mismatched type refuses the
observation. Existing name, selection, container and draft checks remain
unchanged. All FindAll calls in uia.rs are now confined to two filtered
lookup helpers. Explicit standalone comparison diagnostics deliberately
retain their original broad search for reproduction only. UIA can still
traverse the tree internally, and other optional menu property failures
retain their previous behavior. No input, timing or recovery changes.

### UIA stability overhaul — stage 3a: passive cooldown observation

The scheduler's idle loop keeps its existing 250 ms native foreground and
bridge checks, but UIA readiness sampling while no action is eligible has
a minimum one-second interval after a verified sample. The first iteration,
the iteration after a focus pause, and every eligible scheduler boundary
require a fresh snapshot. The scheduler is checked again after that snapshot,
and existing draft, focus, menu and submission guards remain in place.
No cooldown, submission, recovery or in-flight observation timing changes.
Persistent composer-only changes may be detected later during passive
waiting, and transient changes between samples may not be observed.
This is a reduction in provider traffic, not a proof of crash resolution.
The pure gate regression covers initial, periodic, boundary and reset reads.

### UIA stability overhaul — stage 3b: passive result observation

After draft clearance is verified, the template, ordinary plan, setup and
recovery result waits share the one-second passive UIA gate. Existing native
foreground checks, bridge polls, active preparation and draft-clearance
polling intervals are retained. A received frame or relevant timeout
boundary bypasses the gate and requires a fresh snapshot before the
existing outcome checks. Focus resume resets the gate. Recovery backoff
also uses the gate, keeping any dequeued frame across a focus pause rather
than discarding it. No change to result verification, retry rules, deadlines,
input requests or cooldown settings. No new UIA calls are introduced.
Persistent composer-only changes may be detected later; transient changes
between observations can be missed. The existing provider calls still
cannot be forcibly interrupted by a deadline. Unit tests cover the existing
8s, 30s and 120s result boundaries. No claim of live crash resolution.

### UIA stability overhaul — stage 4a: bounded passive read reacquisition

Cooldown observation, the post-result gap and recovery backoff now use a
read-only snapshot wrapper. Only HRESULT 0x80040201 (element unavailable)
permits one new snapshot after 500 ms, within the session deadline and
with the same foreground HWND and process/thread identity. The old root,
array and references are dropped before the new acquisition. A failed
retry, missing/ambiguous composer, changed window or any other HRESULT
still fails closed. Fresh observations pass the existing readiness checks;
cooldown and gap also recheck the bridge after reading. The composer
TextPattern read now propagates this exact HRESULT instead of silently
turning it into absent text. Other optional menu-property handling is
unchanged. No retry is added to control operations, active preparation,
or in-flight result waits in this stage. No input is repeated. The retry
can add 500 ms plus provider call duration to a passive wait, and a
blocked provider call cannot be interrupted. Local read-only diagnostics
retain their stop-on-error behavior. The same-process provider panic is
not repaired by this client-side mitigation.

### UIA stability overhaul — stage 4b: in-flight passive read reacquisition

The bounded 0x80040201 snapshot reacquisition is now also used after
local input acceptance and observed draft clearance in template, ordinary
plan, setup and recovery-result waits. It is not used for active
preparation, a non-cleared draft or a control request. The earlier
session/result boundary limits whether a second read may start; the
previous result-verification and timeout branches remain unchanged.
A queued or already verified frame remains in its existing local slot,
and is not interpreted as permission to repeat input. Initial and
reacquired snapshots still go through existing readiness checks.
A second provider error or a window change during reacquisition remains
fail-closed. The new deadline-composition regression includes the
insufficient-budget boundary. These changes do not repair a Phoenix
process panic or interrupt a blocked COM call.

### Experimental CI modes

Every relevant push to experiment/automation still compiles and runs the
Windows Rust regression/loopback tests and PowerShell fixture checks. It no
longer produces a release executable, runs the WPF or Avalonia packaging
smoke tests, installs the .NET SDK, or uploads Companion packages.
In GitHub Actions, open CI, choose Run workflow and select the
experiment/automation branch. Choose companion_package:

- tests: the same regression checks as a push.
- native: regression checks plus release executable, WPF launcher smoke test
  and snowball-companion artifact.
- desktop (default for manual dispatch): native checks and artifact plus
  Avalonia self-contained publish, self-test and snowball-desktop-preview.

Manual runs of the experimental branch no longer build unrelated WASM.
Main and tag/reusable WASM build behavior is unchanged. The release
workflow is unchanged. Run desktop mode before distributing a new desktop
preview, especially after changing the launcher, UI or worker protocol.
A green push is not a packaged desktop integration test.

### UIA stability overhaul — stage 4c: reject incomplete stale snapshots

Optional TextPattern and slash-menu property reads inside snapshot now
preserve HRESULT 0x80040201 rather than treating it as absent text, a
missing list item, or a missing selection container. The entire observation
is invalidated, even if earlier items were read successfully. Existing
handling for other optional-pattern errors is retained. The existing
passive read reacquisition policy can handle the propagated HRESULT at
its authorized call sites; active preparation still fails closed.
No control operation, target-selection logic, input request, timeout or
retry policy is changed. Unit tests cover the optional read classifier.

### UIA stability overhaul — stage 4d: bounded pre-submit observation

The existing single 500 ms reacquisition for HRESULT 0x80040201 is now
available to read-only snapshots during pre-submit preparation in the
automatic template, plan, setup and recovery paths. The current phase,
verified draft and input history are retained. The retry must fit the
existing session and phase budgets (template 5/30s, regular preparation
8/30s, setup/recovery 8s). Existing independent snapshot, bridge and
control guards still apply. The snapshot helper never performs input.
No new retry is allowed for manual template submissions, AwaitClear,
ambiguous local acceptance, or a failing control request. A second
provider failure or change of foreground during reacquisition still
fails closed. The new phase-policy test covers every phase and the
submission-started flag. No change to cooldown or retry of input.

### UIA stability overhaul — stage 4e: focus interruption during observation

A typed snapshot interruption distinguishes a changed foreground from a
closed or replaced bound window. The reacquisition helper checks native
window identity and foreground before reading, after a successful read,
before the retry and after a successful retry. An initial element-unavailable
failure also checks the window before considering a retry. The existing
unlimited focus pause consumes only the typed same-window interruption,
in template, plan, cooldown, gap and recovery paths. A missing snapshot,
identity change or second provider error remains fatal. Setup queries and
bounded sessions retain stop behavior. Existing focus-pause draft handling,
queued frames and readiness checks are reused; no new input or retry of
control actions is introduced. If the foreground changes and returns
between native checks, that transient change may not be observed.
Tests cover the typed distinction and rejection of missing snapshots,
other errors and non-pausing modes.

### UIA stability audit — 4.1: readiness before result boundaries

Both ordinary and template result waits now share the current-snapshot
readiness predicate. After observed clearance, a changed/nonempty
composer cannot pass through a timeout branch into recovery before its
readiness is checked. The ordinary Finished phase checks the predicate
before the result-wait decision rather than after it. Template clearance
requires a ready snapshot. Existing result verification, deadline values,
focus pause and control operations remain unchanged. Unit tests cover
wrong label, draft, focus, read-only state, inconsistent document and
reported picker evidence. This predicate checks evidence available in
the snapshot; it does not prove that the provider exposes every menu
(notably, list reads remain conditional on slash-shaped drafts).
Long focus pauses and expired result classification remain separate
audit items. No live Phoenix test is implied.

### UIA stability audit — 4.2: preserve recovery boundary after a long pause

The unlimited result-wait branches now examine the existing 30-second
recovery threshold independently of the bounded Normal/Late/Expired
classifier. A long focus pause can cross both 30 and 120 seconds without
an intermediate observation. Upon returning to a verified empty
composer, a matching already observed result still settles first;
otherwise the existing recovery path handles unresolved delivery.
Bounded sessions keep their 120-second expiry and no input is replayed.
A regression checks both modes at 30 seconds, 120 seconds and one hour.
This does not change provider retry deadlines, queue limits, or recovery
verification. A failed UIA observation may still prevent recovery.

### UIA stability audit — 4.3: propagate stale menu reads consistently

The three remaining list-reading paths (member metadata diagnostics,
control-probe command menu, and highlighted target confirmation) now
use the same optional_read classifier as snapshot. HRESULT 0x80040201
propagates rather than being interpreted as an absent candidate or
container. Other optional-pattern errors retain their prior handling.
Control requests still fail closed on errors; this change adds no retry
of control operations. The existing optional_read unit tests cover the
shared classifier. Focus-pause provider errors and draft cleanup are
separate audit items. No live Phoenix test is implied.

### UIA stability audit — 4.4: distinguish pause read failures

The foreground-only Focus Pause reader now explicitly handles valid,
missing and failed snapshots. Element-unavailable (0x80040201) clears
readiness and is tolerated for up to nine consecutive foreground read
failures; the tenth stops safely. Successful reads, missing snapshots
and loss of foreground reset that consecutive-failure counter. Other
HRESULTs stop immediately if the bound window remains foreground.
A missing composer alone is not evidence of a provider crash; the
pause remains passive and prints a diagnostic once per missing episode.
The original two-ready-sample gate and draft cleanup policy are retained.
The limit is a conservative safety decision, not a measured Phoenix
recovery threshold. COM blocking and crash screens without a composer
can still leave a paused session waiting; no hard process watchdog is
introduced. A regression covers the stale counter and reset.

### UIA stability audit — 4.5: queue admission before acknowledgement

The receive-only local Bridge reserves queue capacity under a mutex
before sending the existing acknowledgement. The frame becomes visible
to the consumer only after the write succeeds. A full queue is not
acknowledged; an ACK write failure or receiver fault makes the queue
fail closed, rather than letting an already buffered prefix authorize
further input. A clean close retains FIFO access to committed frames.
The queue remains bounded at 32 entries; this is integrity protection,
not unlimited buffering. The consumer may wait for the local ACK write
(up to the existing socket write timeout, subject to OS behavior).
A successful socket write does not prove remote receipt or durable
storage. The printed Tracker frame still represents an observation,
not a confirmed gameplay step. Standalone bridge behavior, wire schema,
WASM and input policy are unchanged. Synthetic regression tests cover
capacity, absent ACK on overflow, sticky faults, failed ACK, FIFO and
clean versus failed closure. No live integration run is implied.

### Queue migration correction

The Windows regression build exposed two remaining startup calls to the
removed channel receiver. ObservationQueue now provides a condition-variable
wait with the existing caller timeouts and shared fault/FIFO handling.
Both startup callers use the new queue. Offline regressions cover timeout,
publication and fault handling. No protocol or input policy changes.

### UIA stability audit — 4.6: typed incomplete observations

Composer lookup and snapshot now return a typed observation: observed,
missing composer, ambiguous composer, changed composer identity,
changed list-item type or changed draft. Windows HRESULTs remain errors.
Active reads retain the structural failure reason; no incomplete read
can become a focus interruption. One-shot control guards refuse all
incomplete reads. Focus Pause logs the distinct structural reason and
remains passive until the existing readiness gate is satisfied.
Standalone diagnostics retain their refusal policy. No new retry,
input, or provider call is added. Regressions cover all refusal reasons.
A snapshot is still a non-atomic observation, and hidden provider
state is not proven absent.

### UIA stability audit — 4.7: combined offline contracts

The test-only stability_tests module exercises the actual read observation,
resume gate, pause health, idle gate, queue and result-verification
components together with synthetic fixtures. It covers interrupted
consecutive readiness, retained observations, long elapsed clocks,
sequence gaps, sticky acknowledgement faults and distinction between
stats-only resynchronization and a verified action. No production
worker or input path is added. These are component-contract tests,
not execution of the actual Windows UIA loop, Phoenix or Sunbird.

### Phoenix 2229 comparison — pre-submit guard diagnostics

A live comparison on build 2229 completed 56 verified observations and
stopped on HRESULT 0x80040201 before the next Enter was logged. Two
previous snapshot reacquisitions succeeded. This does not identify the
exact failed COM call. The final control guard is separate from the
read-only snapshot reacquisition path. Annotate failures in composer
lookup, shared control guards and final submission reads with the stage
and original numeric HRESULT. Preserve the existing error, refusal and
one-shot semantics; no retry or extra provider call is introduced.
The diagnostic labels contain no draft content or participant names.

### Scheduled-cycle simplification

The scheduled test cycle now uses its existing scheduler and fresh idle
readiness checks as the single inter-action wait. The separate one-second
post-confirmation gap no longer applies to scheduled cycles; this supersedes
older descriptions above. Explicit fixed plans retain their configured gap.
Per-command cooldowns, result confirmation, fresh composer checks and
one-shot input guards are unchanged. During an unlimited cycle's idle
boundary, a nonempty manual draft enters the existing passive focus pause
with no ownership and no cleanup. Unexpected Tracker observations remain
fatal; this is not support for arbitrary concurrent commands. No action
is retried after an uncertain submission.

Phoenix comparison: build 2229 (5557ec4) completed two observed sessions
with 56 and 51 confirmed actions, without a reported client crash. Build
2383 (ef01fa9) produced an AccessKit panic at iterators.rs:558:78.
The exact source location matches AccessKit Consumer v0.38.0's
LabelledBy::next explicit lookup of a referenced node followed by unwrap.
A missing labelled_by node is a plausible cause, not a confirmed Phoenix
source-level diagnosis. The linked upstream egui issue is a precedent,
not proof of the same defect: https://github.com/emilk/egui/issues/3647 .

At the idle scheduler boundary only, an unavailable composer or an exact
UIA_E_ELEMENTNOTAVAILABLE read failure now enters the existing passive
pause rather than immediately terminating an unlimited test session.
The pause retains its existing persistent-error limit, window identity,
empty-composer gate and bridge checks. Other structural/provider errors
remain fatal. In-flight and submission paths are unchanged. Paste refusals
now identify the failed guard, preserving the original short-circuit
order, COM HRESULT, and no-retry behavior. No extra UIA calls or raw draft
contents are introduced.

### Companion reliability audit (Desktop 0.11.11)

- Control, paste and target-picker preparation are read-only functions returning a prepared effect. Only explicit UIA element-unavailable failures receive one fresh read within the original time budget. Window identity, foreground, Bridge observations and the clipboard sequence (for template operations) are rechecked before any effect. Effects are executed outside the retry helper; an uncertain effect is never retried.
- Read-only observation can reacquire a stale element during startup and after known local submission acceptance, including draft clearance. Existing input state and confirmation requirements are retained.
- Only explicitly unsupported optional UIA properties/patterns are treated as absent; other provider errors invalidate the observation. Ambiguous trees and failed cleanup remain fail-closed. Uncertain selection failures no longer fall back to keyboard selection.
- Bridge recovery exhaustion is reported as an unknown delivery rather than a generic worker exit. Disk-log disposal failures do not replace the original session result.
- Regression tests inject transient and persistent read errors, a failed revalidation, and unsupported versus unknown property errors. These offline tests do not establish that the real Phoenix provider is stable. Live validation is restricted to permitted test environments.

### Companion simplification (Desktop 0.11.12)

This entry supersedes the active recovery, automatic draft cleanup and 0.11.11 guard-refactor sections above; earlier entries are retained as history.

- Restore the 0.11.10 UIA control and optional-read behavior. In windows-rs 0.58 an absent COM interface may be represented by an empty error with HRESULT 0. It is not a successful value. Keep mandatory evidence checks and stale-element propagation.
- Keep the existing read-only snapshot reacquisition during known local submission clearance. Never retry control input. A failed final guard still stops; no new generalized retry layer.
- Remove automatic recovery queries. After verified local acceptance, wait for the original matching observation for at most 120 seconds (or the earlier session deadline); no extra query, replay or stats-only resynchronization.
- Pause only at idle boundaries. If the bound window changes during an active draft or unconfirmed submission, stop. Leave all drafts untouched; manual inspection is required before a new session.
- Keep Bridge v3, DPAPI, saved pairing key and WASM unchanged. Key rotation is moved under an advanced expander. Keep existing report fields for historical compatibility; the retired recovery and cleanup counts remain zero in new sessions.
- CI runs the existing isolated WPF changing-tree fixture through the native production snapshot reader, with exact fixture PID, HWND and title checks. It is read-only and requires a functioning Windows UIA desktop. This is not a Phoenix compatibility result or a full gameplay test.

### Desktop 0.11.13 — final UIA read

The planned session's final guard now performs one read-only reacquisition after HRESULT 0x80040201 using the existing 500 ms delay and original time budget. It discards every COM reference from the failed read and starts again from the bound window. All existing draft, focus, menu and modifier checks remain. Recheck the bound window, deadline and Bridge (and clipboard sequence for a template) before the single input boundary. Refusals, persistent/other provider errors, or changed context stop; no draft rewriting or input retry. Standalone one-shot diagnostic controls retain their original fail-closed behavior. Offline fault injection tests exercise the read-only retry decision; the isolated WPF provider test remains a packaging gate, not evidence of Phoenix compatibility.

### Desktop 0.11.14 — observation diagnostics
The receiver still validates the original sequence, snapshot and command evidence. Separate failure messages distinguish a discontinuity, stale/missing state and a snapshot in place of a result. The authenticated loopback wire format and input/stop policy remain unchanged. The paired experimental WASM build adds passive window occupancy and source diagnostics; no automatic recovery queries or blind input replay were added.

### Desktop 0.11.15 — informational observation isolation
The authenticated receiver still validates and logs raw sequences and counters. After setup, the local test view excludes exact unchanged snapshots and exact duplicate observations with only the duplicate count advancing. Its logical sequence and duplicate count are internal to result verification; raw receipt logs remain unchanged. Other observations, including changed inventory, stale evidence, unknown results and disconnects, remain visible. Synthetic tests include 50,000 informational frames and adversarial changed-state cases; no public Discord operation is part of the test. The actual reported leaderboard-triggered exit is not reproduced by this fixture.

### Read-boundary audit candidate (tests before packaging)

- Planned UIA control, menu, target, paste and final-submit reads use one read-only stale-reference recovery contract. The original window, focus, deadline, draft and applicable clipboard/Bridge guards remain. No selection, typing, paste or submission is retried after invocation. The standalone one-shot diagnostics retain their original semantics.
- Startup binds the original window identity before the first snapshot; readiness reads use the existing bounded snapshot recovery. The optional COM-interface policy is unchanged.
- The local WPF fixture now includes a changing command-like menu. Native read-only tests exercise the production menu lookup, including explicitly injected stale-read errors, and distinguish them from actual provider failures. No fixture sends input. Offline observation tests exercise missing results, informational frames, late matching evidence and sequence discontinuity.
- This is a tests-only candidate, not an accepted Desktop release. A green run demonstrates these fixture contracts, not the reliability of a live third-party provider or delivery of an unobserved command.

### Desktop 0.11.16 — passive lifecycle

Unlimited diagnostic test input and observation now have separate lifetimes. If the input function returns an error, its UIA state is dropped, the original reason is recorded, and the same authenticated receiver keeps observing. If the transport ends or fails, a new receive-only listener waits for a new authenticated stream; the old sequence is closed and the Desktop inserts a history gap before accepting a new sequence. No automatic command, draft cleanup, input resume or result replay is possible from this passive path. The clipboard lease is released on transition, and a pause summary is saved immediately. Stop still terminates the owned worker. Bounded and one-shot test behavior is unchanged. Corrupt Desktop observation/completion evidence remains a hard stop, and a plugin-side stream restart may be needed after a disconnect. The native regression covers idle periods and FIFO draining, and Desktop self-test covers suspension evidence and stream-history boundaries. Packaging is gated by CI. This does not establish continuous input or live third-party compatibility.


### Recovery contract — test-only candidate

The unlimited authorized test path now keeps an accepted local submission in a single pending-result state across read outages, focus loss and delayed matching observations. Both template and ordinary preparation use the same read-only settlement path. It requires the original validated matching frame and two fresh ready observations of the same bound empty composer; it never replays input. At a verified idle boundary, unchanged stats/shop observations may advance the baseline without counting as actions. UIA read failures during that boundary or pending settlement may recreate the read client, with a five-second limit on recreation frequency. Bounded and one-shot semantics are unchanged. Contradictory evidence, a changed window identity, transport failure or permanently missing evidence are not automatically resolved by this candidate. V3 cannot prove delivery from inventory alone. This is not a continuous-input acceptance result; CI must compile and exercise the new offline contract before packaging. The new tests do not send input or access any third-party account.


### Diagnostic transport recovery — tests-only candidate

The experimental publisher retains the exact FIFO head until its matching ACK and retries transient loopback transport failures (including HTTP 408/503) with a bounded 500–8000 ms backoff and eight retries. An unlimited receiver can re-ACK only its exact latest committed authenticated observation, without publishing/logging it twice; mismatched or older frames are rejected. A lost ACK no longer invalidates its observation queue. Bounded and one-shot input semantics are unchanged; their receiver remains strict. The new sender/receiver must be paired to exercise this recovery. The SDK's sleep is an async millisecond delay, not the deferred tag's ID. No gameplay action is repeated by the transport. Queue overflow, account/key change, invalid acknowledgement, callback cancellation, listener process restart, exhausted retry budget and a lost terminal End ACK remain explicit failure boundaries. No new stream epoch or proof of a never-observed action is implemented here. CI exercises publisher retry invariants and actual loopback sockets with synthetic observations only.


### Extended diagnostic recovery — tests-only candidate

Active diagnostic publishing retains its exact queued head across a prolonged loopback outage, using a saturating retry counter and at most eight seconds of backoff. Explicit stream termination keeps a finite retry budget; queue overflow, account/key changes, contradictory evidence and a dead/restarted receiver remain separate failure boundaries. While a local test action awaits evidence, verified unchanged stats/shop observations may advance the logical baseline before or after a matching event. The matching outcome is stored separately so informational frames never increment confirmed action counts or substitute for a missing action. A state-changing stats observation is not accepted as proof of the original action. Offline coverage includes 10,000 simulated transport retries, explicit stop during an outage, interleaved observations and a cross-component fixture combining lost ACK, read outage and a late result. These are not live service acceptance tests and do not implement a fresh stream epoch or permanent result-loss reconciliation.


### Read-only checkpoint after missing evidence — tests-only candidate

The unlimited authorized test path retains the original result wait. After 30 seconds without matching evidence and two consecutive reads of the same empty ready composer, it may issue one guarded, argument-free read-only stats probe through the existing setup path. The probe never replays the original gameplay action. A locally accepted query opens a distinct evidence boundary: an ordered owner-verified stats observation with validated inventory, timing and counters may reestablish current state. The original matching result, if observed before that checkpoint, stays separate. Without matching action evidence, the refreshed state resets the scheduler conservatively and logs a resynchronization without increasing confirmed counts. Late or contradictory action evidence observed during checkpoint settlement is rejected. V3 still has observational correlation rather than interaction-ID proof; this does not establish exact delivery or provide a new stream epoch. A failed or permanently missing read-only probe, unknown timing, contradictory evidence, an unready/changed composer and a dead receiver remain explicit limitations. Offline tests cover checkpoint timing, counters, result separation, and synthetic queue-to-scheduler state recovery; actual Windows input and live service behavior are not proven by these tests.


### Unlimited diagnostic checkpoint timing

The checkpoint eligibility threshold is now 30 seconds from local submission acceptance, not a delay imposed on every operation. Original matching evidence still takes priority, and the same two fresh readiness samples remain mandatory. Bounded result expiry stays 120 seconds; startup, per-phase deadlines and cooldown settings are unchanged. The 30-second choice is an initial test parameter, not a measured live latency percentile. A missing checkpoint response is not resolved by changing this threshold.


### Read-only probe retry schedule — tests-only candidate

If a recovery stats probe does not establish evidence, the next guarded read-only attempt is eligible after a delay of 15, 30, then at most 60 seconds measured from the preceding attempt's return. The initial checkpoint threshold remains 30 seconds; each retry requires fresh empty-composer observations. No original gameplay action is replayed. A matching original result or validated checkpoint takes priority, and the first locally accepted read-only probe boundary is retained so a delayed observation is not discarded merely because another probe has become eligible. The tests exercise 10,000 simulated retries and delayed evidence from the first request. No claim is made that V3 can distinguish which of multiple read-only probes generated an observation; incomplete drafts, contradictory evidence, unavailable timing, and broken receiver streams remain explicit boundaries. The bounded path is unchanged.


### Passive diagnostic receiver restart — tests-only candidate

A completely fresh authenticated receive-only fallback can request a new diagnostic baseline from an existing publisher that still has a noninitial frame queued. The response is a distinct 409 / RESET PASSIVE v3 signal, not an ACK. The publisher verifies the current account and pairing key, retains the explicit stop boundary, and starts a fresh snapshot stream without treating the old queued prefix as delivered. The Desktop's existing passive stream reset marker records the history gap. Active and bounded receivers do not accept this reset handshake. This intentionally does not resume command input after a full restart: V3 has no stream epoch or interaction identifier that could establish the interrupted operation's delivery. A silent publisher with no pending frame is not a heartbeat source. Tests exercise passive versus active reset responses, authentication, exact pending frame checks, and preservation of the explicit stop boundary. Paired WASM and Companion builds are required for this new diagnostic handshake.


### Independent listener and observation lifetimes — diagnostic recovery

The TCP listener is now replaceable without reconstructing the authenticated receiver state. In the unlimited diagnostic path an accept or nonblocking-setup transport failure can rebind the same local endpoint while preserving the original sequence, last committed observation, ACK deduplication, and consumer queue. A temporary bind failure retries with a 250 ms delay and respects the stop predicate. A delivery/queue fault remains terminal; bounded sessions do not rebind. Native loopback tests inject an accept failure, an interrupted ACK, and a failed bind, then check exact retransmission, rejection of mutations/gaps, ordered continuation and terminal End. Additional fixtures check the bounded path and explicit stop. This is a within-process transport recovery, not a new publisher epoch or proof of a missing gameplay result. It cannot restore memory after a full process restart and does not change the passive fallback's no-input contract.

### Unlimited test-cycle timing

After a verified throw result, the unlimited test cycle uses local Enter acceptance as an estimated timing reference, retaining the existing 3000–3200 ms interval. Eligibility cannot precede verified settlement. This is not a measured server acceptance timestamp. Bounded cycles, collect timing, checkpoint recovery and confirmed cooldown refusal handling keep their existing conservative timing. The new log reports remaining wait, not the full interval. No changes to Bridge or UIA readiness checks.

### Bounded repeated UIA guard reads

Planned read-only guard preparation may reacquire the UIA element more than once for the specific element-unavailable HRESULT (0x80040201). The existing 500 ms pause, original phase/session deadline, window identity and foreground requirements remain. Without an explicit deadline the previous single-retry budget remains. Refusals, other HRESULTs, changed context and exhausted deadlines still stop the guard. The effect boundary and Bridge/clipboard rechecks are unchanged; no input effect is replayed. The regression test covers two consecutive stale reads followed by fresh evidence, refusal, a different error or budget exhaustion. This addresses the observed two-read failure path, not permanent provider outages or every other UIA read path. Native/live behavior still requires validation.

### Passive UIA availability observation after suspension

If an unlimited test session has already bound a composer and exits input with HRESULT 0x80040201, a separate read-only diagnostic observes the original foreground window for up to 120 seconds nominally, at one-second pauses between samples. A fresh COM apartment and UIA client are used after the input function has returned; no command or draft state is carried into the observer. The window identity and composer label must remain the same. The observer reports a consistent read, a structural/provider failure, or expiry, without printing draft contents. Availability is not command readiness. Input stays suspended in every outcome; restart is manual. The command deadlines, input guards and existing passive Bridge receiver are unchanged. Synchronous UIA calls may exceed the nominal diagnostic deadline, which is why this observation runs separately from the receiver. The 120-second window is a diagnostic choice, not a measured recovery percentile. Unit tests cover the observation classification; they do not prove native provider recovery.

### Standalone diagnostic reconnect

A fresh standalone `--bridge` receiver may now request the existing authenticated v3 passive reset from a still-publishing plugin using the same pairing key. The 30-minute diagnostic limit, strict ACK failure handling, frame validation and explicit stop behavior are unchanged. Only the fresh receiver may request reset; an established sequence still rejects a gap. Use Send Tracker snapshot if the publisher has no pending observation. An ended or failed publisher still needs a fresh manual start. The earlier stream's queued history is not counted as delivered. Active plan receivers, UIA, command submission and restart policy are unchanged. Loopback regression coverage checks both bounded and unlimited receivers with and without passive reset permission, including incorrect keys and rejected old frames after a new start. No new WASM or wire format is required for an already compatible v3 publisher.


### Pre-submit read-only UIA recovery — authorized unlimited test candidate

The active test now keeps a verified preparation alive if the final submit guard exhausts its original read-only retry budget with UIA_E_ELEMENTNOTAVAILABLE (0x80040201). This branch is reachable only before the single effect invocation. It retains the original window identity and draft, checks the existing observation stream and applicable clipboard sequence throughout, and requires two consecutive fresh successful submit guards after the outage. It does not activate a window, rewrite a draft, replay an input effect, accept a refused guard, or recover an unknown HRESULT. A changed window, refused guard, clipboard mutation, unexpected observation or failed/partial input retains the existing no-input/passive fallback. Verified unchanged informational observations can advance the baseline before the effect; state-changing or inconsistent observations remain faults. Timing starts at the actual effect boundary, not the beginning of recovery. The bounded, setup and standalone paths retain their original retry policy. Synthetic tests exercise long read outages, interrupted readiness, refusal and non-UIA failures; Windows CI and an authorized local fixture must still validate the integration. No WASM change or new wire protocol is required.


### Clipboard observation health — diagnostic classification

A clipboard guard now records distinct sequence-unavailable, sequence-changed, read-busy, payload-unavailable and payload-mismatch outcomes. The earlier generic clipboard-changed message did not establish which failure occurred. The original expected sequence and all payload checks are preserved; no clipboard write, automatic reauthorization, command replay or change to the terminal input policy is introduced. Desktop reports retain the exact classified reason across passive stream resets; old logs keep a separate legacy-unverified classification. Unit tests cover the full small sequence/payload matrix and 86,400 simulated observation samples (24 virtual hours) without accessing Windows, the clipboard or an external service. Desktop self-tests check the failure kinds. This is a deterministic diagnostic fixture, not a measured 24-hour soak or a proof of live input continuity.


### Passive observation virtual-day integration regression

The native queue and Desktop's production observation parser/history now have separate offline virtual-day fixtures, each exercising 86,400 synthetic samples across 24 explicitly separated observation epochs. The native fixture also checks 8,640 empty-queue timeouts, ordered consumption, normal closure, and refusal to acknowledge an overflowing queue. The Desktop fixture checks complete frame assembly, bounded 120-point history, discontinuity markers, preserved suspension reason, no increment of confirmed actions, and fail-closed handling of an incomplete frame. No external service, real user, keyboard, clipboard mutation or automatic command resumption is involved. These fixtures simulate a day of observation volume; they do not measure a day of wall-clock uptime, process resource consumption or live client behavior. Existing input policy and wire format remain unchanged.


### Diagnostic disk retention and original suspension reason

The Desktop disk sink retains the active last-session.log plus up to two numbered archives (.1 and .2). Each is limited to 64 MiB of UTF-8 data (192 MiB total); the newest lines remain in the active file and the oldest segment is replaced on rotation. Starting a new session clears the previous session's numbered archives, consistent with the existing latest-session log policy. The UI distinguishes a rotated recent log from an unrotated full log. The original suspension reason is displayed independently of later bridge status messages. Disk logging errors remain explicit; rotation does not alter the observation queue, input authorization, or transport semantics. The offline self-test exercises actual temporary-file writes with small segments, UTF-8 accounting, redaction, retention order, and session reset. No Windows wall-clock resource or live-service endurance claim is made.
