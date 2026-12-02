# Snowball Lab — UI Alpha 2 (2.0.0-alpha.2)

Separate prototype; Alpha 1 and JS Observer remain unchanged. Alpha 1 was compiled and all five screens were visually confirmed in Phoenix on Windows. Alpha 2 compiled and ran on Windows: grids and SVG icons rendered, but PNG data URI probes were blank.

This version tests a four-column overview, two-column upgrades/shop, actual leaderboard columns, native inline SVG icons and embedded indexed PNG bars/charts. All examples are fixed, no gateway, transport, storage or extra grants. No external image URLs. Native numeric values remain visible if the image renderer cannot decode a local data URI. The renderer uses fixed font sizes and 20px icons, and exposes no arbitrary card backgrounds or canvas. The history graphic shows the three known example snapshots at 0, 56.6 and ~374 seconds; common 0–4500 scale. No interpolation of unobserved values beyond connecting the points.

## Build

Use PowerShell 7, with cargo, rustup, git and wasm-opt in PATH. Run the new build.ps1 normally for a fresh checkout, or pass -Reuse -WorkDir to the dedicated SDK checkout created by Alpha 1. The script checks the pinned commit, adds only the new workspace member, and refuses to overwrite different existing Alpha 2 sources or an existing output binary.

Output: out/snowball-lab-ui-preview-alpha2.wasm. Install as a local plugin, separately named. Disable Alpha 1 if desired; keep the JS Observer.

## Visual checks

1. Overview: four metric columns; 2×2 upgrades with 20px icons and bars.
2. Leaderboard: 2/3 native columns, toggle, rank bars and history chart.
3. Session: observed and listed bars; Economy: 2×2 shop.
4. Diagnostics: crosshair SVG, 60% green PNG bar, four-line PNG chart.
5. Tab switching and close/reopen. No server operations.

Sources: [UI WIT](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/wit/ui.wit), [desktop renderer](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/crates/runtime-desktop/src/modal.rs), [image permissions](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/crates/runtime/src/permissions.rs).

The PNG limitation motivated Alpha 3's reusable SVG segments. The five-screen layout was visually inspected; no performance benchmark was recorded.
