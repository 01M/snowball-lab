# Snowball Companion — Avalonia preview 0.11.0

A separate .NET 10 Windows desktop project with Avalonia 12.2.1. Phase one
is a diagnostic dashboard: starts the existing native executable with
`--bridge`, displays its v3 observation stream, owns its process lifetime
and reuses the DPAPI pairing key from the WPF launcher. No command
submission, template import or cycle controls are available in this preview.
The existing WPF launcher remains the functional test-plan frontend.

CI publishes a self-contained win-x64 directory with Snowball.Desktop.exe
and the existing snowball-companion.exe. No PowerShell is needed to launch
the preview. Keep the entire published folder together. The compiled XAML
and a DPAPI self-test are checked in CI; actual UI/DPI behavior is a
Windows integration test. Start receiver, start diagnostic stream in
Sunbird and manually run /stats. Stop stops the owned local receiver only;
stop the plugin stream separately. Rotate key explicitly only if needed.

## 0.11.1
Session, Templates and Connection tabs. Existing bounded test-plan and
cycle options are exposed via the exact native CLI contract. Windows Forms
is referenced solely for the proven OLE clipboard format handling, not UI.
Imported templates and session preferences are encrypted with CurrentUser
DPAPI and saved atomically in desktop-settings.dpapi. Consent is never
stored. The selected template is staged for a session, and the previous
supported clipboard contents are restored only if unchanged. Diagnostics
do not modify the clipboard. No changes to Rust, WASM or wire protocol.
The WPF launcher remains available. CI tests settings, template validation
and argument constraints; Windows clipboard interoperability and visual
behavior still need integration testing.

## 0.11.2
The dashboard separates overview and raw activity log, with shared dark
style tokens, small interaction transitions, connection status, inventory
and progress meters, and bounded observation charts. Charts display only
received inventory/balance pairs, break on missing/stale/sequence gaps,
and label the x-axis as observation order. The log follow toggle allows
reading earlier output. Smoke tests cover observation history, gaps and
retention. No changes to the execution contract, Rust or WASM.

## 0.11.3
Five workspace pages with vertical navigation, dark blue palette, clearer
button hierarchy, custom snowflake window/executable icon, empty states,
bounded categorized log (800 entries), filters, and explicit key rotation
confirmation. Copy log is disabled while the receiver runs to avoid
changing a staged clipboard. Charts still display only observations.
The Rust worker, WASM and protocol are unchanged. Minimum layout is
820x560 DIPs; verify at 100%, 125%, 150% and resized windows.

## 0.11.4
UI polish from 125% screenshots: consistent popup state colors, rounded
navigation, left-aligned pages, compact overview, empty activity states,
disabled actions when the log is empty. The native Windows caption is
retained to preserve snap, accessibility and system behavior.
Performance review: receiver drain timer runs only during a session;
activity rows use a virtualizing stack panel, summary notifications are
batched, chart data is cached per observation update, and render pens
are reused without a LINQ allocation per paint. These are source-level
changes, not measured FPS or CPU improvements.
Windows acceptance: resize at 100%, 125%, 150%; open popup and keyboard
navigate; verify empty/no-match logs and filter transitions; measure
idle CPU and memory in Task Manager after startup; start diagnostic
receiver, request /stats manually, check displayed data and stop;
compare idle CPU before and after the session. No Rust/WASM changes.

The footer retains contextual feedback outside Overview so validation and import errors remain visible. No duplicate activity label on Overview.

## 0.11.5 — motion design
Page content appears immediately with a short 150 ms opacity/5 DIP
translation; rapid navigation cancels the previous transition. Button and
popup feedback is 100 ms, navigation colors 120 ms, displayed meter value
180 ms, changed metric opacity 200 ms, connection dot 150 ms, and the
latest verified graph point gets a finite 150 ms halo. Actual metric
values, history gaps and the receiver are not interpolated or modified.
Windows client-area animation preference is read at startup; disabled
or unavailable settings skip custom motion. Restart after changing it.
No added polling timer or perpetual animation. Forms are capped at
760 DIP while left-aligned. Actual frame pacing and CPU/GPU usage must
be checked on Windows; no claim of native 360 Hz is made.

