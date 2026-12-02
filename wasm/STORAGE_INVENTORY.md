# Storage inventory and dependency audit — roadmap 1.2

Historical pre-migration inventory (dev.43), not the current storage contract. The 2.1 releases use 1,024 journal rows (schema 4, reads 3) and 256 archive segments. See [current architecture](../ARCHITECTURE.md#wasm-storage-211-unchanged-from-210) and [release evidence](RELEASE_CHECKLIST.md).

2026-12-02. Reviewed main 8d7a0852db25ff32a1e4fbe332c38ff7e985b696 (dev.43 code). Static review, not a native/WASM execution. See [STORAGE_RESEARCH.md](STORAGE_RESEARCH.md) for host contract.

Scope correction from user: old archives were deleted. No recovery, import or migration of deliberately removed legacy generations is requested. Preserve the active dev.43 journal v3 and segment archive v1, plus existing boards, ranks, catalog and preferences. The observed 117/128 journal and 28/32 segments are current-format evidence. Legacy-key source support does not establish those keys exist on the user's machine. Do not remove existing fallback paths in this audit or resurrect deleted records.

## Inventory

| Data | Key (account placeholder only) | Numeric schema | Row limit | Decoder byte limit |
|---|---|---:|---:|---:|
| Journal | snowball-journal-v3-{account} | 3 | 128 | 32768 |
| Segment archive | snowball-archive-v1-{account} | 1 | 32 | 32768 |
| Catalog + Hits rank | snowball-observations-v1-{account} | 1 | 40 + 128 | 32768 |
| Coins/Pelted ranks | snowball-rank-{metric}-v1-{account} | 1 | 128 each (quotes forbidden by loader) | 32768 each |
| Public boards (3 metrics) | snowball-board-{metric}-v2 | 1 | 2048 each | 400000 each |
| Legacy Hits board fallback (source only) | snowball-board-v1 | 1 | 2048 | 400000 |
| UI preferences | snowball-ui-preferences-v1 | 2 (also reads 1) | singleton | 128 |

Five current personal records per account, three public board records and one installation-wide preferences record, plus any existing legacy keys in the shared host JSON. Diagnostics has eight history statuses (excludes preferences) and nine rows because catalog/Hits rank share a record. Account/message IDs are internal storage fields; never expose them in exports or aggregate diagnostics. Public snapshots persist ten positional scores, not player IDs. Numeric codecs share a trailing 64-bit FNV-1a-style checksum over little-endian u64 fields (accidental corruption detection, not authentication). Key suffix, numeric schema and export schema are distinct.

## Findings and implementation dependencies

### A. Journal migration — blocker

journal.rs:3–6, 256–332. v3 contains schema/account/count, six cumulative u64 counters, nine fields per retained event and checksum. Push validates order, event, counter overflow, then removes oldest row if full. Decode reconstructs retained contributions, validates cumulative minus retained as a possible prefix, and requires prefix.observations > 0 to imply retained count == LIMIT. Simply raising LIMIT from 128 to 1024 makes a valid 128-row journal with previously evicted events unreadable. A new partially filled journal after expanding also needs a valid invariant when historical evictions exist. Current screenshot shows cumulative == retained (117), so this is not evidence that the user's current data are already affected. Test both evicted and never-evicted v3, append/reload at 129 and eventual new capacity, invalid prefix, overflow and duplicates. Preserve cumulative counters exactly; never reconstruct cumulative from only retained rows. Decide explicit new schema or a rigorously defined compatible retention invariant in 1.3–1.5.

### B. Independent decoder size bounds — blocker

Row limit, token limit and byte cap are independent. Changing one alone may create records the plugin cannot read back. Conservative canonical encoded width bounds (digits plus comma per field, including slack in headers):

| Format | Per-row bound | Header/checksum allowance |
|---|---:|---:|
| Journal | 114 B | 192 B |
| Archive | 214 B | 66 B |
| Board | 152 B | 44 B |
| Rank | 64 B | shared |
| Quote | 72 B | shared |

Journal bound: 3 u64 x 21, kind <=10 (3), amount/balls/capacity/coins 4 x 11, chance <=100 (4). Archive: 3 u64 x 21, 8 u32 stats x 11, chance (4), 8 level fields x 3, 3 u32 review fields x 11, matched (2). Board: 2 u64 x 21 + 10 u32 x 11. Bounds are deliberately conservative; not all maxima can coexist under validation. No arbitrary whitespace allowance assumed.

| Candidate | Canonical byte upper estimate |
|---|---:|
| Journal 128 | 14,784 |
| Journal 512 | 58,560 |
| Journal 1024 | 116,928 |
| Journal 2048 | 233,664 |
| Archive 32 | 6,914 |
| Archive 128 | 27,458 |
| Archive 256 | 54,850 |
| Board 2048 | 311,340 |

Existing dev.33 measured typical fixture sizes: 9135 B journal, 3549 B archive, 213020 B board, 7206 B combined history. These are native serialization sizes, not host quotas. Byte caps should be derived from legal numeric widths and format headers with bounded slack, then tested on valid maximum-width rows. Persistence and JSON clipboard export sizes are different and need independent tests.

### C. Archive v1 cannot establish all activity — high

archive.rs Record contains end-of-segment account snapshot, segment/message/receipt time, throw hits/misses, gross earnings and matched flag. It does NOT retain segment collections/collected, purchases/spent, opening balance, or active duration. core.rs Review contains some of these live fields, but Record::from_tracker drops them. Zero throws is not proof of no activity. An archive filter With activity needs explicit known/unknown semantics for v1 rows, not inferred differences between account snapshots or incomplete journal rows. Preserve unknown legacy-current-format fields, and only add new fields/schema if justified. Do not retroactively label v1 zero-throw segments as idle. Archive overwrites the latest record for the same segment after monotonic checks; only new segments can trigger eviction. No cumulative segment counter exists, so old archive evictions cannot be reconstructed; report unknown pre-migration eviction count and exact post-migration increments if added. Do not count replacements as new segments. Reconciliation flag and gross earnings must survive migration.

### D. Load/write and rollback — high

lib.rs:246–435, 600–623. Current account switch clears live state, resets pages/settings scoped to session, loads account-specific histories, then sets saved message boundary from newest valid journal/archive message. Historical rows never resume live state. Some invalid records block writes; None (absent OR read error) creates empty in-memory records. A transient host read failure followed by a successful set could overwrite a pre-existing key with new history if read succeeds later; the host protects unreadable JSON at the time of set but does not protect the plugin from this sequence. Investigate conservative first-write re-read/validation, conflict and ambiguity handling without falsely claiming absent keys are proven absent. This is a source-derived risk, not an observed loss. Journal and archive writes are separate, ordered archive then journal for accepted state-changing events; cooldown/empty may only enter journal. No atomic cross-key transaction. Keep saved-boundary behavior and separately test one-record-ahead states; do not fabricate missing rows.

Old dev.43 decoders reject records exceeding old count/byte limits even if numeric schema stays unchanged. Same-key expansion can block writes in old builds; a new-key strategy can leave a stale old-key branch if downgraded and later upgraded. Migration must define authoritative generation, conflict behavior, rollback policy, and whether retained old bytes are needed. Do not restore deleted pre-v3 journals or deliberately removed archives. No destructive deletes or parallel writers; do not promise downgrade compatibility without evidence.

### E. Resource and presentation dependencies

- journal.rs: Vec::remove(0) shifts all retained entries on eviction; encode/decode O(n), encode creates Vec<u64> plus decimal String, checksum traverses all fields; summary traverses all rows, chance groups bounded by 0..100. Retained hit/miss counts fit u32 at candidate capacities. Balance builds per-segment runs; SVG tile generation traverses runs/points for each tile; 36 wide / 12 compact tiles. Text chart raster has bounded dimensions but traverses all runs. Measure many singleton segments, long runs, clock reversals and export. Consider a queue only if measurements justify API/codec changes.
- archive.rs: replacement is O(1), eviction O(n), full record encode and decode O(n). lib.rs:1475 clones full archive for Session or historical fallback, even when only ten rows or latest row needed. At larger sizes assess borrowing/selected-row copies without holding a borrow across unsafe host re-entry.
- board.rs: three global boards use Rc, 2048 cap, densest interior thinning preserving first/latest (not FIFO), O(n) eviction search. Existing max-width board round-trip test. No need to enlarge now. Do not count board thinning as journal eviction. History ranks FIFO; exact invalidation/edits also remove or replace rows. Catalog is latest quote per upgrade/target-level, not a price time series. Keep existing rank/catalog/board limits unless later evidence warrants change.
- ui_state.rs HistoryPage uses ten rows, total-dependent page bounds, no baked-in journal cap. newest_first uses reverse/skip/take. Need enlarged and boundary pagination tests. Journal/rank render copies page only; archive copy is noted above.
- lib.rs:1058/1322 use journal::LIMIT; 1321 hard-codes archive 32; 1326 hard-codes two rank limits; 1470 export caption max 128; other export/methodology strings in locale.rs:120,276,303 and corresponding test lists. Use shared limit constants and localized dynamic labels. Diagnostic schema labels must follow format changes. JSON export schema 1 retained_limit field already uses LIMIT, CSV header/column contract remains unchanged; export always all retained rows, not current page or filter. Review host clipboard size and responsiveness without exporting raw IDs.
- bench.rs: archive loop, count assertions, benchmark labels, journal fixture chance split assume old caps. journal tests bounded_and_ordered, export_empty_bounded_and_preserves_receipt_order, cumulative_survives_eviction_and_reload, cumulative_rejects_inconsistent_checksummed_totals, cumulative_overflow_rejects_without_mutation rely on explicit 128/200 or old full-window rule. archive bounded test hardcodes 32/100. ui_state page tests include 32/128 only. Keep explicit old-cap fixtures for migration and add new-cap cases; do not weaken assertions to make tests pass. Journal export length test currently conflates persistence MAX_BYTES with export length: replace with independent export bound/contract checks.
- core.rs MAX_SEEN=4096 is live dedup window with stale/recovery semantics, not a storage cap. Do not change as part of retention expansion.

## Decisions for next stages

1.3: Compare same-key versus versioned-key journal retention/rollback strategies using current v3 data only; establish prefix validation and byte bounds before implementation.
1.4: Decide archive retention and whether activity metadata is needed now; preserve unknowns.
1.5: Define non-destructive upgrade/rollback and ambiguous-read safeguards.
1.6–1.8: Exact journal eviction count = cumulative observations minus retained (checked); archive historical eviction unknown, later increments tracked if implemented. Preserve account boundary, order, totals, no live restoration.
1.9: Update native fixtures and measure candidate capacities/size/cost; then isolated host validation and read-only post-close inspection. No synthetic observations in actual user history. Candidate limits 1024 journal / 256 archive remain provisional. No old deleted archive import, no source changes or tests run in this audit.

## Source index (pinned project baseline)
[journal.rs](https://github.com/01M/snowball-lab/blob/8d7a0852db25ff32a1e4fbe332c38ff7e985b696/wasm/src/journal.rs) · [archive.rs](https://github.com/01M/snowball-lab/blob/8d7a0852db25ff32a1e4fbe332c38ff7e985b696/wasm/src/archive.rs) · [history.rs](https://github.com/01M/snowball-lab/blob/8d7a0852db25ff32a1e4fbe332c38ff7e985b696/wasm/src/history.rs) · [board.rs](https://github.com/01M/snowball-lab/blob/8d7a0852db25ff32a1e4fbe332c38ff7e985b696/wasm/src/board.rs) · [storage_codec.rs](https://github.com/01M/snowball-lab/blob/8d7a0852db25ff32a1e4fbe332c38ff7e985b696/wasm/src/storage_codec.rs) · [lib.rs](https://github.com/01M/snowball-lab/blob/8d7a0852db25ff32a1e4fbe332c38ff7e985b696/wasm/src/lib.rs) · [core.rs](https://github.com/01M/snowball-lab/blob/8d7a0852db25ff32a1e4fbe332c38ff7e985b696/wasm/src/core.rs) · [ui_state.rs](https://github.com/01M/snowball-lab/blob/8d7a0852db25ff32a1e4fbe332c38ff7e985b696/wasm/src/ui_state.rs) · [locale.rs](https://github.com/01M/snowball-lab/blob/8d7a0852db25ff32a1e4fbe332c38ff7e985b696/wasm/src/locale.rs) · [bench.rs](https://github.com/01M/snowball-lab/blob/8d7a0852db25ff32a1e4fbe332c38ff7e985b696/wasm/bench.rs).
