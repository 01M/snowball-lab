# Architecture

## Architecture implementation — 2.2.1-dev.35 (2026-12-14)

This section supersedes the proposed maintenance items in the reassessment below. dev.35 exact code 246cf409 passed [CI #180](https://github.com/01M/snowball-lab/actions/runs/49243418155) (289 native, 12 manifest, both benches and component). Host acceptance remains pending; see [current handoff](wasm/NEXT.md). No storage schema/key, account/game validation, search budget, outgoing grant or stable release change.

- `AccountState` owns the current account identity, testable `account::AccountData` and account-local view choices. Account change replaces the entire state with the same constructor used at plugin load; account epoch and deferred redraw cancellation remain explicit. `PublicBoards` owns public history across account changes; `PreferenceState` owns installation choices and read/write status. Mounted Page and scenario draft retain their own lifecycle. Independent inner cells preserve existing short, synchronous borrows; no borrow held across await. No event bus or framework.
- `core::Outcome` separates accepted stats/events, unchanged results, duplicate, old responses, shop and typed rejection. Text is used for logs/display only. Observer, journal, freshness, span and live-refresh decisions consume the typed result. Rejection reasons retain exact display strings. Typed `StorageStatus` and common write decision preserve previous detail labels and diagnostic storage wire codes. Initial uncertain write drops the unverified in-memory record; loaded-record errors retain accepted memory. No durable write claim.
- `account.rs` participates in native tests: accepted stats/throw, journal entries, duplicate rejection, freshness/span, live ticket and A->B->A replacement. Native tests cover all storage status codes, first-write vs loaded-write failure, reason/control separation and page-generation acceptance. These exercise real pure modules, not host callback ordering or disk I/O.
- Mounted shell actions use page generation; ordinary body actions use body generation; scenario controls retain their existing specialized generations. Detached callbacks are rejected, but valid shell Refresh can recover a failed body. Host checks current page node keys before queuing; the guest guard covers the queued-callback gap.
- One host-native keyboard shortcut definition replaces manual mounted shortcut handles, custom parser and three preset buttons. Enable in Snowball Lab settings for this load, then edit keys in Sunbird's plugin settings. Disabled on reload, explicit disable releases native registration. Reuse the old host key custom-open-shortcut (valid legacy text understood by host parser); stored preset remains fallback for an absent/unreadable choice, and old preferences schema is preserved. Host API returns no registration result; diagnostics say requested, callback count is delivery evidence. Reset leaves native key choice untouched. Language and Composer retain their existing single source rather than migrating storage for its own sake.
- Legacy observed-offer and reference multi-level models share `economy::next_gameplay` and `roll_hit`. Same throw-first tie-break, horizon, deadlines and RNG; purchase validation, prices, objective/search/evaluation semantics remain separate. Existing differential tests and exact output fixtures, plus boundary probability and nonreference-offer tests. No speculative model replacement.
- Actual prerequisite: current rolling Prerelease at 6e2a14fcb or newer with `settings.define-shortcuts` (SDK pin 1bdb51fca). Published stable v0.8.2 lacks this WIT import. min-sunbird 0.8.2 is a coarse metadata floor, NOT a valid claim that published stable can load this component. Do not tag/distribute until current compatible stable is available or the owner explicitly chooses prerelease-only distribution. Existing v2.2.0 release untouched.
- No host acceptance yet. Intermediate CI #176 failed on three remaining old string assertions in Economy; #177 caught native dead-code checks for unconstructed storage enum variants; #178 native tests/benches passed and WASM failed on old shortcut diagnostic reference. Subsequent commits address these, including diagnostic semantics. Final code head 246cf409 passed CI #180; one current-host smoke remains. No local Rust compiler or direct GitHub network from container; CI is available compiler path.


## Architecture reassessment — 2.2.1-dev.34 (2026-12-14)

Reviewed source a941b678bfd02fc3ad60b2b0e7afa3f0534599e7; CI #175 run 49239364720 completed successfully. Current candidate uses SDK 0.8.2 pinned at 1bdb51fca03045775a9509744d8b0505ead288ba. Published stable remains v2.2.0. This section supersedes earlier development descriptions where they differ; historical sections remain evidence. Static architectural review of integration, domain boundaries, persistence, UI lifecycle and host contracts, not exhaustive line-by-line correctness certification or new Phoenix run.

**Keep:** one passive WASM plugin, gateway-only grant, explicit validated account/channel/owner/message routing, conservative stale recovery, separate observed/reference data, bounded pure models, explicit planner calculations, scoped retained results, existing storage keys/formats, native UI and opt-in event-driven redraw. Actual dev.30 guest timing supports retaining synchronous bounded models (synthetic worst observed 60ms, tree <=1ms); not a host frame timing or leak claim.

**Priorities for a future cohesive maintenance batch (not implemented by this review):**

1. State ownership: lib.rs 95–176 contains many independent thread-local fields, while persistence.rs sync_account manually resets their defaults. Group only by actual lifetime (account session including its UI choices and planner, public boards, installation preferences, mounted Page). Use one default/reset path per group; retain epoch guards and separate host resources. Do not invent a DI framework, event bus or generic state store. Incrementally prove A->B->A isolation and unchanged defaults; no storage migration.
2. Typed outcomes: core.rs Tracker::apply/apply_with_shop and reject return static display strings; observer, journal, freshness/span, live refresh and persistence branch on those strings. Replace control-flow strings with explicit Rust outcome/status values, preserving existing reason text at presentation boundary. Storage statuses in ui_state.rs likewise drive write eligibility and missing-count semantics. Consolidate only actual repeated storage decision logic, not the different codecs or retention scopes. Tests must preserve every existing accepted/rejected/unchanged/duplicate distinction and disk-uncertainty behavior.
3. Integration coverage: tests.rs compiles domain modules but not the complete host observer/persistence/UI entrypoints. Test the pure transition/effect decisions for accepted/duplicate/stale, account change, initial ambiguous read, failed writes, and live queue invalidation; no fake full Phoenix runtime. A successful component build doesn't establish callback ordering or rendering. Audit scoped UI tags: Page root and scenario inputs carry generations; most other body actions (including LiveToggle) are raw tags with screen/body/account guards. Verify current host stale-node event filtering, add only necessary scoped callback protection rather than rebuilding the entire UI framework. Treat delayed-event risk as an architectural concern, not a reproduced bug.
4. Native settings: pinned wit/settings.wit supports define-shortcuts and host-managed key selection; runtime imports.rs keys_of, define_shortcuts and KeyHold implement default/registration lifetime. Current custom text parser + presets + manually mounted shortcut + generation + reset/status logic spans lib.rs, ui_state.rs and diagnostics. Prefer one host-native shortcut UI if existing opt-in/disabled semantics and conflicts are addressed; no silent activation or migration. Keep user-owned choices. Native settings for other simple preferences only when migration actually reduces code; do not rewrite history. Old-host import compatibility is no longer a target; unsupported Phoenix locators on current host remain distinct from version fallback.
5. Model overlap: economy.rs retains Comparison/Simulation/Timing (observed offers, 1h three scenarios) while progression.rs/optimizer/forecast/planner provide dated-reference multi-level planning, endgame uses progression. Two schedulers intentionally serve different validation/input and evaluation semantics; existing differential evidence under matching inputs does not make them interchangeable. Consider retiring redundant legacy user-facing routes only if maintainer chooses, or converge pure scheduler logic only after equivalence tests including changed shop prices/effects, purchase action gap, RNG, search seeds and full-yield behavior. Do not implement speculative unification or delete features without approval.
6. Storage: latest runtime imports.rs Stored/Writer/with_stored/write_behind caches parsed values, shares across plugin copies, coalesces writes, atomically replaces file, and reports a prior write failure on later set. No guest durable flush/transaction exposed. Do not add a guest writer, debounce timer, extra DB, or event sourcing. Preserve record checks, ambiguous read protections, account keys, archive/journal recovery boundaries. Per-observation guest encoding remains work; optimize only measured costs. Independent archive/journal writes are not one transaction. Host guards invalid outer JSON, but guest guards invalid inner record formats and unknown history; not equivalent.
7. Presentation: retain stable shell, page-owned ScenarioDraft, explicit Apply, narrow deferred live scope and manual historical/editor pages. Latest WIT Node update/defer can support local in-place updates; no evidence current full body replacement is a critical bottleneck. Use targeted updates only for observed usability issues, avoid custom renderer or speculative diff engine. Native controls may still fail on a current Phoenix locator; do not blindly remove useful fallback. Host registry and slider geometry limitations remain documented.
8. Documentation: this current overview is canonical; prior version-specific notes are historical. The account reset and outcome/status changes are the highest-value structural debt; typed transitions and tests should accompany changes rather than separate framework work. Native shortcut simplification is a concrete SDK opportunity, not a requirement to adopt every API. No new import/recovery/panel/grants, no automation-branch work.

Release decision: dev.34 code remains unchanged by the architecture review; use one combined host acceptance on current SDK/Phoenix before stable publication. Architecture work is not automatically a release gate; address demonstrated correctness regressions first. Explicitly decide whether to undertake a targeted maintenance batch or release the working candidate, rather than repeat broad mechanical decomposition. No runtime test, long-session memory plateau, exact stable host link, or exhaustive coverage inferred.


## Scope and versions

Main contains the release source for [2.2.0 — Road to MAX and Beyond](https://github.com/01M/snowball-lab/releases/tag/v2.2.0), published and distributed on 2026-12-06. Tagged CI passed 252 native tests and both benchmark suites; H05–H17 cover sampled corrected layouts, MAX analytics and guest timing, and H18 is the user-confirmed final release smoke. The [release validation ledger](wasm/RELEASE_VALIDATION.md) records exact evidence and residual limitations. Historical version sections describe their named builds. The canonical implementation is under [wasm](wasm). Historical JavaScript, experiments and benchmarks are separate references, not current WASM build inputs. The observer uses only the gateway grant and sends no game requests. Refresh redraws local observations.

```text
Incoming gateway events
  |-- account / channel / author / interaction validation
  |     |-- MESSAGE_UPDATE completeness gate
  |     |-- self stats, collect, throw, purchase --> Tracker
  |     |      |-- personal segment archive
  |     |      +-- accepted event journal + cumulative totals
  |     |-- public leaderboard --> Board --> position history
  |     |      +-- own verified footer --> rank history
  |     +-- validated shop quote --> catalog / offline model
  +-- native UI reads local snapshots on explicit redraw
```

## Development source layout (2.2.1-dev.11)

The post-release mechanical extraction separates host adapters from presentation without changing the existing domain modules or storage schema:

- `lib.rs`: plugin entry point, subscriptions, shared state, UI lifecycle and event dispatch, preferences and planner coordination.
- `observer.rs`: incoming Gateway parsing, validation, observation and public-board update transaction.
- `persistence.rs`: account transitions, history restoration and personal observation persistence.
- `ui/components.rs`: shared presentation primitives and chart helpers.
- `ui/{overview,leaderboard,session,diagnostics}.rs`: screen presentation and associated explicit local handlers.
- `ui/economy/`: shop, catalog, legacy comparison/simulation, scenario controls, Planner and Endgame presentation.
- Existing domain modules retain their native test harness and offline computation boundaries.

This describes the development candidate, not the tagged v2.2.0 source. The root intentionally remains the composition point; no new state abstraction or arbitrary file-size target. See the [refactoring audit](wasm/REFACTORING_AUDIT.md) for CI and host evidence. dev.11 passed CI #149 and the maintainer reported the combined host smoke working on 2026-12-10. SDK migration in dev.12 is isolated from native-control adoption; see the integration audit.

## 2.2.0 architecture at a glance

The existing passive observer and storage paths remain unchanged. `catalog` merges dated reference data with validated observations for display; `progression` evaluates bounded hypothetical plans; `optimizer` ranks candidate sequences and evaluates held-out seeds; `forecast` evaluates a selected plan and paired payback; `planner` owns scoped in-memory results and stale-input checks. `endgame` projects the MAX reference and optionally compares a retained compatible receipt span. `performance` records opt-in aggregate guest timings, with no persistent changes. Explicit requests trigger heavy work; gateway updates only revalidate snapshots. Legacy Comparison and Simulation retain their original scheduler. See the [methodology guides](wasm/README.md#source-status).

## 2.1.2: two game channels

The 2.1.1 release observed the original channel only. The 2.1.2 release uses one exact allowlist in core.rs for both channel-scoped create/update registrations and the guest routing gate. Same-tag registrations are independent in the pinned Sunbird host: each has its own subscription ID and exact channel filter. All four handles are retained only after successful initialization. Incoming responses still pass the existing bot, caller, completeness, ordering and dedup checks; no active-chat state is consulted. Personal history and storage keys are unchanged. The user confirmed shared personal stats; the user subsequently explicitly confirmed equal public leaderboards and working candidate behavior in Phoenix. The release and stable distribution are complete. Late events remain subject to conservative stale recovery.

## 2.2.0-dev.1: reference economy

The development catalog module keeps the dated 30-level table separate from account-local Quote records. Its display-only merge prefers a shop matching non-stale stats, then the latest retained quote, then the reference. Source and differences are visible; out-of-reference observed levels remain visible. Reference values never enter Tracker, Shop offers, stored history or the existing simulation. No schema change. CI and host UI verification pending.

## 2.2.0-dev.2: remaining upgrade cost

A read-only remaining-cost estimate checks all four caps, stats effects and inventory bounds. A matching shop additionally verifies shovel yield and complete next-level offers. Stats-only estimates label the unchecked shovel effect. Remaining rows must match the dated reference after source precedence; deviations block the estimate instead of extrapolating a changed price schedule. Completed-level price changes do not affect remaining totals. A matching shop can supersede an older conflicting quote. Unknown history is disclosed; no reference values become live purchase evidence. Shop and Catalog show progress, per-upgrade remaining costs, balance, deficit and source counts. Dev.1 CI passed 180/180; dev.2 native and host checks pending.

## 2.2.0-dev.3: bounded progression evaluator

`progression.rs` introduces a pure, offline model for fixed hypothetical upgrade sequences. A validated start may be hypothetical or built from fresh stats via the dev.2 remaining-cost compatibility gate (including its source metadata). Scenario construction bounds throw intervals to 3–60 seconds and the exclusive horizon to 1–43,200 seconds; action gap remains the existing assumed two seconds. Both initial cooldowns are assumed ready. State retains four upgrade levels and effects, coins (u64), inventory, separate next-throw/collect deadlines, seeded RNG and result counters. Each purchase advances exactly one level at the corresponding reference price, never exceeds caps, never borrows coins and preserves existing cooldown deadlines. Entire plans (at most 30 purchases) are checked before evaluation. The evaluator saves for the next planned purchase without skipping, buys when affordable, otherwise follows the legacy throw-first tie-break scheduler, and stops purchasing when the sequence ends. MAX completion is the timestamp of the last purchase (zero if already maxed); non-completion is None, not the horizon. An individual simulation executes at most ceil(horizon/2) actions. No host calls, real timers, journal changes or live purchase reconciliation.

The old 2.1 model remains the UI implementation and regression baseline; the new engine is compiled as a separate module but has no UI call sites. Nine focused native tests and one differential test compare conservation, boundaries, source conflicts, repeated levels, full-price completion, endgame and 65 legacy sequences under three scenarios/four seeds. CI #82 passed 195/195 and WASM packaging. Do not equate fixed-plan simulation with global optimization.

## 2.2.0-dev.4: bounded fixed-plan search

See [optimizer methodology](wasm/OPTIMIZER.md). A separate pure module searches valid ordered prefixes for hits, ending coins or MAX. Every visited prefix, including the empty plan, may stop investment. At most four remaining purchases are exhaustively enumerated on the fixed training seeds; larger cases use an adaptive-width beam (1–8), with a conservative 24 million simulated-action training bound per objective. A search-only funding proxy helps rank incomplete MAX prefixes without redefining completion. Final MAX ranking uses actual completion count and censored times. Four training seeds select the plan; sixteen disjoint held-out seeds evaluate it and the baseline without reselection. The same scheduler and RNG as dev.3 are retained; no adaptive live actions, global-optimality claim, UI integration or persistence changes. Six new native tests; CI #84 passed 201/201 and WASM. Wall-clock cost in Phoenix remains unmeasured.

## 2.2.0-dev.5: MAX and payback forecasts

See [forecast methodology](wasm/FORECAST.md). A separate pure module evaluates a supplied fixed plan on 64 forecast seeds disjoint from dev.4 search and holdout sets. Nearest-rank quantiles keep noncompletion in the denominator; partial plans are distinguished from full plans censored by the horizon. A single next-level purchase (save until affordable) is compared with no buying on matched seeds and the same starting state. Both paths use the shared evaluator scheduler; a streaming merge compares post-action balances at each union timestamp. Payback requires an actual purchase and nonnegative net balance difference, with separate first crossing and final nonnegative interval through horizon. Report elapsed distributions, conditional post-purchase duration sums, ending coin/hit differences and positive/tied/negative counts. No attribution of payback within multi-upgrade sequences, no guarantees after horizon, no new host calls, storage or UI. Eight new tests; CI #85 passed 209/209 and WASM.

## 2.2.0-dev.6: endgame analytics

See [endgame methodology](wasm/ENDGAME.md). A pure independent reference MAX projection uses one shared-scheduler simulation: throws and collects do not depend on RNG at fixed effects without purchases, so expected hits/coins are computed directly. Optional personal comparison requires a live reference-compatible MAX tracker and account-matching retained journal, using only the latest same-segment monotonic suffix after the last purchase within one hour of the latest receipt. The first row is a post-event anchor; validate transitions and tail, check segment counter bounds, require a minimum span/sample, and count elapsed time including gaps. Compare to the same initial inventory and approximate span with the selected model interval; ratios are not hard limits. No reconstruction of old upgrade levels or storage migration; no history is needed for the reference projection. Eight new native tests; CI #86 passed 217/217 and WASM.

## 2.2.0-dev.7: explicit-request workspace

See [planner integration contract](wasm/PLANNER.md). A pure workspace separates validated model inputs, rendering lookup and explicit single-task calculation. One account/epoch-scoped snapshot stores up to three objective results, one MAX forecast tied to the exact FastestMax sequence, and four payback results. Invalid evidence or scope change clears it; valid input drift yields only an explicitly outdated snapshot, with original inputs. New computation replaces the previous input snapshot; same-key requests reuse results. Fresh source metadata remains separate from numeric cache identity. No calculations from lookup, automatic actions, persistence, host callbacks or new UI call sites. Six new native tests; CI #87 passed 223/223 and native benchmark (see PERFORMANCE.md). Host latency acceptance still pending.

## 2.2.0-dev.8: strategy planner UI

Economy adds Planner alongside legacy analysis. Local settings and one selected objective, explicit calculation guarded by current page/account and fresh reference-compatible context. Conservative 8M action bound includes training and both holdout paths, checked before computation. All presets remain selectable; combinations over the provisional synchronous gate are disabled, not silently truncated. Render original starting state for cached outdated results and current source metadata for matching results, with explicit last-redraw semantics. Gateway only clears invalid cache or observes drift; no automatic calculation or redraw. Two new native tests and extended EN/RU label coverage; CI #88 passed 225/225 and WASM. Phoenix pending.

## 2.2.0-dev.9: forecast and payback UI

Planner adds three internal panes with shared settings and workspace. MAX forecast requires the exact current FastestMax result, with navigation-only shortcut to that goal; never invokes search implicitly. Already MAX requires no forecast. Payback selects one next level and calculates only that pair of paths per seed. All-run reached counts and P10/P50/P90 preserve unresolved ranks, signed mean differences include all runs, conditional post-purchase recovery durations include only recovered runs, and isolated recovery is explicitly limited to horizon. Frozen snapshots keep original input/source metadata. Independent action bounds under the same provisional ceiling; current pane and selected upgrade checked on press. No storage or new host permissions. Two new native tests and label coverage; CI #89 passed 227/227 and WASM.

## 2.2.0-dev.10: endgame UI

Economy adds Endgame, independent hypothetical MAX with separate bounded local controls, explicit current MAX inventory copy and theoretical totals/rates. On manual redraw only, at most one projection and one retained receipt-suffix comparison; no optimizer or forecast calls. Show observed interval, receipt age, sample counts, observed and modeled hourly rates using their own denominators, unclamped ratios and unavailable reasons. Account change resets local controls; reference projection works without stats. Two new tests and localization coverage, CI and Phoenix pending.

## Current Rust modules

| Module | Responsibility |
| --- | --- |
| src/lib.rs | Sunbird integration, routing, account lifecycle, storage adapters, native UI and model cache |
| src/core.rs | Host-independent parsing, reconciliation, deduplication (4,096 entries), active segment counters |
| src/archive.rs | Account-scoped historical snapshots, 256 segments |
| src/board.rs | Three public top-ten categories, up to 2,048 snapshots per category, parsing and elapsed-time graphs |
| src/economy.rs | Shop validation and offline projections |
| src/catalog.rs | Dated reference economy and compatibility gate |
| src/progression.rs | Bounded fixed-plan evaluator |
| src/optimizer.rs | Bounded ordered-prefix search and independent sample evaluation |
| src/forecast.rs | Censor-aware fixed-plan timing and paired next-level payback |
| src/endgame.rs | Reference MAX projections and optional observed receipt-span comparison |
| src/planner.rs | Validated controls, scoped result snapshot and explicit calculation requests |
| src/performance.rs | Opt-in fixed-slot guest timing aggregates and isolated synthetic probes |
| src/history.rs | Observed upgrade catalog (40 quotes), personal rank history (128 per category) |
| src/journal.rs | 1024 retained accepted events, cumulative counters, retained graphs and JSON/CSV export |
| src/storage_codec.rs | Shared numeric encoding and checksum |
| src/ui_state.rs | Host-independent UI recovery and navigation state |
| src/chart_text.rs | Bounded local text chart raster |
| src/locale.rs | English/Russian presentation and status labels |
| src/tests.rs | Native test entry point |

## Data lifecycle

- Self stats establishes live state only with independently verified subject evidence. Self-stats subject verification succeeded in dev.23 on the tested host; foreign/ambiguous live cases remain pending. Historical snapshots never resume live state. Overview separates account accuracy from segment accuracy and last accepted state receipt from last verified stats receipt; age is descriptive, not proof of freshness.
- Accepted collect, throw and purchase responses must reconcile with observed inventory, rewards and/or matching shop quotes. Duplicate or malformed responses are not counted as new actions. Partial edits to known personal responses can mark the tracker stale. A fresh matching stats snapshot preserves the active segment; mismatch or recovery starts a new one.
- The active segment tracks opening balance, gross earned coins, spending, net flow, collects and purchases. The observation span is measured between first and last accepted state receipt, including idle time, and freezes on stale; a backwards receipt clock step invalidates elapsed duration until a new segment. Retained listed-chance groups have separate marginal 95% Wilson intervals conditional on independent common-probability outcomes; no pooled common-probability interval for mixed segments. Intervals describe available observations, not proof of fairness. The archive retains gross throw earnings, not a full expense history. Cumulative journal analytics count accepted journal observations, not the entire lifetime account.
- At account load the newer valid archive/journal tail supplies the saved-message boundary. Separate host writes are not transactional; unsaved observations and gaps cannot be reconstructed.
- Leaderboards store position scores, not identities or individual player trajectories. Player IDs are transient evidence for uniqueness and top-ten membership. Own footer rank requires caller agreement and score/membership checks. Existing saved ranks are not retroactively certified. A routed recognized bot response with malformed leaderboard rows invalidates exact personal rank evidence; accepted public snapshots remain historical. Incomplete edits that never reach the board parser remain a limitation. Scores displays a historical own-rank fallback with receipt time; only a live own response matching the latest public snapshot receives the current-table label. Windows end at the last received snapshot and use real elapsed receipt times; sparse baselines may exceed the requested interval.
- Shop quotes are live only; observed offer history is saved separately. Catalog displays validated offer receipt UTC and effect units, not inferred prices. A verified purchase invalidates the used quote. Unknown or inconsistent data requires new stats and shop evidence.

## WASM storage (unchanged in v2.1.2 and 2.2.0 development)

| Key | Scope / limit |
| --- | --- |
| snowball-archive-v1-{account} | Personal archive, 256 segments |
| snowball-journal-v3-{account} | Journal schema 4 (reads 3), 1024 rows + cumulative counters |
| snowball-board-hits-v2 | Public Hits, 2,048 snapshots |
| snowball-board-coins-v2 | Public Coins, 2,048 snapshots |
| snowball-board-pelted-v2 | Public Pelted, 2,048 snapshots |
| snowball-observations-v1-{account} | Personal catalog + Hits rank history |
| snowball-rank-coins-v1-{account} | Personal Coins rank history |
| snowball-rank-pelted-v1-{account} | Personal Pelted rank history |

Hits may read the legacy snowball-board-v1 key if its category key is missing. Journal v4 reads current v3 in place and never imports legacy v1/v2 keys. Dev.43 cannot read v4 or archives above its old limit; downgrade requires a compatible backup, with loss of newer observations if restored. Temporary account-scoped deletion in dev.18–23 was verified against the active installation's disk storage and removed in dev.24 (see [release checklist](wasm/RELEASE_CHECKLIST.md)). Older journal keys, if present in another installation, are ignored rather than migrated or deleted by dev.24. Other storage is unchanged. The stable plugin identity is snowball-lab; beta/RC and JavaScript use separate namespaces. Invalid decoded records block writes. Checksums detect accidental corruption, not deliberate tampering. Host storage get cannot distinguish absence from a read failure; set/delete queue writes and cannot confirm disk durability.

## Model and rendering

The legacy Simulation/Comparison model evaluates a one-hour hypothetical window with current observed offers, separate cooldowns, assumed two-second interaction gap and default throw intervals of 5/10/15 seconds (adjustable 3–60). The three-second throw cooldown and independent collect/throw cooldowns are manual observations, not an official specification. The model uses a seeded Monte Carlo and deterministic projections; timing resets on restart/account change. The bounded cache holds a single complete validated model input and three scenario results, reusing unchanged scenarios by equality; changed game input misses the cache. The separate Planner workspace holds one input snapshot with at most three strategies, one MAX distribution and four next-level paybacks. All supported UI intervals/horizons fit the deterministic 8M conservative search ceiling including holdout; reduced search is disclosed. AnySpace default and optional FullYield share Scenario across strategy and forecasts. Explicit frozen MAX uses the original same-scope compatible snapshot. Endgame uses independent bounded redraw-only reference and optional receipt comparison; no heavy gateway calculation. See [PLANNER.md](wasm/PLANNER.md). SVG clipping skips strictly disjoint integer bounds before running the same clipper. The plugin queues accepted changes immediately; the host may coalesce writes. Retention is bounded as described above. See [game mechanics](GAME_MECHANICS.md) for evidence and assumptions.

The UI rebuilds active content with lightweight tracker snapshots and shared immutable leaderboard data. Top-level navigation sits outside a bounded 520px scroll body; the host may still scroll the outer modal on short windows. Trends defaults to Wide SVG (18×2 fixed-size tiles), while Balance history defaults to Text (Braille). In development dev.23, Trends uses at most 581 canonical quantized SVG bodies; the historical exact renderer remains in the native benchmark. Balance SVG is unchanged. See [CHART_RENDERING.md](wasm/CHART_RENDERING.md) for quality and host acceptance limits. Compact SVG uses 12×1 tiles. Each view retains independent in-memory Wide/Compact/Text choices; both render elapsed-time coordinates and balance gaps, subject to text quantization. The host has a shared non-evicting 1024-unique-SVG registry; use Text if SVG becomes incomplete. No registry occupancy query or clear is available through the plugin API. Journal, personal rank history and saved segments are paginated newest-first (10 rows per page); page indices are local, clamped to current retained lengths and reset on account change. Main screen, subviews, chart size and page indices survive closing/reopening within the same account session; Quick Actions Open statistics explicitly opens Overview. Account changes reset selection. Body actions check the rendered account and its in-memory epoch, including observed A→B→A transitions before redraw. Quick Actions checks account and Composer epochs across its awaited dialog. The SDK exposes a tag rather than a unique event origin: same-tag queued presses after a successful redraw cannot always be attributed to an old node, and unobserved account changes cannot be detected. Rank page resets on category change. Refresh can shift newest-relative rows. Exports remain full-retained. Navigation retries failed updates; a failed content build detaches the old body and blocks its actions until redraw. SDK insert/remove have no success result. Copy diagnostics is explicit, clipboard-only, and emits fixed aggregate fields and allowlisted storage labels (unrecognized host versions are omitted); no raw responses, IDs, gameplay values, paths or arbitrary errors. Quick Actions copies literal commands or opens local statistics only. Installation-wide UI preferences use a separate checksummed snowball-ui-preferences-v1 record (Composer desired visibility, Ctrl+Alt+7/8/9 preset and language, no account IDs; schema 2 reads legacy schema 1 without writing until explicit change). Invalid preferences are preserved until explicit reset; missing data is ambiguous and defaults are only written after an explicit change. The optional desktop shortcut is off after reload; change preset while off. Host does not guarantee exclusive key registration. Reset affects only preferences and restores English. locale.rs translates presentation only, including dynamic formatting and event labels; unknown canonical status strings fall back to English, while parser, exports, log strings and storage keys remain unchanged. Russian Overview and sampled host layout are verified; complete language and rare-state coverage is not claimed. No automated game commands or outgoing requests are part of main.

## Build and validation

The canonical build is [wasm/build.ps1](wasm/build.ps1), pinned to Sunbird 3c0869fec4353e1dd46355c78f9b515c9eb0ffda and Rust nightly-2026-11-20. It copies and verifies the entire src tree and refuses conflicting reused sources. Native tests compile from src/tests.rs. See [build instructions](wasm/README.md) and [release checklist](wasm/RELEASE_CHECKLIST.md).

Stable v2.0.0 was reported to pass 39 native tests, packing and Phoenix smoke checks on Windows. Dev.23 passed 103/103 native tests in 0.07 s and packed a 186,707-byte component without warnings in the supplied build log. Dev.33 passed 138/138 native tests in 0.25 s and packed a 251,028-byte component, SHA-256 827beb3d81dff5391245c729c7d8c9929f73028ae7c05fd24727a3304bca592d. Dev.41 passed 153/153 native tests in 0.25 s; pinned SDK build verified 12 source files plus Cargo.toml, but WASM compilation failed with E0308 (Diagnostics returned Result<(), String> from content()). Dev.42 passed 153/153 native tests in 0.24 s and packed a 281034-byte WASM component without warnings per supplied build log. All principal screens were reviewed visually. Dev.43 was visually checked; its exact test log was not supplied. Dev.47 passed 166 native tests and clean packing, native benchmark and normal restart; dev.48 host screenshots show zero UI errors. Final 2.1.0 build passed after chart-handler correction and user confirms it works; exact artifact digest verified. Native benchmarks do not measure WASM/Phoenix performance. See [changelog](CHANGELOG.md) for historical milestones. Never commit credentials, personal logs or generated binaries.

## Normal command refusals (2.1.1)

Five newly recognized no-op responses pass through the existing personal identity, message ordering and deduplication gates. Self and bot target refusals preserve verified state. Full inventory and maxed upgrade responses require matching local facts; insufficient coins requires consistent arithmetic and balance, an unmaxed upgrade and matching offer price if a compatible shop quote is present. Contradictions mark state stale. No new journal record types, storage keys, schema versions, freshness increments, or model changes are introduced. Unknown responses remain conservative.

## UI Polish 2.0 (dev.35 onward)

> Historical development notes. The pending items and intermediate defaults below describe their named dev builds, not the current release. Current policy is documented above.

Actual dev.33 screenshots motivated a second visual pass, separate from the dev.34 animation probe. Overview uses two figure columns and two indicator columns: each indicator owns its label, number, bar and context. Accuracy uses fractional fill (tenths of a percentage point; no bar for no throws). A single accepted-snapshot age replaces duplicated technical lines; detailed accepted receipt and verified stats timestamps remain in Diagnostics, including age caveat. Stale and historical warnings remain explicit. No data, exports, grants, or game rules changed. Chart, Session, Economy, Diagnostics and localization polish remain planned; no claim that new layout was tested.

### Chart rendering (dev.36)

Pinned Sunbird desktop draws SVG icons at 20px; its process-global SVG registry has a 1024-unique-content cap with no eviction in the inspected implementation (runtime-desktop/src/icons.rs). Additional tiled width would increase node and distinct-asset pressure. The existing renderer keeps 12×1/18×2 tiles, thicker strokes, larger endpoint markers for balance runs and explicit scales/segment count. No bridging of gaps. A manually enabled Diagnostics local PNG probe requests a 640×160 Image using a constant synthetic data URI; the runtime permission gate accepts non-HTTP schemes but desktop GPUI loading of data URIs is not verified. Node acceptance is not render success. No actual account data enters the URI. Existing charts remain independent; do not adopt Image for real charts until host capability is confirmed. See wasm/CHART_RENDERING.md.

### Dev.37 follow-up

Dev.36 screenshots confirmed the local PNG node was accepted but invisible; remove its fixture and controls. Wide Trends uses two columns, Compact one; number of SVG tiles per plot unchanged. Optional text charts use a bounded Braille raster (at most 72×12 characters, one code-text component per graph), in-memory account-session toggle; no external image, SVG registration, timer or storage key. Font alignment and legibility unverified; short gaps can merge at low raster resolution. SVG remains default. Overview groups metrics in one grid, uses compact metric/upgrade stacks, adds account heading and account totals, removes ordinary storage footer, and displays current effects only from stats or a matching shop (shovel). Shared progress geometry uses 21 fill states (up to 5% of a cell approximation; exact numeric values unchanged). No game schemas, grants or mechanics changed.

### Dev.38 chart scopes and reading order

Balance graph supports All, 15m, 1h and active tracker segment. All scopes restrict to latest nondecreasing receipt range; time windows end at latest retained receipt, include exact cutoff, no invented baseline. Current requires exact tracker segment, not last saved segment; distinguish no rows and insufficient distinct receipt times. Only graph filtered; totals, export, storage unaffected. Both SVG and text use identical plot data. Text resolution adjusted within bounds; sixth scope cell keeps odd Wide Trends plot in its own column. Methodology toggles are in-memory per account session, with essential caveats visible; personal rank precedes Scores and active Review precedes archive even when stale/empty. Native and host checks pending.

### Dev.39 Economy presentation

All five Economy sections use compact presentation. Shop effect transitions and observed quote affordability are distinct; catalog uses one unit per transition and numeric prices under a unit header. Timing buttons are disabled at model bounds; no change to timing policy. Comparison preserves original project calls and formulas, separates baseline from deltas, and highlights maximum strictly positive displayed delta (ties at 0.1 precision) per scenario/metric, not an optimal strategy. Simulation retains the same cached results and held-out selection; negative/zero deltas receive appropriate color. Optional methodology per account session. No model or storage changes; build and host checks pending.

### Dev.40 diagnostics and preferences presentation

Diagnostics has three in-memory subsections: Status, Storage, Settings. Account changes reset to Status. Storage shows all eight records using the existing export status classification, distinguishes unavailable counts from zero, and keeps queued writes explicitly unconfirmed. Status groups parser, owner and update counters; full receipt times remain available. Settings groups language, Composer, shortcut and preference reset. Preference callbacks require current Settings body, export is available on Status/Storage only; account/epoch guards unchanged. No preference schema, storage keys, shortcut registration policy or diagnostics v1 format changes. Build and live validation pending.

### Dev.41 cross-screen audit

Remove duplicate version banner from every screen and use small gaps in wrapping control rows. Keep chart scope and balance-vs-lifetime caveats visible with methodology collapsed; move leaderboard details switch near its metadata. Empty/missing historical records are differentiated; journal export buttons disabled when no retained entries. Storage count availability derives from read status, not merely placeholder object existence; header explicitly describes in-memory counts. Correct Russian Pelted terminology. Native test enumerates audited literal/dynamic UI labels, not a complete localization proof. No storage format, model, parser or grants changes. Host narrow-window/scroll and rare-state checks still required.

### Dev.43 screenshot follow-up

Secondary navigation is created as a sibling before the scroll host using Node.insert(child,before), and replaced alongside each body; failed body construction removes obsolete secondary actions. This does not guarantee sticky controls in a short outer modal. Same account/epoch guards remain. Journal totals merge only when cumulative and retained event counts match; empty current review stays compact, archive unchanged. Four-column metric layouts, fractional rank bars, precise window durations, per-event colors and within-page segment separators, single catalog table, model baseline ending balance delta, and separate catalog/rank storage counts. No model or storage/export changes. Remaining: verify layout and clipping; archive activity filter, richer distribution charts, and full localization/diagnostic details polish deferred until actual host review. No animation merge.


### dev.11 evidence hardening

Account-local reference ShopEvidence and Endgame Coverage are in-memory only, reset on account transition. A conflicting/unverified own shop cannot disappear as optional absent evidence when legacy SHOP is discarded; only later compatible shop clears the gate. Planner records saved-history availability outside numeric cache identity. Known failed accepted journal retention blocks personal comparison for that segment; no claims of complete coverage or disk durability. Independent hypothetical Endgame unchanged. See wasm/ECONOMY_AUDIT.md; CI pending.

### dev.12 planner resource policy

Interactive strategy uses a deterministic profile selected before calculation using conservative action and candidate bounds; original search retained if it fits, otherwise reduced width, then three instead of four training seeds only if needed. All profiles use the full requested horizon, same scoring and 16 holdout seeds. No changes to scheduler, forecast or persistence. Profile selection is a pure function of already-keyed levels and scenario; cached results store actual width and sample count. See wasm/OPTIMIZER.md; CI pending.

### dev.13 collection policy

Scenario carries an explicit hypothetical rule, default AnySpace. FullYield checks available capacity against min(current shovel yield,current capacity) on every scheduling step. Planner Settings/key and original snapshot identify the rule; optimizer, forecast and paired payback share the selected Scenario. Endgame independent setting drives both projections; old one-step simulator unchanged. No automatic actions or persistence, same deadlines and action bounds. CI pending.

### dev.14 strategy interpretation

Presentation helpers distinguish partial planned purchase scope, cost, conditional actual MAX completion time and funding-deficit fallback from full completion. Separate explicit frozen forecast path revalidates active pane/account and current evidence, requires identical levels/settings and a retained outdated scope, uses original context and plan without mutation except forecast slot. Same budget/seed set; current exact-key calculation remains unchanged. CI pending.

### dev.15 Economy layout

Existing seven section hooks remain reachable; primary and additional rows wrap independently. Shared scenario stepper presentation, grouped catalog and compact quantile/rate comparison blocks retain source and outcome semantics. No model, cache, storage or action dispatch changes. Actual host wrapping/scroll/EN-RU acceptance pending.

### dev.16 performance diagnostics

Opt-in session-only fixed-slot timing aggregates; host.now wall milliseconds, no paint/monotonic claim. Measure actual planner cold/reuse, frozen, revalidation, Economy tree construction, Endgame projection/comparison. Explicit synthetic probes use a local fixture/workspace, same guard, fixed-plan forecast, no game operations or persistence. Copy from Performance exports only aggregate timing/work/error counts. Account change resets/turns off measurement. See wasm/PERFORMANCE.md; CI and host evidence pending.

### dev.17 pre-release cleanup

Runtime version derives from Cargo package metadata, with the required literal SDK version checked before packaging. Native regression tests now check the documented dated reference table and existing accessors, deny warnings, and verify sanitized performance host-version export. No new storage or dependency, scheduling or cache policy changes. Both native benchmark harnesses run in CI. Current host/release gates in wasm/RELEASE_VALIDATION.md; CI pending.
