# Moriarty — falsification

Execution basis: fair copies under the case scratch directory, `CARGO_TARGET_DIR` in that scratch space, no write to the subject worktree. Host isolation is a separate directory, not a sandbox. Network was used only to download the CI Wasm artifact and to read GitHub metadata. Sequential pass; prior exposure includes the sealed sources and Watson's first deposition, not Holmes's paper.

## Attempts

M-A-1. Hypothesis: the new test would still pass if the diagnostic kept the old wording. Attacked contract: issue acceptance and the documented sentence. Method: run the named test on red commit `20eb63c191bb873c7e7f4f778475881ecde373f2`. Oracle: the test must fail and print the old sentence. Outcome: NOT_REPRODUCED as a product pass; the test failed, exit 101, with `None: no state directory: XDG_STATE_HOME is not set, empty or absolute and there is no home directory; receipts there were not looked for`. Artifacts: `evidence/moriarty/red-diagnostic.*`. Limits: one test name, one host.

M-A-2. Hypothesis: the sealed head still emits the old sentence for an absent, empty or relative setting with no home. Method: the named test on a fair copy of `23fa942b4d4c46e5934dce72ea43b0e3509ecd9d`, then an independent probe that requires the full sentence. Oracle: exact problem text. Outcome: NOT_REPRODUCED. Both passed. Probe stderr records the three cited settings and the neighbours with a home directory, `/`, and `/a/../b`. Artifacts: `evidence/moriarty/head-diagnostic.*`, `evidence/moriarty/probe-diag.*`, `evidence/moriarty/bs_probe_state_diag.rs`.

M-A-3. Hypothesis: restoring the old wording on the sealed head would leave the new test green. Mutant name: `restore-old-state-diagnostic`. Patch SHA-256 `f951e23dadce6ca514c06c8e817ef2bb4ff2cbf7386021067d6d038c3011602a`. Method: replace `not absolute` with `absolute` in a scratch copy and re-run the named test. Expected red: the old sentence. Outcome: CONFIRMED_FINDING against the mutant, not against the candidate. The test failed with the old sentence. The maintained test kills this mutant. Artifacts: `evidence/moriarty/restore-old-diagnostic.diff`, `evidence/moriarty/mutant-restore-old.*`.

M-A-4. Hypothesis: a relative setting with a home directory still raises the missing-state problem. Method: independent probe. Outcome: NOT_REPRODUCED. Problems empty; state location under `/fixture-home/u/.local/state/...`.

M-A-5. Hypothesis: the Wasm pin names some other module. Method: download `parley-vous-core-wasm` from run `50468816753` and hash it. Outcome: NOT_REPRODUCED. SHA-256 `0b6c4a8c288e37a15110e0b6bc5bbfb2031bccb7f250a66f89efba14e2ff3d77`. Artifact bytes were not retained on the evidence branch.

M-A-6. Hypothesis: every missing-state problem now uses the documented sentence. Method: non-UTF-8 `XDG_STATE_HOME`. Outcome: CONFIRMED_FINDING M-F-1. The env-error path keeps its own sentence.

M-A-7. Full `read_locate` suite on the sealed head: 37 passed. `cargo fmt -p parley-vous-core -- --check` and `cargo clippy -p parley-vous-core --tests --locked -- -D warnings` exited 0.

## Findings

M-F-1. Table 1 can be read as promising the new sentence whenever there is no home directory. The environment-error path does not use it. Same mechanism as H-F-2. CONFIRMED. EXECUTED.

M-F-2. None against the acceptance witness. The old wording is detected.

## Stateful coverage

Polling: INAPPLICABLE. No retry loop. Saved positive evidence: INAPPLICABLE. Identity/readiness: EXERCISED by M-A-2 and M-A-4 for absent, empty, relative and absolute settings. CLI and recovery commands: NOT_EXERCISED. Repository conventions: EXERCISED by fmt, clippy, the locate suite, and the reported CI jobs.

## Limits

No CLI process was run. No local Wasm rebuild. `bun test` was not run in this case. A killed mutant validates the maintained test against that one restoration, not against every weaker oracle.

The weakest hinge, the old sentence, did not survive the new test. That is a fact about this test and this wording.
