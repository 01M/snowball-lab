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

## Diagnostic stream v2

Companion 0.7.0 / experimental WASM 2.1.1-dev.2.auto.7: shared protocol,
bounded sequence-checked event stream, explicit start/stop, local
acknowledgements, fail-closed account/key changes. New tests cover
wire format, sequencing, queue limits, outcome classification and
loopback HTTP. This is diagnostic only; there is no remote control or
guaranteed correlation to a specific submitted command. v1 is superseded.

Gateway observation queues diagnostic frames and requests a deferred
lifecycle callback for transport, avoiding HTTP awaits in the gateway
handler itself. A cancelled in-flight request fails closed.
The experimental CI job now tests and builds the native Companion and
uploads its executable with SHA-256 alongside the existing WASM job.
Stable main and the release/distribution workflows are not changed.

## Companion 0.8.0

Protocol v2 and the existing WASM remain unchanged. The native test plan
is supplied locally, has a fixed bounded list and requires fresh stats.
It waits for matching observed results, stops on uncertainty, and
requires manual target selection with a display-label guard. No account-ID
validation or deterministic interaction correlation is claimed. The
Windows launcher uses PowerShell 7 and WinForms; CI packages it and checks
its syntax. The native UI and live test plan require runtime verification.

## 0.8.1
Native-only launcher improvements, explicit foreground composer binding
and bounded dynamic selection within an approved test picker, with exact final draft verification.
No new bridge endpoint or WASM change. No account-ID proof; manual
selection fallback. Main advanced independently after auto.8; no merge
is performed in this native-only iteration.

## 0.8.2
The exact bot-target refusal has its own Tracker diagnostic reason and
uses the existing v2 rejected result. Native read-only member metadata
inspection is available. Dynamic target submission is disabled until
identity and bot classification can be verified; fixed human test
participants remain supported. No new Discord permissions.

## 0.9.0
Native clipboard template mode uses the three observed GPUI formats without
hash generation, stores templates in launcher memory, verifies the staged
clipboard with Win32 APIs, and pastes once in the bound empty composer.
Human confirmation of the resulting structured throw (Enter) is required.
The normal matching Tracker verification follows. No new WASM change.

## 0.10.0
Paired protocol v3 adds timing to observed snapshots. Native pure scheduler
has separate monotonic timers, bounded test cycles and full-batch collection.
The previous explicit plan is retained. No new Discord permissions.

## 0.10.1
Use validated shop effect, not a capacity fallback. Manual shop quote
during setup when required; v3 unchanged. Main refusal semantics merged.
Explicit local template import/export; no keys stored in template files.

## 0.10.2
The launcher is now WPF rather than WinForms, with per-monitor V2 thread
DPI awareness requested before window creation. Existing child arguments,
wire protocol and bounded test behavior remain unchanged. A DPAPI-protected
pairing key is reused for this Windows user until explicitly rotated.
Start stages the selected template; restoration is restricted to empty,
plain text or the exact supported GPUI format and requires both matching
clipboard sequence and payload. No arbitrary clipboard formats are read
or overwritten by automatic staging. CI parses and loads the visual tree
and checks mode/control state without starting the child process.
