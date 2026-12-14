# Snowball Lab — development instructions

## Start here (main)

Read [wasm/NEXT.md](wasm/NEXT.md) first. It is the only current handoff: goal, exact candidate/CI/artifact, blockers, next action, acceptance and source map. Verify live HEAD and CI before acting; a docs-only HEAD is not a new binary. Do not reconstruct the project from chat history or read every historical audit. Read only the source and evidence needed for the task.

These instructions describe the passive analytics plugin on `main`. Do not apply them as an automation-branch development plan or change `experiment/automation`, stable tags, distribution or upstream repositories as a side effect.

## How to work

- Deliver the requested user-visible outcome, not a series of architectural proposals. Preserve existing behavior unless changing it is the task. Re-evaluate the plan if evidence contradicts it. Stop adding speculative abstractions.
- For a continuation, inspect GitHub directly: current ref, last code-changing commit and its actual CI jobs/artifact. Never ask the owner to supply accessible CI logs, files or previously established facts.
- Build one coherent batch. Read affected definitions, all consumers and tests before editing, including host-only modules and standalone benchmark entrypoints. Prefer minimal diffs; use a single atomic tree/commit with an expected-head lease for connector-only multi-file writes. Never force-push or overwrite concurrent edits.
- Before pushing: review changed imports, callers, enum matches, removed identifiers, EN/RU labels, all affected test harnesses, and Cargo/plugin version equality. Confirm actual upstream WIT/runtime behavior at the pinned revision for new SDK APIs. Do not infer availability from a version string.
- Run the fast local preflight below whenever a checkout/toolchain is available, then a full component build for host-interface changes. If only GitHub access is available, state that limitation and use CI; inspect the exact failing job and fix the root cause before requesting any installation. Do not keep changing unrelated code while CI is red. CI is not Phoenix acceptance.
- Use current supported Sunbird/Phoenix, not compatibility shims for old versions. Keep reproducible pins, update dependencies together only when there is a concrete benefit or incompatibility. Verify prerelease vs stable import availability separately.
- Ask for at most one consolidated host smoke per coherent candidate; group checks by actual changes. Do not demand screenshots of already verified unchanged views or reset the user's history/account to create fixtures. A user report is valid evidence for its stated scope; record untested cases as such.
- Passive incoming observation and offline models only; no new grants, outgoing actions, automated gameplay, storage format/key migrations or history removal without explicit scope authorization. Preserve observed vs reference provenance and applied vs draft state.
- Close each session by updating `wasm/NEXT.md` in place (not appending another long audit): exact code SHA, checks, concrete result, remaining blocker and next action. Historical docs are evidence, not parallel active task queues. Keep the current handoff short.

## Fast local preflight

From repository root, PowerShell 7, with the pinned Rust toolchain installed (same commands as CI; no extra framework):

```powershell
$test = Join-Path ([IO.Path]::GetTempPath()) "snowball-tests-$PID.exe"
try {
    rustc +nightly-2026-11-20 --edition=2024 -D warnings --test ./wasm/src/tests.rs -o $test
    if ($LASTEXITCODE -ne 0) { throw 'Native test compilation failed' }
    & $test
    if ($LASTEXITCODE -ne 0) { throw 'Native tests failed' }
    python ./wasm/tools/test_check_manifest.py -v
    if ($LASTEXITCODE -ne 0) { throw 'Manifest tests failed' }
} finally {
    if (Test-Path -LiteralPath $test) { Remove-Item -LiteralPath $test }
}
```

This checks pure Rust and manifest-checker fixtures, not the host integration. For a full local build follow [wasm/README.md](wasm/README.md) and `wasm/build.ps1`; use a fresh output directory and appropriate dedicated pinned SDK checkout. CI runs both benchmarks, optimized component build, actual embedded manifest, component header and checksum. Do not weaken warnings or tests to get green. No new preflight workflow is needed.

## Documentation maintenance

- [NEXT.md](wasm/NEXT.md) owns the current candidate and next action; [ROADMAP.md](wasm/ROADMAP.md) owns direction and deferred decisions. [ARCHITECTURE.md](ARCHITECTURE.md) describes the actual current implementation, not future proposals.
- Keep the root README and user guide clear about stable vs development; release notes describe the unpublished candidate until published. Update the changelog for meaningful changes. Technical contracts belong in the relevant model/storage/chart guide. Keep old evidence attached to its named version; archive superseded long documents with immutable revision links.
- A docs-only change usually needs no binary rebuild. Exception: CI watches GAME_MECHANICS.md because native tests verify its catalog table. Never change that table without evidence and corresponding code/test review. Check relative links and anchors after restructuring.

## Communication

Respond in the owner's language (normally Russian). Give verified results, links, material tradeoffs and actual blockers. Do not ask the owner to run intermediary builds or repeat completed checks. No promises to continue asynchronously. Do not assert a speedup, successful install, stable compatibility or complete runtime coverage without evidence.
