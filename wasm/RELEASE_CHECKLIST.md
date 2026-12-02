# 2.1 pre-release checklist

Status at dev.23: source changes only. Do not mark checks passed without evidence. Stable v2.0.0 is unchanged.

## 1. Build and static verification

- [ ] Verify clean intended checkout and exact commit; use main, not experiment/automation.
- [ ] Check Cargo and plugin metadata versions agree, and gateway is the only explicit grant.
- [ ] Compile host-independent tests from src/tests.rs and run all 103 expected tests (update count if further tests are added).
- [ ] Run build.ps1 in a fresh dedicated SDK checkout and output directory. Verify the pinned SDK revision, all copied source hashes (including storage_codec.rs and ui_state.rs), packing output and SHA-256. Inspect warnings and failures.
- [ ] Validate reuse safeguards separately if using -Reuse; do not overwrite differing files.

## 2. Phoenix integration (manual commands only)

- [ ] Install the development WASM using stable plugin identity; disable other observers. Record exact build and host version.
- [ ] Confirm plain self /stats is accepted and owner verified. Check foreign-target and incomplete/ambiguous responses cannot import personal statistics. If live mention format differs, obtain minimal redacted structural evidence and fix the parser; do not weaken ownership checks blindly.
- [ ] Observe collect, throw (hit/miss), cooldown/empty, shop and an affordable purchase if available. Compare accepted balances/inventory/counters against fresh stats. Verify stale recovery and matching snapshot behavior; no duplicate reward counting.
- [ ] Check MESSAGE_CREATE/UPDATE routing, incomplete updates, duplicate responses and late responses. Document scenarios not reproducible in live client rather than marking them passed.
- [ ] Check journal v3 fresh start, cumulative totals, retained export (JSON/CSV), restart restoration and history separation. Verify archive/journal ordering and retention via native tests.
- [ ] Exercise Hits, Coins and Pelted leaderboards, own and foreign responses, ranks and sparse windows. Check age labels, clock behavior where feasible and retained graph rendering.
- [ ] Exercise all tabs, Catalog, Session views, model timing, refresh and empty/error states. Quick Actions must only copy literal text or open stats. Verify dismissal, clipboard contents and shortcut registration/delivery/disable behavior.
- [ ] Verify account isolation where feasible; avoid recording account IDs or personal logs in public files.

## 3. Mandatory temporary cleanup removal (release blocker)

- [ ] Run dev.18 or later in Phoenix; verify the active account's old journal v1/v2 keys are absent after a normal restart, while v3 and other storage remain intact. Inspect only necessary local key names; do not publish personal storage. The SDK delete call does not confirm disk writes.
- [ ] **REMOVE both temporary storage::delete calls and cleanup log/comment from load_journal() in wasm/src/lib.rs.** Do not remove the v3 journal. Do not add legacy migration back.
- [ ] Verify no temporary cleanup remains in the release sources; update docs and rebuild/retest the final binary.

## 4. Release gate

- [ ] Resolve all blocking defects or explicitly document remaining limitations. Do not claim runtime tests passed if not performed.
- [ ] Review final diff, test results, component size, hash, grants and source version.
- [ ] Prepare accurate release notes and rollback instructions; older builds do not read journal v3. No stable tag/release or download link change until explicitly approved.
