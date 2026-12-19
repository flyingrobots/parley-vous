# Moriarty testimony — bs-pr675-2026-12-19

A claimed round-trip is only as strong as the writer it names and the oracle that watches it. This inquiry attacked the issue outcome, the acceptance test, the documented run path, and the identity-workspace copy, at the sealed head.

## Basis

| Item | Value |
| --- | --- |
| Case | `bs-pr675-2026-12-19` |
| Role | Moriarty, initial inquiry |
| Timestamp | 2026-12-19T10:04:31Z |
| Target | `flyingrobots/parley-vous` pull request 675 |
| Worktree | `$TMPDIR/…` |
| HEAD verified | `5d6690cdd9a60472e585dbebf1e6c64917ffbc91` |
| Tree verified | `1d2eace9baa4d528a26d5a6fef04e51147c9dc28` |
| Base / merge-base | `d930bed09d0ff04d64b7b2670d5402d995692472` |
| Subject dirty/untracked | empty `git status --porcelain=v1 -uall` at start and end |
| Review basis | FULL |
| Author overlap | none; this investigator did not author the change |
| Prior exposure | packet, sealed worktree, snapshots, live GitHub issue 221 and pull request 675; sibling directories were not read |
| Packet omission | the Moriarty packet did not include `references/stateful-code-review.md`; that reference was read from the Baker Street skill because `scripts/check-native-identity.py` is an identity decision |

The strongest consequential claims attacked were: the example writes the TypeScript hello output back with the crate writer; the test proves that round-trip; a consumer can follow the example README; adding `examples/hello/rust` as a workspace member still lets the native identity check load; and CI on this head is green.

Issue 221 outcome, as data: `examples/hello/rust` builds, reads the TypeScript hello tool's output with the crate's reader, and writes it back unchanged with its writer. Issue 221 acceptance, as data: the test builds and runs it and the output equals its input as JSON. The reading used here is that "its writer" is the crate writer, parallel to "the crate's reader", and consistent with closed prerequisite 242's write API and read API. A weaker reading, that "its writer" means the program's own stdout write, would leave the writer half of M-F-1 as a naming dispute; the source fact that `Adapter` is never called would still stand.

## Execution and isolation

Probes ran in a `git archive` of the sealed head extracted to `$TMPDIR/…`. The subject worktree was not edited, committed, or used as a build directory. Isolation was a separate directory, not a sandbox: the same user, host network, and Cargo/npm caches remained available. Credentials were not inspected. GitHub reads used the login-home prefix. Production systems were not contacted.

The ignored Wasm pin was copied from the sealed worktree into the scratch tree after its SHA-256 matched `packages/parley-vous/core/identity.json` `coreSha256` `f71a4ccea7f717cb7b9f0761bfb44b5b7b02caaac12c43b87c00cde9f0508758`. `bun install --frozen-lockfile` ran in scratch. Cargo builds wrote scratch `target/` or an evidence target directory.

Host free space was about 24 GiB before builds and 21.44 GiB after, below the 50 GiB floor in `RESOURCES.md`. The work was treated as a focused example/unit-test check rather than a heavy campaign: scratch plus the writer-probe target stayed under 1.2 GiB together. Full local `cargo clippy --workspace` and full local `bun test` were not run.

Runtimes observed: bun 1.4.5, cargo 1.100.1, rustc 1.100.1, Python 3.9.6, git 2.56.1, npm 11.20.0. CI `checks` on this head used bun 1.5.0.

Lockfile hashes matched the seal: `Cargo.lock` `b01b51666ae027888d32b40290d889a2e886d468171b21aa2ea936d4346a92b8`, `bun.lock` `f6f9dc35bfc2cb9c9653065d2d26dc5bf9ce134ea526458569799625d3088faa`, `package.json` `c74254281f42442c3af21f230debfcd79e0635c5e4421a4e1903623e7de5f344`. Live pull request body SHA-256 matched the seal: `4896aa5e0f55e489bf15d5a9097cdac8dc7f69b6ea9ec5f8b20d524f751e02d7`.

Replay artifacts, commands, cwd, stdout, stderr, and exit status are under `$TMPDIR/…`. File digests are in `evidence/moriarty/setup/evidence-hashes.json`.

## Attempts

### M-A-1 — crate writer is not called

