# Moriarty — under what conditions it fails

Execution basis: local `cargo test` in the sealed worktree, extra probes in a scratch copy, and a scratch mutant that dropped the new attribution call. `scripts/run_mutant.py` was BLOCKED twice: first a wrong relative patch path, then `git archive` refused repository symlinks. The scratch mutant is EXECUTED; it is not a `run_mutant.py` fair copy. Isolation: ordinary user process, no sandbox. Network: GitHub artifact download only for the pin. Worktree remained at `0c7817a861d8028eb97e5d8529291aa1c13cbd62` with a clean status.

## Attempts

### M-A-1 Maintained fixtures
Hypothesis: the three new tests fail on this head.
Oracle: the tests' own assertions.
Outcome: NOT_REPRODUCED. Command: `cargo test -p parley-vous-core --test read_bundles --locked -- a_receipt_the_locator_cannot_inspect a_location_that_cannot_be_listed a_run_whose_receipt_cannot_be_read`. Exit 0. Four tests passed.
Also: full `read_bundles` 64 passed, exit 0.

### M-A-2 Drop location-stage attribution
Hypothesis: without `attribute_located_receipts`, the first fixture still passes.
Oracle: the fixture expects `foldable() == false`.
Outcome: CONFIRMED_FINDING against the old behavior, KILLED for the mutant. Scratch copy with the call removed. Exit 101. Assertion `left: ([3], true) right: ([3], false)`. The maintained fixture distinguishes the old foldable bundle from the repaired refusal.
Name: `drop-located-receipt-attribution`. `run_mutant.py` result BLOCKED; scratch replay used instead.

### M-A-3 Other run remains foldable
Hypothesis: attributing RUN's inspect failure also refuses RUN2.
Probe `probe_other_run_stays_foldable_when_a_named_receipt_cannot_be_inspected`. NOT_REPRODUCED.

### M-A-4 State copy names the run
Hypothesis: a readable state receipt of the same run still leaves the bundle foldable.
Probe `probe_state_copy_names_the_run_when_repo_receipt_cannot_be_inspected`. NOT_REPRODUCED. Bundle kept seq 2 and was not foldable.

### M-A-5 Inspect failure that names no run
Hypothesis: `.jsonl` with a failed metadata call is assigned to another run.
`run_of_file_name` returns none for `.jsonl`. Probe `probe_inspect_failure_that_names_no_run_stays_load_only`. NOT_REPRODUCED. Defect run was None; RUN2 stayed foldable.

### M-A-6 Named failure with only a different run readable
Probe `probe_named_inspect_failure_does_not_enter_a_different_run`. NOT_REPRODUCED. No bundle for RUN; RUN2 foldable; named defect remained in `Load::defects`.

### M-A-7 Reuse after named location failure
Probe `probe_reuse_is_unavailable_when_named_location_failure_reaches_the_run`. NOT_REPRODUCED. `reuse.unavailable` was true.

### M-A-8 Uninspectable file absent from located files
Probe `probe_uninspectable_receipt_is_absent_from_located_files`. The observation held: the path is not in `located.files` or `files`. This is locate behavior, not a new load regression. Bridge encode of a zero-line summary was NOT_ATTEMPTED.

## Findings
No new behavioral finding. M-A-2 shows the old defect and that the first fixture kills it.

## Stateful coverage
Identity/readiness: EXERCISED by M-A-1 through M-A-7. Polling: INAPPLICABLE. Saved positive evidence: INAPPLICABLE. CLI recovery: INAPPLICABLE. Repository conventions: cargo tests run; full workspace clippy NOT_EXERCISED locally, REPORTED by CI.

## Limits
Wasm module behavior was not executed. TypeScript reader not attacked. Finite probes do not prove every location fault.
