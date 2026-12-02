# Snowball Lab 2.0 Beta 2 — local archive

Beta 1.1 live test passed on Windows: one collect, five throws (2 hit / 3 miss), 216 → 245 coins, 8 → 7 snowballs, 110 → 114 collected, reconciliation matched, 0 rejected. This version preserves the tested parser, adds account-scoped archive and keeps historical data separate from live state.

Each accepted stats/collect/throw updates the latest observation segment, up to 32 segments per account. A fresh stats after reload or mismatch starts a new segment. No old review is resumed. Only accepted state is archived, not raw messages. A versioned bounded numeric JSON format includes a corruption-detection checksum (not authentication). Unknown or invalid archive values block writes, preserving the original. Older response IDs cannot overwrite the saved archive. Timestamps are Unix milliseconds.

Sunbird storage get can return none for missing data or read failure; the host refuses writes to an unreadable/corrupt storage file. Storage set uses write-behind: success means queued, not fsync or confirmed durable. After normal restart verify the archive. No guarantees for abrupt crashes. Storage belongs to the plugin identity; separate package name keeps JS history separate. SDK documents shared JS/WASM storage for the same plugin identity, but the old schema/account binding must be audited before migration; do not rename or overwrite the old plugin. Old Observer and Beta 1.1 are unchanged.

## Tests/build
```powershell
$test = Join-Path $env:TEMP "snowball-beta2-tests.exe"
rustc --edition=2024 --test .\experiments\wasm-beta2\src\tests.rs -o $test
if ($LASTEXITCODE -eq 0) { & $test }
pwsh -File .\experiments\wasm-beta2\build.ps1 -Reuse -WorkDir <existing dedicated SDK checkout>
```

18 tests (9 prior + 9 new). Normal restart recovery, archived values, fresh stats reconciliation and creation of a new segment were verified in Phoenix on Windows. Standalone 18-test output was not retained; the later 37-test Beta 4 suite includes these regressions. Output: out/snowball-lab-beta2.wasm. Disable previous Beta, keep JS Observer. Run self /stats, observe a few actions, repeat /stats, confirm matched. Close and reopen client normally, open Beta 2 before new /stats: expect HISTORICAL and matching saved numbers; then run /stats and confirm new segment. Diagnostics shows queue status and segment count. Leaderboard/Economy still not ported.

SDK references: [storage and host WIT](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/wit/types.wit), [write-behind implementation](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/crates/runtime/src/wasm/imports.rs).