- Hypothesis: `examples/hello/rust` writes the accepted lines with the crate writer.
- Attacked contract: issue 221 outcome; crate write API (`Adapter::start` / `emit` / `end` / `run`).
- Method: inspect `examples/hello/rust/src/main.rs`; `nm` the scratch-built `target/debug/hello-rust`.
- Oracle: a writer call would name `Adapter` or an emit path; the binary would contain a `parley_vous` `Adapter` symbol.
- Outcome: CONFIRMED_FINDING
- Finding: M-F-1
- Basis: SOURCE and EXECUTED
- Evidence: `repo:examples/hello/rust/src/main.rs#L11-L28@5d6690cdd9a60472e585dbebf1e6c64917ffbc91` imports only `parley_vous::read::{LineOutcome, scan_line}` and writes `record.raw`. `evidence/moriarty/probes/hello-rust.nm` contains `scan_line` and no `parley_vous` `Adapter` symbol. README and source comments state that the crate writer is not used.
- Limits: this does not decide whether a later change could satisfy "unchanged" and "crate writer" together.

### M-A-2 — crate writer restamps identity

- Hypothesis: a program that used the crate writer on this greeting could emit the original hello lines unchanged.
- Attacked contract: issue 221 outcome conjunction of writer and unchanged lines; spec §1.3 envelope; `EmitRequest.record` "with no t, seq or run, which the run gives it".
- Method: build and run `evidence/moriarty/probes/writer-probe`, which starts a new `Adapter` run and emits one `hello.greeting` result. Compare its stdout with a captured TypeScript hello stream.
- Oracle: unchanged output would keep the original `run`, `t`, and `seq`.
- Control: the same captured hello stream fed to the sealed `hello-rust` binary.
- Outcome: CONFIRMED_FINDING
- Finding: M-F-1
- Basis: SOURCE, EXECUTED
- Evidence: `repo:crates/parley-vous-core/src/bridge/generated.rs#L725-L727@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`; `repo:crates/parley-vous-core/src/write/line.rs#L460-L499@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`. Writer stdout `evidence/moriarty/probes/writer-probe.stdout.jsonl` begins with run `01MA6W0C09QM8B7E15W1P3BTNK`. Hello input `evidence/moriarty/probes/hello.stdout.jsonl` begins with run `01MA6VY852108XXB3Y0WW5WEQW`. `writer-vs-hello.inspect.txt`: `bytes_equal False`, `json_equal False`. Exit 0, `writer_status=0`.
- Limits: the probe emitted a new greeting rather than attempting to pass a full envelope line to `emit`. The emit schema does not accept `t`, `seq`, or `run` on the record.

### M-A-3 — sealed example round-trips the TypeScript hello stream

- Hypothesis: the sealed example fails to build, fails to read the TypeScript hello output, or fails JSON equality.
- Attacked contract: issue 221 acceptance; pull request claim that `scripts/hello-rust.test.ts` builds, runs, and checks JSON equality.
- Method: in scratch, `bun test scripts/hello-rust.test.ts`. Separately pack/install/build/run the TypeScript hello tool, then run scratch `target/debug/hello-rust` on that stdout and compare bytes and JSON.
- Oracle: test exit 0 and 10 expects; byte and JSON equality of the captured streams.
- Outcome: NOT_REPRODUCED
- Finding IDs: none
- Basis: EXECUTED; CI log is REPORTED corroboration of a different bun version
- Evidence: `evidence/moriarty/probes/hello-rust-test.stderr` `(pass) ... [50511.80ms]`, 1 pass, 10 expects, exit 0. `roundtrip.inspect.txt`: 910 bytes in and out, `bytes_equal True`, `json_equal True`, run id preserved. CI checks job log: hello-rust test passed in 30321.83 ms; `Ran 2141 tests across 66 files`, 2130 pass, 11 skip, 0 fail.
- Limits: one local bun 1.4.5 run and one CI bun 1.5.0 run. JSON.parse equality is weaker than byte equality; this stream happened to be byte-equal. The test itself does not compare bytes.

### M-A-4 — acceptance test detects a missing reader

