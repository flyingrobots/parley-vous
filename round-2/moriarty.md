# Moriarty — falsification

Case `2026-12-19-pr-667-round-2`. Sequential pass after Holmes. Same agent. Packet `packets/moriarty.md` and the stateful-code-review reference were read.

## Execution and isolation

Attacks ran as source inspection of the merge and as the two focused cargo suites in the scratch archive. No sandbox beyond process isolation. The worktree was not modified. No Docker, no Wasm rebuild.

## Attempts

### M-A-1 Merge rewrites writer sources
Hypothesis: `5c5d9b10` changes `write/`, `write_outputs`, fixtures, or `identity.json` relative to `4e052da4`.
Oracle: empty `git diff` on those paths; identical blob IDs.
Outcome: NOT_REPRODUCED. Writer sources, fixtures, and identity are unchanged. The crate delta is only the two wrapper-recorder test files brought from `main`.

### M-A-2 Changelog drops one Unreleased entry
Hypothesis: the merge keeps only one of the wrapper-to-recorder or output-slot entries.
Oracle: both `#629` and `#571` core entries present at head.
Outcome: NOT_REPRODUCED. Both entries remain. Hello-world example entry from `main` is also present.

### M-A-3 Identity pin replaced by a local macOS hash
Hypothesis: `identity.json` no longer holds the Linux CI pin from `4e052da4`.
Oracle: `coreSha256` `8451bc5b0fcd281d66dc569f01786f4398664193aad4261ec8f6f9492a6c85aa`.
Outcome: NOT_REPRODUCED. The pin is unchanged. `main` still holds the older pin `f71a4cce…`; the merge kept the feature-branch pin, as expected because `main` did not touch that file.

### M-A-4 `write_outputs` fails on the merged head
Hypothesis: merged tree no longer satisfies the eight writer cases.
Oracle: `cargo test -p parley-vous-core --test write_outputs --locked --offline`.
Outcome: NOT_REPRODUCED. Exit 0, 8 passed.

### M-A-5 Wrapper fixtures fail against the output-recording writer
Hypothesis: `end` now flushes outputs or otherwise breaks wrapper-boundary assertions.
Oracle: `cargo test -p parley-vous-core --test wrapper_recorder --locked --offline`; harness does not call `record_output`.
Outcome: NOT_REPRODUCED. Exit 0, 12 passed. `flush_outputs` is a no-op when pending is empty.

### M-A-6 Silence written as `unknown` or `null` after the merge
Hypothesis: merged writer defaults `complete`.
Oracle: `complete_is_omitted_when_the_caller_makes_no_claim`; `flush_outputs` passes `None`; serde skips `None` and refuses `null`.
Outcome: NOT_REPRODUCED. The omission test passed. Writer sources match `4e052da4`.

### M-A-7 F-1 repaired by the merge
Hypothesis: `main` updated `docs/topics/parley-emit/README.md`.
Oracle: the “No writer emits it yet” sentence.
Outcome: NOT_REPRODUCED as a repair. The sentence remains. F-1 stays open.

## Findings

### M-F-1
Same mechanism as H-F-1 / prior F-1. Status CONFIRMED. Severity LOW. Disposition FOLLOW_UP.

### M-F-2
Same mechanism as H-F-2: pull-request body still names `4e052da4`. Status CONFIRMED. Severity LOW. Disposition FOLLOW_UP.

## Stateful coverage

Polling or retry loops: INAPPLICABLE. The merge adds no poll loop.
Saved positive evidence: EXERCISED by identity of slot-binding sources and `write_outputs` OG-50 fixtures at this head. Attempt M-A-4.
Identity, switch, or readiness: EXERCISED for unchanged slot identity. Attempt M-A-1.
CLI and recovery commands: INAPPLICABLE. No CLI surface in this delta.
Repository conventions: PARTIAL. Focused cargo tests ran. Full Bun gates and Wasm suites were not re-run; CI success is REPORTED.

## Limits

No mutation campaign. Wrapper tests were not instrumented to dump receipts and search for `receipt.outputs`. Finite tests do not prove every host.

The weakest hinge after a merge is a silent writer change. The sources did not move, and the writer tests still passed.
