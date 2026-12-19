# Moriarty testimony

Phase: initial inquiry. Plain voice. Role: Moriarty.

## Execution basis

Scratch copies lived under `$TMPDIR/…`. The subject worktree was not modified. `scripts/run_mutant.py` was BLOCKED because the archive contains `LICENSE` and `NOTICE` symlinks. The same patches were then applied by hand in `git archive` copies and run with cargo. That manual path is EXECUTED, with weaker isolation than the runner. No network was required for the cargo trials. `CARGO_TARGET_DIR` was outside the subject.

Dump probe: a scratch copy of the suite printed each harness outcome. DUMP_EXIT 0. Evidence: `evidence/moriarty/dump.stdout`.

## Attempts

M-A-1. Hypothesis: recorder bytes can be mixed into simulated child stdout without the suite failing. Contract: issue 629 isolation; RFC 0002 §3. Method: mutant `isolation-mix-recorder-into-child-stdout`, patch sha256 `457960cb784b013c5478b5a9d6764c696cfab0eb3db031422da5a0de052b5ffc`, which copies recorder stdout into the child stdout buffer. Command: `cargo test -p parley-vous-core --test wrapper_recorder --locked --offline -- --nocapture`. Oracle: failure naming recorder bytes in child stdout. Outcome: CONFIRMED_FINDING against the mutant, not against the candidate. The suite failed. `healthy_child_exit_0...` panicked with `recorder bytes entered child stdout`. The lifecycle test also failed its marker equality. Limit: the candidate harness never performs that copy. The isolation checks detect mixing once the harness puts recorder bytes on the child buffer. They do not create a child.

M-A-2. Hypothesis: the child-exit-3 test would stay green if the harness reported outer exit 2. Contract: issue 629 scope that the outer wrapper returns 3. Method: mutant `child-exit-3-outer-exit-set-to-2`, patch sha256 `34f4d1b4616d41b4fbce1cc824248903a7a13462a8b255fc578b272fa0d3175c`. Outcome: the suite failed. Assertion `left: Some(2) right: Some(3)` with message `the outer wrapper returns the child's code`. This shows the test checks the harness field. It does not show that a wrapper process returned 3. The dump of the unmutated harness shows `outer_exit=Some(3)` on that path, matching the constant in `child_exit_3`.

M-A-3. Hypothesis: the child-exit-3 test would stay green if the harness closed with `end(0)` instead of `end(2)`. Contract: end status 2 after child exit 3. Method: mutant `child-exit-3-end-status-0`, patch sha256 `b0ed4c91518da3ad19b86b19721b05bda8d5e0a01c93e9d60bc96cfd6a8827fb`. Outcome: the suite failed. The observed panic was `harness.rs:362:56: called Option::unwrap() on a None value`. Expected red was an end-status assertion. The suite did not stay green. The panic is diagnostic that `end(0)` did not yield a usable status on that path. It is not the named `end.status` assertion. I record the mutant as failed; I do not treat the panic text as the status oracle.

M-A-4. Hypothesis: the metadata test would fail if the writer left the secret in `note`. Contract: WR-5 and spec redaction. Method: source inspection of the oracle plus the dump. Outcome: NOT_REPRODUCED as a current leak. Dump shows `"note":"[redacted]"` and redaction events at `/note` and `/request/args/0/value`. Source inspection shows the test would still pass if `note` were omitted, because it only asserts the secret is absent. That is an oracle weakness, not a demonstrated leak.

M-A-5. Hypothesis: `Adapter` can already bind dedicated non-stdio sinks. Contract: issue 629 risk; R0-4. Method: source inspection of constructors and `NativeStreams::write`. Outcome: NOT_REPRODUCED. No constructor accepts another `Streams`. Protocol writes go to process stdout and stderr. The gap is real.

M-A-6. Hypothesis: the writer rewrites child code 3 into end status 3, or writes protocol end status 3. Contract: spec §3.2 and §3.4; RFC 0002 §4. Method: dump of child-exit-3 and of `protocol_end_status_3`. Outcome: NOT_REPRODUCED. Child-exit-3 receipt has termination code 3 and end status 2. `end(3)` was refused (`reserved_status_3_refused=true`) and the later end carried status 0.

M-A-7. Hypothesis: a close failure after `end` amends the written end. Contract: spec §3.3. Method: dump of post-end close failure. Outcome: NOT_REPRODUCED. Written end status stayed 0; recorder status was 4; `after_end_write_refused=true`.

## Findings

M-F-1. CONFIRMED oracle weakness on WR-5b, same mechanism as a metadata check that does not require the field or `[redacted]`. Conditional impact: a later writer regression that drops `note` would not fail that test. Severity LOW. Basis: SOURCE and EXECUTED dump.

M-F-2. CONFIRMED documentation and assertion language treat harness-assigned outer exit as an observed wrapper return. Conditional impact: R0-4 could over-read the exit split as process-level proof. Severity LOW, because the page says the wrapper is simulated. Basis: SOURCE of harness `finish` and the living texts; EXECUTED dump and outer-exit mutant.

M-F-3. The adapter gap is not a finding against this pull request. It is a source-real constraint correctly left unfixed.

## Faulty probes

`run_mutant.py` BLOCKED on archive symlinks. Those runner attempts did not execute the suite. The manual archive trials are the executed mutants. The first end-status patch also changed another `end(2)` call; it was replaced by the narrower patch named above. The dump apply of `scratch/dump-outcomes.patch` failed with unexpected EOF; dump tests were appended to a scratch copy instead. Those failed setups are not product results.

## Untried vectors

Real child spawn, PTY, native adapter execution with inherited stdio, `bun test`, and the full workspace cargo test were not tried in this pass. Signal termination and launch-failure rows of RFC 0002 §4 are outside the twelve cases.