- Hypothesis: `scripts/hello-rust.test.ts` fails if the example never calls the crate reader.
- Attacked contract: issue 221 outcome that the program reads with the crate reader; the test's own comment that it checks that outcome.
- Method: replace scratch `examples/hello/rust/src/main.rs` with `echo-without-reader.rs`, which echoes stdin and contains the substring `parley_vous` in a comment, then run the acceptance test. Restore the original source and verify it matches HEAD.
- Oracle: a test that established reader use would fail this mutant.
- Control: M-A-3 on the restored original source.
- Outcome: CONFIRMED_FINDING
- Finding: M-F-2
- Basis: EXECUTED
- Evidence: `evidence/moriarty/probes/echo-mutant-test.stderr` `(pass) ... [27687.38ms]`, exit 0, 10 expects. Mutant SHA-256 `2dbf60697c357305b3337d9af79d33823a8f985a68a5d5cafc275eb1394d5391`. Restored `main.rs` SHA-256 `cac15f09f9b1e782e26ec10a9081c9be1bb11e886933952c5c0f7555ea3661fe`.
- Limits: this shows the oracle does not require the reader. It does not show that the sealed example fails to call `scan_line`; M-A-1 and M-A-3 show that it does.

### M-A-5 — acceptance test's source check is the substring `parley_vous`

- Hypothesis: the test's last assertion fails when `main.rs` lacks `parley_vous`.
- Attacked contract: the test's source oracle.
- Method: after a faulty first control, replace scratch `main.rs` with `echo-without-substring.rs`, which contains no `parley_vous`, and rerun the test.
- Oracle: exit nonzero at `toContain("parley_vous")`.
- Outcome: NOT_REPRODUCED as a product failure; the corrected control failed as the test source is written
- Finding: supports M-F-2
- Basis: EXECUTED
- Evidence: `echo-no-substring-corrected.stderr` shows JSON equality already succeeded, then `expect(...).toContain("parley_vous")` failed. Exit 1.
- Faulty probe: the first `echo-without-substring.rs` still contained `parley_vous` in a doc comment. That run exited 0 and is retained as `echo-no-substring-test.*` plus `echo-without-substring.faulty.rs` and `echo-no-substring-faulty-probe.txt`. It is not evidence that the substring check is absent.
- Limits: the corrected control shows the last assertion is a substring check, not a reader or writer check.

### M-A-6 — README run path

- Hypothesis: the README build-and-run commands produce a runnable binary at the documented path.
- Attacked contract: `examples/hello/rust/README.md` how-to; consumers copying the example.
- Method: in scratch, `cargo build --manifest-path examples/hello/rust/Cargo.toml --locked`, then run `examples/hello/rust/target/debug/hello-rust`. `cargo metadata` for `target_directory`.
- Oracle: documented path exists and runs; workspace layout is the independent expected location for a member.
- Outcome: CONFIRMED_FINDING
- Finding: M-F-3
- Basis: EXECUTED and SOURCE
- Evidence: cargo build exit 0; `readme-binary-paths.txt` shows `scratch/target/debug/hello-rust` present and `examples/hello/rust/target/debug/hello-rust` absent. Documented run exit 127, stderr `no such file or directory: examples/hello/rust/target/debug/hello-rust`. `cargo metadata` `target_directory` is the workspace `target`. `repo:examples/hello/rust/README.md#L11-L13@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`. `repo:Cargo.toml#L4-L6@5d6690cdd9a60472e585dbebf1e6c64917ffbc91` lists `examples/hello/rust` as a workspace member. The acceptance test sets `CARGO_TARGET_DIR` and looks under that directory, so it does not follow the README path.
- Limits: `target/debug/hello-rust` from the workspace root did run and reproduced the hello stream.

### M-A-7 — identity workspace still loads

- Hypothesis: adding the workspace member leaves `scripts/check-native-identity.py` unable to load the copied manifest.
- Attacked contract: pull request claim that the identity check copies `examples/hello/rust`; cargo job identity step.
- Method: read the copy list; run `python3 scripts/check-native-identity.py` in scratch.
- Oracle: unittest OK, mixed-build refusals still fire.
- Outcome: NOT_REPRODUCED
- Finding IDs: none
- Basis: SOURCE, EXECUTED; CI cargo job log is REPORTED
- Evidence: `repo:scripts/check-native-identity.py#L20-L25@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`. Local run: `Ran 1 test in 36.421s` `OK`, exit 0. CI cargo job: `Refuse incompatible linked Rust cores` printed `OK`. Clippy in that job compiled `hello-rust`.
- Limits: the identity predicate itself was not re-derived beyond the existing test. The change copies one extra member so Cargo can load the workspace.

### M-A-8 — "unchanged" on line shapes other than the captured hello stream

