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
