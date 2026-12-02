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
