# Snowball Lab — UI Alpha 3

Alpha 2 was visually tested on Windows: native inline SVG icons and grids worked, embedded PNG data URIs were blank. Alpha 3 removes all image URL nodes, replaces progress with two fixed reusable SVG shapes, wraps leaderboard cells in full-width columns, and presents the three observed historical examples as a table instead of a missing graph. All exact values remain text. Upgrade and probability bars round to 10 steps, leaderboard to five. Native icon size remains fixed and tint follows the host theme.

This is still a fixed-data UI experiment, without live data, storage, network or extra grants. No changes to Alpha 1, Alpha 2 or the JS Observer.

Build from PowerShell 7 with the same prerequisites and pinned SDK:
```powershell
pwsh -File .\experiments\wasm-ui-alpha3\build.ps1 -Reuse -WorkDir <previous dedicated SDK checkout>
```
Or omit both switches for a fresh checkout. Output: out/snowball-lab-ui-preview-alpha3.wasm. Install separately.

Check Diagnostics for six filled and four outlined segments. Verify leaderboard columns align, toggle switches correctly and tab close/reopen works. Windows visual validation passed: SVG segments, aligned leaderboard cells, and the five screens rendered. Performance was not measured.