The sidebar reports Motion on/off. A failure to load optional motion styles disables custom motion rather than preventing app startup. Identical repeated metric values do not retrigger opacity feedback.

## 0.11.9 — full refill
Show collect yield, the capacity-minus-yield threshold and remaining inventory
space needed. Cycles use a matching shop or consistent catalog-backed stats;
the latter can avoid a setup shop query. A collection smaller than the full
usable batch stops the cycle for fresh evidence. Cooldown refusal handling,
channel checks and manual fixed-plan semantics are retained.

## 0.11.7 — channel selection
The session form selects either snowball channel from a dropdown. Saved exact
labels migrate to the corresponding selection, retaining the accessible prefix.
Click Start authorized test to confirm channel authorization and participant
approval; no separate checkbox or persisted consent. Native guards remain unchanged.

## 0.11.6 — observation integrity
The dashboard commits a complete receiver observation only after its
header, inventory, optional timing and counters have been received.
Malformed, missing or out-of-sequence lines and queue overflow invalidate
the observation stream until restart. The 60s no-snapshot notice and
worker exit clear live metrics, retaining previous graph history.
A synthetic receiver replay and loopback malformed/truncated request
tests are included in CI. The existing bounded scheduler has an
additional fixed fixture; no execution changes. No visual redesign.

### Unreleased functional changes
The launcher attaches its native child to a Windows kill-on-close job;
assignment failure aborts the session. A clean process exit is not
sufficient to mark a test completed: all expected step markers and the
completion marker must match, without observation faults. Manual stop
is reported separately and never retries. Collect-only plans ignore
a retained throw template. Added synthetic wire/result replay and
completion tests; Windows integration has not yet been verified.
The session limits, input contract and visual layout are unchanged.

The job smoke test uses only an inert local child. An abrupt launcher crash can still leave staged clipboard contents; restoration remains best-effort on ordinary exit. No claim is made of atomic process creation and assignment.

Clipboard restore now retries a transient pre-write access failure at
most twice, while revalidating the staged clipboard on every attempt.
No retry follows an uncertain write; changed contents are preserved.
The original clipboard remains in memory only, and the launcher stays
busy until restoration finishes. This is best-effort, not an atomic
clipboard transaction or crash recovery. Session results now count
confirmed hits, misses and collects. Observation integrity failures
request worker termination rather than continuing with an invalid
dashboard. Synthetic recovery tests use no actual clipboard.

Test setup preserves the initial five-second handoff, then waits up to
ten seconds for the user to focus the same empty composer. Two ready
reads are required, and a foreground change, different composer,
non-empty draft, ambiguous composer, or unexpected Tracker update
aborts without input. No automatic focus or draft clearing. Cycle mode
no longer passes an unused explicit gap setting; fixed safety intervals
and game cooldowns are unchanged. This is readiness handling, not
randomized timing or human-behavior imitation.

Test sessions now require the exact accessible composer label, stored
with existing protected settings. Existing settings without the field
load with an empty label; the user must enter it before the next test.
The label is not a channel ID or independent proof of authorization.
The initial five-second handoff is retained; an explicit label permits
up to ten additional seconds for the user to return to Discord. Once
a composer is observed, mismatch or ambiguity stops setup. No automatic
window activation. Phase-specific timeout messages and measured local
UIA/Tracker receipt latency are diagnostic only; action timing is unchanged.

Partial keyboard batches now attempt only necessary key-up cleanup
for adjacent pairs and the nested Ctrl+V sequence. The original action
still fails and is never retried. Cleanup can also fail; it is not a
guarantee that every key is released after external process termination.

