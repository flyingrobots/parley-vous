# Holmes — verification

Case `2026-12-19-pr-667-round-2`. Head `5c5d9b10c9a85e0046e33c4b07905bc0155989da`. Base `b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb`. Review basis `DELTA_ANCESTOR` from `4e052da48823a0f065128d86e7e18b8da7635638`.

## Reading and execution basis

Sequential Holmes pass after the frozen Watson first deposition. Sibling Moriarty testimony was not used. Packet `packets/holmes.md` was read. Author overlap: none.

EXECUTED in this case, in a git-archive scratch copy of the sealed head, with `CARGO_TARGET_DIR` outside the worktree:

- `cargo test -p parley-vous-core --test write_outputs --locked --offline` — exit 0, 8 passed
- `cargo test -p parley-vous-core --test wrapper_recorder --locked --offline` — exit 0, 12 passed

CI success on `5c5d9b10` is REPORTED from GitHub check rollup. `bun test`, `bun run check`, `bun run typecheck`, Wasm rebuilds, and Docker were not run.

The worktree `$TMPDIR/…` remained at `5c5d9b10` and clean after inspection.

## Delta examined

`git merge-base --is-ancestor 4e052da4 5c5d9b10` succeeded. The only later commit is merge `5c5d9b10` with parents `4e052da4` and `b2ec5a11`.

`git diff --name-status 4e052da4..5c5d9b10` lists 14 paths: `CHANGELOG.md`, wrapper-recorder tests, runner-boundary docs, runner-schemas README, hello TypeScript example files, and `scripts/hello-typescript.test.ts`.

Unchanged since `4e052da4`: `crates/parley-vous-core/src`, `crates/parley-vous-core/tests/write_outputs.rs`, OG-05/18/33/50 fixtures, `packages/parley-vous/core/identity.json`, `docs/ARCHITECTURE.md`. Identity blob `58eb231248a81f13b6e7989661f1ed14c6224f2d`. `coreSha256` remains `8451bc5b0fcd281d66dc569f01786f4398664193aad4261ec8f6f9492a6c85aa`.

## Claims

### H-C-1
Proposition: Writer sources, output fixtures, and `packages/parley-vous/core/identity.json` are unchanged since the READY head `4e052da4`.
Assessment: SUPPORTED. Basis: SOURCE.
Evidence: identical git blobs for `outputs.rs`, `run.rs`, `write/mod.rs`, `write_outputs.rs`, and `identity.json`; `git diff` of those paths is empty.
Limits: tests under `crates/parley-vous-core/tests/wrapper_recorder*` were added by the merge; they are not writer sources.

### H-C-2
Proposition: `CHANGELOG.md` Unreleased keeps both the wrapper-to-recorder entry and the run-unique output-slot entry.
Assessment: SUPPORTED. Basis: SOURCE.
Evidence: head changelog lines for `#629` and `#571`; `4e052da4` already had the `#571` entry; `b2ec5a11` had the `#629` and hello-world entries and no `#571` line.
Limits: changelog wording was not re-audited against every other Unreleased item.

### H-C-3
Proposition: At this head, `Run::record_output` allocates a new slot per occurrence, `bind_slot` refuses a second binding, `emit_outputs` writes `parley-vous.receipt.outputs`, and `complete` is the caller’s statement with no default and no `null`.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: `outputs.rs` `record_output`, `bind_slot`, `emit_outputs`, `flush_outputs`; generated `ReceiptOutputs.complete` uses `skip_serializing_if = Option::is_none` and refuses `null`; `write_outputs` 8 passed at this head, including the four completeness tests and OG-05/18/33/50 fixtures.
Limits: execution used the scratch archive, not a process crash.

### H-C-4
Proposition: The merge of `main` did not change the reviewed writer behaviour.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED, INFERENCE.
Evidence: writer sources identical to `4e052da4`; `write_outputs` still observes the same fixtures; wrapper suite does not mention `record_output`, `emit_outputs`, `bind_slot`, or `receipt.outputs`; `flush_outputs` returns immediately when pending is empty; wrapper_recorder 12 passed.
Limits: wrapper tests do not assert absence of `receipt.outputs`; they assert their own boundary oracles. Hello TypeScript uses `parley-vous/write` and does not call the new core methods.

### H-C-5
Proposition: Prior finding F-1 remains true at this head.
Assessment: SUPPORTED. Basis: SOURCE.
Evidence: `docs/topics/parley-emit/README.md` lines 236-238 still say “No writer emits it yet” and that the contract is pinned ahead of writer emission (T10b). The core writer at this head emits the record.
Limits: packages still do not emit; the page’s false sentence is about any writer.

### H-C-6
Proposition: CI on the examined head is green.
Assessment: SUPPORTED. Basis: REPORTED.
Evidence: GitHub statusCheckRollup for head `5c5d9b10`, all named checks SUCCESS; CodeRabbit NEUTRAL.
Limits: this case did not re-read job logs.

## Findings

### H-F-1
Related: prior F-1; living documentation.
Status: CONFIRMED. Basis: SOURCE.
Evidence: `docs/topics/parley-emit/README.md#L236-L238` still says no writer emits the record.
Impact: a reader of that page → treats core writer emission as unimplemented → may look for T10b as future work.
Severity: LOW. CHANGELOG, rustdoc, and ARCHITECTURE remain current.
Prevalence: the sentence is present at this head.
Origin: EXPOSED.
Intentionality: UNKNOWN.
Disclosure: UNDISCLOSED to readers of that page.
Disposition: FOLLOW_UP.
Decision relevance: does not prevent READY.

### H-F-2
Related: pull-request body after the merge.
Status: CONFIRMED. Basis: SOURCE.
Evidence: PR body SHA-256 `22457fdb2021cb9d2e2b4a0e371cfa1dfedba9fc318b7d0ebd46ae108869b615` still names `4e052da4` as “this head”.
Impact: a maintainer reading only the body → may treat `4e052da4` as current → may miss that merge `5c5d9b10` is the head under review. Later comments name the new head.
Severity: LOW. GitHub’s pull-request head and later comments identify `5c5d9b10`.
Origin: INTRODUCED by the merge without a body update.
Intentionality: UNKNOWN.
Disclosure: the body itself is stale; later comments disclosed the merge.
Disposition: FOLLOW_UP.
Decision relevance: does not prevent READY.

## Coverage limits

This delta did not re-run the round-1 Bun gates, Wasm suites, or a FULL re-reading of every writer line. Writer identity plus `write_outputs` at the new head is the check that reviewed behaviour still holds. Fresh blind pass was not performed.
