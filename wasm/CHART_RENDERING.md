# Chart rendering

## Current policy (2.2.1)

**Leaderboard time coverage.** Scores and Trends use the latest run of nondecreasing receipt times. If the clock moves backwards, **All** shows the number of usable snapshots out of the total retained, even when only one remains in that run. Older rows stay in storage. Changes require two distinct receipt times.

| View | Default | Alternatives / meaning |
| --- | --- | --- |
| Leaderboard Trends | Wide SVG | Compact SVG or Text; position scores against elapsed receipt time, not individual trajectories |
| Session balance | Text; Observations X axis | Wide/Compact SVG; Time preserves elapsed receipt spacing, Observations compresses gaps. Period selection is independent of axis and cumulative journal totals. |

SVG uses fixed 20px host tiles (Wide 18×2; Compact 12×1). Trends uses a bounded palette of at most 581 distinct SVG bodies; the balance SVG path is unchanged. The shared host registry limit (1,024 in inspected code) is not eliminated or independently measured. Text is a bounded approximate raster that avoids chart SVG allocation; no cross-segment lines are invented. If SVG becomes blank or incomplete, use Text or restart Phoenix. Earlier host evidence is below and in [performance](PERFORMANCE.md). RC.2 CI #190 host Trends screenshots exposed thick rectangular fragments from complex raster masks. The targeted correction preserves the same 325 line/dot + 256 mask identities: connected near-straight clipped fragments use a chord within half the endpoint quantization step, and complex masks use small occupied-cell marks instead of filled rectangles. Complex fragments remain approximate and may appear dotted; no new connections or chart assets are introduced beyond the finite palette. CI #191 passed and three host screenshots (Wide 24h, Wide All, Compact All) confirmed the reported rectangular fragments disappeared; minor seam thickness variations remain. Long-session registry occupancy and genuinely complex/dotted cases are not independently validated by these screenshots. See [NEXT.md](NEXT.md).

## Historical renderer investigation

The following records describe their named versions and pinned host, not new tasks or current default settings.

Historical Sunbird pin: 3c0869fec4353e1dd46355c78f9b515c9eb0ffda.

## What the actual host exposes

- wit/ui.wit: Icon and Image components. Image takes URL, width, height; no canvas, SVG-size control, or viewport query.
- crates/runtime-desktop/src/modal.rs: SVG icon path uses gpui.svg_any at 20px; Image calls image_div(url,width,height). gpui.rs image_any delegates source loading to GPUI (URL vs asset); no explicit data-URI decoding in this inspected code.
- crates/runtime/src/permissions.rs: image gate accepts non-http/https/relative-network schemes; accepting a data URI does not establish actual desktop rendering.
- crates/runtime-desktop/src/icons.rs: MAX_SVG 64 KiB, MAX_ICONS 1024, content-hashed global registry with no eviction in inspected implementation. New unique SVGs can stop being registered after reaching cap; this is a possible host failure mechanism, not proof it caused the user's screenshot. Do not expand the tile grid or add many animated SVG variants until tested.
- crates/runtime/src/wasm/imports.rs and pages.rs: node updates redraw page snapshots; no cheap animation path established.

## Changes and limits

Keep 12×1 compact and 18×2 wide tiles. Larger balance segment boundary dots (singleton included), smaller interior dots, rounded 2-unit stroke. Never connect different segments or claim intermediate observations. Count only segments of the rendered monotonic receipt-time range. Scale labels are numeric bounds, not a fully aligned axis. Shared leaderboard range displayed once; remove duplicate metadata, preserve last receipt and baseline, actual time span and coverage, and caveat. Full chart width/height improvement remains unresolved.

## Capability test

Diagnostics → Test local chart image. Static 160×40 indexed PNG (transparent background, gray guide dots, two blue line segments with gold endpoints), requested display size 640×160. The URI is constant synthetic content only, no account data or remote host, no new grants. Host accepting node creation does not guarantee image decoding, fetch behavior, or display. If blank/rejected, hide test; actual charts unaffected. Record exact host version, screenshot, any UI errors, and whether both segments/endpoints visible. Check repeated redraw and narrower window. Do not treat this as real chart rendering. If supported, develop bounded renderer and measure host resource use; otherwise retain existing chart rendering and document limitation.

