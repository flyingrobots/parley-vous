# Holmes testimony

Phase: initial inquiry. Plain voice. Role: Holmes.

## Basis and exposure

I read the sealed worktree at `f71a1db779ae6d7027b6e673ee763e71656aed3e`, issue 629, issue 631, RFC 0002 §§3–4 and §8, spec v0.3 §§3.2–3.4, the changed fixture and living pages, `crates/parley-vous/src/adapter.rs`, `crates/parley-vous/src/ports.rs`, and `crates/parley-vous-core/src/bridge/session.rs`. I also read the case's recorded gate outputs, dump probe, and three manual mutant trials. I did not modify the worktree.

This pass is sequential, not a fresh context. I had already sealed the case and read adapter source. I did not use Watson's first deposition as evidence.

Execution in this case, recorded earlier at the same head: `cargo test -p parley-vous-core --test wrapper_recorder --locked --offline` exited 0 with 12 passed; `cargo test -p parley-vous-core --locked --offline` exited 0 and included that suite; `cargo fmt --all -- --check`, clippy, `bun run check`, and `bun run typecheck` exited 0. I treat those as EXECUTED in this case. GitHub check-runs for `cargo` and `checks` on this head are REPORTED success. `bun test` and `cargo test --workspace --all-features --locked` were not run locally in this case.

## Claims

H-C-1. The wrapper-to-recorder suite runs under `cargo test -p parley-vous-core --test wrapper_recorder --locked --offline` and passes on the host. Assessment: SUPPORTED. Basis: EXECUTED. Evidence: `evidence/gates/wrapper_recorder.stdout` reports `ok. 12 passed; 0 failed`. Limit: one host, this head.

H-C-2. The lifecycle fixture asserts that simulated child stdout and stderr contain no recorder-looking bytes across start, emit, warning, error, and end. Assessment: SUPPORTED for that simulated boundary. Basis: SOURCE of `wrapper_recorder.rs` lines 125–151 and `harness.rs` `finish` plus `MemoryStreams`; EXECUTED pass of `recorder_bytes_never_enter_child_stdout_or_stderr_across_the_lifecycle`. Limit: `finish` fills child buffers with markers independently of recorder writes. The assertion checks those buffers. It does not observe a child process.

H-C-3. On the child-exit-3 path, the receipt holds `parley_runner.completed` with `termination.code` 3, a `parley-vous.error`, and `end.status` 2. Assessment: SUPPORTED. Basis: SOURCE of the test and harness; EXECUTED dump in `evidence/moriarty/dump.stdout` lines 26–45. The harness emits the completed record, the error, and `end(2)`. The writer preserves those values. Limit: the outer exit 3 is assigned by `finish(..., Some(3), ...)`, not returned by a process.

H-C-4. An invalid `parley_runner.started` missing `request` warns `output.record_invalid` and leaves recorder status 0. A mid-run stdout refusal ends with status 4. A receipt close failure after `end` leaves the written `end` at status 0 and reports recorder status 4. Assessment: SUPPORTED. Basis: SOURCE of the tests; EXECUTED dump lines 120–183.

H-C-5. The native adapter cannot bind a `Streams` implementation other than `NativeStreams`. Assessment: SUPPORTED. Basis: SOURCE. `Adapter` stores `streams: NativeStreams`. `Adapter::new` constructs `NativeStreams`. `with_callbacks` calls `new`. `wire()` returns `NativeHost` whose streams are those `NativeStreams`. `NativeStreams::write` delivers to `io::stdout()` and `io::stderr()`. No constructor takes another `Streams`. The core `Host` is generic over `S`. The pull request changes none of those adapter files.

H-C-6. The pull request records that adapter gap and does not add a constructor. Assessment: SUPPORTED. Basis: SOURCE of the living page, changelog, test-plan closer, and the pull request body and docs comment.

H-C-7. The definition of done's fixture output and confirmed-versus-gap list are posted on the pull request. Assessment: SUPPORTED. Basis: SOURCE of comments 7863382241 (`ok. 12 passed`) and 7863401341 (confirmed list and adapter gap).

H-C-8. Table 1 of the living page, the changelog entry, and test-plan WR-2/WR-3 present the outer wrapper's return as a fixture observation. Assessment: SUPPORTED as a reading of those texts. Basis: SOURCE. The living page's opening also says the suite simulates the outer wrapper and that child buffers are filled with markers. Limit: the table caption says "Writer-boundary behaviour the fixture suite observed."

H-C-9. Test-plan WR-5b says `request.args` and the metadata field contain `[redacted]` and not the secret. The named test requires `[redacted]` in args and only the absence of the secret in metadata. Assessment: SUPPORTED. Basis: SOURCE of `test-plan.md` line 28 and `wrapper_recorder.rs` lines 200–227. EXECUTED dump shows the writer did write `"note":"[redacted]"`. Limit: current writer behaviour is not the same as the oracle.

H-C-10. No shipped library or CLI behaviour changed. Assessment: SUPPORTED. Basis: SOURCE of the seven changed paths: changelog, two fixture files, and four documentation files.

## Findings

H-F-1. CONFIRMED. The living page, changelog, and test plan state that the fixture observed the outer wrapper returning 0 or 3. The harness assigns `outer_exit` in `finish`. The child-exit-3 test message says "the outer wrapper returns the child's code" while comparing that assigned field. Impact: an R0-4 reader of the confirmed table can treat a harness assignment as a writer-observed wrapper exit. Severity: LOW. The page opening already says the wrapper is simulated, and the adapter gap is stated separately. Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: partial; simulation is disclosed on the page, the assignment is not named in Table 1. Disposition proposed: FOLLOW_UP. Decision relevance: issue 629 allows a simulated wrapper; the acceptance bullet asks for recorded child code 3, a structured error, and end status 2. Those writer observations hold.

H-F-2. CONFIRMED. WR-5b's oracle is weaker than the test plan and than issue 629's edge case that a declared secret in runner metadata is redacted. The test passes if `note` is absent, because a missing field becomes JSON `null`, which does not contain the secret. Impact: a writer that dropped the metadata field would still pass WR-5b. Current dump shows the field present and redacted. Severity: LOW. Origin: INTRODUCED. Disposition proposed: FOLLOW_UP. Decision relevance: the acceptance bullets do not name metadata; the issue test plan does. Current writer output meets the stronger claim. The suite does not fully pin it.

No finding that the adapter gap is false, or that this change should have added a constructor. Issue 629's risk clause requires the gap to be surfaced rather than hacked around.

## Coverage limits

I did not run `bun test` or the full workspace cargo test locally. I did not spawn a child or PTY. I did not re-run the suite in this Holmes pass; I used the recorded executions at this head. RFC 0002 artifact filtering, project placement, and reader behaviour are outside this suite, as the living page says.