- Hypothesis: every accepted line is written back unchanged, as the README and CHANGELOG say.
- Attacked contract: README/CHANGELOG "unchanged"; issue title "round-trips real lines".
- Method: feed the sealed binary spaced JSON, a blank line between records, CRLF endings, and an unterminated last line. Also feed non-JSON and a JSON object with no envelope.
- Oracle: byte equality with the input for accepted records; nonzero exit for defects.
- Outcome: CONFIRMED_FINDING for the broader "unchanged" wording; NOT_REPRODUCED against the captured TypeScript hello stream in M-A-3
- Finding: M-F-4
- Basis: EXECUTED and SOURCE
- Evidence: spaced input remained byte-equal. Blank middle line: exit 0, blank dropped. CRLF input: exit 0, output LF-only and equal to the original LF hello bytes. Unterminated last line: exit 0, output gained a trailing newline. Non-JSON and no-envelope inputs: exit 1, empty stdout. Source: `stdin.lock().lines()` strips `\n` and a preceding `\r`; empty lines are skipped; `writeln!` appends `\n`.
- Limits: the TypeScript hello tool's captured stdout in this case was LF-terminated, had no blank lines, and no CR. Issue acceptance asks only for JSON equality of that tool's output.

### M-A-9 — CHANGELOG Unreleased and CI green

- Hypothesis: CHANGELOG has no Unreleased entry, or CI on this head is not green.
- Attacked contract: issue 221 definition of done, excluding the later merge-commit step.
- Method: read `CHANGELOG.md` at HEAD; `gh pr checks`; download checks and cargo job logs.
- Outcome: NOT_REPRODUCED
- Finding IDs: none
- Basis: SOURCE, REPORTED
- Evidence: `repo:CHANGELOG.md#L12@5d6690cdd9a60472e585dbebf1e6c64917ffbc91` has the Unreleased hello-world Rust entry. `gh pr checks` listed 12 completed checks, 11 pass and CodeRabbit skipping. Run `50471901594` `headSha` `5d6690cdd9a60472e585dbebf1e6c64917ffbc91`, conclusion success.
- Limits: GitHub checks were re-read on 2026-12-19; they remain another party's execution.

## Findings

### M-F-1 — the example does not write with the crate writer

- Related claims: issue 221 outcome; pull request title "through the Rust crate"; case acceptance that the change does what the issue requires.
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: M-A-1, M-A-2; `repo:examples/hello/rust/src/main.rs#L1-L28@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`; `repo:examples/hello/rust/README.md#L3-L5@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`
- Impact: a merge or a copied example that treats issue 221 as done → repository owner and consumers of the hello examples → the crate writer is not demonstrated, and a writer-based rewrite of the captured hello stream changed `run`, `t`, `seq`, and JSON identity.
- Severity: HIGH. The recorded outcome requires the crate writer. The omission is disclosed in the example README and source comments; disclosure does not supply the missing writer path.
- Prevalence: every run of the sealed example. The source never calls the writer.
- Origin: INTRODUCED
- Intentionality: YES. The source comments and README state that the writer is not used because a new run would not be the input.
- Disclosure: DISCLOSED to readers of the example README, source comments, and pull request body. UNDISCLOSED as a completed issue outcome if the pull request is taken as closing 221.
- Disposition: REQUIRED_REPAIR
- Decision relevance: issue 221 outcome is an acceptance criterion of this case. JSON acceptance of the reader-echo path can still hold.
- Next check: whether a repaired head calls the crate writer, and whether any such call can still meet "unchanged" / JSON equality.

### M-F-2 — the acceptance test does not establish reader or writer use

- Related claims: issue 221 acceptance; the test comment that cites the issue outcome, including "with its writer".
- Status: CONFIRMED
- Basis: EXECUTED, SOURCE
- Evidence: M-A-4, M-A-5; `repo:scripts/hello-rust.test.ts#L1-L3@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`; `repo:scripts/hello-rust.test.ts#L146-L149@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`
- Impact: CI or a local `bun test scripts/hello-rust.test.ts` pass → owner treating that pass as proof of the issue outcome → a stdin echo whose source contains `parley_vous` satisfies the test, including JSON equality of the TypeScript hello stream.
- Severity: MODERATE. The issue acceptance text asks only that the test build and run the example and that output equal input as JSON. The test comment claims the fuller outcome. The sealed example does call `scan_line`; the defect is the oracle, not a demonstrated failure of the sealed binary on the hello stream.
- Prevalence: every run of this test file.
- Origin: INTRODUCED
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED in the test file, which cites the writer outcome.
- Disposition: REQUIRED_REPAIR
- Decision relevance: a passing test is not sufficient evidence that the outcome's reader and writer clauses hold.
- Next check: a repaired oracle that fails the echo mutant in M-A-4.