### Read-only test setup
Avalonia test sessions pass --auto-setup with an explicit composer label.
Legacy CLI/WPF manual setup is unchanged. Automatic test sessions wait for the user to start the plugin stream and
focus the configured empty composer. The worker requests /stats once;
a bounded cycle requests /upgrade once only if validated timing is
missing. Only an exact argument-free draft is accepted, and only a
matching stats/shop observation with consistent counters completes setup.
Purchases, unexpected observations and unrecognized draft shapes stop
the session. Queries are not counted as gameplay steps; the 16-step and
180-second gameplay limits remain. Diagnostic stream mode is unchanged.
Actual no-argument draft shapes for these queries have not yet been
validated in Phoenix. No new permissions or Discord HTTP transport.

### Preflight and local session summaries
Before clipboard staging, the desktop validates the saved key, worker,
session configuration and whether its local loopback port can be bound.
This advisory port check sends no requests and cannot prove pairing or
reserve the port until worker launch. On restoring cycle settings, a
single saved template is selected only when no selection exists and
the saved target is empty or matches; consent is still required.
Every started session saves a bounded structured last-session.json in
%LOCALAPPDATA%/SnowballLab/Companion/reports; an error also updates
last-error.json. Reports contain observations and outcome counts, not
raw logs, participant/channel labels, clipboard data or credentials.
The last observed values are not proof of final state after an error.
Existing manual log copy remains. Diagnostic stream start/stop still
requires its explicit plugin UI controls; no plugin change.

CI job lifecycle test now synchronizes with an inert ready child,
verifies actual membership, then requires termination within ten seconds
of closing the job. The child cannot normally exit until its sixty-second
wait expires. The test does not assume a particular kernel termination
exit code. CI captures diagnostic stdout/stderr. A failure to terminate
still fails the build; production job ownership and session logic are
unchanged.

Template readiness now reports separate target, slash suggestion,
argument list and empty-composer blockers with counts only. Unverified
list ownership remains a reason to stop, not permission to submit.
The five-second readiness timeout also covers an empty pasted draft.
The existing read-only worker mode (--inspect-arguments --show-draft)
can inspect a manually prepared, unsent draft and its accessible list
labels before any rebuild; do not include input/submit flags.

### Saved clipboard template and extended bounded tests
Starting an explicitly authorized template test stages the selected
saved template even if the existing clipboard contains an unsupported
format. The original unsupported payload is replaced without backup;
the UI warns of this before consent and logs that restoration is
unavailable. Plain text, empty clipboard and valid copied templates
retain existing recovery behavior. Clipboard reads retry at most twice
on a transient access error; changed sequence or write failure still
stops startup. No clipboard write is attempted at cleanup when backup
was unavailable. Import validation is unchanged.
The Avalonia cycle accepts 1–64 confirmed actions, with a ten-minute
gameplay deadline; explicit plans and the thirty-minute bridge
deadline are unchanged. Existing cooldown, focus, observation,
authorization and Stop guards still apply. Legacy launcher limits
remain unchanged. No unattended restart.

### Unlimited authorized test cycle

Avalonia now exposes a separate Unlimited test cycle. This mode has no fixed
step or session-duration budget, including the loopback receiver. The finite
cycle and standalone diagnostic receiver retain their existing budgets.
Unlimited still requires an explicitly authorized test channel, approved
participant template, fresh setup observations and an exact composer label.
The existing cooldowns, foreground/composer guards, per-action and per-request
timeouts, sequence validation, Stop and job ownership remain active. Errors
stop input; there is no automatic restart or retry of uncertain delivery.
The progress display shows confirmed actions rather than a percentage. Local
session reports use schema 2 with null Expected for an unlimited session.

### Unlimited regression and measurement baseline

Experimental branch pushes now run the Windows Companion CI. The offline
regression replays 10,000 synthetic observation frames with duplicate and gap
checks. It is not a live interaction or throughput benchmark. Report schema 3
adds monotonic whole-session elapsed milliseconds and count/min/mean/max of
native response latency log samples. These measurements include responses
observed before an action is fully confirmed, not just completed steps.
Missing samples are represented by null statistics. Memory use for these
aggregates is constant. No command timings or permissions were changed.

