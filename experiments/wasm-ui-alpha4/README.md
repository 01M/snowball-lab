# Snowball Lab — UI Alpha 4 (Visual Polish)

Separate fixed-example prototype. Alpha 3 was compiled and all five screens were visually confirmed on Phoenix for Windows (SVG segment bars and aligned grids). Alpha 4 compiled and all five screens were visually confirmed on Windows, including composed SVG trends.

- Overview: inventory has exactly eight slots and accuracy uses ten rounded slots; five-level upgrades now show exactly five segments.
- Leaderboard: historical table includes four experimental monochrome vector trends, each formed from six 20px icons. The chart uses a common 0–64 hit delta scale and equal snapshot spacing, not actual elapsed time. It is a chart of these specific nondecreasing example sequences, not a general time-series plot. Exact values remain in the table. Small tile seams or clipping are possible.
- Removed redundant inner header; retained active tab highlighting.
- No tab icons: the pinned desktop modal renderer discards Button.icon. No PNG data URIs, network, storage, gateway, extra grants, or game actions.

Build using the same pinned SDK, cargo, git and wasm-opt in PATH:
```powershell
pwsh -File .\experiments\wasm-ui-alpha4\build.ps1 -Reuse -WorkDir <existing dedicated SDK checkout>
```
Omit -Reuse/-WorkDir for a fresh checkout. Output: out/snowball-lab-ui-preview-alpha4.wasm. Install separately and disable previous previews if desired. Keep JS Observer v1.2.1.

## Visual and performance checks
- Overview: eight inventory slots, ten accuracy slots, shovel 3/5 and mittens 0/5.
- Leaderboard: four mini trends; toggle change column; exact values still present. The trend geometry is experimental.
- Diagnostics: one gently then steeply rising trend, inspect seams.
- Switch Overview/Leaderboard 20 times and close/reopen, watching for visible delays or unexpected memory growth. No timing or memory claims without measurement.

Ten arithmetic fixtures were checked in JavaScript against the Rust formulas (not a Rust test or compiler run). Rust compilation and visual output were subsequently verified on Windows; runtime performance remains unmeasured. Previous experiments and JS Observer are unchanged.

[Desktop renderer, pinned revision](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/crates/runtime-desktop/src/modal.rs)
