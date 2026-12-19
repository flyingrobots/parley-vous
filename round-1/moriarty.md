# Moriarty — falsification

Case `bs-pr668-572-2026-12-19`. Role: Moriarty. Sequential labeled pass. I saw the sealed target. I did not see sibling testimony before writing this paper. I did not issue a verdict.

> I selected the weakest hinge: the claim that a contract check refuses `from` beside `origin`. It did not hold. That is a fact the prosecution must endure.

## Execution and isolation

Probes ran on the sealed worktree and in scratch worktrees under `$TMPDIR/…`. Network was used for Docker generate and for `gh`. No credentials were inspected. Scratch worktrees share Git metadata and are not sandboxes. The original checkout was not used as the subject.

Stateful code review: INAPPLICABLE. The change adds optional schema members and fixtures. It does not add polling, saved-evidence readiness, identity switches, or recovery commands.

## Attempts

**M-A-1.** Hypothesis: the generated schema rejects `from` beside `origin`. Contract: issue 572 test plan edge; contracts InputDescriptor mutual exclusion; spec §4.4 reader validation against JSON Schema. Method: compile head and inputs schemas with Ajv 2020 and validate fixtures. Oracle: schema rejection. Control: `sha256` beside `error` must fail. Outcome: CONFIRMED_FINDING for schema admission; the control failed as expected. Artifacts: `evidence/moriarty/ajv-probe.json`. Limits: one validator implementation.

**M-A-2.** Hypothesis: the shipped TypeScript reader refuses the pair. Method: `validator()` and `checkRecord` on the OG-01 from-beside-origin record. Oracle: invalid / not ok. Control: `sha256` beside `error` is invalid. Outcome: CONFIRMED_FINDING. The reader returned `validated`; `checkRecord` returned ok. Artifacts: `evidence/moriarty/reader-validate-probe.json`, `evidence/moriarty/checkrecord-probe.json`.

**M-A-3.** Hypothesis: the T7a suite would fail if the claimed contract refusal were absent. Method: read the suite; run it at head. Oracle: a failing assertion if no check refuses the pair. Outcome: NOT_REPRODUCED as a suite failure. The suite passed because it never asks a product check to refuse the pair. This negative result applies only to that suite. Artifacts: `scripts/provenance-members.test.ts`; `evidence/holmes/provenance-members-test.stderr`.

**M-A-4.** Hypothesis: a second `@parley_vous_exclusive` on `InputDescriptor` can be generated. Method: in a detached scratch worktree, add `@parley_vous_exclusive(fields: ["from", "origin"])` and run `bun run scripts/generate.ts`. Oracle: generate refuses or emits a second `not`. Outcome: CONFIRMED_FINDING of the stated generator limitation. Docker lowering failed: `Duplicate non-repeatable directive '@parley_vous_exclusive'`. A first attempt from `git archive` failed earlier with `generate.released_baseline_unresolved` because the tree was not a git repository; that setup failure is retained and is not the product result. Artifacts: `evidence/moriarty/generate-second-exclusive.stdout`, `evidence/moriarty/generate-second-exclusive-worktree.stderr`.

**M-A-5.** Hypothesis: `inv_derivation` without `inv` is refused. Method: Ajv and TypeScript reader on the OG-01 contract-negative record. Oracle: invalid, if T7a claims a current refusal. Outcome: schema and reader admit the record. Contracts already call this a reader check. Finding deferred to scope: T7a safe intermediate state says no reader resolves the members.

**M-A-6.** Hypothesis: `origin` generated as a `const`, or `complete` placed on the descriptor as a named property. Method: schema inspection. Outcome: NOT_REPRODUCED. `origin` is an open string; `complete` is not a descriptor property. Open descriptors still admit an unknown `complete` field; the fixture records that.

**M-A-7.** Hypothesis: writers emit the new members. Method: inspect core writer construction. Outcome: NOT_REPRODUCED. New members are `None`.

## Findings

**M-F-1.** `from` beside `origin` is admitted by the generated schema, Ajv, `checkRecord`, and the TypeScript reader. The fixture `because` text and the pull request say a contract check refuses it. No such check was found. Conditional impact: if a consumer validates the pair, the record is treated as valid. Status: CONFIRMED.

**M-F-2.** The generator limitation is real: a second exclusive directive does not lower. That fact explains schema admission. It does not create the claimed refusal.

**M-F-3.** The T7a suite is weaker than OG-47’s semantic oracle. A green T7a run does not detect admission of the forbidden pair.

## Faulty probes

The archive generate attempt is retained as failed setup, not as evidence that generate cannot add members. The unstaged `bun test` Wasm mismatch is an environment failure, not a schema defect.

## Untried vectors

Python reader validation; Rust reader validation; `cargo test`; live GitHub Actions re-execution. CI `cargo` and `checks` remain REPORTED.

> The generator’s refusal held. The contract’s refusal did not appear.
