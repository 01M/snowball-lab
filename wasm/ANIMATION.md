# Animation experiment (dev.34)

This branch is based on main dev.33, commit 21c406fa7d7d72c1e8d3f2831e686194273ce580. Main and the stable release are unchanged. This is a feasibility probe, not production animations.

## Host contract and design

Pinned Sunbird 3c0869fec4353e1dd46355c78f9b515c9eb0ffda exposes host.sleep, host.defer and ui.node.update; no general-purpose animation or transform API. The desktop modal already has native open/close springs. In crates/runtime/src/wasm/imports.rs a node update calls pages::redraw; pages.rs reconstructs the full PageSpec and sends update_page. That is why this probe stays on a small synthetic screen instead of redrawing the full Overview. WIT states changes made during one guest call reach the screen together when it returns. Deferred callbacks create separate guest calls, but actual intermediate visibility is unverified.

Diagnostics → Animation preview (experimental) → Play / replay animation. Synthetic values: 170→240 coins, 122→129 hits, 10→18/20 inventory. Smoothstep integer interpolation; six requested delays of 35ms, target 210ms excluding scheduling/render overhead. No permanent timer. Only one next frame is queued per active ticket; rapid replays invalidate earlier tickets, although already queued callbacks may still wake and exit. The host can drop queued jobs; reset/refresh restores the preview in that case. No game actions, data or storage writes in the animation path. Refresh, screen changes, dismissal and observed account changes invalidate the probe. Stop / reset returns it to initial synthetic values. Native tests cover interpolation and finite ticket cancellation; host behavior is not established.

## Verify

1. Build and test main dev.33 first. Keep its binary for rollback.
2. Build dev.34 from a separate worktree, using a fresh SDK checkout and output folder. Run all native tests; no claims of success until executed. Install as an update without deleting storage.
3. Open preview, start once, record the screen (prefer 60 fps or higher), verify intermediate values and final values. Check actual elapsed time and visible stalls; the nominal 210ms is not a guarantee. Try replay, rapid presses, stop, refresh, tab switch and closing during the transition. Verify no animation after exit and no UI errors.
4. Compare process CPU and memory against idle and repeat the probe. Host reconstructs page snapshots per changed node, so do not equate node count with measured rendering cost. If intermediate frames are not visible or overhead is high, do not integrate this technique into Overview.
5. Roll back to dev.33 normally, preserving storage. The preference schema and all game storage keys remain identical. Do not publish this experiment as stable.
