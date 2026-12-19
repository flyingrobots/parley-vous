# Moriarty testimony

Role: Moriarty. Phase: falsification.
Reviewer basis: sequential labeled pass by the same agent. Not a fresh context.
Prior exposure: the candidate diff, Watson first deposition, and Holmes source claims were already in this context. Attacks were chosen against the acceptance contract, not against an expected READY verdict.
Plain voice: yes.

## Execution and isolation basis

Subject checkout `$TMPDIR/…` was left unchanged. Tests that import the package ran from scratch copies under `$TMPDIR/…`. Network was used to download the CI Wasm artifact and to read GitHub logs. No production state was touched. Isolation is a separate directory, not a sandbox. First probe attempt from the case directory failed to import `parley-vous/read`; that setup failure is recorded separately and is not a product result.

Candidate Wasm digest: `847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f`.
Base Wasm digest used for RED: `8451bc5b0fcd281d66dc569f01786f4398664193aad4261ec8f6f9492a6c85aa`, taken from `$TMPDIR/…` after hashing, matching the base pin.

## Attempts

### M-A-1
Hypothesis: The mixed-defect fixture fails on the sealed head.
Attacked contract: issue 466 mixed fixture; RD-122e.
Method: `bun test packages/parley-vous/test/read/exact.test.ts -t "the number warning names only the runs whose lines hold such a number"` in `$TMPDIR/…`.
Oracle: the test's own assertions.
Outcome: NOT_REPRODUCED. Exit 0; 1 pass, 0 fail.
Artifacts: `evidence/moriarty/green/fixture.stderr.txt`.
Limits: One fixture shape.

### M-A-2
Hypothesis: Surrounding RD-120 to RD-126 tests fail on the sealed head with the pinned Wasm.
Attacked contract: existing number and hold-back tests.
Method: `bun test packages/parley-vous/test/read/exact.test.ts` in `$TMPDIR/…`.
Outcome: NOT_REPRODUCED. 109 pass, 0 fail.
Artifacts: `evidence/moriarty/green/exact.stderr.txt`.

### M-A-3
Hypothesis: On the candidate, a mixed number/depth load still names the depth-held run in the number warning, or names the number-held run in the depth warning.
Attacked contract: warning run lists.
Method: `packages/parley-vous/probe-warnings.ts` case `mixed-number-and-depth` against scratch copy of head plus candidate Wasm.
Oracle: number `runs` equals the number run only; depth `runs` equals the depth run only.
Outcome: NOT_REPRODUCED. Number detail `{lines:1, runs:[01M81NYC9E28S33150VJB00001], runs_total:1}`. Depth detail `{lines:1, runs:[01M81NYC9E28S33150VJB00002], runs_total:1}`. Status 0.
Artifacts: `evidence/moriarty/probes/candidate.stdout.json`.

### M-A-4
Hypothesis: The same mixed load on the base pin still shows the original defect, so the candidate result is not an oracle that would pass on the old core.
Attacked contract: historical defect.
Method: same probe against archived base `8cb135f478d43d732103760c77714a400ac5fa15` with base Wasm.
Outcome: CONFIRMED_FINDING against the base, not against the candidate. Base number warning named both runs, `runs_total` 2, and the problem text said "1 line(s) of 2 run(s)". Base depth warning also named both runs.
Artifacts: `evidence/moriarty/probes/base.stdout.json`.
Limits: The Wasm bytes came from another worktree whose digest matched the base pin. They were not rebuilt here.

### M-A-5
Hypothesis: A depth-only load still emits a number warning, or a number-only load still emits a depth warning.
Method: probe cases `depth-only` and `number-only` on candidate and base.
Outcome: NOT_REPRODUCED on both heads. Depth-only emitted only the depth warning. Number-only emitted only the number warning.

### M-A-6
Hypothesis: A run that holds both an unrepresentable number and a depth-held line is omitted from one of the warnings.
Method: probe case `same-run-both-defects`.
Outcome: NOT_REPRODUCED. Both warnings named that one run on candidate and base.

### M-A-7
Hypothesis: Two number-held runs plus one depth-held run still mix the lists on the candidate.
Method: probe case `two-number-one-depth`.
Outcome: NOT_REPRODUCED on the candidate: number `runs` were the two number runs, `runs_total` 2; depth `runs` was the depth run only. On the base, both warnings named all three runs.

### M-A-8
Hypothesis: The maintained fixture's `toMatchObject({ runs: [depthRun] })` would still pass if extra runs were present.
Method: Bun `expect({ runs: ["a","b"] }).toMatchObject({ runs: ["a"] })`.
Outcome: NOT_REPRODUCED. Extra elements failed; exact match passed. The depth assertion in the maintained test therefore rejects the base mixed-load depth list.

### M-A-9
Hypothesis: Narrowing the depth warning's bundle filter broke the existing Rust depth-warning tests.
Method: `cargo test -p parley-vous-core --test read_budget --locked -- a_read_warns_of_lines_beyond_its_limit the_held_back_warning`.
Outcome: NOT_REPRODUCED. 3 passed.
Limits: Those tests use the exact number profile and do not emit `read.number_unrepresentable`.

### M-A-10
Hypothesis: The candidate pin does not name the Linux CI artifact of this head.
Method: download `parley-vous-core-wasm` from Actions run 50478166605 and hash it; compare with `identity.json` and the worktree module.
Outcome: NOT_REPRODUCED. All three digests are `847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f`.

### M-A-11
Hypothesis: CI did not run the named fixture.
Method: read checks job log.
Outcome: NOT_REPRODUCED as a missing run. The log contains `(pass) ... the number warning names only the runs whose lines hold such a number` and `2132 pass`. Basis of that log read: REPORTED CI output, not a re-execution of the whole CI job.

## Findings

No candidate finding was established by these attacks. The original mixed-list defect reproduced on the base and did not reproduce on the candidate under the methods above.

## Faulty probes

M-A-setup-1: running `probe-warnings.ts` from the case directory failed with `Cannot find module 'parley-vous/read'`. Outcome BLOCKED. Retracted as a product accusation. The same script later ran from scratch copies of the trees.

## Coverage matrix

| Row | Status | Reason |
| --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | Warning construction is a single pass over a completed load |
| Saved positive evidence | INAPPLICABLE | No saved receipt of a prior warning is reused as a later verdict |
| Identity, switch, or readiness decisions | EXERCISED | M-A-3, M-A-4, M-A-10: warning run identity and Wasm pin identity |
| CLI and recovery commands | NOT_EXERCISED | Native CLI uses the exact profile and does not emit the number warning; not required for the TypeScript mixed fixture |
| Repository conventions | EXERCISED | Named fixture, changelogs, living docs, and CI checks job |

Untested: 21-run truncation, escaped run spellings on a number line, mixed defects on a history segment, Python/wasmtime suites, full local `bun test`.

## Limits

Finite fixtures do not prove every load shape. Native exact-profile reads were not executed. wasm-tools and wasmtime were absent from PATH.
