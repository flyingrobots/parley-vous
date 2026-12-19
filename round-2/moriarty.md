# Moriarty falsification

Role: Moriarty. Phase: falsification.

## Execution basis

Labeled sequential pass. Fresh context was not available. Prior exposure includes Watson and Holmes papers. Mutants ran in a fair copy under `$TMPDIR/…`, not in the subject worktree. Isolation is a copied tree, not a sandbox.

## Attempts

M-A-1. Hypothesis: CON02 producer bound can return to `count_only` without the suite failing. Method: in the fair copy, set CON02 lens and producer bound to `count_only`, then `bun test scripts/og-58.test.ts`. Oracle: the consumer-table test fails on `loss_bound` `unknown`. Outcome: CONFIRMED_FINDING against the Round 1 suite; NOT_REPRODUCED against this head. The mutant failed. Artifacts: `evidence/moriarty/mut-con02-wrong-values.stderr.txt`. This kills Round 1 F-2 for CON02.

M-A-2. Hypothesis: P01 expected `examined` can be `partial` without the suite failing. Method: mutate P01 expected examined, rerun the OG-58 suite. Oracle: producer oracle test fails. Outcome: NOT_REPRODUCED. The mutant failed. Artifacts: `evidence/moriarty/mut-p01-wrong-expected.stderr.txt`.

M-A-3. Hypothesis: POL04 can lose a store file without the suite failing. Method: delete `store-without-forbidden-run` permitted receipt, rerun. Oracle: POL04 disk-store test fails. Outcome: NOT_REPRODUCED. The mutant failed. Artifacts: `evidence/moriarty/mut-pol04-drop-store.stderr.txt`.

M-A-4. Hypothesis: the OG-58 runner test requires an observed lens. Method: run `bun test scripts/og-58.test.ts` on the subject without wasm or CLI. Outcome: CONFIRMED_FINDING. The suite passed 6/6. Artifacts: `evidence/holmes/bun-test-og58-no-wasm.stderr.txt`. Same as Round 1 F-7.

M-A-5. Hypothesis: a dual-reader run at this head disagrees with `observed-5fb06102.jsonl`. Method: `bun run conformance` with pinned wasm and scratch CLI. Oracle: 48 member tuples. Outcome: NOT_REPRODUCED. Members were equal. Both readers failed all four fixtures. OG-58 `failing`, problems 0.

M-A-6. Hypothesis: CON02 still carries producer `count_only`. Method: read the file and the independent oracle. Outcome: NOT_REPRODUCED. Bound is `unknown`.

M-A-7. Hypothesis: POL04 still lacks stores. Method: list `tables/pol04-noninterference/` and compare permitted receipt bytes. Outcome: NOT_REPRODUCED. Two stores exist; permitted receipts are byte-identical.

## Findings

M-F-7. Same as H-F-7 / Round 1 F-7. CONFIRMED, LOW, FOLLOW_UP.

No new HIGH failure was found. Repaired Round 1 HIGH findings did not reproduce.

## Untested vectors

POL04 stores were not read under a policy that forbids `secret-audit`. Table records were not executed as reader fixtures. A first-release producer applied to CON01 kind `sampled` was computed by the oracle as `examined: unknown`, while the fixture's `expected_producer` is `whole` under the disclosed later-producer assumption.
