# Holmes verification

Case: bs-2026-12-19-parley-vous-pr663-r2
Head: e4a8d05f0db17a4d8232dd8b7e128dc398366fd5
Basis: DELTA_ANCESTOR from 338debe6c6eacec03debf0c58184502c01cd5136
Voice: plain
Prior exposure: sequential pass after Watson first; Round 1 findings were rechecked, not treated as proof.

## Reading and execution

Read host-context sources, tests, production script, docs, fixtures, changelog, CI workflow, PR body, and issue #580 as data. Executed repository gates and the production demonstration in a scratch copy. Subject worktree `$TMPDIR/…` stayed at the sealed head and clean.

## Claims

H-C-1. `establish_local_user_context()` takes zero arguments and is the only public establishment entry. SUPPORTED. SOURCE `crates/parley-vous/src/lib.rs` and `host_context/mod.rs`.

H-C-2. On Unix the check uses kernel uid/euid/gid/egid and `getpwuid_r` home, not `$HOME`. SUPPORTED. SOURCE `unix.rs`. The production function does not read environment variables.

H-C-3. Positive production establishment without a supplied path was observed. SUPPORTED. EXECUTED Linux root container: `scripts/check-host-context-production.sh` ran ignored test `production_positive_establishes_local_user_context_without_supplied_path` as ephemeral user `pv_pos_*` with poisoned HOME/XDG/cwd; test passed.

H-C-4. Launch-only and HC04 negatives return `config_absent` when passwd-home `host.json` is absent. SUPPORTED. EXECUTED Darwin default tests and Linux ephemeral negative.

H-C-5. The 21 fixtures still run through private `unix::evaluate` with an injected home. SUPPORTED. SOURCE `src/host_context/tests.rs`. That corpus is not the production demonstration.

H-C-6. Duplicate keys and a `$serde_json::private::Number` uid object are rejected as `config_malformed`. SUPPORTED. EXECUTED lib tests.

H-C-7. The command does not call the check. SUPPORTED. SOURCE: no `host_context` reference under `src/bin`. This matches T8b1's intermediate state.

H-C-8. Non-Unix returns `UnsupportedPlatform`. SUPPORTED as SOURCE. Not executed on a non-Unix runtime in this case.

H-C-9. Default `cargo test` and the CI cargo job skip the ignored positive and ephemeral negative tests and do not run the production script. SUPPORTED. SOURCE workflow and EXECUTED cargo test: 2 passed, 2 ignored. GitHub cargo job at this head skipped the same two tests.

H-C-10. Local `bun test` on the sealed head: 2445 pass, 3 skip, 0 fail after the scratch `node_modules` was a real directory. SUPPORTED. EXECUTED. Earlier CONS-3/CONS-4 failures were a scratch `node_modules` symlink outside the clone, not a product regression. GitHub `checks` at this head passed CONS-3 and CONS-4 on the merge commit.

H-C-11. `cargo fmt --all --check`, clippy, workspace tests, `bun run check`, and `bun run typecheck` passed on the sealed head. SUPPORTED. EXECUTED.

## Prior findings rechecked

H-F-1 / Round 1 F-1: WITHDRAWN. Production zero-argument Established was executed.
H-F-2 / Round 1 F-2: WITHDRAWN as the required production HC04 repair. Isolated corpus HC04 still does not present those channels; recorded separately as F-14.
Round 1 F-3: WITHDRAWN. `HostIdentity`, `HostContextVerdict`, and `unix::evaluate` are `pub(super)`.
Round 1 F-4: WITHDRAWN. Unique-key precheck; lib test passed.
Round 1 F-5: WITHDRAWN. PR test-plan boxes are checked.
Round 1 F-6: WITHDRAWN. Living heading no longer says the command checks.
Round 1 F-7: WITHDRAWN. Typed decode from original text; lib test passed.

## Remaining findings

H-F-3. Fixture README still describes the shipped command's check while the corpus injects a home. CONFIRMED MODERATE FOLLOW_UP.
H-F-4. CI does not run the production demonstration. CONFIRMED MODERATE FOLLOW_UP.
H-F-5. Living `host-context.md` omits unique-key rejection. CONFIRMED LOW FOLLOW_UP.

## Coverage limits

Darwin production positive not executed: the script requires Linux root. Live setuid not executed. Non-Unix runtime not executed. Fresh blind pass not performed. GitHub checks ran on merge commit of this head into later main. wasm-tools WIT JSON was not regenerated locally; `docs.test.ts` skipped.