### Session cleanup reliability

Clipboard restoration and report persistence are independent cleanup steps.
A restoration exception is logged but does not suppress the report attempt.
Session failure kinds distinguish clipboard staging from worker startup/run
exceptions. A log overflow after an End frame still invalidates observation
evidence. Stop tolerates the child exiting between the status check and Kill.
No automatic restart, command timing change or new permissions are introduced.

### Startup and final-state handling

A repeated import of an existing template now persists the selected entry.
The protected pairing store reuses an existing key if another first launch
wins file creation. Invalid null template records are rejected, and encrypted
settings writes enforce the same size bound as reads. Preflight errors are
shown as errors rather than neutral activity. Stop is disabled during final
cleanup and does not overwrite the already calculated result. No changes to
command execution, timings, or consent requirements.

### Diagnostic report integrity

Once the completion sequence has faulted, subsequent log lines cannot extend
its confirmed prefix. Repeated or malformed plugin end markers are rejected.
A report with an integrity fault describes only the prefix confirmed before
the fault, not the actual total activity. The worker's execution behavior and
wire protocol are unchanged.

### Focus-loss reporting and historical metrics

Idle cycle readiness failures now identify the failed condition without logging
composer contents. The same guard conditions remain mandatory, with an extra
foreground check after sampling. Only exact idle focus-loss errors receive
`Focus lost`; integrity failures and other errors remain errors. No automatic
resume, focus capture or timing changes. Overview retains the last complete
observation of the ended session with an explicit non-live label; a new session
clears it. Report schema stays at version 3, with more specific FailureKind
values. The actual focus transition and UI layout require Windows verification.

### In-flight focus stops and report evidence

Focus loss is now distinguished in template, setup, and plan/gap checks where
explicitly observed. An in-flight action may have reached the server even when
its local step is not fully confirmed. Report schema 4 adds TrackerHits,
TrackerMisses and TrackerCollects, independent of confirmed-step counts.
These are complete observed event counts, not proof of command attribution.
The ended Overview uses its existing subtitle for the non-live label.
No automatic restart or focus capture.

### Positive throw timing margin

The bounded and unlimited test-cycle executors use a 3000–3200 ms local
throw interval (positive 0–200 ms timing margin sampled once per interval).
The Session configuration and worker Activity log show the range, and the log
records the actual selected interval after each confirmed throw. Collect timing,
confirmation, foreground and composer checks, and stop behavior are unchanged.
The margin is not a guarantee of server receipt or an anti-detection feature.

### Uncertain delivery and late observations

An action awaiting its original delayed observation exposes an amber
Awaiting late result status. During that wait, no further input is issued.
A verified late result settles the original action; a missing result at the
hard deadline is classified as Delivery unknown rather than a generic error.
The report preserves the last verified prefix and records the explicit timeout
kind. `last-uncertain.json` is written separately from `last-error.json`.
No blind resubmission or assumed server outcome. The 120-second limit is a
local diagnostic budget, not evidence that the remote action failed.

### In-session service recovery (Unlimited)

Recovering indicates gameplay is paused while the worker waits or sends an
argument-free stats probe. No consent reset, clipboard restaging or plugin
restart is necessary for a successful recovery. The worker does not infer a
hit/miss from fresh stats. Report schema 5 records recovery starts, verified
late settlements, stats-only resynchronizations and probe timeouts separately.
A conflicting observation or invalid composer still stops the session.

### Focus pause (Unlimited)

Paused retains the running worker, consent and clipboard lease while the
original window or composer is not ready. Return to the exact empty composer;
no automatic focus capture. A preserved bridge result still needs normal
verification. Schema 7 adds FocusDraftCleanups to the focus pause/resume
counters. Only exact known never-submitted drafts are eligible for a one-shot
cleanup, after two matching samples and verified whole-text selection. Changed
or unverified drafts require manual clearing; no Enter is sent by cleanup.
Stop remains available while paused.
