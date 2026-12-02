# 2.1 pre-release checklist

Status at dev.24: cleanup removed in source; final candidate build and smoke checks pending. Stable v2.0.0 is unchanged. Checkmarks refer to the tested dev.23 unless stated otherwise.

## 1. Build and static verification

- [x] Intended main checkout and exact dev.23 commit 2a180427f6694251e3bb15e67bc6c87ed9bc8820 verified; unrelated untracked companion lockfile left untouched.
- [x] Cargo/plugin metadata agree and gateway is the only explicit grant (source review).
- [x] 103/103 native tests passed on Windows in 0.07 s, no failures or skipped tests.
- [x] Fresh pinned SDK checkout and packing succeeded; ten source files plus Cargo.toml hash-verified. No warnings in supplied log. Component: 186,707 bytes; SHA-256: 669d506e6291a86372a16e9c8d7f24cd6a8e09638848bddca29382325bcac77d.
- [ ] Reuse safeguards have not been exercised; use fresh checkout for final validation.

## 2. Phoenix integration (manual commands only)

Tested host: 2026.12.01.1955-39ea140. Evidence: supplied build output, screenshots, matching JSON/CSV exports and user-reported UI/restart checks. No raw personal logs committed.

- [x] Dev.23 installed and five main tabs rendered. Self stats accepted, owner verified three times in observed run.
- [x] Collect, hit, miss, shop and Aim Training VI purchase accepted. Matched fresh stats preserved current segment, purchase and throw-weighted chance counters. No rejected personal responses or duplicates in observed positive run.
- [x] Journal analytics, retained export (20 matching JSON/CSV rows), segment separation and normal restart restoration checked. Eviction and invalid records covered by native tests; live eviction not exercised.
- [x] Hits, Coins and Pelted snapshots received; scores, trends, personal rank history and actual interval labels observed. Pelted checked in all three views.
- [x] Economy shop, comparison, simulation, independent timing change in simulation and catalog rendered. User reported UI, Quick Actions and optional shortcut checks passed. Zero UI errors in supplied diagnostics.
- [x] User reported full normal-restart check passed, including no live-state restoration before fresh self stats and a new segment after it.
- [ ] Remaining negative cases: foreign-target stats, incomplete/ambiguous responses, cooldown/empty, stale recovery, delayed/duplicate edits and account switching where feasible. Native tests cover several of these; live failures were not induced. Verify or explicitly document limits before release.
- [ ] Comparison after a timing change was not independently evidenced; verify if needed. Forced UI error recovery was not exercised in Phoenix. Live storage failure/crash durability and real performance are not established.
- [ ] Earlier five retained v3 entries predate the tested plugin session; exact origin not established. No legacy journal keys remain in the inspected store. Do not infer migration solely from older timestamps.

## 3. Mandatory temporary cleanup removal (release blocker)

- [x] Dev.23 physical storage inspection after normal close: valid JSON, no journal v1/v2 keys, schema 3 with 20 retained and 20 cumulative observations. Archive, category and legacy board keys, catalog and rank keys present. User reports restart restoration passed.
- [x] Dev.24 source removes both temporary storage::delete calls and cleanup log/comment from load_journal(). v3 load path unchanged; no migration added.
- [ ] Build/test dev.24; update without deleting storage, verify existing journal persists, fresh self stats and normal restart work. Review final sources for absence of temporary cleanup.

## 4. Release gate

- [ ] Resolve blocking defects or explicitly document remaining limitations. Do not claim unperformed runtime tests passed.
- [ ] Review final diff, test results, component size, hash, grants and source version.
- [ ] Prepare accurate release notes and rollback instructions; older builds do not read journal v3. No stable tag/release or download link change until explicitly approved.

Non-blocking UI polish noted during integration: redundant Back to shop button, navigation scrolls with long page content, compact graphs. These are deferred rather than mixed into the cleanup-only candidate.
