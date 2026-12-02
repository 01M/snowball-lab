# Sunbird Capability Probe

Independent WASM diagnostic plugin (0.1.0). SDK pinned to 3c0869fec4353e1dd46355c78f9b515c9eb0ffda. No Discord write, rewrite, messages, or HTTP grants. Gateway is the only additional grant. No outgoing requests, raw payload dumps, account/channel IDs, or Snowball Lab state. The probe does not test composer insertion or request replay.

## Build (Windows, PowerShell 7)

Use a separate checkout to avoid touching an existing working tree:

```powershell
git clone --branch experiments/capability-probe https://github.com/01M/snowball-lab.git snowball-probe
cd snowball-probe
pwsh -File .\experiments\capability-probe\build.ps1
```

Requires Git, rustup, Windows linker and wasm-opt on PATH, as in the main project. Install experiments/capability-probe/out/sunbird-capability-probe.wasm locally. Its distinct name keeps Snowball Lab untouched. Keep the filename unchanged.

## Smoke checklist

- Record Phoenix build separately; the report contains the actual Sunbird host version and OS.
- Click the header and composer buttons independently. Close/reopen the page. Registration is not a callback test.
- Test Confirm, Cancel and dismiss in the dialog. None can mean dismissal or unsupported UI.
- Test storage: set/get/delete of a single synthetic key; this checks host memory, not durable disk writes.
- Copy report and paste into a local editor (clipboard contents are replaced only on explicit press). The copy API returns no success flag.
- Register Ctrl+Alt+9 only if free, press it, then release and check it no longer opens the probe.
- Optionally subscribe to the next own message in the current channel. Use a test channel where you are permitted to send a message manually, close the report only after the test if needed (closing releases the subscription). If the modal prevents typing, skip the live callback test; registration alone is not proof. Release manually or close the page. No content is read.
- Check command registration. The pinned WASM runtime is expected to return NotOnThisPlatform; if registered, /sunbirdprobe returns a local Reply only.
- Disable/uninstall the probe and visually check buttons/shortcut disappear. Keep Snowball Lab installed. Review capability lines in Sunbird log even if both entry buttons fail.

Report includes capability status, not identities or channel IDs. Clipboard and visual cleanup require human confirmation. The probe is not a runtime benchmark or permission/security certification.

## Validation

Source checked against pinned WIT and Desktop/WASM host implementations. Compilation and actual Phoenix tests pending.
