No finding requires a repair before a human merge decision on this head.

> *Watson laid the map of tests upon the table.* “Table 4 still names the older unreadable-file witnesses,” *he said.* “A later reader who trusted that table alone would not learn that the pending-record test had been added.”

**F-1 LOW FOLLOW_UP.** `docs/topics/parley-read/core-lines.md` Table 4 still maps RD-2e to `rd_2e_…` and “a read that fails after its first chunk.” It does not name `a_read_that_fails_before_a_record_is_complete_gives_none_of_its_bytes`. Proposed follow-up: name the new test in that row. This does not withhold READY: the pull request claims no reader change, and the issue asked for docs only where a behaviour change is verified.

> *Holmes counted the window.* “The assertion asks whether the file exceeds sixty-four kibibytes,” *he said.* “On this head that number is the reader’s chunk. The count is correct. A later change of the chunk would be a different examination.”

**F-2 LOW FOLLOW_UP.** The size assertion hard-codes `64 * 1024` rather than `CHUNK_BYTES`. On this head the literal equals `CHUNK_BYTES`, and the trace shows a 65,536-byte first window. Proposed follow-up: compare against `CHUNK_BYTES` and size the pad from that constant.

> *Moriarty altered one figure in the injection.* “Let the first read be refused,” *he said.* “The test still passed. The committed fixture uses the second read. The assertions, left alone, do not record that distinction.”

**F-3 LOW FOLLOW_UP.** Mutant `pending-read-refuse-first-read` changes skip 1 to skip 0 and the test still passes. The retained assertions do not themselves observe that a record byte was consumed before the refused read. On this head the executed trace shows the committed skip-1 fixture refuses the second read at offset 65,536 while 4,634 bytes remain, and the call returns `receipt.unreadable` §5. Proposed follow-up: make the retained witness observe that unread record bytes remain.

## Checks

- Local `cargo test -p parley-vous-core --test read_quarantine --locked`: EXECUTED, 46 passed, including the new witness and the earlier short-file case.
- Case `read_at` trace: EXECUTED. New fixture 70,170 bytes; first window 65,536 with no newline; refused second read at offset 65,536; `receipt.unreadable` §5. Old fixture 322 bytes; second read at offset 322.
- Mutant `pending-read-short-fixture`: KILLED by the size assertion.
- Mutant `pending-read-swallow-port-error`: KILLED; the mutated reader returned `Ok` with an unterminated fragment.
- Mutant `pending-read-refuse-first-read`: PASSED; recorded as F-3, not as a product regression. An earlier FAILED trial on a shared target directory is withdrawn as a contaminated probe.
- GitHub `cargo` check: REPORTED SUCCESS.
- Official `run_mutant.py`: BLOCKED on archive symlinks; manual fair copies were used.
- Fresh investigator contexts: not available; sequential labeled passes and a sequential self-check.
- TypeScript and Python readers, and whole-repository `bun test`: not re-run in this case.

Decision: **READY**. Valid only for head `2cea068f2a2b596b7f66772272c61f563463b81c`, the recorded artifacts, environment, and examined scope. Reassess affected claims when these change. Merging remains with the reviewer or code owner after all other requirements are met.
