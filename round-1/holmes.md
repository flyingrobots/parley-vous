# Holmes — verification

Role: Holmes. Phase: sequential labeled pass after Watson’s first deposition was frozen. This pass did not read Watson’s findings as instructions; the same reviewer wrote both. Fresh context was not available.

Manner: `plain: false`. Register kept brief.

## Reading basis

Inspected at head `2cea068f2a2b596b7f66772272c61f563463b81c`:

- `crates/parley-vous-core/tests/read_quarantine.rs` (the added test and the earlier unreadable-file tests)
- `crates/parley-vous-core/src/read/lines.rs` (`CHUNK_BYTES`, `read_lines_chunked`)
- `crates/parley-vous-core/src/read/file.rs` (`read_receipt_file`, `ReadError::Unreadable`)
- `crates/parley-vous-core/src/memory/fault.rs` and `filesystem.rs` (`inject` skip)
- `crates/parley-vous-core/src/memory/filesystem/operations.rs` (`read_at`)
- `crates/parley-vous-core/tests/read_common/mod.rs` (`ok_end`)
- `docs/topics/parley-read/core-lines.md`
- issue 461 and pull request 674 body
- the pull request diff against merge-base `0507d440ae680ef42aba9169544f0288f15a2a97`

No command was executed in this Holmes pass. Historical CI success is REPORTED from GitHub check metadata, not re-observed here.

## Claims

H-C-1. The pull request changes only `crates/parley-vous-core/tests/read_quarantine.rs`, adding 48 lines and deleting none.  
Assessment: SUPPORTED. Basis: SOURCE. Evidence: `git diff 0507d440ae680ef42aba9169544f0288f15a2a97...2cea068f2a2b596b7f66772272c61f563463b81c`.

H-C-2. The reader sources `lines.rs` and `file.rs` are unchanged by this pull request.  
Assessment: SUPPORTED. Basis: SOURCE. The diff names one test file.

H-C-3. `read_receipt_file` reads through `read_lines`, which calls `read_lines_chunked` with `CHUNK_BYTES`. `CHUNK_BYTES` is `64 * 1024`.  
Assessment: SUPPORTED. Basis: SOURCE. `lines.rs` lines 15, 106–107; `file.rs` line 719.

H-C-4. `read_lines_chunked` asks `read_at` at offset 0 for `chunk` bytes, then continues from the returned length until a read returns no bytes. The first failing `read_at` returns the port error; lines already buffered are not returned.  
Assessment: SUPPORTED. Basis: SOURCE. `lines.rs` lines 115–131.

H-C-5. The added test writes one newline-terminated line of 70,169 bytes plus newline, total 70,170 bytes. That is longer than 65,536. The first 65,536 bytes contain no newline. 4,634 bytes remain after a full first window.  
Assessment: SUPPORTED. Basis: SOURCE of the fixture construction and independent length arithmetic recorded in `evidence/sealed`. Limit: arithmetic is not a `read_at` trace.

H-C-6. The added test injects `Fault::Refuse` on `Op::ReadAt` for that path with skip 1, so the first matching `read_at` of the faulted call is let through and the second matching `read_at` is refused.  
Assessment: SUPPORTED. Basis: SOURCE. Test inject arguments; `Faults::meet` decrements skip before refusing.

H-C-7. `read_receipt_file` does not call `read_at` before `read_lines`. Path normalisation uses the environment, not a file read.  
Assessment: SUPPORTED. Basis: SOURCE. `file.rs` `read_file_for`.

H-C-8. On a partway port failure, `read_receipt_file` returns `Err(ReadError::Unreadable)` with `receipt.unreadable`, section `§5`, and the run named by a receipt path. It does not return a `FileRead`.  
Assessment: SUPPORTED. Basis: SOURCE. `file.rs` lines 707–722.

H-C-9. The added test, if it reaches its assertions, requires `unwrap_err()`, `ReceiptUnreadable`, run/file/section, and `FsErrorKind::Other`. That is refusal evidence. It does not assert a quarantine defect.  
Assessment: SUPPORTED. Basis: SOURCE.

H-C-10. Issue 461 accepts quarantine or refusal evidence. Refusal is the documented outcome of an unreadable receipt file.  
Assessment: SUPPORTED. Basis: SOURCE. Issue acceptance; `core-lines.md` “A file that cannot be read at all is not an empty file.”

H-C-11. The earlier test `a_file_that_fails_after_a_good_chunk_is_an_error_and_gives_none_of_its_lines` writes two short `end` lines, total 322 bytes, and injects the same skip-1 refuse. That file fits in one 64 KiB window, so its second `read_at` is the empty end-of-file probe.  
Assessment: SUPPORTED. Basis: SOURCE of the fixture and `ok_end` text. This is the gap issue 461 records.

H-C-12. The added test first reads the same file with no fault and requires one record, so the padded line is a record the unfaulted reader accepts.  
Assessment: SUPPORTED as a source claim about the assertion. Whether that assertion currently passes is for execution.

H-C-13. The pull request body claims `cargo test -p parley-vous-core --test read_quarantine --locked` passed 46 tests on this head.  
Assessment: UNRESOLVED in this pass. Basis: NONE for execution. GitHub `cargo` check SUCCESS is REPORTED and is not a local re-run.

H-C-14. The added test hard-codes `64 * 1024` rather than `CHUNK_BYTES`. `CHUNK_BYTES` is public on `parley_vous_core::read`.  
Assessment: SUPPORTED. Basis: SOURCE. On this head the literal equals `CHUNK_BYTES`. A later change of `CHUNK_BYTES` without a matching fixture change is a future condition, not a present mismatch.

H-C-15. `core-lines.md` Table 4 still maps RD-2e to `rd_2e_…` and “a read that fails after its first chunk,” and does not name the new test.  
Assessment: SUPPORTED. Basis: SOURCE.

H-C-16. The issue definition of done requires a retained disposition of the original finding and a passing acceptance witness. The issue also places “changes to original review-thread state” out of scope.  
Assessment: SUPPORTED as a statement of the issue text. Whether the witness passes is H-C-13.

## Findings and omissions

No product finding is confirmed in this pass. Two observations remain for adjudication after execution:

- H-F-1 (observation, not yet a finding). The size assertion uses a literal equal to the current chunk size. If execution shows the current reader requests 64 KiB, the present witness can still leave unread bytes. The literal is a later-maintenance risk.
- H-F-2 (observation). Table 4 omits the new test. The issue required docs only for verified behaviour changes. The pull request claims no reader change.

The `read_receipt_file` rustdoc that says a file that cannot be read “is not an error but a defect of the result” contradicts the `Result` API. That text is outside this diff and is not this pull request’s claim.

## Coverage limits

This pass did not run tests, did not trace `read_at`, and did not apply mutants. CI results remain REPORTED.

## Next checks

Execute the named suite. Trace `read_at` windows on the new fixture with the fault installed. Show that a short fixture fails the new size assertion. Show that a reader which returns buffered bytes after a partway failure fails the new test.

> The count of bytes is correct. Whether the second read still holds those bytes is a question for the port, not for the comment.
