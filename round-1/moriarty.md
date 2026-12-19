# Moriarty — falsification

Role: Moriarty. Phase: sequential labeled pass after Watson’s first deposition and Holmes’s verification were frozen. This pass did not treat those papers as instructions. The same reviewer wrote them. Fresh context was not available.

Manner: `plain: false`. Register kept brief.

## Execution basis

Inspected and ran against head `2cea068f2a2b596b7f66772272c61f563463b81c`. The subject worktree `$TMPDIR/…` was not edited. Probes ran in a case-owned export at `$TMPDIR/…`, whose `read_quarantine.rs` digest matches the sealed test file `9e72fad02a8f2bc3dba9bc23d55e76043f25b8ca2302049250835f733784a4ca`.

Toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, with the rustup toolchain first on `PATH`. Scratch is not a sandbox. Network was unused by the cargo commands. Continuation re-runs on 2026-12-19T09:48Z–09:49Z repeated the suite, the `read_at` trace, the skip-0 reader probe, and the three named mutants on fresh `CARGO_TARGET_DIR`s.

`scripts/run_mutant.py` was BLOCKED: the archive contains LICENSE/NOTICE symlinks (`evidence/moriarty/mutants/*/run/result.json`). Manual fair copies under `evidence/moriarty/mutants/*/fair/tree` were used instead. Those copies are investigative scratch, not a claim that the official runner completed.

## Attempts

### M-A-1. Named suite on the sealed head

Hypothesis: the pull request’s claimed 46-test pass is false, or the new witness fails.  
Contract: `cargo test -p parley-vous-core --test read_quarantine --locked`.  
Method: run that command in the export.  
Oracle: exit 0 and both `a_read_that_fails_before_a_record_is_complete_gives_none_of_its_bytes` and `a_file_that_fails_after_a_good_chunk_is_an_error_and_gives_none_of_its_lines` reported `ok`.  
Outcome: NOT_REPRODUCED. Continuation: `evidence/moriarty/rerun-continuation/suite/stdout.txt` sha256 `eba16bf2ce484125ab47e4b270f4871195649046854000b507d7218838e7d784`, 46 passed, exit 0. Earlier run `evidence/moriarty/suite.stdout` sha256 `38a1f0c0b3cc4f42170ad3fcd59de60d8bd7b967a6d55620356b12a9485286ac` agrees.  
Limit: this suite does not log `read_at` offsets.

### M-A-2. `read_at` trace of the new fixture and of the old short fixture

Hypothesis: the new test still fails only an end-of-file probe, or the first window already contains the newline.  
Contract: issue 461, failure before all record bytes are consumed; reader contract that a partway `read_at` failure returns none of the file’s lines.  
Method: case-only test `baker_trace_pending_read.rs` wrapping `MemoryFilesystem`.  
Oracle: on the faulted new fixture, a successful first window of 65,536 bytes with no newline, then a refused read at offset 65,536, then `receipt.unreadable` and `§5`. On the old fixture, file length 322 and a refused second read at offset 322.  
Outcome: NOT_REPRODUCED for the accusation. Continuation trace stdout sha256 `8f3b3263b6f7ef23e4c9d3d1422c86047842b29d37fd1cf0d27587f75c8d665b`:

- `CHUNK_BYTES=65536`
- `file_len=70170`
- `newline_in_first_chunk=false`
- unfaulted reads: offset 0 len 65,536; offset 65,536 len 4,634; offset 70,170 len 0; one record
- faulted reads: offset 0 ok 65,536; offset 65,536 err Other
- `faulted_code=receipt.unreadable`, `faulted_section=§5`
- old fixture: first read returns all 322 bytes; second read at offset 322 is refused

Limit: the trace is a case probe, not a maintained test. It establishes this head and this fixture, not every future chunk size.

### M-A-3. Mutant `pending-read-short-fixture`

Hypothesis: the new test still passes on a file that fits in one chunk, restoring the old end-of-file gap.  
Patch sha256 `83a5e699155d4ede71dd537d05ef710d2619cd0e778d83e99559a76fd01fa0ee` (`pad` 70_000 → 100).  
`expected_red`: `the file must cross one 64 KiB read, so the refused read still holds record bytes`.  
Outcome: CONFIRMED_FINDING against the mutant, not against the head. Continuation stderr sha256 `7883ff7b0965ab531875d247383172fd9ed3ff006eb4099c448fe930cdec9d2e`, exit 101, panic at the size assertion. Reviewer records KILLED.  
Limit: mutation calibration, not a historical reproduction of the old 322-byte fixture.

### M-A-4. Mutant `pending-read-swallow-port-error`

