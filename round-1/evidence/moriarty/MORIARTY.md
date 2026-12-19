# Moriarty falsification

Role: Moriarty. Phase: falsification.

## Exposure and execution basis

Labeled sequential pass by the same agent. Prior exposure: case opening, Watson first deposition, and Holmes verification, including the dual-reader run and the independent table oracle. Fresh context was not available. I did not author the change.

Execution: mutations ran only in the fair copy `$TMPDIR/…`. Original table bytes were restored and compared to the subject. The subject worktree stayed clean. Network was unused for these probes. Isolation is a separate directory, not a sandbox. `PARLEY_VOUS_CLI` named the scratch CLI. Wasm in the copy matched pin `80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4`.

## Attempts

M-A-1. Hypothesis: a wrong producer posture in `producer-combinations.json` is caught by `scripts/og-58.test.ts`. Attacked contract: corpus integrity tests guard the hand-written expected values. Method: in the fair copy, set P01 `expected.coverage_examined` to `partial` and `expected.loss_bound` to `count_only`, then `bun test scripts/og-58.test.ts`. Oracle: the test fails. Control: restored original bytes. Outcome: NOT_REPRODUCED as a detecting safeguard; the suite passed 6/6. Finding: M-F-1. Artifacts: `evidence/moriarty/mut-p01-wrong-expected.stderr.txt`. Limits: one mutant; other fields untried.

M-A-2. Hypothesis: a wrong CON02 consumer or producer value is caught by the consumer test. Method: set CON02 `expected_consumer.loss_bound` to `count_only` and `expected_producer.loss_bound` to `none_in_scope`, then run the same suite. Oracle: the test fails. Outcome: NOT_REPRODUCED as a detecting safeguard; 6/6 passed. Finding: M-F-1. Artifacts: `evidence/moriarty/mut-con02-wrong-values.stderr.txt`. The committed CON02 producer bound `count_only` is already the wrong Table 3a-iii value, and the test still passes on the unrestored head.

M-A-3. Hypothesis: dropping one producer combination is caught. Method: delete P30, run the suite. Oracle: failure on length 30. Outcome: CONFIRMED_FINDING against the mutant, which is a successful safeguard for completeness of count. The test failed as expected. No product finding. Artifacts: `evidence/moriarty/mut-drop-p30.stderr.txt`.

M-A-4. Hypothesis: `bun run conformance` lists every OG-58 table case. Method: dual-reader run on the fair copy at the sealed head. Oracle: fixture events for table JSON or for more than four OG-58 fixtures. Outcome: NOT_REPRODUCED. Four `fixture.json` paths were listed; `tables/*.json` were absent. Finding: M-F-2. Evidence: Holmes dual-reader transcript, reused here as EXECUTED in this case. Limit: this attempt used the current `read.lens` adapter only.

M-A-5. Hypothesis: CON02 `expected_producer.loss_bound: count_only` follows Table 3a-iii. Method: source comparison of CON02 `lens_input.loss.by[0].quantity` `at_least` with Table 3a-iii row 2, which maps any non-`exact` quantity to `unknown`. Oracle: producer bound `unknown`. Outcome: CONFIRMED_FINDING. Finding: M-F-3. The consumer bound `unknown` matches Table 3a-v row 2. The producer field does not.

M-A-6. Hypothesis: POL04 supplies two stores that differ only in whether a forbidden unit exists. Method: read `policy-table-3a-iv.json` POL04. Oracle: two stores, two reads, identical expected lenses. Outcome: CONFIRMED_FINDING that those artifacts are absent. Finding: M-F-4. The record has descriptions and `must_produce_identical_ledger_and_posture: true`.

M-A-7. Hypothesis: the counted `not_permitted` rejection required by RFC OG-58 is in the corpus. Method: read `edges.json` and search OG-58 for a `not_permitted` entry with a count. Oracle: a fixture that expects rejection. Outcome: CONFIRMED_FINDING of absence. Finding: M-F-5. EDGE01 covers `count: 0` only.

M-A-8. Hypothesis: the committed baseline JSONL cannot be reproduced at this head. Method: dual-reader conformance at the fixture head, compare 48 member tuples to `observed-5fb06102.jsonl`. Outcome: NOT_REPRODUCED. The member tuples were equal. This does not re-execute the author's process on `5fb06102`. Limit: wasm and CLI identities are this case's, not a recovered author machine image.

M-A-9. Hypothesis: expected values were copied from current readers. Method: compare fixture `none_in_scope`/`count_only` with observed reader `none`/`count-only`. Outcome: NOT_REPRODUCED. The spellings differ in the direction of the contracts, not the readers.

## Findings

M-F-1. Integrity tests do not guard producer postures or CON02 values. Status: CONFIRMED. Basis: EXECUTED. Impact: a wrong expected value can remain in the corpus while `bun test scripts/og-58.test.ts` stays green; T8a1 would then bind to it. Severity: HIGH in combination with M-F-3, because the undetected CON02 producer value is already wrong at this head. The test gap alone would be MODERATE. Origin: INTRODUCED. Disposition: REQUIRED_REPAIR for the wrong value; FOLLOW_UP for the broader test gap unless the wrong value's repair includes a detecting test.

M-F-2. Table cases are not runner fixtures. Status: CONFIRMED. Basis: EXECUTED, SOURCE. Impact: issue 565's golden test-plan sentence is unmet for those records; T8a1 gets runner verdicts only for four window reads. Severity: MODERATE if T4b may not change the runner and the table JSON is accepted as the corpus; HIGH if every combination had to be a listed `fixture.json`. T2/T17 own runner form. Many combinations are not first-release window reads. Disposition: FOLLOW_UP for a decision-table adapter, unless adjudication treats the test plan as a T4b merge bar.

M-F-3. CON02 producer bound contradicts Table 3a-iii. Status: CONFIRMED. Basis: SOURCE. Impact: same as Holmes H-F-1. Severity: HIGH. Disposition: REQUIRED_REPAIR.

M-F-4. POL04 is not two stores. Status: CONFIRMED. Basis: SOURCE. Impact: the noninterference obligation cannot be executed from this corpus. Severity: HIGH against RFC OG-58 and issue 565 background. Disposition: REQUIRED_REPAIR if merge requires the pair as executable fixtures.

M-F-5. Counted `not_permitted` edge absent. Status: CONFIRMED against RFC OG-58. Severity: MODERATE. Issue 565 test plan does not name it. Disposition: FOLLOW_UP.

## Stateful coverage matrix

| Row | Status | Attempts | Asserted property | Outcome | Untested |
| --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | none | no loop in the change | N/A | N/A |
| Saved positive evidence | INAPPLICABLE | none | corpus files are static | N/A | N/A |
| Identity, switch, or readiness | INAPPLICABLE | none | no runtime identity decision in the change | N/A | runner case-state computation is existing T2 code, not changed |
| CLI and recovery commands | INAPPLICABLE | none | no CLI change | N/A | N/A |
| Repository conventions | EXERCISED | M-A-1 to M-A-9 | hand-written fixtures, runner discovery, native `bun test` | mixed: completeness count held; value checks did not | full workspace `bun test` left to CI report |

## Faulty probes

None retracted. Mutation files were restored.

## Limits

I did not fuzz receipt JSONL. I did not build a second wasm. I did not attempt to author the missing POL04 stores. Sequential exposure means these attempts were chosen after Holmes, which is disclosed and is not blindness.
