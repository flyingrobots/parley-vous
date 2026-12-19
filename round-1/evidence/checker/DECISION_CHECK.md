# Decision check

Reviewer basis: SEQUENTIAL_SELF_CHECK. Prior exposure: this checker wrote the first Watson deposition, Holmes, Moriarty, and Watson recall. Author overlap: none. Fresh checker was not available.

Draft examined: `$TMPDIR/…` from `case.json` digest `e89976cce3e0b93638903505a389703c26dc5c203636037dc739d2a663449bf8`. Exact draft decision: READY.

## Decision obligations

O-1. Issue 461 acceptance: a fixture injects failure before the reader consumes all record bytes and asserts quarantine or refusal evidence. HOLDS. Reopened `crates/parley-vous-core/tests/read_quarantine.rs` lines 238–283 at the sealed head: the fixture pads one record, asserts length greater than 64 KiB, injects skip 1, and requires `unwrap_err`, `ReceiptUnreadable`, run/file/`§5`, and `FsErrorKind::Other`. Reopened continuation trace stdout: file_len 70170, newline_in_first_chunk false, faulted first read offset 0 ok_len 65536, faulted second read offset 65536 err Other, faulted_code receipt.unreadable, section §5. The old short fixture still fails its second read at offset 322 after returning all 322 bytes.

O-2. Issue definition of done: retained disposition and passing acceptance witness. HOLDS for this head. The named suite continuation stdout ends `46 passed` with the new test `ok`. The original finding’s disposition is the added witness. Original review-thread state is out of scope.

O-3. Issue risk: a check may pass without observing the reported behaviour; require a distinguishing witness. HOLDS for this head, with a remaining follow-up. The reported gap was a second-read failure after every record byte had already been returned. The short-fixture mutant fails the size assertion. The trace distinguishes the new fixture from that gap. F-3 records that the retained assertions alone would also pass a first-read refusal. That is an oracle limit, not a present failure of the committed skip-1 fixture.

O-4. Pull request claim: test-only change; one record longer than 64 KiB; refused second read while the record is incomplete; `receipt.unreadable` with no records returned; reader unchanged. HOLDS. Reopened `evidence/sealed/pr.diff`: only `read_quarantine.rs`. Trace shows no `FileRead` on the faulted call. Suite includes the old short-file test still passing.

O-5. No required repair remains. HOLDS. No CRITICAL or HIGH finding. F-1, F-2 and F-3 are CONFIRMED LOW FOLLOW_UP. None meets the adverse-consequence rule for REQUIRED_REPAIR on this head.

O-6. Subject identity. HOLDS at check time: worktree HEAD `2cea068f2a2b596b7f66772272c61f563463b81c`, porcelain empty; live PR head the same.

## Material reassurances

R-1. “On this head the reader already refuses that read.” HOLDS for the examined fixture. Trace and suite. Not a universal claim about every filesystem.

R-2. “No records returned.” HOLDS as `unwrap_err` on `Result<FileRead, ReadError>`, confirmed by the trace’s error path. The test does not inspect a returned record list.

R-3. GitHub cargo SUCCESS. HOLDS only as REPORTED. Local suite is EXECUTED.

## Required repairs

None. Check of absence HOLDS.

## Probe dispositions

P-1 through P-8. HOLDS. Each is ARCHIVE with a stated reason. No maintained-test destination is claimed as validated graduation. Faulty skip-0 trial is archived under E-1. Official runner BLOCKED is archived, not treated as a product pass.

## Findings

F-1 HOLDS as CONFIRMED LOW FOLLOW_UP. Table 4 line 87 reopened.

F-2 HOLDS as CONFIRMED LOW FOLLOW_UP. Literal `64 * 1024` reopened; trace shows CHUNK_BYTES 65536.

F-3 HOLDS as CONFIRMED LOW FOLLOW_UP. Skip-0 continuation stdout reopened: test ok. Trace reopened: committed skip 1 still refuses the second read mid-record.

## Coverage matrix

HOLDS as recorded. Saved-positive then refusal EXERCISED. Polling, identity, and CLI INAPPLICABLE. Repository conventions: local suite EXECUTED; whole-repository `bun test` not re-run, disclosed.

## Draft decision

READY against the recorded acceptance criteria. Path to READY is empty. Follow-ups remain visible. Coverage limits remain: sequential self-check; no fresh investigator contexts; mutant runner BLOCKED; TypeScript and Python readers unexamined; CI REPORTED.

Sampling of remaining SUPPORTED claims was not assigned.

## Recommendation

Issue as drafted. Recheck if the head or the record changes.

Incomplete checks: none decision-critical within the examined scope. The sequential basis is disclosed and does not by itself withhold READY.
