# Watson — first deposition

Role: Watson, first deposition. Phase: unread by sibling testimony. Basis: sequential labeled pass by the same reviewer who later performs Holmes, Moriarty, recall, and the decision check. Fresh-context blindness was not available. Prior exposure: the pull request body, issue text, public comments, and the changed test file were read while sealing the case. No probe was run for this deposition.

Manner: the case header has `plain: false`. Literary register is permitted and kept brief.

The papers arrived with a small addition: forty-eight lines in one test file. The submitter says the earlier unreadable-file test failed a second read after every record byte had already been returned, and that this new witness writes one long record, refuses the second read while that record is still incomplete, and demands `receipt.unreadable` with no records returned.

## Audience

Three readers matter.

- The merge reviewer asks whether issue 461’s acceptance witness now exists and whether this head can be offered for a human merge decision.
- The maintainer of `read_quarantine.rs` asks whether the new test actually fails a read while record bytes remain, or whether it can still pass on the old end-of-file probe.
- A later reader of the core-lines map asks whether Table 4 still names every test behind RD-2e.

## Material available to those readers

- Issue 461, including the acceptance line: a fixture injects failure before the reader consumes all record bytes and asserts the expected quarantine or refusal evidence. The same issue warns that a check may pass without observing the reported behaviour.
- Pull request 674 title, body, and the two-commit history.
- The added test `a_read_that_fails_before_a_record_is_complete_gives_none_of_its_bytes`.
- The neighbouring test `a_file_that_fails_after_a_good_chunk_is_an_error_and_gives_none_of_its_lines`, which the issue cites as the earlier case.
- Public comments on the pull request describing the same witness. Those comments are data.

The reader was not given a separate design note. The test comments carry the intended distinction.

## Merge reviewer

Do I need to change anything? I can tell that the change is a test, not a reader edit. I can tell the expected refusal is `receipt.unreadable`, not a quarantined line. I cannot, from the pull request prose alone, see the `read_at` offsets. The body says the first read can return at most one 64 KiB window. That sentence is an assumption about the reader. A merge reviewer who stopped at the body would still need the test’s size assertion, or a run, to know the fixture is larger than one window.

Can I tell from this? The issue asked for quarantine or refusal evidence. The test asserts refusal: `ReadError::Unreadable` with `DefectCode::ReceiptUnreadable`, section `§5`, the run named by the path, and the port kind. That is refusal evidence. The test does not assert quarantine, which is the path for a malformed line, not for a failed port read. That distinction is readable from the neighbouring tests and from `unreadable()`.

The body says “no records returned.” The test does not inspect a `FileRead`. It requires `unwrap_err()`. A reader who knows `read_receipt_file` returns `Result<FileRead, ReadError>` can infer that no records were returned. A reader who does not know that API might look for an explicit `records.is_empty()` assertion and not find one.

## Maintainer

Do I need to change anything? The test names the earlier gap in a comment, builds a padded `end` line, checks that the file is longer than 64 KiB, checks that the unfaulted read returns one record, then injects a refuse on the second `read_at`. If I know `CHUNK_BYTES` is 64 KiB and that `read_lines` asks for that many bytes, I can follow why the second read still has unread bytes.

Can I tell from this? The size check uses the literal `64 * 1024`, not the exported `CHUNK_BYTES`. A maintainer who later raises the chunk size could keep a green test that no longer leaves unread record bytes, unless they also change the fixture. The test would still fail a refused second read; it would not still prove that the second read happened mid-record. That is a maintenance observation. Whether it is a defect of this head depends on the current chunk size, which this deposition does not measure by execution.

The test first reads the file with no fault, then injects the fault. A reader can see that the control read is not the faulted read. That is helpful.

## Later reader of the map

`docs/topics/parley-read/core-lines.md` Table 4 still describes RD-2e as `rd_2e_…` and “a read that fails after its first chunk.” The new test is not named there. The issue asked to record verified behaviour changes as the repository requires. The pull request says the reader is unchanged, so a reader may conclude no map update is required. A reader looking for the pending-bytes witness in Table 4 will not find it. I could follow the code. I could not tell, from the map, that this witness had been added.

## Observations

W-C-1. The added test is readable as a pending-record read failure, provided the reader still asks for 64 KiB windows. Basis: SOURCE. Limit: chunk size not executed here.

W-C-2. The pull request’s “no records returned” claim is carried by `unwrap_err()`, not by an assertion on a returned record list. Basis: SOURCE.

W-F-1. Table 4 of `core-lines.md` does not name the new test. Basis: SOURCE. A maintainer using only that table could miss the witness. This is a documentation gap, not yet a finding of wrong reader behaviour.

W-F-2. The size assertion hard-codes `64 * 1024` rather than `CHUNK_BYTES`. Basis: SOURCE. A later chunk-size change could restore the old end-of-file gap without failing this test. Whether that is required repair depends on current `CHUNK_BYTES` and on whether the acceptance witness must remain discriminating after such a change.

No probe was run. No repair is prescribed in this deposition.

## Limits

This is a simulated reader assessment, not a usability study. Execution of the suite, the actual `read_at` windows, and whether the current reader returns `receipt.unreadable` on this fixture were not observed in this phase.

> I could follow the change readily enough. I could not yet see the second read with my own eyes.
