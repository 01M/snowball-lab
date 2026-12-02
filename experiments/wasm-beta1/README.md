# Snowball Lab 2.0 Beta 1 — passive session observer

Separate plugin based on visually tested Alpha 4. No changes to the stable JS Observer or previous experiments. Only the gateway grant is requested; the plugin subscribes after Discord's handler and never sends requests or changes messages. Reads only Snowball Bot responses from the configured event channel and the current account. Use plain manual /stats with no target (metadata may omit subject). No storage or historical migration, leaderboard/shop model not ported. UI refresh is manual, no per-message redraw. Partial updates missing routing/interaction metadata are ignored; a subsequent /stats exposes discrepancies. New account resets in-memory state when next checked.

## Tests and build

From PowerShell 7 in the repo:

```powershell
$test = Join-Path $env:TEMP ("snowball-beta1-tests-" + [guid]::NewGuid().ToString("N") + ".exe")
rustc --edition=2024 --test .\experiments\wasm-beta1\src\core.rs -o $test
if ($LASTEXITCODE -eq 0) { & $test }
```

The seven Rust tests cover stats parsing, malformed payloads, the reconstructed 254→289 coin session, dedup/changed responses, recovery and the bounded window. They have not been executed in the authoring environment (Rust unavailable). Then use build.ps1 with the same pinned SDK as Alpha 4, optionally -Reuse -WorkDir for its dedicated SDK checkout. Output out/snowball-lab-beta1.wasm.

Install alongside JS Observer, disable previous visual previews if desired. Approve only gateway if prompted. Run manual self /stats, open Beta 1, compare values with JS. Collect and throw manually, press Refresh, compare, then repeat /stats: reconciliation should be matched. Diagnostics should show no rejected events on a normal sample. If a format differs, send the Beta 1 log lines. No actual user IDs, content or full payloads logged. No history is persisted by Beta 1, and its displayed values disappear after reload by design.

SDK sources pinned at 3c0869fec4353e1dd46355c78f9b515c9eb0ffda: [gateway](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/wit/gateway.wit), [host](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/wit/types.wit), [JSON](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/wit/json.wit).

Source implementation only: compile, Rust tests, WASM packing and live compatibility pending.
