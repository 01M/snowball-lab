# Snowball Lab 2.0 Beta 4
Economy module. Keeps Beta 3 identity and archive keys. Shop is session-only and parsed from /upgrade responses. Validates quote balance at receipt and all levels/known effects against stats. Purchases require fresh self /stats and /upgrade. Invalid or changed responses invalidate the quote. Model inputs use latest observed balance and inventory.

Offline one-step and Monte Carlo models ported from JS, 5/10/15s assumed throw intervals, independent cooldowns, 2s interaction gap, 3600s horizon, 16 screening / 64 separate validation runs, one purchase per currently observed offer. Cached by inputs, calculated only when Economy opens or refreshes. 65 candidate sequences maximum.

37 tests (28 prior + 9 economy); parity fixtures obtained by executing actual JS model on synthetic shop (level 5 pockets, hypothetical price 152, not a confirmed quote). All 37 host-independent tests passed on Windows in 0.03 seconds before the subsequent text-only update. The three dead-code warnings came from UI-facing helpers not used by the test binary. WASM compilation and Phoenix Economy integration for this version remain to be confirmed. Build in fresh SDK checkout with build.ps1, output snowball-lab-beta2.wasm. Update installed plugin without deleting storage. Run self /stats then /upgrade without purchase, compare shop and JS results for same inputs, verify archives survive restart. Old Beta 3 and JS untouched.


See the [main installation guide](../../README.md#install-wasm-windows) for prerequisites, test commands, build output, and upgrade instructions. Refresh redraws local observations; it does not retrieve a new shop quote. Model results are hypothetical, not live measurements.
