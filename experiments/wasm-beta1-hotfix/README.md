# Snowball Lab Beta 1.1 — stats parser hotfix

Beta 1 compiled and all seven core tests passed on Windows. The live user test reached the stats parser but rejected both responses. The initial error was resolved by the hotfix; a fresh snapshot and subsequent collect/throw reconciliation passed in Phoenix.

The hotfix handles prefixed / inline upgrade names similarly to the stable JS grammar, keeps numerical validation, and reports the specific known field or upgrade name that failed, without logging personal values or raw messages. Two additional tests cover formatted upgrades (including capacity 20 / pockets level 5) and precise errors. Existing Beta 1 and JS Observer remain unchanged.

Build from PowerShell 7 (same prerequisites as Beta 1):
```powershell
$test = Join-Path $env:TEMP "snowball-beta11-tests.exe"
rustc --edition=2024 --test .\experiments\wasm-beta1-hotfix\src\core.rs -o $test
if ($LASTEXITCODE -eq 0) { & $test }
pwsh -File .\experiments\wasm-beta1-hotfix\build.ps1 -Reuse -WorkDir <existing dedicated SDK checkout>
```

Output: out/snowball-lab-beta1-hotfix.wasm. Disable old Beta 1 before installing this separate package. Leave JS Observer enabled. Run self /stats and check Overview or Diagnostics. If rejected, report the fixed field label shown in the UI or log.

Nine Rust tests are included. Live integration passed on Windows; the isolated nine-test console output was not retained here. The later Beta 4 suite includes these parser regressions.
