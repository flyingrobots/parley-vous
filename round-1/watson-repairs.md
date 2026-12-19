# Watson recall

Phase: recall. Plain voice. Role: Watson. New-context recall is not available; this is the same reviewer after the frozen first deposition, Holmes, and Moriarty.

## First deposition preserved

The first deposition remains `testimony/WATSON_FIRST.md`. W-F-1 is now informed by the harness and the dump. The confirmed table still does not say that outer exit and child markers are assigned by the harness. The page opening does say the wrapper is simulated and that child buffers are filled with markers.

## Affected audiences

Maintainer: can merge the fixture suite if the gate accepts READY. The two follow-ups do not require a code change to the writer or adapter.

R0-4 ruler: can rule that the native adapter cannot bind dedicated sinks. Should treat outer-exit numbers as the simulated harness's assigned returns, and child-console markers as harness-filled buffers whose isolation check looks for recorder-looking bytes. The living page already says the proof is the core bridge over memory ports.

Wrapper author: cannot keep recorder lines off the child console with the current adapter. That instruction is clear.

## Repair menu

W-R-1. Finding: harness-assigned outer exit presented as observation. Type: DOC, CHANGELOG, and TEST message. Concrete edit: in Table 1, the changelog sentence, WR-2/WR-3, and the child-exit-3 assertion message, say that the simulated harness assigns the outer return, and that the writer observations on that path are the recorded child code, the structured error, and `end.status`. Audience: R0-4 ruler and later wrapper author. Rationale: the texts currently name an outer return the writer does not produce. Effort: small documentation edit. Disposition: FOLLOW_UP. Scope: FOLLOW_UP. Acceptance: a reader of the confirmed table can tell which numbers the harness assigned. Validation: PROPOSED. Adverse-consequence check: the page already discloses simulation, and issue 629 requires a simulated wrapper. I do not elevate this to REQUIRED_REPAIR. No named wrong action is established beyond a possible over-read that the opening text already contradicts.

W-R-2. Finding: WR-5b does not require metadata to remain and contain `[redacted]`. Type: TEST and DOC. Concrete edit: assert that `note` is present and equals `[redacted]`, matching the test-plan oracle. Audience: later writer maintainer. Rationale: the current oracle would miss a dropped field. Effort: a few assertions. Disposition: FOLLOW_UP. Scope: FOLLOW_UP. Acceptance: the test fails if `note` is missing or still holds the secret. Validation: PROPOSED. Current dump shows the writer already redacts `note`. No current leak.

Nothing to do on the adapter constructor. Issue 629 required the gap to be surfaced, not closed.

## Probe triage

W-P-1. Isolation mix mutant. Destination: ARCHIVE. The maintained lifecycle test already expresses isolation. The mutant showed detection when recorder bytes were copied into child stdout. Promoting the mutant itself is unnecessary.

W-P-2. Outer-exit mutant. Destination: ARCHIVE. It calibrates the harness-field assertion. It does not belong in the suite as a second copy of the same check.

W-P-3. End-status-0 mutant. Destination: ARCHIVE. The suite failed, but by unwrap rather than the status assertion. A FOLLOW_UP could make the harness report a missing status without panicking. That is not required for this decision.

W-P-4. Dump probe. Destination: ARCHIVE. Investigative evidence of writer output.

W-P-5. `run_mutant.py` symlink BLOCKED attempts. Destination: ARCHIVE. Failed setup, not a product result.

W-P-6. WR-5b strengthened oracle. Destination: MINIMIZE_THEN_PROMOTE, PROPOSED, tied to W-R-2. Not validated in this case.

## Nothing-to-do check

The maintainer does not need to add an adapter constructor for this issue. The R0-4 ruler needs the gap record, which is posted. The two follow-ups improve the record and the metadata oracle. They are not required repairs for the requested acceptance.
