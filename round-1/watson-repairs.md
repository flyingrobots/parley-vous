# Watson recall

Role: Watson, recall. Phase: recall.

## Exposure

Continuation of the same agent that wrote the first deposition. I received the frozen first deposition, Holmes testimony, Moriarty testimony, the provisional adjudication, and the underlying evidence. This is not a fresh first read. The first deposition remains unchanged in `WATSON_FIRST.md`.

## Audience check

Code owner: cannot merge as READY while F-1 and F-3 remain open.

T8a1 implementer: would take CON02 `expected_producer.loss_bound: count_only` as a producer oracle and would have to invent POL04 stores. Those are wrong-action paths.

T17 owner: still cannot list table cases; that remains follow-up if T4b is not required to change the runner.

Later reviewer: the integrity tests will not catch a drifted producer posture.

Operator: still nothing to operate.

## Repair menu

W-R-1. Finding F-1. Type: TEST and corpus data. Scope: THIS_CHANGE. Disposition: REQUIRED_REPAIR. Edit: in `conformance/og/OG-58/tables/consumer-table-3a-v.json` CON02, set `expected_producer.loss_bound` to `unknown`, and set `lens_input.loss.bound` to `unknown` if that input is meant to be a lawful producer line. Keep `expected_consumer.loss_bound` as `unknown`. Update the `because` text so it cites Table 3a-iii row 2 for the producer and Table 3a-v row 2 for the consumer. Audience: T8a1 and corpus reviewers. Acceptance: CON02 producer bound is `unknown`; a test asserts that value. Effort: under one hour. Validation: PROPOSED.

W-R-2. Finding F-2. Type: TEST. Scope: THIS_CHANGE if bundled with W-R-1, otherwise FOLLOW_UP. Disposition: FOLLOW_UP as a standalone finding; include a detecting assertion in the F-1 repair so the wrong value cannot return unnoticed. Edit: assert each producer case's expected examined and bound against Tables 3a-ii and 3a-iii, and assert each CON row's consumer values, including CON02. Audience: later editors of the corpus. Acceptance: the P01 and CON02 mutants from this case fail the suite. Effort: a few hours. Validation: PROPOSED. Mutation calibration in this case showed the current suite stays green.

W-R-3. Finding F-3. Type: TEST and corpus data. Scope: THIS_CHANGE. Disposition: REQUIRED_REPAIR. Edit: add two hand-written stores, or two `read.lens` fixtures if a first-release policy can express the pair, that differ only in whether a unit of the forbidden class exists, with identical expected ledger and posture matching POL04. If first-release `local-user` cannot express the policy, record that limit in the OG-58 README and still write the two stores and identical expected lenses as the corpus pair RFC OG-58 names. Audience: T8a1. Acceptance: a reader of OG-58 can point to two stores and one shared expected lens. Effort: several hours. Validation: PROPOSED.

W-R-4. Finding F-4. Type: DOC. Scope: FOLLOW_UP. Disposition: FOLLOW_UP. The README already says table cases wait for a later adapter. Optional: say explicitly that issue 565's golden runner sentence is met only for the four `read.lens` fixtures. No code change in T4b unless the owner requires runner listing. Validation: PROPOSED.

W-R-5. Finding F-5. Type: TEST. Scope: FOLLOW_UP. Add a counted `not_permitted` rejection record, or state that T4c owns it. Validation: PROPOSED.

W-R-6. Finding F-6. Type: DOC. Scope: FOLLOW_UP. Record the fixture-commit dual-reader run beside the `5fb06102` record. Validation: PROPOSED. This case's run is evidence, not a substitute for the author's record.

W-R-7. Finding F-7. Type: TEST. Scope: FOLLOW_UP. Require `observed` lines, or skip when wasm is absent, so a missing module is not scored as the intended baseline failure. Validation: PROPOSED.

W-R-8. Finding F-8. Type: DOC. Scope: FOLLOW_UP after investigation. Name the group a later producer assigns to `sampled`, or choose a kind whose group the contracts already give. Validation: PROPOSED.

Nothing-to-do is not available. F-1 and F-3 meet the adverse-consequence rule: they violate the recorded contract that expected values come from the tables, and they would lead T8a1 to bind readers to a wrong producer bound or to invent the noninterference stores.

## Probe triage

W-P-1. M-A-1 P01 wrong expected mutant. Intended contract: integrity tests guard producer postures. Disposition: MINIMIZE_THEN_PROMOTE. A maintained test should fail when P01 expected examined or bound is wrong. Not validated in tree. Linked repair: W-R-2.

W-P-2. M-A-2 CON02 wrong values mutant. Disposition: MINIMIZE_THEN_PROMOTE with W-R-1 and W-R-2. Current suite does not detect it.

W-P-3. M-A-3 drop P30. Disposition: PROMOTE as already maintained: the completeness test failed. Oracle follows from the 30-tuple contract. Already in `scripts/og-58.test.ts`.

W-P-4. M-A-4 runner listing. Disposition: ARCHIVE as investigative evidence of current runner behaviour. A decision-table adapter would be T17 work, not a unit test of this head.

W-P-5. M-A-5 CON02 source comparison. Disposition: ARCHIVE as the evidence for F-1. The repair's acceptance check is the lasting test.

W-P-6. M-A-6 POL04 source read. Disposition: ARCHIVE. After W-R-3, a maintained test should require two stores.

W-P-7. M-A-7 missing counted `not_permitted`. Disposition: ARCHIVE. FOLLOW_UP with W-R-5.

W-P-8. M-A-8 member-tuple reproduction. Disposition: ARCHIVE. Supports the baseline record; not a new maintained test.

W-P-9. M-A-9 spelling comparison. Disposition: ARCHIVE. Supports the anti-circular claim for the four runnable fixtures.

## Limits

Repairs are proposed, not implemented. I did not edit the subject branch.