### M-F-3 — the example README names a binary path Cargo does not produce

- Related claims: consumers who would copy the hello examples; README how-to.
- Status: CONFIRMED
- Basis: EXECUTED, SOURCE
- Evidence: M-A-6; `repo:examples/hello/rust/README.md#L11-L13@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`
- Impact: a consumer follows the README from the repository root → that consumer → the documented run command exits 127 because the workspace member binary is `target/debug/hello-rust`.
- Severity: MODERATE. The how-to fails. The acceptance test uses `CARGO_TARGET_DIR` and does not exercise the documented path. `check-examples` walks JSON/JSONL fences, not this `sh` block.
- Prevalence: every consumer who follows the README on this head.
- Origin: INTRODUCED
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED in the README.
- Disposition: REQUIRED_REPAIR
- Decision relevance: copied-example audience; not the JSON acceptance item itself.
- Next check: run the documented commands on a repaired README.

### M-F-4 — accepted lines are not always written back unchanged

- Related claims: README and CHANGELOG "writes each accepted line back unchanged"; issue title "real lines".
- Status: CONFIRMED
- Basis: EXECUTED, SOURCE
- Evidence: M-A-8; `repo:examples/hello/rust/src/main.rs#L16-L27@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`; `repo:CHANGELOG.md#L12@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`
- Impact: a producer that emits CRLF JSONL, blank lines, or an unterminated last line → a consumer comparing bytes → the output is not the input, even when `scan_line` accepts the records.
- Severity: LOW for the issue 221 TypeScript hello stream, which was byte-equal in M-A-3. The over-broad "unchanged" wording is the affected contract.
- Prevalence: depends on the producer. Not observed on the captured hello stdout in this case.
- Origin: INTRODUCED
- Intentionality: UNKNOWN
- Disclosure: the README says accepted lines are written unchanged; it does not mention CRLF, blank lines, or unterminated fragments.
- Disposition: FOLLOW_UP
- Decision relevance: issue acceptance is JSON equality of the TypeScript hello output, which held. This finding does not by itself falsify that JSON item.
- Next check: whether a repaired example preserves CR and unterminated fragments, or narrows the "unchanged" claim to LF-terminated records.

## Stateful coverage

`scripts/check-native-identity.py` is an identity decision. The change only copies an extra workspace member so Cargo can load the copied root manifest.

| Row | Status | Attempts | Notes |
| --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | none | no polling or retry in the changed example or identity copy |
| Saved positive evidence | INAPPLICABLE | none | no saved receipt or readiness cache in the change |
| Identity, switch, or readiness decisions | EXERCISED | M-A-7 | runtime owner remains the native adapter identity check; local and CI runs passed after the copy included `examples/hello/rust` |
| CLI and recovery commands | INAPPLICABLE | none | the example is a stdin filter; the identity script is a unittest |
| Repository conventions | EXERCISED in part | M-A-3, M-A-7 | local hello-rust test and identity check ran; CI clippy compiled `hello-rust`. Local full clippy and full `bun test` were not run |

## Faulty probes and corrections

1. The first `bun install` wrapper used zsh variable `status`, which is read-only. The install itself completed (`11 packages installed`). A frozen reinstall exited 0. Recorded in `setup/bun-install.wrapper-fault.txt`.
2. The first no-substring control still contained `parley_vous` in a doc comment and exited 0. That run is retained and is not used. The corrected mutant, with no `parley_vous` substring, failed the last assertion. See M-A-5.

## Limits and untried vectors

- Full local `bun test`, `bun run check`, `bun run typecheck`, and `cargo clippy --workspace` were not run. CI reports for those jobs are REPORTED.
- oldest-bun jobs were not re-executed locally.
- Windows and non-Unix `Adapter` were not examined; the example uses `read::scan_line`, which is not Unix-gated.
- The writer probe did not attempt to pass original envelope lines to `emit`.
- Schema validation of the hello lines was not run; `scan_line` returning a record is not schema validity.
- Doctor checks of the TypeScript hello receipt were not repeated; that tool is out of the pull request's stated scope.
- Merge-commit policy is a later human step and was not examined.
- `origin/main` at seal was `b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb`, later than the pull request base. Mergeability against current main was observed as MERGEABLE/CLEAN on the live pull request read; that is a GitHub fact, not a local merge trial.

A safeguard which survives is still only a fact about the method that struck it. The hello stream round-tripped. The writer, the oracle, and the documented path did not.