Hypothesis: a reader that treats a failed `read_at` as end of file would still pass the new test.  
Patch sha256 `2314db42c06789af0cba675bcc1e794b3b19216b8185ad97d4c65f70e9606e68` (`?` → `Err(_) => break` in `read_lines_chunked`).  
Recorded `expected_red` was the helper text `not an unreadable file`.  
Outcome: CONFIRMED_FINDING against the mutant. Continuation stderr sha256 `b90e62a4fade52527eb56b9b510c278dc5b89e6e7f009e45f16a6a65bbf79bb7`, exit 101. The panic is `unwrap_err()` on `Ok(FileRead { lines: 0, records: [], defects: [Unterminated …] })`. The helper string did not appear because `unwrap_err` fires first. The diagnostic is still that the mutated reader returned a successful `FileRead` instead of refusing. Reviewer records KILLED, with that correction of `expected_red`.  
Limit: the swallow path returns the first window as an unterminated fragment. It does not prove every possible silent-success reader.

### M-A-5. Mutant `pending-read-refuse-first-read`

Hypothesis: the test’s own assertions require that some record byte was already returned before the refused read.  
Patch sha256 `9b06cbc9adf09cbd9f0108f83962f9a1fc2d012c010a827fa9c8da1e14929853` (skip 1 → 0).  
Outcome: the hypothesis is REFUTED as a property of the test oracle. Continuation stdout sha256 `4640fad35ede97b5ea2fb686f13205a7ad2a3707a0faff02ad531ab761865a66`, exit 0, test `ok`. A first-read refusal still satisfies the test.

Faulty earlier trial: the first skip-0 run used shared `scratch/mutant-target` after the swallow mutant and FAILED with `unwrap_err` on an empty `Ok(FileRead)`. That FAILED result is a contaminated probe, archived at `evidence/moriarty/mutants/pending-read-refuse-first-read/fair/`. It is not diagnostic of the skip-0 patch. Clean re-runs on fresh targets passed.

Finding: M-F-1.

### M-A-6. Skip-0 refuse on the unpatched reader

Hypothesis: refusing the first read is a product defect, or a skip-0 injection after a prior successful read is not refused.  
Method: case-only test `baker_skip0_after_prior_read.rs` on the unpatched export.  
Outcome: NOT_REPRODUCED. Continuation stdout sha256 `6216393e7da7b1378f281f3f84d3e1e24d23f18c68ecea4f994e26d11b1c8108`: skip 0 without a prior read, skip 0 after a prior successful read, and skip 1 after a prior successful read all returned `Err Unreadable` / `receipt.unreadable` / `§5` / `Other`.  
Limit: three injections, one fixture.

### M-A-7. Source attack on the size assertion

Hypothesis: the test’s size check can stay green after `CHUNK_BYTES` rises above the fixture length.  
Method: SOURCE. The assertion is `line.len() + 1 > 64 * 1024`. `CHUNK_BYTES` is `64 * 1024` on this head.  
Outcome: NOT_REPRODUCED on this head. The later condition is INFERENCE, recorded as M-F-2.

### M-A-8. Table 4 omission

Hypothesis: Table 4 still names every RD-2e core test, including the new witness.  
Method: SOURCE of `docs/topics/parley-read/core-lines.md` line 87.  
Outcome: CONFIRMED that the new test is unnamed. Finding M-F-3.

## Findings

M-F-1. The retained test’s assertions do not themselves observe that a record byte was consumed before the refused read. Changing skip 1 to skip 0 leaves the test green. Trigger: a later edit that refuses the first `read_at`, or a reader whose first window already holds the whole file while the size assertion still uses the literal 64 KiB. Affected audience: a maintainer who treats a green test as proof that unread record bytes remained. Consequence: the retained CI witness can pass without observing the pending-bytes condition. On this head, M-A-2 shows that skip 1 does refuse the second read while 4,634 bytes remain. Severity LOW: the present head still exercises the pending read; the impairment is the witness’s self-contained discrimination. Origin INTRODUCED by the new test. Disposition candidate FOLLOW_UP.

M-F-2. The size assertion hard-codes `64 * 1024` rather than `CHUNK_BYTES`. On this head the literal equals `CHUNK_BYTES`, and M-A-2 shows a 65,536-byte first window. A later increase of `CHUNK_BYTES` above 70,170 could restore an end-of-file probe while the size assertion stayed true. Severity LOW. FOLLOW_UP.

M-F-3. Table 4 still maps RD-2e to `rd_2e_…` and “a read that fails after its first chunk,” and does not name the new test. A later reader of that table could miss the pending-bytes witness. The pull request claims no reader change. Severity LOW. FOLLOW_UP.

No CRITICAL, HIGH, or MODERATE product defect was reproduced on this head.

## Stateful coverage

The changed code is a saved-evidence reader test. Saved positive evidence then a newer refusal was EXERCISED: the unfaulted read returns one record, then the refused read returns `receipt.unreadable` and no `FileRead`. Polling, identity/readiness, and CLI recovery are INAPPLICABLE to this test-only change. Repository conventions: local cargo suite EXECUTED; GitHub `cargo` SUCCESS is REPORTED.

## Limits

Untried: TypeScript and Python readers; a real permission-denied file rather than `MemoryFilesystem`; chunk sizes other than the current `CHUNK_BYTES`; directory-level loading. CI remains REPORTED. The official mutant runner remains BLOCKED on archive symlinks.

> The second read was refused while the record was still unfinished. The test, left to its own assertions, would also have applauded a refusal that happened before the first byte.
