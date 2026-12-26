# Changelog

Development entries record evidence at their named versions. The current status is in [NEXT.md](wasm/NEXT.md). Published release notes are on [GitHub Releases](https://github.com/01M/snowball-lab/releases).

## 2.2.1 — Your season in review (2026-12-26)

[Stable release](https://github.com/01M/snowball-lab/releases/tag/v2.2.1) · [Verified distribution](https://github.com/01M/snowball-lab/actions/runs/51949608768) · Final release for Snowsgiving 2026

- Bring together the [RC.1](https://github.com/01M/snowball-lab/releases/tag/v2.2.1-rc.1) redesign and [RC.2](https://github.com/01M/snowball-lab/releases/tag/v2.2.1-rc.2) refinements across all five screens. Highlights include native navigation and shortcuts, optional live updates, clearer balance and leaderboard charts, cumulative spending and earnings, local or UTC session timestamps, and explicit scenario controls.
- Require Sunbird Desktop 0.8.3 or later on a supported Phoenix build. The manifest uses the corresponding Sunbird build timestamp, `2026.12.14.2141`, for the native shortcut API.
- Guide users to saved analytics and the event journal when fresh stats are unavailable. Clarify the difference between cumulative totals and retained events, and improve help on empty screens in English and Russian.
- Report the actual leaderboard span when a clock change limits the **All** window. Keep saved data and calculation rules unchanged.
- Keep **Apply scenario values** as the primary Planner action. Strategy, forecast and payback calculations are no longer the default action for Enter.
- Preserve the plugin identity, permissions, storage keys, history format and economy models from 2.2.0.

## 2.2.1-rc.2 — published prerelease

- Retain native Overview metric/progress node identity on compatible live observations; changed text and native bars update in place. Structural changes, stale state, unsupported renderer or update failure use the existing full redraw. No artificial animation timer or new storage/grants. Primary navigation uses a persistent native Segmented Control, Refresh alongside; secondary navigation, filters, charts and scenario choices share the native segmented style with prior button fallback. Group-specific input routing preserves existing actions and draft/Apply semantics. Host reported no selection animation in the first RC.2 candidate. Restored shared Shop upgrade renderer after CI #185 exposed the missed caller. CI #187 passed but host screenshots exposed crowded secondary navigation and wrapped labels. Follow-up CI #188 passed but host still wrapped several labels and overlapped archive helper text. Compact native-only EN/RU labels across all choice groups, a single secondary divider, grouped Session controls, and harmonized metric/supporting text addressed the observed English wrapping and overlap in eight sampled #189 host views. Final targeted polish aligns cumulative Analytics metrics with Endgame, groups receipt metadata, restores readable upgrade effects and reduces Session spacing without changing model/data behavior; CI #190 passed and the maintainer accepted the final visual checks and all seven agreed functional checks. Subsequent Wide Trends screenshots showed thick rectangular fallback fragments. The focused correction retains the finite 581-body palette, uses thin near-straight lines and small occupied-cell marks for complex fragments. CI #191 passed (293 native tests, 12 manifest tests); Wide 24h, Wide All and Compact All host screenshots confirm the rectangular fragments are gone. Targeted visual acceptance completed; minor seam variations remain. [Published 2026-12-15 UTC](https://github.com/01M/snowball-lab/releases/tag/v2.2.1-rc.2) after explicit approval and successful [release workflow](https://github.com/01M/snowball-lab/actions/runs/49425562609), with all three assets verified. Latest remains v2.2.0. The [prerelease channel](https://github.com/01M/snowball-lab/actions/runs/49428784538) was synchronized to the exact published RC.2 WASM without rebuilding. Actual host interpolation is not established.

## 2.2.1-rc.1 — published prerelease

- Maintainer approved separate prerelease after dev.36 passed the agreed visual and functional smoke. Application source unchanged except version metadata. Stable v2.2.0 distribution unchanged.
- Release tooling accepts exact RC tags, checks matching draft channel, derives the notice identity from the actual fresh guest build, and collects/verifies all three assets before manual prerelease publication. [Published 2026-12-14 UTC](https://github.com/01M/snowball-lab/releases/tag/v2.2.1-rc.1) after successful [release workflow](https://github.com/01M/snowball-lab/actions/runs/49387562402); 289 native tests, 12 manifest tests, both benchmarks and three release assets verified. Latest remains v2.2.0. A separate [prerelease installation channel](wasm/README.md#prerelease-distribution) mirrors the exact published RC; [first synchronization](https://github.com/01M/snowball-lab/actions/runs/49402827237) passed without rebuilding the plugin.

## 2.2.1-dev.36 — live-switch layout correction (development)

- The dev.35 maintainer screenshot shows a wrapped native switch overlapping the BALANCE label. Remove the horizontal receipt/switch wrapper. Overview keeps status and metrics uninterrupted, with the switch a separate vertical child below the current segment; waiting/historical states retain the switch.
- Session Review uses the same direct-column switch layout after timezone controls instead of a wrapping row. Preserve actual native control, toggle behavior, paused history and callback guards.
- Source correction only; exact CI and Phoenix visual verification pending. Stable remains unchanged.

## 2.2.1-dev.35 — architecture simplification (development)

- Account-local data and view choices have one resettable owner; public boards and installation preferences are separate. Typed observation/storage outcomes replace string-based control flow. Shared storage-write decisions retain existing uncertainty safeguards.
- Generation-scoped shell/body callbacks and native Sunbird shortcut management replace stale-action risks and custom registration/parser logic. Shortcut opt-in resets after reload. Current rolling Prerelease required: published Sunbird 0.8.2 lacks the native shortcut import.
- Shared gameplay scheduling and RNG across legacy and progression models; distinct validated price/input contracts retained. Added native lifecycle, status, callback and model-equivalence regressions.
- [CI #180](https://github.com/01M/snowball-lab/actions/runs/49243418155) passed 289 native tests, 12 manifest tests, both benchmarks and optimized component/checksum. Exact host acceptance pending; [artifact and next steps](wasm/NEXT.md). Stable v2.2.0 unchanged.

## 2.2.1-dev.34 — existing-product polish (development)

- Overview and Shop present validated known levels and eligible reference shovel effect, explicitly labelled; no forced shop refresh merely to display completion. Planner retained-result preview appears above editor with original inputs and outdated state.
- Endgame prioritizes collection policy and removes redundant inventory presets. Saved analytics places recorded financial totals above chart, defaults balance X axis to Observations and retains Time. Snapshot age is explicitly at redraw.
- [CI #175](https://github.com/01M/snowball-lab/actions/runs/49239364720) passed; final host acceptance combined with dev.35. No new storage or game-model contract.

## 2.2.1-dev.33 — toolchain refresh (development)

- Pin SDK 0.8.2 main revision `1bdb51fca03045775a9509744d8b0505ead288ba`, retain upstream Rust nightly-2026-11-20, upgrade Binaryen to 134.a and minimum metadata to 0.8.2.
- [CI #173](https://github.com/01M/snowball-lab/actions/runs/49238335400) passed 283 native tests, 12 manifest tests, both benches and component. No independent host ABI acceptance inferred.

## 2.2.1-dev.32 — native inline live switch (development)

- Replace dev.31 full-row action button with native Mana Switch in existing Overview receipt and Session timezone rows. Remove redundant status text, retain deferred refresh behavior.
- [CI #172](https://github.com/01M/snowball-lab/actions/runs/49236741595) passed. Layout not separately accepted; combined host smoke pending.

## 2.2.1-dev.31 — opt-in live analytics (development)

- Deferred local redraw for accepted observations on Overview and latest Session Segments; one pending ticket, no polling or automatic game actions. Manual history and editor pages remain unchanged.
- [CI #171](https://github.com/01M/snowball-lab/actions/runs/49235288910) passed 283 native and 12 manifest tests after correction of the raw deferred tag signature. Maintainer confirmed live updating; full-row button rejected and replaced in dev.32.

## 2.2.1-dev.30 — targeted visual polish (development)

- Remove duplicate Planner MAX message, compact Endgame assumptions and move Saved analytics graph ahead of detailed metrics.
- [CI #169](https://github.com/01M/snowball-lab/actions/runs/49232058857) passed 281 native and 12 manifest tests. Maintainer screenshots accepted the three targeted layouts. Guest performance measured (synthetic strategy maximum 60 ms); preliminary process memory samples do not establish or rule out a leak. Extended stress testing deferred by maintainer.

## 2.2.1-dev.29 — R8.3: shared visual polish and balance axes (development)

- Align Overview totals and indicators, place misses/listed chance under accuracy, retain secondary totals and current effects. Match Overview/Shop upgrade hierarchy and show a single verified MAX completion summary without an extra badge.
- Session uses signed-wide flow formatting throughout (no negative/positive zero), clearer observation span and segment markers, actual chart bounds visible in selected timezone. Explicit Time / Observations x-axis over the same retained scope, separate segment runs and true-time default; observation order compresses pauses without claiming active time. No change to stored receipts, aggregates, filters, exports or existing time coordinates.
- Diagnostics actions precede long content; aligned status KPIs, explain eight records/nine data rows, clarify journal rolling limit. Remove duplicate Composer heading, group shortcut action and registration status, compact disabled/empty Performance while retaining caveats.
- dev.28 CI #167 passed 279 native tests, 12 manifest tests, both benches and WASM without compiler warnings in inspected logs. Added two observation-axis regressions. dev.29 CI and targeted host acceptance pending.

## 2.2.1-dev.28 — R8.2: scenario and results polish (development)

- Promote Apply to the native footer only while an editor has unapplied values; remove it on clean state. Each footer instance has a separate event generation. Keep heavy Calculate actions explicit in the body, disable while dirty, and omit ineligible requests. Enter is not a calculation shortcut. All original calculation budget, snapshot, account and applied-input guards remain.
- Combine Reset and scenario status; show discard warning only while dirty. Compact applied context and preserve evidence warnings. Group Planner strategy/payback decimals, dense strategy tables; for already-MAX snapshots with identical no-purchase results, show one concise KPI summary with validation counts and allow full comparison through methodology.
- Endgame presents applied projections before controls, four KPI columns, then scenario settings and observed activity. No automatic recomputation during edits. Existing sliders and range limits retained; endpoint clipping remains an upstream host issue.
- dev.27 CI #166 passed 278 native tests, 12 manifest tests, both benches and WASM. Added editor action-state regression; dev.28 CI and actual dynamic footer / scenarios host behavior pending.

## 2.2.1-dev.27 — R8.1: leaderboard layout corrections (development)

- Correct the host-confirmed Scores alignment regression: use the same zero-gap outer Column for headers, combined position/score text, relative progress and delta. No bare Row in a grid cell. Preserve the three-column design, exact scores, position deltas and historical-rank warnings; mute unchanged or unavailable delta values without equating them.
- Use two columns for Compact as well as Wide trends; move real observation bounds and grouped scale/sample count above plots, condense redundant annotations, preserve the bounded renderer and independent Text fallback. Keep actual receipt coverage and interpolation caveats.
- Personal history labels the last rank change, uses UTC table cells without repeating UTC, and shares the tested dense-cell composition from Session.
- Shared paging shows grouped counts, no one-page controls, and only distinct valid destinations; added exhaustive fixture regression for visible moves. Remove duplicate Scores divider. No SDK, model, observation or storage changes.
- dev.26 CI #165 passed 277 native tests and 12 manifest tests. All five core visual batches reviewed; dev.27 CI and targeted host validation pending.

## 2.2.1-dev.26 — R8: acceptance preparation and source-review corrections (development)

- Preserve strictly validated Prerelease host build identifiers in redacted diagnostics instead of returning unrecognized for the observed host version format. Arbitrary suffixes and paths remain rejected.
- Apply the same positive existence recheck used for history to an initially missing UI preferences record. Block ordinary writes if a record exists but was not loaded, or an initial write failed; session changes remain in memory. Explicit reset affects only the existing preference key. No schema change or durability guarantee.
- dev.25 CI #164 passed 276 native tests, 12 manifest tests, both benches and WASM without compiler warnings in inspected logs. Added preference recheck regression and extended host identifier tests. Prepare consolidated R8 acceptance; dev.26 CI/host pending. No new feature expansion, SDK bump, game history changes or release publication.

## 2.2.1-dev.25 — R7: diagnostics and native settings (development)

- Move UI error and storage-attention counters to the Status summary; group counts and keep validation details. Compact storage ratios and optional detailed warnings without equating queued writes to persistence.
- Performance results precede optional synthetic probes. Hide unavailable actions, show Reset only for existing samples, retain guest/host timing caveats.
- Native Sunbird settings page exposes a custom shortcut text field and local Open settings / Open statistics actions. Validated Ctrl/Alt with optional Shift and key name; existing preset is the fallback when the native field is blank. Keep native custom text as its sole stored source; no new preference schema or SDK pin. Explicit registration only; changing native text releases the old binding, and generation-scoped callbacks reject old registrations. Native custom text is not cleared by the separate legacy UI reset.
- Use base native Toggle for Composer and measurement switches with existing explicit-state handlers and fallback buttons. All new in-panel labels have EN/RU translations. Host settings titles remain English.
- dev.24 CI #163 passed 275 native tests, 12 manifest tests and WASM, without compiler warnings in inspected logs. dev.25 CI and host acceptance pending.

## 2.2.1-dev.24 — R6: Session and local receipt times (development)

- Compact current observation summary, four-column archive (hits/throws together), grouped values, filter/count row, dense cells and visible archive status/caveats. Preserve ten rows per page and zero-throw segments.
- Group cumulative/retained journal analytics and signed net flow without narrowing wide integers. Compact event journal and hide export buttons when no entries exist; exports still cover all retained entries, not the selected filter.
- Session UTC / Local time selection uses the existing SDK local-offset at each receipt. UTC is default, account-scoped in memory; explicit offset on local timestamps and UTC fallback when unavailable. Elapsed time, ordering, stored timestamps and JSON/CSV are unchanged.
- dev.23 CI #162 passed 273 native tests and 12 manifest tests, both benchmarks and WASM. Paired synthetic trend generation medians: Compact 1.2557 → 0.2013 ms; Wide 2.0754 → 0.3249 ms. Not Phoenix frame measurements or equal-quality geometry. dev.24 CI/host pending. Balance SVG unchanged pending T12 visual evidence; Text remains default.

## 2.2.1-dev.23 — R5: leaderboard and bounded SVG trends (development)

- Show requested versus actual observation coverage prominently, with explicit warnings for partial coverage or an older baseline. Keep changes tied to position scores, not player rank or lifetime earnings.
- Compact score table from four to three columns, preserve relative score bars and missing baseline semantics, distinguish historical own rank, group saved scores and rank changes.
- Use grouped shared scale, real elapsed time and observation bounds in Trends. Replace dynamic leaderboard SVG paths with a fixed palette of at most 581 bodies: 325 quantized single segments/dots and 256 complex-tile occupancy masks. Keep independent Text charts; Session balance renderer remains unchanged. This bounds only our trend asset identities, not host registry occupancy or rendering quality.
- Add native coverage/palette/layout-geometry tests and a synthetic bounded trend benchmark alongside the exact historical renderer. Remove unused import from dev.22.
- dev.22 CI #161 passed 269 native tests, 12 manifest tests, both benches and WASM. dev.23 CI and combined host acceptance pending; no model, observer, storage, SDK or grant changes.

## 2.2.1-dev.22 — R4: account dashboard and shop (development)

- Lead Overview with prominent balance/hit totals in a direct wrapping row, retain inventory/accuracy indicators, remove redundant fill percentage and compact current segment into a single summary row. Keep freshness, missing effect and historical warnings.
- Use one shared upgrade card for Overview and matching Shop. Keep level and exact effect, display a short MAX badge only for completed fresh levels, retain progress only for unfinished levels.
- Show Shop balance and current offers first; move remaining-cost estimate below them, retaining estimate availability with missing or mismatched shop. Keep affordability, source and uncertainty disclosures. Partial remaining-cost table lists only unfinished upgrades. Compact Catalog cells and group visible Comparison/Simulation fixed-point values.
- dev.21 CI #160 passed 269 native tests, 12 manifest tests, both benchmarks and WASM; host acceptance for R2/R3 remains pending. dev.22 CI and combined R2–R4 host acceptance pending. No new grants, SDK, storage or calculation changes.

## 2.2.1-dev.21 — R3: unified scenario editor (development)

- Planner and Endgame use one typed selected draft over existing applied model settings. Native inputs, fallback steppers, goal/policy, inventory presets and Reset edit the same values. Apply commits them together; explicit calculations retain their applied-input and budget guards. Refresh, methodology and Planner panes retain selected values for the same account/epoch and section.
- Retain native control handles and update only changed labels, selections, controls and status during edits. Replace just a programmatically changed slider (fresh event generation) to avoid the host retaining a drag when the new tuple equals its initial tuple. No model evaluation or full guest body rebuild on an edit. Projected results continue to use applied inputs; Endgame reference summary is compact and its hourly duplicate is omitted for a 1h horizon.
- Place Apply as the last direct primary child of the page, enabling native desktop footer promotion, with a non-scroll-body fallback. Clean Apply is a no-op. Calculate remains explicit. Scope scenario controls and dismissal tags with non-reused generations; react to the SDK account-switch callback and preserve existing guards.
- Native tests for composed edits, reset, invalid inventory and scope retention; CI/host acceptance pending. No new grants, SDK migration, storage or model algorithm changes.

## 2.2.1-dev.20 — redesign R2: navigation and content hierarchy (development)

- Persistent secondary navigation contains destinations only. Economy shows all seven existing sections in one wrapping row, with the original active selection. Leaderboard keeps Scores/Trends/My rank history as destinations, with labeled metric and period filters in the scrolling body; personal history has no period filter.
- Session uses the more accurate Segments label; Diagnostics retains its four destinations. Methodology and diagnostic copy/details actions move to the end of applicable content, including empty states; they are no longer styled as active tabs. Top-level tabs use smaller gaps; Refresh and all existing action tags remain.
- No new navigation state, SDK bump, calculation, storage, grant or scenario-draft behavior changes. Retain the 520px scroll limit until narrow/short-window host validation.
- dev.19 CI #158 passed 266 native tests and 12 manifest tests, both benches and WASM. Seven EN screenshots confirm partial R1 acceptance; Shop badge color, Planner goal row, Performance enabled state and functional/RU checks pending. dev.20 CI/host acceptance pending. See [working audit](wasm/REDESIGN_WORKING_NOTES.md).

## 2.2.1-dev.19 — redesign R1: visual foundation and control defects (development)

- Replace overlapping native segmented strategy and policy controls with compact native buttons. Keep existing action semantics; unified scenario drafts are a separate R3 change.
- Use explicit dark green success badges, simplify completed Road to MAX, and hide offer-only caveat when no offers remain.
- Hide synthetic probe actions while measurements are disabled, with localized explanation. Preserve handler guards and opt-in behavior.
- Add tested display-only fixed-point grouping and compact horizon labels. Combine slider labels with numeric values; dropdowns display their selected value once and applied value when pending. Group visible Shop, Overview, leaderboard and archive numbers consistently; Endgame decimal precision unchanged.
- dev.18 CI #157 passed 264 native and 12 manifest tests, both benches and WASM. See temporary [redesign audit](wasm/REDESIGN_WORKING_NOTES.md) for visual evidence. dev.19 CI/host acceptance pending; slider clipping and radio availability remain unresolved. No model, SDK, grant or storage changes.

## 2.2.1-dev.18 — native status badges (development)

- Use native theme-colored badges for completed Road to MAX, affordable offers and maxed upgrade cards in Economy. Preserve exact effects, prices and missing-coin amounts; keep warnings, long explanations and catalog sources as text.
- Unsupported builds use the equivalent text label; no new callbacks, settings, model or storage changes. Badge fill is a background, so existing foreground colors are not passed as custom fills.
- dev.17 [CI #156](https://github.com/01M/snowball-lab/actions/runs/49194204211) passed 264 native tests, 12 manifest tests, both benchmarks and WASM build. Live select, segmented, radio and checkbox acceptance remains pending. dev.18 completes the planned native control implementation; verify the combined candidate before redesign. Slider endpoint clipping remains open.

## 2.2.1-dev.17 — native radios and checkboxes (development)

- Diagnostics Settings uses native radio choices for interface language and a checkbox for the desired Composer entry. Actual registration status and Retry remain separate. Diagnostics Performance uses a native checkbox for opt-in measurements; Reset and probes stay explicit buttons.
- Handle Toggled with existing body/account guards and explicit desired booleans; repeated identical checkbox events do not invert state. Preserve localized labels, old button fallback, preferences format, shortcut registration semantics, measurement lifetime, and history.
- dev.16 [CI #155](https://github.com/01M/snowball-lab/actions/runs/49193204599) passed 264 native tests, 12 manifest tests, both benchmarks and WASM build. Live select/segmented acceptance still pending. dev.17 CI and host checks pending.

## 2.2.1-dev.16 — native segmented choices (development)

- Planner strategy goal and Planner/Endgame collect policy use Discord's native segmented control, with localized entries and the original buttons as a fallback on unsupported builds.
- Validated Input events use the existing scoped selection handlers. Immediate choices retain the previous behavior (including discarding unapplied scenario drafts); Planner calculations remain explicit. No model, SDK, storage, grant or stable-distribution changes.
- dev.14 host screenshots confirm all three native sliders render and report selected endpoints while the applied values stay unchanged. Thumbs clip at the endpoints; host layout defect suspected, not fixed here. Apply and calculations not verified. dev.15 [CI #154](https://github.com/01M/snowball-lab/actions/runs/49057317120) passed 263 native tests and full build; dropdown host validation pending. dev.16 CI and host validation pending.

## 2.2.1-dev.15 — native horizon select (development)

- Planner and Endgame use a native dropdown for all six existing horizon presets, with localized labels and a stepper fallback when the host refuses the control.
- Horizon choices and slider changes share a page-local draft and explicit Apply. A selection does not run a model; Planner still requires an explicit calculation. No new grants or changes to stable distribution.

## 2.2.1-dev.14 — native scenario sliders (development)

- Planner interval (3–60 s), Endgame interval (3–60 s) and starting inventory (0–reference MAX capacity) use native integer-step sliders when available, retaining the old stepper on unsupported hosts.
- Page-owned draft values update adjacent text only during drag. Apply explicitly commits the selected values and rebuilds once; existing planner calculations remain explicit and reject pending edits. Other actions discard uncommitted edits. Pending/applied labels preserve the distinction between preview and current results.
- Extend body/account guards to Input; validate decimal integer steps; preserve existing reset/copy/policy/horizon behavior and all models. CI and real drag/keyboard/refresh behavior pending.

## 2.2.1-dev.13 — native progress indicators (development)

- Use the pinned SDK's native progress node for inventory, accuracy, upgrade levels, Road to MAX and relative leaderboard scores. Existing numeric labels, translations, model inputs and SVG/text charts remain unchanged.
- Unsupported component builds retain the previous SVG indicators; other creation errors use existing UI error handling. Zero denominators retain the legacy rendering. The fallback requires a host exposing the new WASM import; it cannot make older runtimes instantiate the component.
- Add bounded fraction regression coverage. CI #151 passed 261 native tests and both benchmarks but failed before guest compilation because upstream rewrote history. Update SDK pin to latest upstream d4ea59d6f6f4faaaaa09c49eb0a82a68ba77b913; checked UI/Gateway/JSON/world WIT, toolchain and packer unchanged from previous pin. Gateway grant and storage unchanged. [CI #152](https://github.com/01M/snowball-lab/actions/runs/48458662021) passed 261 native tests and 12 manifest tests, both benchmarks and WASM. English native progress visual acceptance passed on Sunbird Prerelease 0223a64ab / Phoenix 2.0.100825; Stable 0.8.0 cannot link the new import. Performance comparison and remaining compatibility checks pending; no stable release preparation.

## 2.2.1-dev.12 — isolated Sunbird SDK migration (development)

- Pin the SDK to 0e2b1077617cff69ef165750b1cf8b7be0001222, the source identified by the official rolling prerelease on 2026-12-09 UTC (SDK workspace 0.8.0). Retain the pinned Rust nightly, Binaryen, package name and gateway-only grant.
- Raise the candidate minimum Sunbird metadata to 0.8.0 and update the manifest verification and synthetic test expectation. This version floor is not proof of compatibility with the published v0.8.0 tag: new controls were added after that release. Test this candidate on the matching prerelease channel/build; the channel is rolling.
- No new UI methods, event handlers, storage changes or algorithm changes. [CI #150](https://github.com/01M/snowball-lab/actions/runs/48436502145) passed 260/260 native tests, 12/12 manifest tests, both benchmarks and the WASM build; maintainer reported the candidate working. Stable v2.2.0 unchanged; no release preparation.

## 2.2.1-dev.11 — passive observer and storage integration (development)

- Extract passive Gateway routing, parser adapter and observation into observer.rs; extract account reset, archive/journal/history load/save and rank/board restoration into persistence.rs.
- Keep host subscription registrations, shared thread-local state, UI lifecycle and dispatch in lib.rs. Preserve all function bodies, keys, validation, receipt order and host calls; only module imports and required visibility change. No new grants or SDK changes. [CI #149](https://github.com/01M/snowball-lab/actions/runs/48247087351) passed 260/260 native tests, 12/12 manifest tests, both benchmarks and WASM build; maintainer reported the combined candidate working in Phoenix on 2026-12-10.

## 2.2.1-dev.10 — overview and diagnostics presentation (development)

- Extract Overview metrics, upgrades, receipt labels and segment summary into ui/overview.rs, and Diagnostics status/storage/settings/performance, redacted copy and probe handlers into ui/diagnostics.rs.
- Keep shared screen dispatch, historical snapshot selection, preference lifecycle, state and Gateway unchanged. Preserve view borrowing and exact function bodies apart from visibility and the Overview arm's borrowed-node function boundary. [CI #143](https://github.com/01M/snowball-lab/actions/runs/48201862853) passed 260/260 native tests, 12/12 manifest tests, both benchmarks and full WASM build.

## 2.2.1-dev.9 — economy presentation modules (development)

- Extract Economy shop/catalog/comparison/simulation/timing, shared scenario controls and screen guards into ui/economy/mod.rs, Planner strategy/forecast/payback into planner_ui.rs, and Endgame into endgame_ui.rs.
- Keep existing account state, observer/context revalidation, performance recording, dispatch tags and storage at crate root. All extracted function bodies, validation and call order unchanged except required visibility; no new dependencies or SDK changes. [CI #142](https://github.com/01M/snowball-lab/actions/runs/48200982620) passed 260/260 native tests, 12/12 manifest tests, both benchmarks and full WASM build.

## 2.2.1-dev.8 — session presentation module (development)

- Move Session current-segment review, retained archive, journal views, analytics, balance chart and explicit journal export into ui/session.rs.
- Keep shared pagination, account state, observer, storage, screen dispatch, historical snapshot selection and existing export checks unchanged. The review match arm becomes a function receiving the same snapshot and archive reference; closure early-return behavior and subsequent archive rendering are preserved.
- Mechanical extraction only; initial CI #132 exposed a partial-move error corrected by borrowing the existing TrackerView state. [CI #138](https://github.com/01M/snowball-lab/actions/runs/48185440266) passed 260/260 native tests, 12/12 manifest tests, both benchmarks and full WASM build.

## 2.2.1-dev.7 — leaderboard presentation module (development)

- Move the leaderboard scores, trend charts and personal rank history rendering into ui/leaderboard.rs, leaving shared pagination, receipt formatting, state and observer unchanged. Only board_view is exported within the crate; use explicit imports and crate-root SDK bindings.
- Preserve function bodies, translations, chart fallback, shared Rc snapshot and UI call sites. SDK unchanged. [CI #131](https://github.com/01M/snowball-lab/actions/runs/48144881363) passed 260/260 native tests, 12/12 manifest tests, both benchmarks and WASM build. No stable release preparation.

## 2.2.1-dev.6 — shared UI components (development)

- Move common node, layout, text, button, metric grid, inventory/upgrade bar and chart helpers into ui/components.rs. Function bodies, SVG literals, UI labels and call sites unchanged. Keep shared state, tags, plugin metadata declaration and handlers in lib.rs.
- Scope only the necessary helper exports within the crate; no SDK, storage, routing or calculation changes. Mechanical source reconstruction matches dev.5 exactly except imports/module declarations and version. Initial CI #127 exposed a generated-binding import scope error; corrected with crate::sunbird in f4c705b. [CI #128](https://github.com/01M/snowball-lab/actions/runs/47958233786) passed 260/260 native tests, 12/12 manifest tests, both benchmarks and WASM build.

## 2.2.1-dev.5 — reuse routed Gateway metadata (development)

- Reuse the selected interaction resource and its command name, flags and personal identity within a routed MESSAGE_UPDATE instead of reading them again in observe. Keep public leaderboard processing and CREATE's original key fallback.
- Read primary interaction name once; retain exact legacy fallback when absent/non-text, including primary empty-string precedence. Add 25-case differential selection/call-count test and route invariants to the existing matrix.
- No changes to account or stats-subject checks, decision predicates, event acceptance, persistence, UI or SDK. No cross-message cache. [CI #113](https://github.com/01M/snowball-lab/actions/runs/47900816580) passed 260/260 native tests, 12/12 manifest tests and both benchmarks. Combined host smoke reported working by maintainer on 2026-12-08; no independent host log/digest or exhaustive UPDATE coverage.

## 2.2.1-dev.4 — testable Gateway update classification (development)

- Extract the existing MESSAGE_UPDATE command/context/body predicate to host-independent UpdateFacts. Preserve the early ID/author gates, counters, stale-state invalidation, metadata precedence, and subsequent observe path.
- Read the content resource's text once instead of twice when determining presence and nonempty text. Preserve distinction between an empty string, missing/null text and a touched body.
- Add an exhaustive 10,752-case differential routing matrix against the frozen predicate and a focused test of ownership, ephemeral flags, public leaderboard, empty text and incomplete update rules. [CI #111](https://github.com/01M/snowball-lab/actions/runs/47879982581) passed 259/259 native tests and 12/12 manifest tests; host verification pending.

## 2.2.1-dev.3 — single shop embed lookup (development)

- Reuse the first matching Upgrade Shop embed rather than scanning the same incoming payload twice. Keep matching semantics, field/footer parsing, malformed-shop rejection and content fallback for purchase/refusal replies. Remove the second lookup's expect.
- No changes to Gateway filters, update classification, ownership, deduplication, persistence or model/UI code. Existing native tests cover parsers, not host JSON resource calls; [CI #110](https://github.com/01M/snowball-lab/actions/runs/47861771188) passed 257/257 native tests, 12/12 manifest tests and both benchmarks; targeted host smoke remains pending.

## 2.2.1-dev.2 — numeric storage parser consolidation (development)

- Replace four identical bounded decimal-array parsing loops with one shared helper. Existing raw-byte and token bounds, grammar, checksum, schema, account and row validation remain in their original locations. Encoding and writes unchanged.
- Add five regression tests for historical grammar, malformed values, exact token caps, deterministic differential mutations against the frozen old parser, and exact historical encoding roundtrip. [CI #109](https://github.com/01M/snowball-lab/actions/runs/47857988970) passed 257/257 native tests, both benchmark suites and 12/12 manifest tests. No new permissions or SDK changes. Stable v2.2.0 unchanged.

## 2.2.1-dev.1 — Sunbird desktop integration (development)

- Declare desktop platform and minimum Sunbird 0.6.9; clarify plugin-manager description. Platform metadata is a compatibility declaration, not security verification. Windows host smoke pending; Linux/macOS not verified.
- Pin the earliest identified upstream platform-support commit 9823d96 rather than current head. Add tests and CI verification of the embedded manifest. No observer, storage, permissions, identity or model changes intended. Stable v2.2.0 unchanged. See [integration audit](wasm/SUNBIRD_INTEGRATION.md).

## 2.2.0 — Road to MAX and Beyond (2026-12-06)

**Release summary:** complete 30-level upgrade catalog, remaining-cost estimates, bounded multi-level strategy search, MAX forecast and paired payback, Endgame projections and eligible observed comparisons, two explicit collection policies, bilingual Economy UI and opt-in guest performance diagnostics. Passive observation, plugin identity, permissions and storage formats unchanged. Tagged release CI passed 252 native tests and both benchmarks; user confirmed final host smoke. The published release includes the verified companion notices; stable distribution #4 passed. See [release evidence](wasm/RELEASE_VALIDATION.md).

- Release preparation: author 01M, Cargo metadata, public documentation refresh and stable distribution checks for exact release-specific notice bundle.

- dev.1: complete dated reference catalog, source-aware read-only merge (matching shop, saved quote, reference), visible deviations and observed extra levels. Existing tracker, storage and simulation unchanged. Four new native regression tests; CI #79 passed 180/180 and WASM packaging. Live UI validation pending.
- dev.2: reference-compatible remaining cost, levels and affordability in Shop and Catalog; stats-only estimates label unchecked shovel yield, matching shop/saved deviations in remaining levels block totals. Five new regression tests, including all 4,356 level combinations; CI #80 passed 185/185 and WASM packaging.
- dev.3: separate bounded multi-level evaluator; validates entire plan and reference-compatible observed start, supports repeated upgrades, 1s–12h exclusive horizons and 3–60s throw intervals. Carries balance, inventory, levels, independent cooldown deadlines, counters, deterministic RNG and censored time-to-MAX. Nine new progression tests plus one differential test against the unchanged 2.1 evaluator (65 sequences × 3 scenarios × 4 seeds); CI #82 passed 195/195 and WASM (317,283 bytes). No new UI controls or optimizer in dev.3.
- dev.4: separate bounded fixed-plan optimizer for hits, ending coins and MAX; stop at any visited prefix, exhaustive finite training sample for at most four remaining purchases, horizon-scaled beam otherwise. Four fixed training and sixteen disjoint held-out seeds; held-out winner and no-purchase baseline reported without reselection. Funding proxy only ranks intermediate MAX prefixes; actual completion counts and censored ranking distinguish failures. Six new native tests; CI #84 passed 201/201 and WASM (317,283 bytes). No UI, storage or transport changes.
- dev.5: fixed-plan MAX distributions on 64 separate forecast seeds, nearest-rank P10/P50/P90 with noncompletion kept in the denominator, explicit structurally partial plans. Paired single next-level purchase versus no buying on common seeds, merging simultaneous action timestamps, first and sustained-through-horizon recovery, net ending balance and hits, conditional duration sums. Shared evaluator scheduler, bounded work, no strategy reselection. Eight new native tests; CI #85 passed 209/209 and WASM (317,283 bytes). No UI, storage or transport changes.
- dev.6: independent reference MAX projections with exact modeled action counts and expected hits/coins, optional live reference-compatible MAX receipt-span rates from a bounded retained suffix after the latest purchase and clock rollback, transition and tail checks, minimum sample and same-span model comparison. Eight new native tests; CI #86 passed 217/217 and WASM (317,283 bytes). No history migration, new UI, storage or transport changes.
- dev.7: host-independent planner workspace with bounded in-memory snapshot, validated account/epoch and reference-compatible input keys, pure current/outdated/empty lookup, explicit single-task compute and reuse, separate MAX forecast requiring the exact current strategy, bounded horizon/cadence controls. Six new tests; CI #87 passed 223/223 and optimized native planner timing, WASM 317,283 bytes. No new UI call sites or storage/transport changes.
- dev.8: bilingual Strategy Planner in Economy, explicit one-objective calculation, original snapshot inputs, holdout vs no-purchase comparison, ordered purchase levels and prices, provisional 8M conservative synchronous work gate (all horizon presets retained, expensive combinations disabled). Current account/epoch and reference gate rechecked on press; invalidate on stale evidence, no gateway computation/redraw. Two new native tests and extended localization test; CI #88 passed 225/225 and WASM (338,651 bytes). No storage or outgoing actions.
- dev.9: Planner Strategy/MAX forecast/Payback panes with shared settings and cache; exact-current Fastest MAX prerequisite, independent single-upgrade payback tasks, all-run quantiles and reached counts, signed ending balance/hit differences, conditional post-purchase recovery means, explicit partial plan and already-MAX states. Independent bounded requests and pane/upgrade dispatch checks. Two new native tests and extended EN/RU coverage; CI #89 passed 227/227 and WASM (353,640 bytes). No automatic calculations, storage or outgoing actions.
- dev.10: bilingual Endgame reference MAX projection independent of account/history, separate bounded cadence/horizon/inventory controls and explicit copy from verified MAX. Optional observed rates vs same-span reference, last receipt, sample and gap metadata, unavailable reasons. Two new native tests and extended labels; CI #90 passed 229/229 and WASM (371,276 bytes), zero WASM warnings. Bounded redraw-only work, no storage/transport changes.
- dev.11 audit ledger recorded against dev.10; runtime version unchanged at audit. See [ECONOMY_AUDIT.md](wasm/ECONOMY_AUDIT.md) for prioritized open findings and release gates.
- dev.11 evidence hardening: retain explicit shop conflict independently of legacy quote slot, disclose saved-history availability in planner snapshots, latch known journal retention loss per segment and always qualify personal comparison. Four native tests, CI #91 passed 233/233 and WASM (373,690 bytes). No changes to purchase reconciliation, storage format or math.
- dev.12: E02 tighter conservative action/candidate bound, preserve original beam where possible, explicitly reduced deterministic profile otherwise. All supported inputs fit unchanged 8M ceiling including full 16-seed holdout; forecast 64 unchanged. Three new native tests and extended benchmark/localization; CI #92 passed 236/236 and WASM (375,604 bytes).
- dev.13: E03 explicitly selectable AnySpace/FullYield collection policy in Planner and Endgame, propagated consistently through search, holdout, MAX and paired payback. Legacy default and old Simulation/Comparison unchanged; policy included in snapshot identity. Seven new native tests (including the full fixed-effect comparison matrix) and EN/RU labels; CI #93 passed 243/243 and WASM (377,868 bytes).
- dev.14: E05 explicit goal, plan coverage/cost, completed-only MAX mean, fallback and holdout warning; separate bounded frozen MAX forecast for same-level/settings inventory/balance drift, no rebasing/search. Three native tests and EN/RU labels; CI #94 passed 246/246 and WASM (386,576 bytes).
- dev.15: E07 grouped visible Economy navigation, shared wrapping scenario steppers, upgrade-grouped two-column catalog, three-column event quantiles and observed/model comparison. Retain all essential warnings and evidence. One locale regression test; CI #95 passed 247/247 and WASM (387,176 bytes); Phoenix layout acceptance pending.
- dev.16: E08 opt-in local aggregate guest timing diagnostics and explicitly triggered isolated synthetic probes; same action budget, no account or storage mutation. Three native tests; CI #96 passed 250/250 and WASM (398,894 bytes); actual host measurements pending.
- dev.17: E09 pre-release documentation and build hygiene; Cargo-derived runtime version with SDK metadata guard, native warning gate, dated reference-table consistency test, shared host-version allowlist for performance exports, both native benchmark harnesses in CI and unified [candidate acceptance checklist](wasm/RELEASE_VALIDATION.md). Two native tests; CI #97 passed 252/252, zero native/guest warnings, both benchmark suites passed, WASM 398,894 bytes; host testing identified layout blocker H04.
- dev.18: flatten scenario control rows to address actual Phoenix overlap in Planner and Endgame; merge methodology into secondary navigation row and flatten forecast event blocks. Presentation only; CI #98 passed 252/252, zero compiler warnings, both benchmarks passed, WASM 398,459 bytes. Sampled host retest H05–H16 confirms corrected layout, MAX comparison, guest timings and Russian/narrower layout; remaining gaps in RELEASE_VALIDATION.md.
- dev.19: final presentation polish: hide inapplicable MAX forecast and payback actions (dispatch guards unchanged), use secondary styling for disabled Planner-family controls, replace misleading purchase footer, improve Russian wording and explain that unavailable Endgame comparisons are included in unsuccessful diagnostics. No changes to models, instrumentation counters/export format, storage, permissions or SDK. CI #99 passed 252/252 (2.31s), both benchmark suites and WASM verification; 398,760 bytes. H17 targeted English smoke passed; residual verification gaps remain documented.

## 2.1.2 — Two Channels, One Game

- Observe both supported snowball channels automatically via four channel-scoped subscriptions (create/update for each), one exact guest allowlist and the existing shared tracker, shop, journal, archive and leaderboard state. No channel selector, active-chat dependence, new grants, requests, or storage schema change.
- User confirms matching personal stats across channels. User also confirms equal public leaderboards in both channels. Preserve existing global ordering, duplicate and stale recovery protections. Three synthetic regression tests added; push CI passed 176/176 and WASM packaging. User reports the candidate works in Phoenix; user explicitly confirms equal public leaderboards. Tag build also passed 176/176; its same-size WASM had a different digest from push CI. User elected to skip repeat live testing of the exact release binary. Published as Latest on 2026-12-03 with matching release notice bundle; automatic distribution succeeded (47169191369). See release evidence for exact hashes and limitations.

## 2.1.1 — Reliability Update

- Recognize observed self/bot target refusals, full inventory, maxed upgrades and insufficient coins. Preserve verified state for consistent refusals; contradictory numeric or upgrade evidence still requires fresh stats. Deduplication and changed-response protections remain in place. These five no-op responses are not added to the journal, do not advance freshness or change hit/coin/cooldown counters; journal schema unchanged.
- Confirm Snow Shovel IV/V purchases and maximum effect of six per collect. Seven focused regression tests added; initial CI #5 on 787bf81 succeeded (3m 14s, user screenshot). Final versioned push CI run 46919348914 passed (173/173, optimized WASM 306440 bytes); tag CI and draft run 46957171586 reproduced the same digest, and publication triggered successful distribution run 46959979921. Release published as Latest on 2026-12-02 with WASM, checksum and third-party notice archive. Repeat live host smoke tests omitted by user decision.

## 2.1.0 — Beyond the Snowball

- Expanded local event history (1024) and segment archive (256), with cumulative journal totals after eviction, v3-to-v4 in-place reading, conservative initial-write protection and no deleted legacy history import.
- Reworked five native screens: three leaderboard metrics, observed rank summaries, elapsed-time charts, journal and archive filters, pagination, retained JSON/CSV export, and retained/cumulative analytics.
- Validated shop quotes and bounded offline upgrade comparisons/simulation, explicit timing assumptions, observed price catalog and combined offer cost.
- English/Russian interface, optional Composer quick actions (copy only), opt-in desktop shortcut, local preferences and redacted diagnostics.
- Stronger identity, stale-state, partial-edit, account and UI-event guards. Same plugin identity and gateway-only grant; no automated commands or outgoing game requests.
- Independent chart modes: Wide SVG Trends, Text Balance; optional manual fallback due to host SVG registry limit. See release notes for upgrade and rollback cautions.
- Prior dev.47: 166/166 native tests, native benchmark, clean WASM pack and normal upgrade/restart verified; dev.48 sampled host checks passed. Final native suite passed (166/166); corrected final WASM pack passed (303305 bytes). A chart callback compilation error was fixed without changing model, storage or chart defaults. User confirms final version works; uploaded component hash verified. See the [public 2.1.0 release notes](https://github.com/01M/snowball-lab/releases/tag/v2.1.0) and [validation ledger](wasm/RELEASE_CHECKLIST.md).

## 2.1.0-dev.49 — Independent chart defaults

- Restore Wide SVG by default for Leaderboard Trends on user feedback; retain Text by default for Balance history. Independent in-memory mode selection, reset on account change/reload. Both retain Compact/Wide/Text and the SVG fallback warning.
- Dev.48 host screenshots show 127 retained observations, zero UI errors and storage warnings, functioning Text charts and first-page boundary buttons. Installed host 2026.12.02.1126-eee357b. Exact dev.48 test/build/hash not supplied.
- No changes to history, model, permissions or renderer algorithms. Shared host SVG registry remains limited; switching to Text avoids registering dynamic chart SVGs, not a global fix. Dev.49 native/build/host verification pending, 166 native tests expected.

## 2.1.0-dev.48 — Final host feedback

- Default to the verified Text chart renderer on load/account reset. Keep optional Wide/Compact SVG with an explicit blank-chart fallback hint. The host's global 1024-asset registry remains a limitation; no claim to fix its implementation.
- Hide unavailable page moves and skip no-op boundary redraws. Clarify throw filters include cooldown/empty-inventory responses; remove duplicate export note. No schema, model or grant changes.
- Dev.47 host screenshots confirm journal/archive filter counts, archive arithmetic, restored history vs live stats, and Russian Overview. Dev.48 requires a fresh build and targeted smoke test; 166 native tests expected, no new test execution claimed.

## 2.1.0-dev.47 — Pre-validation review

- Preserve ambiguous-read status across rejected journal/archive mutations; check both value and key presence before first writes to historical records, including legacy Hits fallback destination. If a record reappears or the first write returns an error, block further writes to that record until reload. No transactional absence/disk guarantee from SDK.
- Clarify cumulative vs retained journal explanation and ambiguous empty state; display journal warnings, localize remaining two session decimal strings, remove production-only unused plot toggle.
- One new storage status regression test (166 expected). No new features, storage schema, grants or model changes; combined native/WASM/host validation pending.

## 2.1.0-dev.46 — Cross-screen polish

- Tighten plugin-owned page/content gaps; distinguish leaderboard metric/view groups, keep exact receipt coverage in methodology and use locale-aware grouped integer values and neutral zero deltas.
- Direct Wide / Compact / Text chart controls, shared scale and elapsed scope outside the plot grid; retain proven SVG tile dimensions and text fallback.
- Compact empty current segment, separate cumulative and retained journal summaries with throws/hits/accuracy/collected, keep full export with journal heading and distinguish collects from hits.
- Collapsible diagnostic explanations, explicit reconciliation and tracked response labels, fill percentages with near-capacity warning, simplified settings. No new persistence, SDK permissions or model changes.
- One integer formatting regression test (165 expected); source-only candidate. Host layout/behavior, tests, build and performance not yet verified.

## 2.1.0-dev.45 — Practical analytics

- Journal filters (all, throws including failed attempts, collects including cooldown, purchases, stats), matching-count pagination and full retained export independent of filter.
- Saved segment All / With throws and accuracy (undefined without throws); v1 does not identify collection/purchase activity. Personal rank retained last/best/worst and change per observation, including across page boundaries.
- Clarify hits-first model objective, purchase gap vs upfront comparison, hour horizon and combined offer price. Keep Monte Carlo parameters unchanged after independent synthetic JS comparison (24 scenario cases; alternate 16+64 shortlist matched 256-run reference 24/24 versus current 23/24; only changed case improved reference mean hits by 0.172/hour; not proof of optimality or a WASM benchmark).
- Four additional host-independent tests (164 expected), source only. No schema/grant changes relative to dev.44. Native, build and host tests pending.

## 2.1.0-dev.44 — Bounded storage expansion

- Retain 1024 journal events and 256 archive segments (8x), with independent 128/64 KiB decoder bounds and unchanged other storage limits. Journal v4 reads strict current v3 in place, preserving cumulative totals and retained rows even after historical eviction; no deleted legacy archive import or new keys. Archive v1 encoding unchanged.
- Report exact journal evictions, unknown past archive evictions, consistent localized capacity labels, and guard initial writes against a key reappearing after ambiguous read. Failed initial writes require reload. SDK absence/error ambiguity and queued durability remain limitations.
- Expand fixtures, add v3 upgrade, max-width and archive continuity tests, update synthetic benchmark. Native/WASM/host execution pending; no stable release. Older builds cannot read journal v4 or expanded archives; back up storage before updating.

## 2.1.0-dev.43 — Screenshot-driven UI follow-up

- Move secondary navigation and methodology actions before the scroll body, preserving error recovery. Use compact metric grids, fractional leaderboard indicators, exact-second window coverage.
- Merge duplicate analytics until eviction; compact empty Review, color journal events and mark segment transitions within each page. Preserve data and exports.
- Clarify per-offer affordability, comparison labels and model ending balance delta; single catalog table. Separate catalog and Hits rank counts; compact settings and status. Localize selected numeric displays.
- Dev.42 passed native/WASM build; all five main sections reviewed via screenshots. Two additional tests (155 expected). Dev.43 validation pending; animation branch not merged.

## 2.1.0-dev.42 — Diagnostics WASM build fix

- Fix E0308 in content(): propagate diagnostics_view() errors and return the constructed root Node, as for other screens.
- Dev.41 passed 153/153 native tests in 0.25 s; the pinned SDK compiler rejected the UI glue. Dev.42 requires a new WASM build. No new native tests or behavior changes beyond the corrected dispatch.

## 2.1.0-dev.41 — Cross-screen consistency and empty-state audit (UI Polish 2.0, step 6)

- Compact wrapping rows, remove repeated version strip, keep chart anchors and current-balance caveats visible, move methodology control before leaderboard data.
- Distinguish missing reads from known zero in Storage, clarify in-memory counts, improve missing/empty archive, journal, rank and catalog states; disable unavailable exports. Keep account-not-present distinct from waiting for /stats.
- Fix Russian Pelted terminology and shorten labels; audit direct literal translations and add two tests (153 expected).
- Source audit only; grouped dev.38–41 build and host validation pending. No changes to parser, economy, storage schema or grants.

## 2.1.0-dev.40 — Diagnostics and Settings (UI Polish 2.0, step 5)

- Separate Status, Storage and Settings inside Diagnostics. Group parser, update and owner counters, preserve freshness and safety caveats.
- Eight storage records in a labeled status table, explicit unavailable counts, queued writes unconfirmed; shared status source with unchanged diagnostics v1 export.
- Compact preference sections and require active Settings for preference actions; language, Composer, shortcut policy and persisted format unchanged. Reset explanation includes English default.
- One presentation regression test added (151 expected); native and host validation pending.

## 2.1.0-dev.39 — Economy visual polish (UI Polish 2.0, step 4)

- Compact shop and catalog effects, clear price/affordability and missing coins; preserve full receipt timestamps.
- Separate no-purchase baseline and incremental hit/net coin comparison; highlight best positive displayed deltas, including ties. No model changes.
- Group timing controls by scenario with disabled bounds; clarify simulation plans, signed results, completion and methodology.
- Two presentation tests added (150 expected); native and host validation pending.

## 2.1.0-dev.38 — Balance scopes and reading order (UI Polish 2.0, steps 2/3)

- Filter balance graph by 15m, 1h, all retained or exact active tracker segment, anchored to latest retained receipt and monotonic clock suffix. Distinguish empty and same-time scopes; leave journal summaries and exports unchanged.
- Improve Braille proportions and use a sixth informational cell in Wide Trends; keep both renderers and preserve true gaps. Show essential caveats with expandable methodology in Leaderboard and Session.
- Put personal rank before public scores and current segment before archived segments, including stale and empty states. Use wide throw count and fractional accuracy indicators in Review.
- Three native tests added (148 expected). Dev.37 host screenshots confirm both renderers; dev.38 compilation and visual checks pending.

## 2.1.0-dev.37 — Compact Overview and chart layout (UI Polish 2.0, step 2b)

- Add Account statistics heading; one metrics grid, tighter label/value spacing, consistent upgrade groups and observed effects. Move account-wide counters above upgrades; remove routine storage footer from Overview (Diagnostics retains it).
- Unify bar geometry with a bounded 21-state fill palette; exact numeric values unchanged. Wide Trends two columns, Compact one, same plot tile count.
- Remove invisible local PNG experiment after real dev.36 screenshots. Add optional local Braille text renderer for balance and Trends; distinct runs, bounded raster, no new SVG assets. Default remains SVG, actual font support and layout pending.
- Four native tests added (145 expected). No changes to game rules, storage keys or permissions. Dev.37 build pending.

## 2.1.0-dev.36 — Chart clarity and local image probe (UI Polish 2.0, step 2a)

- Keep existing tiled chart sizes; thicken lines and distinguish balance segment boundaries, including singleton segments, without connecting gaps. Add explicit scale/elapsed time and plotted segment counts. Compact repeated leaderboard metadata and distinguish current chart size from switch action.
- Inspect pinned SDK image and icon paths; add a manually enabled synthetic PNG capability probe in Diagnostics. No additional permission, account data in images, or production renderer change. Host visibility and SVG cache behavior require testing.
- One new native regression test (141 expected). Native/WASM and real-client visual validation pending.

## 2.1.0-dev.35 — Overview visual hierarchy (UI Polish 2.0, step 1)

- Group balance and hits, and pair each inventory/accuracy label and figure with its own fractional indicator and compact context. Reuse the same metrics for the clearly labeled historical Overview. Keep stale and empty states explicit; no unknown-accuracy bar.
- Replace redundant technical lines with a single accepted-snapshot receipt age, distinguishing missing receipt and clock reversal. Move exact accepted and verified stats receipt timestamps and caveat to Diagnostics. Keep upgrades ahead of secondary segment context.
- Two new native tests (140 expected); existing shortcut preset test now covers labels. Build and visual validation pending. Main is based on tested dev.33; dev.34 animation branch remains separate. No game storage, parsing or grants changes.

## 2.1.0-dev.33 — Regression hardening (polish step 8)

- Guard pending Quick Actions dialog across detected account transitions and Composer unmount/remount, including language changes. Track account epochs on rendered pages to catch observed A→B→A before redraw. Same-tag host events after redraw cannot be uniquely attributed.
- Invalidate exact personal rank evidence on routed recognized malformed leaderboard rows while retaining historical public snapshots. Do not remove unrelated newer personal evidence.
- Three added native tests (138 expected); static review complete for this pass, compiler, host integration and performance checks pending. No game storage schema/key, grant or automation changes.

## 2.1.0-dev.32 — Bounded model cache and performance harness (polish step 7)

- Reuse unchanged deterministic Monte Carlo scenarios for the same complete validated model input; changing a single interval need not recompute the other two. Preserve seeds, sequence scoring, retention and storage write timing.
- Skip strictly disjoint tile segments before floating-point clipping; keep boundary behavior. Fix Refresh button label on language changes.
- Add a standalone optimized synthetic native benchmark and controlled Phoenix measurement protocol. Three added native tests (135 expected). Actual timings, build and host measurements pending.

## 2.1.0-dev.31 — English/Russian presentation (polish step 6b)

- Add English/Russian selector in Diagnostics; translate navigation, screen labels, dynamic messages, durations, upgrade effects, event descriptions, known statuses and Quick Actions. Unknown canonical strings fall back to English. Parser, logs and canonical exports remain language-independent.
- Persist language in the existing UI preference record using schema 2; read schema 1 with English default and preserve Composer/preset choices. Only explicit changes write preferences. Reset restores English; no game data schema/key or permission changes.
- Clarify empty history/storage states. Three added native tests (132 expected); compilation, actual full translation coverage, language switching, persistence and host layout remain pending.

## 2.1.0-dev.30 — Persistent UI preferences (polish step 6a)

- Add Composer entry opt-out and retry, three selectable Ctrl+Alt digit presets (7/8/9) and explicit UI preference reset in Diagnostics. Key interception remains off after plugin reload; change preset while disabled. Guard callbacks against inactive presets.
- Store only Composer visibility and selected preset in a separate checksummed preferences record. Installation-wide, no account identifiers. Preserve invalid records until explicit reset; distinguish queued writes from disk confirmation. Existing game keys, schemas and grants unchanged.
- Three added native test cases (129 expected). Actual build, host mount/unmount, key callbacks and preference restoration pending. Russian localization remains a separate unfinished substep.

## 2.1.0-dev.29 — Observation span and statistical uncertainty (polish step 5)

- Show current segment first/last accepted-state receipt and elapsed observation span, including idle time. Ignore rejected, duplicate, cooldown and non-state events; keep span frozen while stale and reset on segment/account change. Backwards receipt clock steps invalidate duration until a new segment.
- Share one host-independent Wilson 95% interval calculator for common-chance session samples and separate retained listed-chance groups. Use widened counts, explicit empty sample handling, and bounded endpoints. Do not pool mixed-chance throws or present marginal intervals as simultaneous tests or fairness evidence.
- Five added host-independent tests (126 expected), no storage or grant changes. Native/WASM compilation and real-client verification pending.

## 2.1.0-dev.28 — Navigation memory, catalog timestamps and diagnostics (polish step 4)

- Remember successful top-level screen, subviews and historical page positions while the same account session remains active; reset on account change or plugin reload. Quick Actions Open statistics explicitly opens Overview. Detect previous-account body actions and redraw Overview instead of applying them.
- Display existing validated offer receipt UTC and effect units in Catalog; distinguish upgrades without observed offers. No inferred prices.
- Add explicit Copy diagnostics (clipboard only): typed aggregate counts, boolean flags, allowlisted storage statuses and strictly recognized host version. Excludes IDs, raw messages, gameplay values, paths and arbitrary errors; actual clipboard delivery pending.
- Five added host-independent tests (121 expected). No storage schema/key, grant or game logic changes. Native/WASM compilation and real-client verification pending.

## 2.1.0-dev.27 — Retained history pagination (polish step 3)

- Show all retained journal entries, personal rank records in each category and saved observation segments in ten-row newest-first pages. Add Newest/Newer/Older/Oldest controls, range labels and disabled boundary buttons.
- Keep separate page indices; clamp to current retained length, reset on account change, panel reopen and rank category change. Ignore page actions for the wrong section and redraw on detected account change. Pages are relative to the newest retained record and may shift when observations arrive.
- Export still copies all retained journal rows regardless of current page. No changes to retention limits, schemas, keys, grants or game behavior. Four added host-independent tests (116 expected); compilation and live verification pending.

## 2.1.0-dev.26 — Navigation and chart layout (polish step 2)

- Place top-level navigation and Refresh outside a dedicated 520px bounded scroll body; wrap main navigation when needed. Preserve redraw recovery in the body container. The host can still scroll the outer modal on very short windows. Remove redundant Back to shop.
- Use wide (18×2) or compact (12×1) SVG tile grids for leaderboard trends and journal balances. Move trend labels above plots, clip on both axes with common scales, preserve vertical same-X transitions and segment gaps. Toggle size locally; default wide, reset on account change. No external images or network calls.
- Four additional host-independent tests (112 expected), including seam clipping, vertical changes, common scales and disconnected journal segments. Native/WASM build, actual Phoenix layout and performance verification pending. No storage or grant changes.

## 2.1.0-dev.25 — Observation freshness and rank presentation (polish step 1)

- Record accepted-state and verified stats receipt times separately in account-session memory. Cooldowns, duplicates, shop and rejected responses do not advance state freshness. Archive and journal writes share the same receipt timestamp for an event. Display account accuracy and segment accuracy separately; age does not guarantee current state.
- Show last known own rank with explicit historical label and receipt time when no live own response matches the latest public snapshot. Saved rank history is never promoted to live evidence. Applies to all three categories.
- Clarify missing-storage ambiguity in status messages and Diagnostics; no change to storage API, schemas, keys or permissions. Temporary journal cleanup remains removed.
- Five added host-independent tests (108 expected); native/WASM compilation and real-client verification pending. Navigation and charts remain the next polish step.

## 2.1.0-dev.24 — Remove verified temporary journal cleanup

- Remove both obsolete journal deletion calls and the associated log/comment. Journal v3 storage and all other keys remain unchanged. No migration, game logic or grant changes.
- Dev.23 passed 103 native tests and clean WASM packing; principal live Windows/Phoenix checks, matching exports and normal restart restoration were reported successful. Disk inspection confirmed old journal keys absent and v3 counters intact. Record evidence and outstanding live negative cases in the release checklist.
- Record purchased Aim Training VI and observed level VII quote. Final candidate build and smoke validation pending; stable v2.0.0 unchanged.

## 2.1.0-dev.23 — Build inputs and release documentation (audit step 10)

- Fix the stale manual source copy list: discover the complete src tree, copy missing files, verify hashes and reject changed or unexpected existing sources in a reused SDK checkout. Check existing output before preparation. This addresses missing storage_codec.rs and ui_state.rs in clean WASM builds.
- Refresh architecture and build documentation, distinguish current development from stable download, and consolidate outstanding verification and temporary journal cleanup into a canonical release checklist.
- No game logic, storage schema or grant changes. 103 expected native tests, unchanged; PowerShell build script execution, native tests and WASM/Phoenix validation pending.

## 2.1.0-dev.22 — UI recovery and navigation (audit step 9)

- Detach an outdated body when building its replacement fails and reject body actions until a successful redraw. Keep top-level navigation and Refresh for recovery; count UI errors and explain local-only refresh. SDK insert/remove return no status, so visual delivery is not confirmed.
- Update only old/new navigation buttons on normal screen transitions; retry all buttons after an update failure. Catalog is accessible as a regular Economy subtab.
- Header and shortcut refresh an existing page instead of doing nothing; Quick Actions has a scoped dialog guard, still only copies literal commands or opens local statistics. Required initialization handles are published after both gateway subscriptions succeed.
- Four additional host-independent UI state tests (103 expected); native/WASM compilation and real-client verification pending. No storage or grant changes.

## 2.1.0-dev.21 — Session review semantics (audit step 8)

- Count verified collections, collected snowballs and purchases within the active observation segment. Track opening balance and show gross earnings, spending and net observed flow even before the first throw.
- Compare observed accuracy with the throw-weighted mean listed chance, not the current upgrade value. Keep common-chance Wilson intervals only for non-mixed samples. Current listed chance is shown separately.
- Matching stats preserve segment counters; mismatch or stale recovery resets them with a new opening balance. Historic archive rows remain gross earnings only; no inferred historical expenses, schema or grant changes.
- Four additional host-independent tests (99 expected); native/WASM compilation and real-client validation pending.

## 2.1.0-dev.20 — Storage and rendering overhead (audit step 7)

- Use a shared numeric checksum and direct-to-String encoder for board, archive, journal and history. Preallocate numeric buffers; preserve exact serialized bytes and schema.
- Share immutable leaderboard render snapshots with Rc and use copy-on-write for mutation, avoiding full history clones during normal rendering. Navigation update optimization deferred to UI audit so failed host updates can be considered.
- Keep retention limits, validation and save cadence. The pinned Sunbird host already coalesces queued file writes; no plugin-side delayed persistence or new grants. No measured latency or memory claims.
- Four additional host-independent tests (95 expected), including byte compatibility and maximum-size board roundtrip. Native/WASM compilation and real-client verification pending.

## 2.1.0-dev.19 — Leaderboard evidence and time labels (audit step 6)

- Reject duplicate numeric player IDs within all three top-ten categories. Validate own footer rank against exact transient player membership, including ties and outside-top-ten claims. Never persist or log player identifiers.
- For processed latest snapshots, clear invalidated same-message rank records and live rank when footer evidence is no longer sufficient; use the original snapshot receipt time for accepted corrections. Old/partial or malformed responses are not reconstructed; existing historical records are not retroactively certified.
- Label baseline spans exceeding the selected interval and snapshot age relative to local clock; windows end at the last observed snapshot, not now. No storage schema or grant changes.
- Four additional host-independent tests (91 expected). Native/WASM compilation and real-client verification pending. README contains a blocking checklist item to remove temporary journal deletion after verifying it in Phoenix.

## 2.1.0-dev.18 — Temporary obsolete journal cleanup (audit step 5 revision)

- On account load, request deletion of exactly the active account's journal v1 and v2 keys using the pinned SDK storage.delete API. The v3 journal, archive and other storage remain untouched; no migration or additional grants.
- Cleanup is idempotent and temporary; remove after live verification. The host queues disk writes and delete returns no status. A log records the request, not confirmed deletion.
- 87 expected native tests, unchanged; WASM compilation and live storage verification pending.

## 2.1.0-dev.17 — Fresh journal generation (audit step 5 revision)

- Start the cumulative journal at a separate account-scoped v3 key. No legacy fallback, migration or deletion; schema 3 only. Existing v1/v2 keys, archive, other history and permissions are untouched.
- New journal counters start at zero when no v3 value is returned; subsequent reloads restore v3 totals and retained rows. Invalid v3 data blocks journal writes rather than falling back.
- Replace legacy migration coverage with explicit legacy rejection and fresh-start/roundtrip coverage (87 expected tests). Compilation and live validation pending.

## 2.1.0-dev.16 — Cumulative journal analytics (audit step 5)

- Preserve cumulative accepted observation counts, hits, misses, purchases, spending and collected snowballs as retained rows are evicted. Derive earned coins from hit/miss counts and distinguish net observed flow from account balance. Display cumulative and retained analytics separately.
- Store totals and retained rows together in journal schema 3 under the existing v2 key. Read v1/v2 and seed totals exactly once from retained entries. Validate cumulative totals against retained contributions and feasible evicted-prefix counts; reject overflow before mutation. Historical omissions and earlier identity assumptions cannot be repaired by migration.
- Keep the 128-row window, retained plots, JSON/CSV export schema and grants unchanged. Older builds cannot read schema 3 after it is written; preserve the data on rollback. Host write durability is not confirmed.
- Five additional host-independent tests (87 expected); native compilation and live migration validation pending.

## 2.1.0-dev.15 — Archive and journal restart boundary (audit step 4)

- At account load, use the newer message ID from the independently decoded archive and journal as a fixed personal-response boundary. Do not restore live stats, merge records, or rewrite old history. Ignore old responses before owner parsing and in the host-independent tracker, including after a fresh snapshot.
- Diagnostics counts skipped old personal responses and reports journal push rejection explicitly. Different archive/journal tails can be legitimate (e.g. cooldown observations). Host writes are still independent and asynchronous; this is not a transaction or a guarantee against unseen or unsaved observations.
- Four additional host-independent tests (82 expected); no schema, key, or grant changes. Native tests and live client validation pending.

## 2.1.0-dev.14 — Stats subject verification (audit step 3)

- An own interaction caller is not sufficient to prove stats ownership. Require exactly one recognized stats embed and an exact numeric user mention in its description matching the current account; any non-null explicit target in either metadata object must agree. Malformed or missing subject evidence is not silently treated as self. The same embed is used for parsing numeric fields.
- Foreign/unverified snapshots never update live or saved statistics. A conflicting already-known message marks the tracker stale; unrelated foreign responses do not. Diagnostics shows identity-check counts separately from accepted observations; no raw subject IDs or descriptions are logged. Existing archives are preserved, not retroactively certified.
- Four additional host-independent tests (78 expected). The actual stats description was redacted in the earlier probe; mention grammar remains an assumption to verify on a real client. A different description format will fail closed until supported. No new grants or storage changes.

## 2.1.0-dev.13 — Partial message update handling (audit step 2)

- Distinguish MESSAGE_CREATE from MESSAGE_UPDATE. Pinned SDK forwards the dispatch JSON, not a fully merged cached message. Route only updates with independently present bot identity, relevant flags, command, required result field and (for personal responses) own caller and interaction key. Normal response validation still applies. Never merge partial data or invent missing fields.
- Ignore incomplete updates to unknown messages and metadata-only patches; a body-bearing incomplete update to a known personal response marks the tracker stale without applying it, invalidates the live shop, and requires fresh stats. Full updates still use normal deduplication and reconciliation. Retired messages are not retained for patch lookup.
- Diagnostics counts routed, ignored and uncertain in-scope updates (not acceptance counts); resets on account change. No raw payload logging, new grants or storage changes. Four new host-independent regression tests (74 expected); SDK integration and real update fixtures still need validation.

## 2.1.0-dev.12 — Deduplication recovery hardening (audit step 1)

- Track the highest observed response message ID even if the response is rejected. Recovery requires a newer stats snapshot. An exact known duplicate still does not apply twice or clear a stale state.
- When the bounded 4,096-key map is retired on a fresh stats snapshot, retain its conservative interaction-key watermark (including rejected overflow observations). Ignore pre-checkpoint messages; reject new messages carrying retired-range keys without applying them. A delayed interaction can fall below that watermark; fail closed and require another fresh snapshot, not inferred ordering.
- Preserve the existing storage formats, observation scope, accepted event accounting and matched-segment review on ordinary rotation. Four additional core regression tests (70 expected). Compilation and live validation pending.

## 2.1.0-dev.11 — Navigation and optional panel shortcut

- Separate leaderboard Scores, Trends and personal rank history; separate current segment, saved analytics and event journal. Wider twelve-tile elapsed-time trend plots include position #2, common scale and explicit span. No additional outgoing activity or grants.
- Diagnostics shows the actual host version, and an opt-in Ctrl+Alt+9 local panel shortcut, off after reload. Retain the mounted handle until disabled, guard repeated opens and count received callbacks. Registration is not proof of callback delivery.
- One extra host-independent trend test (66 expected). Native dialog sizing and sticky tabs remain host-controlled; no claim of runtime layout verification. Dev.9–11 await combined build and smoke test.

## 2.1.0-dev.10 — Journal export

- Add explicit Copy JSON / Copy CSV actions to Session → Event journal. Export all retained accepted entries, not only the ten displayed rows. Stable export schema 1, fixed event/upgrade tokens, receipt milliseconds and ordinal segment numbers; preserve original receipt order including clock rollback. No account IDs, message IDs, raw payloads or internal segment IDs.
- Verify current account and active journal screen before copying. Empty or unavailable journal does not replace clipboard. Host clipboard result is void, so notification confirms request only. No new grants, persistence changes or outgoing requests.
- Three new host-independent tests (65 expected), including exact JSON/CSV fixtures, event mapping and retention. Dev.9 and dev.10 await combined compilation and runtime validation.

## 2.1.0-dev.9 — Retained session analytics

- Separate active-segment review from retained journal totals: earned, spent, net observed flow, purchases, collected and accuracy grouped by reported chance. Totals exclude missing/evicted events; never combine journal totals with segment archive totals.
- Plot absolute balance across the latest nondecreasing receipt-clock range; segment boundaries are not joined. Keep existing storage schemas and keys.
- Diagnostics retains the last rejection across stats recovery until account change/reload; group diagnostic sections. Exercise previously untested display helpers and use the declared window list.
- Four additional host-independent tests (62 expected). Compilation and runtime validation pending. No new grants or outgoing actions.

## 2.1.0-dev.8 — Verified purchase observations

- Parse successful upgrade confirmations. Require a fresh tracker and a previously validated matching shop quote, next level, old/new effect, and exact balance after cost. Duplicate detection precedes validation; unknown or mismatched responses require /stats. Invalidate the used quote; no inferred next price or effect.
- Record verified purchases and costs in journal v2, reading legacy v1 if v2 is absent. Preserve the legacy key; existing session, leaderboard and shop history archives are unchanged. Session shows verified earned/spent/net for the current segment and distinguishes mixed listed hit chances.
- Five added host-independent tests; combined development suite has 58 expected tests. Windows validation: 58/58 tests in 0.07 s, WASM packed (158956 bytes, SHA-256 93E8112352F816C44D44386B128E63C5C1C258051A2F17D6E7C6E54E29E83FFE), one unused-constant build warning. Phoenix screenshots show all primary tabs, composer menu, three accepted leaderboard categories, preserved Hits history, and verified Aim Training V purchase (410 → 246 coins, 66% → 70%). Journal accepted the purchase at 07:58:08 UTC, before matching server values at 07:58:29 UTC; an intervening rejection caused a new segment (reason unknown). Clipboard action, all window switches and post-restart persistence not independently confirmed. No new grants or outgoing requests.

## 2.1.0-dev.7 — Quick Actions

- Optional composer button opens a native choice dialog: copy literal /throw or /collect text, or open local statistics. Dismissal does nothing. Clipboard is requested only after explicit selection; the host API has no success result. No composer insertion, outgoing requests, command execution or new grants.
- Keep the original header entry and diagnostics; optional composer mount failure does not stop observation. Version dev.6 skipped to distinguish this source from the separate experimental dev.6 build.
- Capability Probe confirmed composer press, native dialog and clipboard on the installed Phoenix runtime. Combined Snowball Lab compilation and smoke test remain pending.

## 2.1.0-dev.5 — Leaderboard categories and time windows

- Separate Hits, Coins and Pelted by embed title and score unit; separate public and account-scoped personal histories. Existing Hits archive is read as fallback and kept untouched; new public keys are independent.
- Replace adjacent snapshot change and three-snapshot trend with 15m/1h/6h/24h/All windows (default 1h), actual elapsed time, coverage labels and signed position deltas. Retain up to 2048 samples per category, thinning dense interior observations at capacity while preserving endpoints.
- Four additional host-independent tests for categories, time windows, clock rollback and retention. Live raw Coins/Pelted embeds and rendering remain to be verified. No new permissions or outgoing requests.

## 2.1.0-dev.4 — Event journal

- Save up to 128 validated incoming observations per account, including stats, collection, hit/miss, cooldown responses and empty inventory responses.
- Optional Session journal shows recent receipt times and validated post-event inventory and balance. Duplicate, stale or rejected events do not become successful observations.
- Independent checksummed storage; existing archives and models are unchanged. No outgoing requests.
- Four additional host-independent tests, including a synthetic replay of observed inventory and coin arithmetic. Combined local validation pending.

## 2.1.0-dev.3 — Saved observations

- Save latest validated shop quote per observed upgrade level and account, separately from current shop data.
- Save up to 128 personal rank observations per account, with a separate optional history view.
- New checksummed archive blocks writes if invalid; existing personal and public archives remain unchanged. No inferred levels, history migration or other player identifiers.
- Four additional host-independent tests; dev.2 and dev.3 are awaiting combined local validation.

## 2.1.0-dev.2 — Economy layout

- Split Economy into Shop, Comparison, Simulation and Timing subviews. Shop is the default when opening the panel.
- Keep analysis and settings off the shop screen; render only the selected subview. No changes to the model, storage or gateway behavior.
- Timing controls and both analysis tables were reported working in dev.1. Dev.2 needs a local build and UI check.

## 2.1.0-dev.1 — Economy timing

- Label the manually observed three-second throw cooldown separately from hypothetical action intervals and the reported collect cooldown.
- Share scenario timing between both offline tables; add independent interval controls and reset, preserving 5/10/15-second defaults and existing model behavior at defaults.
- Include timing in the model cache key; settings are session-local. No new grants, outgoing actions or storage migration.
- Add two regression tests; compilation and runtime validation pending. Stable v2.0.0 remains published.

## 2.0.0 — Stable

- Promote verified RC 1 to canonical wasm/ source.
- Adopt the stable plugin identity snowball-lab and output snowball-lab.wasm. Start with separate storage; retain previous archives without migration. Preserve archive formats, UI and model behavior.
- Compile two test-only helpers only in tests; add a regression covering shop quote deduplication and display helpers.
- All 39 tests passed on Windows (0.03 s); component built without warnings and Phoenix smoke check reported passed.
- Published v2.0.0 on GitHub Releases with the 121,775-byte WASM component and SHA-256 checksum.

## 2.0.0-rc.1 — Candidate

- Replace full tracker clones in native UI with a compact presentation snapshot.
- Defer personal archive clones until needed; retain storage and model behavior.
- Add reproducible native Rust and Node benchmarks with parity fixtures.
- 38/38 tests passed; WASM packed successfully (121,766 bytes); user reported integration checklist passed.
- Native Rust and Node model fixture measured 4.71 ms and 26.42 ms mean respectively on the developer's Windows machine; not a runtime comparison.

## Unreleased — documentation

- Synchronize documentation with the current JS and WASM implementations and observed test results.
- Retain the latest UI/documentation wording changes; no functional changes.

## 2.0.0-beta.4 — Economy

- Parse and validate observed upgrade shop quotes.
- Port one-step projections and seeded Monte Carlo from JS; cache results by inputs.
- Add native shop and model comparisons.
- Preserve Beta 2 plugin identity and archive keys.
- 37/37 Rust tests passed on Windows; Phoenix Economy screen verified; tabs reported instantaneous. Restart/archive and live JS parity checks remain unconfirmed for Beta 4.

## 2.0.0-beta.3 — Leaderboard

- Add public top-10 capture, bounded local history, own rank, and SVG trends.
- Display UTC dates and fractional inventory indicators.
- Preserve personal archive schema and plugin identity.
- 28 tests included; user reported integration checklist passed.

## 2.0.0-beta.2 — Persistence

- Account-scoped archive of up to 32 observation segments.
- Versioned checksummed storage; historical data stays separate from live state.
- Normal restart recovery and creation of a fresh segment verified in Phoenix.

## 2.0.0-beta.1.1 — Parser hotfix

- Accept formatted upgrade names and identify the specific invalid stats field.
- Verified live collect/throw accounting and reconciliation (216 to 245 coins, five throws, matched).

## 2.0.0-beta.1 — Observer core

- Port incoming event routing, current-account lookup, stats and incremental parser, reconciliation and session review to Rust.
- Seven core tests and WASM build passed; initial live stats format required the subsequent hotfix.

## 2.0.0-alpha.4 / alpha.3 / alpha.2 / alpha.1 — Native UI

- Alpha 1: native screens and tabs; compiled and visually verified.
- Alpha 2: grids and inline SVG icons rendered; PNG data URI probes were blank.
- Alpha 3: aligned leaderboard cells and reusable SVG segments.
- Alpha 4: inventory and exact level segments, composite SVG trends and reduced header clutter.

## JavaScript 1.2.1 — Current comparison baseline

- Native page navigation with sheet fallback, five separate views.
- Public leaderboard history, session review and offline economy comparison.
- Local regression and synthetic event workload available.

## 1.0.1

- Recognize observed throw cooldown responses without changing the last valid state; verified subsequent reconciliation.

## 1.0.0

- Bound deduplication window and recover with a fresh stats snapshot at capacity.
- Save historical observation segment without merging accounts or sessions after reload.
- Revalidate shop effects against fresh stats.
- Add reproducible local regression tests.
- Initial live QuickJS verification was pending at publication; later versions were tested in Phoenix.

## 0.9.0

- Retrospective observation segment, Wilson interval and snapshot reconciliation.

## 0.8.0

- Offline multi-step hypothetical upgrade comparisons.

## 0.7.0

- Strict parsing of observed shovel purchase confirmation.

## 0.6.1

- Compact native panel; remove redundant Close action.
- Preserve 0.6 offline what-if model and storage schema.
- Initial repository baseline. Earlier ZIP releases are not reconstructed as Git history.

