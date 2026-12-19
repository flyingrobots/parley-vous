# Holmes — what the evidence establishes

Case: `2026-12-19-pr-671-round-1`  
Head examined: `364e24035b908bdc21cda093b7b1558bbe3cac06`  
Basis: SOURCE inspection of the sealed worktree, plus EXECUTED local `cargo fmt`, `cargo clippy`, and `cargo test` of `read_bundles` recorded by the front office and repeated here as case execution.  
Prior exposure: sequential pass after Watson's first deposition and after the front office sealed the diff.

## Claims

### H-C-1
Proposition: At the sealed head, `fold` records the file and line of the copy that first supplied each retained field, and a `copies.disagree` defect names that standing copy rather than the record's first line.  
Assessment: SUPPORTED  
Basis: SOURCE, EXECUTED  
Evidence: `repo:crates/parley-vous-core/src/read/bundle.rs#L398-L426@364e24035b908bdc21cda093b7b1558bbe3cac06`; probe `PROBE acceptance` named line 2 as standing.  
Limits: The standing location is in the defect `problem` text. `Defect.file` and `Defect.line` remain the disagreeing copy.

### H-C-2
Proposition: The folded record still keeps the first copy's line.  
Assessment: SUPPORTED  
Basis: SOURCE, EXECUTED  
Evidence: `LoadedRecord.line` is documented as the first copy's line; the acceptance fixture asserted `records[0].line == 1` while the standing body came from line 2.  
Limits: Per-field sources are not exposed on `LoadedRecord`.

### H-C-3
Proposition: The acceptance fixture verifies both conflicting values and their actual provenance.  
Assessment: SUPPORTED  
Basis: SOURCE, EXECUTED  
Evidence: `a_field_first_supplied_by_a_later_copy_keeps_that_copy_as_its_source` asserts `"kept-from-second"`, `"later-conflict"`, line 2 stands, line 3 unused, record line 1. Local run passed.  
Limits: One fixture. Other families were probed separately.

### H-C-4
Proposition: On red commit `29252ff78ac4b860b4e393b56890823f0e7c4eb5`, the same regression fails because the diagnostic names line 1 as standing.  
Assessment: SUPPORTED  
Basis: EXECUTED  
Evidence: `evidence/moriarty/red-29252ff7.stderr`  
Limits: Author's earlier red comment is REPORTED; this claim rests on the case rerun.

### H-C-5
Proposition: The projection fold does not emit `copies.disagree` for a body field first supplied by a later projected copy; it emits `copies.projected_disagree`, which does not name a standing copy.  
Assessment: SUPPORTED  
Basis: SOURCE, EXECUTED  
Evidence: `fold_projections` at `repo:crates/parley-vous-core/src/read/bundle.rs#L551-L569@364e24035b908bdc21cda093b7b1558bbe3cac06`; probe `PROBE projection-later-field`.  
Limits: The probe used three sole projections. Receipt-plus-projection body differences remain superseded, which was not re-probed here beyond existing suite `rd_23a`.

### H-C-6
Proposition: CI on the sealed head is green.  
Assessment: SUPPORTED  
Basis: REPORTED  
Evidence: GitHub check rollup for run 50467516289, `headSha` `364e24035b908bdc21cda093b7b1558bbe3cac06`, conclusion success, retrieved 2026-12-19T09:10Z.  
Limits: This case did not re-run CI or rebuild the Wasm module.

### H-C-7
Proposition: `docs/topics/parley-read/core-bundles.md` now states that the standing copy is the copy that supplied the retained value, and that the record keeps the first copy's file and line.  
Assessment: SUPPORTED  
Basis: SOURCE  
Evidence: `repo:docs/topics/parley-read/core-bundles.md#L27@364e24035b908bdc21cda093b7b1558bbe3cac06`

### H-C-8
Proposition: `docs/topics/parley-read/test-plan.md` RD-6c names the new provenance witness.  
Assessment: REFUTED  
Basis: SOURCE  
Evidence: RD-6c still says only that the fuller record is returned and the disagreement is a reported defect.

## Findings

### H-F-1
Related: H-C-8  
Status: CONFIRMED  
Severity: LOW  
The test-plan ledger omits the new provenance witness. Living reference and changelog were updated. A maintainer using only the test plan would not see the new obligation.

### H-F-2
Related: pre-existing test `a_disagreement_keeps_every_value_and_says_which_copy_stood`  
Status: CONFIRMED  
Severity: LOW  
Origin: PRE_EXISTING  
That older test still accepts digits that also occur as line numbers. The new fixture does not. Issue 449's acceptance is carried by the new fixture.

## Coverage limits

Wasm package suites and an independent hash of `coreSha256` were not executed. TypeScript sources no longer contain the `stands and states` diagnostic; the npm reader loads through the core module. Native review providers CodeRabbit and Codex did not complete a review of this head.

## Next checks

Moriarty probes of sidecar standing copies, second-file copies, and a mutant that restores record-line standing.
