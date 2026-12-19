# Watson — recall, repairs, and probe triage

Role: Watson, recall. Phase: after the first deposition was frozen, and after Holmes and Moriarty returned. The first deposition remains unchanged at sha256 `acc2a8a29e4f8b247003ccbfbb5d387a23689fd9aaaa12dff7c5eac9a8ccb515`. Holmes sha256 `de6a68bacd0013493b6f33d7e8aaf89f538b9fc284d7dc75e2022115eb161f05`. Moriarty sha256 `e42bd6267e118155b2ca8329145bf458f63794374649b81dc7855ac0e2109689`.

Prior exposure: this recall is the same reviewer who wrote the first deposition and the later papers. Fresh-context recall was not available.

Manner: `plain: false`. Register kept brief.

## What the later evidence changed for a reader

The first deposition could not see the `read_at` windows. The trace now shows them. On this head the new fixture is 70,170 bytes, the first window returns 65,536 bytes with no newline, and the refused second read begins at offset 65,536 while 4,634 bytes remain. The faulted call returns `receipt.unreadable` and `§5`. The old 322-byte fixture still fails its second read at end of file.

A merge reviewer who runs the named suite can see the new test pass. A merge reviewer who does not run the case trace still cannot see the offsets from the test’s assertions alone. The size assertion and skip 1, together with the current `CHUNK_BYTES`, are what make the retained test a pending-read fixture on this head.

## Findings after recall

W-R-F-1, from W-F-1 and M-F-3. Table 4 omits the new test. CONFIRMED, LOW, FOLLOW_UP. A later reader of Table 4 could miss the witness. That reader is not shown taking a wrong product action on this head, and the issue asked for docs only where a behaviour change is verified. The pull request claims the reader is unchanged.

W-R-F-2, from W-F-2, H-F-1, and M-F-2. The size assertion hard-codes `64 * 1024`. CONFIRMED, LOW, FOLLOW_UP. On this head the literal matches `CHUNK_BYTES`. The later mismatch is a maintenance risk, not a present false witness.

W-R-F-3, from M-F-1. The retained test still passes when the first read is refused. CONFIRMED, LOW, FOLLOW_UP. The issue’s acceptance on this head holds because the executed fixture, with skip 1 and the current reader, injects the failure while record bytes remain. The retained oracle does not itself record that observation.

No REQUIRED_REPAIR. The adverse-consequence rule is not met for these three: none violates a present contract on this head, none names an audience that would take a wrong action from the current witness, and none loses integrity or essential use.

## Repair menu

W-R-1. DOC. In Table 4, name `a_read_that_fails_before_a_record_is_complete_gives_none_of_its_bytes` beside the existing RD-2e tests. Audience: later reader of `core-lines.md`. Finding W-R-F-1. Scope FOLLOW_UP. Disposition FOLLOW_UP. Effort: minutes. Acceptance: Table 4 names the new test. Validation PROPOSED.

W-R-2. TEST. Replace the literal `64 * 1024` in the size assertion with `CHUNK_BYTES`, and size the pad from that constant. Audience: maintainer of `read_quarantine.rs`. Finding W-R-F-2. Scope FOLLOW_UP. Disposition FOLLOW_UP. Effort: minutes. Acceptance: a deliberate increase of the compared constant fails the size assertion until the fixture grows. Validation PROPOSED.

W-R-3. TEST. Make the retained witness observe that unread record bytes remain when the read is refused: for example, assert skip 1 against a recording port, or fail the test if the refused call is the first `read_at`. Audience: maintainer and merge reviewer. Finding W-R-F-3. Scope FOLLOW_UP. Disposition FOLLOW_UP. Effort: under an hour. Acceptance: the skip-0 mutant fails, and a short fixture still fails. Validation PROPOSED. This would strengthen the oracle; it is not required for the present head, whose trace already shows the pending read.

Nothing to do before a human merge decision, for the audiences of this case, beyond reading the follow-ups. The merge reviewer can treat the executed witness as holding on this head.

## Probe triage

W-P-1. Named suite run. Destination ARCHIVE as case evidence. The maintained suite already exists.

W-P-2. `read_at` trace. Destination ARCHIVE. It is the observation that the pending-bytes condition held on this head. Promoting it is optional and belongs with W-R-3, not with this decision.

W-P-3. Mutant `pending-read-short-fixture`. Destination ARCHIVE as mutation calibration. KILLED.

W-P-4. Mutant `pending-read-swallow-port-error`. Destination ARCHIVE as mutation calibration. KILLED, with the corrected diagnostic.

W-P-5. First skip-0 trial on a shared target directory. Destination ARCHIVE as a faulty probe. Its FAILED result is withdrawn.

W-P-6. Clean skip-0 mutant re-runs. Destination ARCHIVE as oracle-limit evidence. The test passed; that is the finding, not a product regression.

W-P-7. Skip-0 reader probe on the unpatched export. Destination ARCHIVE. It shows the reader still refuses a first-read failure.

W-P-8. Official `run_mutant.py` attempts. Destination ARCHIVE as BLOCKED setup, not as product evidence.

> I can follow the change, and I can see the second read now. I would keep the three follow-ups in view. I would not hold the merge decision for them.