The fixture was constructed with PNG signature, indexed palette, transparency chunk and a zlib stored block. Chunk CRCs and block length/complement were verified during generation; actual Phoenix decoding untested. No native build executed for dev.36 yet.

## Actual dev.36 result and dev.37 follow-up

User screenshots show the reserved PNG space blank despite node accepted, UI errors 0. The probe was removed; no remote image alternatives are authorized. Wide Trends now uses two columns at the same plot tile count; Compact is one column. Optional `Try text charts` uses one native Code text block per graph. Pinned modal.rs implements TextStyle::Code via build_code_box with monospace gg sans mono; actual Braille glyph availability and width are unverified. Local bounded raster marks each run independently, including singleton and equal-X observations. Quantization can merge very small gaps; no fabricated cross-run line. No SVG assets for chart shapes in text mode; remaining UI icons still use SVG. Toggle shared within account session, off by default. Verify against SVG and hide if unsuitable. Progress bar SVG palette now limited to 21 distinct contents instead of arbitrary thousandths. Native test/build and host measurements pending.

## Dev.38

Dev.37 user screenshots confirm text and SVG on identical 107 observations/14 segments. Both show genuine gaps. Wide text balance spans approximately 650px versus SVG 450px in supplied cropped image, not standardized measurements. Braille font works in this environment but dotted/quantized. Dev.38 adjusts bounded text dimensions and fills the last Wide Trends row with a scope summary, not an extra graph. Scope filtering uses latest monotonic receipt range and active segment; never joins runs. No new grants or renderer API assumptions. Host layout remains to be verified.

## Final 2.1.0 chart policy

Dev.47 Wide/Compact appeared blank before a full Phoenix restart; Text worked on the same history and Wide recovered after restart. Inspected Sunbird desktop icons.rs caps the shared content-hashed SVG registry at 1024 entries without eviction; actual occupancy was not measured. Dev.48 made Text default for both charts, but user feedback showed Trends too tall. Dev.49 restores Wide SVG Trends and retains Text Balance with independent in-memory choices. Switch to Text if SVG disappears; restarting Phoenix may restore SVG. No arbitrary-size renderer or host fix claimed. Final corrected build passed and user confirms it works. Specific final chart mode and long-session behavior have not been independently instrumented.

## 2.2.1-dev.23 — bounded leaderboard SVG candidate (T12 / R5)

The Desktop host's fixed 20px icons and shared 1024-entry registry remain unchanged. Leaderboard Wide/Compact retain the same 18×2 / 12×1 tile counts. The existing clipper now emits clipped endpoints; its exact historical formatter is retained for regression tests and the paired native benchmark. A tile with one quantized segment or touching/overlapping collinear segments uses a canonical unordered pair of endpoints on a 5×5 local lattice (including dots): 325 possibilities. Other complex tiles use the existing global 2×4-per-tile raster occupancy, 256 possibilities. Dense flat series stay thin instead of switching to the coarse mask purely due to sample count. Empty cells share an empty body. Coordinates, rank, time, values and position do not enter asset identity. Maximum 581 different trend SVG bodies over any number of redraws; other plugins/assets and already occupied slots are outside this bound. This is a finite candidate, not an eviction fix or guaranteed long-session renderer. Complex tiles may look coarse; single segments quantize at six viewbox units (about five host pixels). Shared seams for simple lines use the same clipping/quantization; raster transitions and visual quality still require live checks. Text remains an independently available higher-resolution approximate renderer. Session Balance Wide/Compact remain on the existing renderer until R6/host evidence; no new grant, PNG re-probe, external image or arbitrary canvas claim. Native tests verify palette cardinality, canonicalization, simple lines, complex fallback, empty tiles, dimensions and unchanged exact clipping. The native bench measures exact and bounded path generation on identical retained data, not host render latency. CI and actual Phoenix appearance/long-session acceptance pending.
