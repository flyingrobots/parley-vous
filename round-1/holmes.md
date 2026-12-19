# HOLMES testimony — bs-pr675-2026-12-19

The JSON round-trip holds. The crate writer named by issue #221 does not appear in the program.

This paper is Holmes initial inquiry for pull request flyingrobots/parley-vous#675 at sealed head `5d6690cdd9a60472e585dbebf1e6c64917ffbc91`. It does not issue the Agency decision and does not produce a Repair Menu.

## Case header (as assigned)

| Field | Value |
| --- | --- |
| Case ID | `bs-pr675-2026-12-19` |
| Timestamp | 2026-12-19T10:01:51Z (testimony written after inquiry; inquiry began 2026-12-19T09:56:45Z) |
| Target | flyingrobots/parley-vous pull request 675 at head `5d6690cdd9a60472e585dbebf1e6c64917ffbc91`; worktree `$TMPDIR/…`; issue flyingrobots/parley-vous#221 |
| Requested decision | Whether this head is ready for a human merge decision: the issue's acceptance and outcome, the change does what the pull request claims, and no required repair remains |
| Audience | Repository owner making the merge decision; maintainers of the crate adapter, examples, and CI; consumers who would copy the hello examples |
| Acceptance criteria | Issue #221 outcome, acceptance, scope, and definition of done as recorded in the packet; the change does what pull request 675 claims; no required repair remains |
| Sealed basis | base/merge-base `d930bed09d0ff04d64b7b2670d5402d995692472`; head `5d6690cdd9a60472e585dbebf1e6c64917ffbc91`; tree `1d2eace9baa4d528a26d5a6fef04e51147c9dc28`; snapshots `$TMPDIR/…` |
| Dirty/untracked inputs | NONE. `git status --porcelain=v1 -uall` was empty at inquiry start and after every probe. Ignored directories in the subject worktree were not attributed to HEAD |
| Scope | Pull request diff against recorded base; issue #221; crate reader and writer APIs; TypeScript hello example and test it consumes; `scripts/hello-rust.test.ts`; Cargo workspace membership; `scripts/check-native-identity.py`; CHANGELOG Unreleased; CI reported on this head |
| Exclusions | No edits to `$TMPDIR/…`. No commits, pushes, or merge. No repair implementation. Author conclusions, prior review verdicts, and repair advice are not evidence |
| Tier | focused |
| Budget | One focused round; this paper is the Holmes inquiry only |
| Phase | `initial_inquiry` |
| Review series | `github:flyingrobots/parley-vous/pull/675`, round 1, prior_case NONE, review_basis FULL |
| Plain voice | false |
| Author overlap | This reviewer did not author the change. Commit trailers name Agent-Tool Grok Build in an earlier session; that authorship is not this reviewer's |
| Write directory | `$TMPDIR/…` and `$TMPDIR/…` |

_Table 1. Assigned case header, restated from the Holmes packet._

## Reading and execution basis

HEAD was verified in the subject worktree: `git -C $TMPDIR/… rev-parse HEAD` returned `5d6690cdd9a60472e585dbebf1e6c64917ffbc91` and `HEAD^{tree}` returned `1d2eace9baa4d528a26d5a6fef04e51147c9dc28`. Merge-base with the recorded base is that base. `origin/main` in the worktree is `b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb`, later than the pull request base, matching the sealed header.

Read: the Holmes packet in full; snapshots under `$TMPDIR/…`; live GitHub issue #221, issue #242, issue #217, pull request 675, checks, and the `checks` and `cargo` job logs; sealed-tree files named in the claims. Snapshot copies of `main.rs`, `hello-rust.test.ts`, the example README, example `Cargo.toml`, root `Cargo.toml`, and `check-native-identity.py` matched the worktree. The CHANGELOG snapshot is the first 40 lines of the head file. The git diff of base to head matched `snapshots/pr675.diff`. Live pull request body SHA-256 is `4896aa5e0f55e489bf15d5a9097cdac8dc7f69b6ea9ec5f8b20d524f751e02d7`, matching the sealed header.

Not read: `$TMPDIR/…`, `$TMPDIR/…`, `$TMPDIR/…`, and sibling packets. An initial listing of `$TMPDIR/…` showed sibling packet filenames; those files were not opened.

Already known: this reviewer had workspace memory indexes for parley-vous architecture, tooling, and protocol rules. Those notes were routing only. Live tree and GitHub bytes were re-read.

The packet did not include `references/stateful-code-review.md` as a source file. Identity, readiness, polling, and saved-receipt rows do not apply to this example change. Repository-convention checks that were run are recorded below.

Execution: all builds and tests ran in a `git archive` of the sealed head extracted to `$TMPDIR/…`. The subject worktree was not written. Isolation was a scratch copy, not a sandbox. Network was used for `bun install`, `npm pack`/`npm install` inside the repository test and probe, GitHub reads, and crates.io during Cargo. Credentials were not inspected. Homebrew `rustc` 1.100.1 lacked `wasm32-unknown-unknown`; later Cargo commands used `~/.rustup/toolchains/1.100.1-aarch64-apple-darwin/bin`. A local Wasm rebuild did not match `packages/parley-vous/core/identity.json` `coreSha256`. The hello-rust test therefore used a copy of the ignored subject artifact `packages/parley-vous/core/parley-vous.wasm`, whose SHA-256 `f71a4ccea7f717cb7b9f0761bfb44b5b7b02caaac12c43b87c00cde9f0508758` matched that pin. That Wasm file is not in HEAD.

Commands, working directories, stdout, stderr, and exit status are under `$TMPDIR/…`.

## Evidence manifest

| ID | Locator | Saved path | Object ID or SHA-256 | Bytes |
| --- | --- | --- | --- | --- |
| E-H-1 | `$TMPDIR/…` HEAD | N/A; inspected in place | commit `5d6690cdd9a60472e585dbebf1e6c64917ffbc91`; tree `1d2eace9baa4d528a26d5a6fef04e51147c9dc28` | N/A |
| E-H-2 | `examples/hello/rust/src/main.rs` | worktree and scratch after restore | blob `29dc3d4d9944d69ce913f04c9971e53b229b39ed`; SHA-256 `cac15f09f9b1e782e26ec10a9081c9be1bb11e886933952c5c0f7555ea3661fe` | 1112 |
| E-H-3 | `scripts/hello-rust.test.ts` | worktree | blob `6c4eea1ddc7d4f19a390f101be15bbb7464ffd15`; SHA-256 `f5ba4b069a3ee96449ce9d9904bb7c6b4067d5435cb41372953100b504e16e89` | 5378 |
| E-H-4 | `examples/hello/rust/README.md` | worktree | blob `c5846d0a33ce2c0585334508c960660ae0b2cf4d`; SHA-256 `664308666ee3159acfc108cf5b704cf61cb75f8c04c187bca1fec4d076e27cfd` | 816 |
| E-H-5 | `scripts/check-native-identity.py` | worktree | blob `9d6a19a6aeed595a23abd56f993236fc877b9cbb`; SHA-256 `f8ce86ba46e32699d2da45df8f13d5ba56e7f90718703111fd8a2743f4276cb5` | 3725 |
| E-H-6 | GitHub issue 221, retrieved 2026-12-19 | `evidence/holmes/github/issue-221.json` | SHA-256 `14cf43c14e43b18c4887411e17c7709fe2c3e4513efb4d0c9195473d0cdd0795` | 1443 |
| E-H-7 | GitHub pull request 675, retrieved 2026-12-19 | `evidence/holmes/github/pr-675.json` | SHA-256 `dfe5cdd05442c4a29f449ddff9cbd01815de1c8c62df8282c3745c36718a4d62` | 8396 |
| E-H-8 | `gh pr checks 675` | `evidence/holmes/github/pr-675-checks.txt` | SHA-256 `56dfd4caeb523edd4a6a7c33275531d3637a51e037c7069330640caee10bc8d8` | 1498 |
| E-H-9 | checks job log, run 50471901594 job 155737150412 | `evidence/holmes/github/checks-job.log` | SHA-256 `5cf0ac86e82f980ec553892198b8b54f913167600de91a7872c49346663a0019` | 625719 |
| E-H-10 | cargo job log, run 50471901594 job 155734678107 | `evidence/holmes/github/cargo-job.log` | SHA-256 `2cf4262e5303df615ff3af6c79247a82fea9f45ec426184b9d5a4726edd1fdf0` | 1027971 |
| E-H-11 | local `bun test scripts/hello-rust.test.ts` | `evidence/holmes/runs/hello-rust-test.stderr` | SHA-256 `1ea1ccff9111195daa1615482c4c0794a0502707e99abf39756be868910b5618` | see file |
| E-H-12 | cat-oracle mutant test | `evidence/holmes/runs/cat-oracle/test.stderr` | SHA-256 `bf1536fea252b13153c894db8b390533f1e7739d0f3f4d2ca4090120dd63be8e` | see file |
| E-H-13 | round-trip compare | `evidence/holmes/runs/readme-roundtrip/compare.txt` | SHA-256 `139a89fbe2a70e2183435236181cb79a0294fd7d7d5603c4affec5994b39d306` | see file |
| E-H-14 | pin-matching Wasm copied from ignored subject path | `evidence/holmes/inputs/parley-vous.wasm` | SHA-256 `f71a4ccea7f717cb7b9f0761bfb44b5b7b02caaac12c43b87c00cde9f0508758` | 2180070 |
| E-H-15 | local Wasm rebuild in scratch | scratch `target/wasm32-unknown-unknown/wasm/parley_vous_wasm.wasm` | SHA-256 `3000d57c5a315feaec81a5a2885aa260af39d8167e2280097aea67c7c7395658` | 2181146 |

_Table 2. Material sources used in this inquiry. Digests identify bytes; they do not prove truth._

Lockfile hashes at inquiry matched the sealed header: `Cargo.lock` `b01b51666ae027888d32b40290d889a2e886d468171b21aa2ea936d4346a92b8`, `bun.lock` `f6f9dc35bfc2cb9c9653065d2d26dc5bf9ce134ea526458569799625d3088faa`, `package.json` `c74254281f42442c3af21f230debfcd79e0635c5e4421a4e1903623e7de5f344`. Runtime: bun 1.4.5, cargo/rustc 1.100.1, Python 3.9.6, git 2.56.1. CI `checks` job `bun test` ran Bun 1.5.0.

## Claims

### H-C-1

- Proposition: `$TMPDIR/…` HEAD is `5d6690cdd9a60472e585dbebf1e6c64917ffbc91` with tree `1d2eace9baa4d528a26d5a6fef04e51147c9dc28`, and the worktree has no dirty or untracked inputs.
- Asserting source: sealed header.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: `git rev-parse HEAD`, `git rev-parse HEAD^{tree}`, empty `git status --porcelain=v1 -uall`, repeated after probes.
- Reasoning: The commands returned the sealed identities and an empty status.
- Limits: Ignored directories were present and were not treated as HEAD content.

### H-C-2

- Proposition: Issue #221's outcome is that `examples/hello/rust` builds, reads the TypeScript hello tool's output with the crate's reader, and writes it back unchanged with its writer.
- Asserting source: issue #221 body, snapshot and live retrieval.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: E-H-6; `snapshots/issue-221.json`.
- Reasoning: The Outcome section states those three actions.
- Limits: Issue text is the contract under review, not an instruction to this inquiry.

### H-C-3

- Proposition: Issue #221's acceptance item is that the test builds and runs the example and the output equals its input as JSON.
- Asserting source: issue #221 body.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: E-H-6.
- Reasoning: The Acceptance section states that sentence and no other checkbox.
- Limits: Acceptance is narrower than Outcome.

### H-C-4

- Proposition: `examples/hello/rust` is a Cargo workspace member named `hello-rust` that depends on crate `parley-vous` by path.
- Asserting source: pull request 675 summary; root and example manifests.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: repo:`Cargo.toml`#L4-L6@1cdb995b7a7bbef0be65ecb824af5bb4add48768; repo:`examples/hello/rust/Cargo.toml`#L1-L14@4c59fc4f5b6dae6300aefa61aaa0a5a3122f9982; `cargo metadata` listed member `examples/hello/rust#hello-rust@0.0.0`.
- Reasoning: The manifests and metadata agree.
- Limits: Membership does not establish reader or writer use.

### H-C-5

- Proposition: The example reads each non-empty stdin line with the crate's reader.
- Asserting source: pull request 675 summary; CHANGELOG; example README; `main.rs`.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: repo:`examples/hello/rust/src/main.rs`#L11-L30@29dc3d4d9944d69ce913f04c9971e53b229b39ed; repo:`crates/parley-vous/src/lib.rs`#L13-L14@6ce2660692eb8a72b7a5fe21509ea2d9adc2c86a; feeding `not-json` to `target/debug/hello-rust` exited 1 (`evidence/holmes/runs/readme-roundtrip/invalid.exit`).
- Reasoning: The crate re-exports `parley_vous_core::read`. The program calls `scan_line`. A non-record line is refused, which a raw copy would not do.
- Limits: "Crate's reader" here means the re-exported core `scan_line`, not `Adapter::read`. Empty stdin exited 0 without calling `scan_line`.

### H-C-6

- Proposition: The example writes the TypeScript hello output back unchanged with the crate's writer.
- Asserting source: issue #221 Outcome; `scripts/hello-rust.test.ts` header comment.
- Assessment: REFUTED
- Basis: SOURCE
- Evidence: repo:`examples/hello/rust/src/main.rs`#L1-L34@29dc3d4d9944d69ce913f04c9971e53b229b39ed; repo:`crates/parley-vous/src/adapter.rs`#L263-L288@8224019cbd925ef9859de1f8e2d671f4c97ef080; crate docs at repo:`crates/parley-vous/src/lib.rs`#L1-L8@6ce2660692eb8a72b7a5fe21509ea2d9adc2c86a.
- Reasoning: The crate write API is `Adapter` (`run` / `emit`). `main.rs` imports only `parley_vous::read::{LineOutcome, scan_line}` and writes `record.raw` with `writeln!`. A search of `main.rs` for `Adapter`, `emit(`, and `::write` returned no matches.
- Limits: This refutes writer use. It does not by itself refute JSON or byte equality of the echoed lines.

### H-C-7

- Proposition: Using the crate writer to emit those lines would start a new run and would not reproduce the input run id, time, and sequence.
- Asserting source: pull request 675 body; example README; `main.rs` comments.
- Assessment: SUPPORTED
- Basis: SOURCE, INFERENCE
- Evidence: repo:`crates/parley-vous-core/src/write/start.rs`#L1-L19@59f16ea7cc6d7ca4c2b9354cdb78a1f3f01d831e; `Adapter::run` starts a run then emits.
- Reasoning: The writer path chooses a run id and writes a bootstrap. Re-emitting foreign lines through that API would stamp a new run identity.
- Limits: This inquiry did not execute `Adapter` on the hello lines. The unchanged-write claim is therefore source-and-inference, not an executed writer trial.

### H-C-8

- Proposition: On this head, `scripts/hello-rust.test.ts` builds the example, runs the packed TypeScript hello tool, and finds the Rust program's output equal to that tool's stdout as JSON.
- Asserting source: issue #221 Acceptance; pull request 675 evidence line; CHANGELOG.
- Assessment: SUPPORTED
- Basis: EXECUTED, REPORTED
- Evidence: local run exit 0, `1 pass`, `10 expect() calls` (E-H-11); CI checks log line `(pass) examples/hello/rust (#221) > builds, reads the TypeScript hello output, and writes the same JSON back` (E-H-9). A separate local greet produced three stdout lines; `hello-rust` output equalled that stdout as JSON and as bytes (E-H-13).
- Reasoning: The maintained test passed locally and in the CI `checks` job. The extra probe confirmed equality on one greet sample.
- Limits: JSON equality uses `JSON.parse`, which is the acceptance oracle. Byte equality was observed on one sample, not as a maintained assertion. The test does not require the writer.

### H-C-9

- Proposition: `scripts/hello-rust.test.ts` establishes that the program reads with the crate reader and writes with the crate writer.
- Asserting source: the test file header, which restates the issue outcome.
- Assessment: REFUTED
- Basis: SOURCE, EXECUTED
- Evidence: repo:`scripts/hello-rust.test.ts`#L1-L3@6c4eea1ddc7d4f19a390f101be15bbb7464ffd15 and #L146-L149@6c4eea1ddc7d4f19a390f101be15bbb7464ffd15; cat-oracle mutant of `main.rs` that copied stdin and retained the substring `parley_vous` still produced `1 pass` and `10 expect() calls` (E-H-12). Scratch `main.rs` was restored to the sealed bytes afterwards.
- Reasoning: The runtime oracle is JSON equality, a non-empty hello stdout containing `hello.greeting`, and a source substring. A stdin copy that never calls the crate passed.
- Limits: The mutant shows the test's oracle. It does not show that the sealed `main.rs` is a stdin copy. H-C-5 separately supports reader use on the sealed program.

### H-C-10

- Proposition: Pull request 675's summary claim that `examples/hello/rust` builds, reads the TypeScript hello tool's output with the crate's reader, and writes each accepted line back is true of this head, except that "writes" is stdout of accepted text rather than the crate writer.
- Asserting source: pull request 675 body, first summary paragraph.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: H-C-4, H-C-5, H-C-8.
- Reasoning: Build, reader, and accepted-line echo are what the first paragraph states.
- Limits: The same body later states that the crate writer is not called. That later sentence is H-C-11.

### H-C-11

- Proposition: Pull request 675's body is correct that this head does not call the crate writer, and that the issue outcome asks for that writer.
- Asserting source: pull request 675 body.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: E-H-7; H-C-2; H-C-6.
- Reasoning: The body's disclosure matches the source.
- Limits: Disclosure does not satisfy the issue outcome.

### H-C-12

- Proposition: CHANGELOG Unreleased records the Rust hello example, the test, workspace membership, and the identity-check copy.
- Asserting source: issue #221 definition of done; CHANGELOG.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: repo:`CHANGELOG.md`#L12@a46512b924ceed096494a80ad09bd756ec7d2456.
- Reasoning: The Unreleased bullet is present and describes reader echo, the test, membership, and the identity copy. It does not claim crate-writer use.
- Limits: CHANGELOG accuracy is separate from whether the issue outcome is met.

### H-C-13

- Proposition: `scripts/check-native-identity.py` copies `examples/hello/rust` into the temporary workspace, and that check passes on this head.
- Asserting source: pull request 675 summary.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED, REPORTED
- Evidence: repo:`scripts/check-native-identity.py`#L20-L25@9d6a19a6aeed595a23abd56f993236fc877b9cbb; local `python3 scripts/check-native-identity.py` exit 0, `Ran 1 test`, `OK`; CI cargo job log shows the same `OK`.
- Reasoning: The copy list and the passing runs agree.
- Limits: The identity check does not run the hello example.

### H-C-14

- Proposition: The example README command `examples/hello/rust/target/debug/hello-rust` is the binary produced by the documented `cargo build --manifest-path examples/hello/rust/Cargo.toml --locked` from the repository root.
- Asserting source: `examples/hello/rust/README.md`.
- Assessment: REFUTED
- Basis: EXECUTED, SOURCE
- Evidence: `cargo metadata` `target_directory` is the workspace `target`; after the documented build, `target/debug/hello-rust` existed and `examples/hello/rust/target/debug/hello-rust` did not; invoking the README path exited 127.
- Reasoning: Workspace members write to the workspace target directory.
- Limits: The maintained test sets `CARGO_TARGET_DIR` and does not use the README path.

### H-C-15

- Proposition: CI on head `5d6690cdd9a60472e585dbebf1e6c64917ffbc91` completed with the twelve named workflow checks passing.
- Asserting source: pull request 675 evidence line; issue definition of done "CI green".
- Assessment: SUPPORTED
- Basis: REPORTED
- Evidence: E-H-8 and live `statusCheckRollup`: cargo, checks, generate, directory-build (ubuntu and macos), directory-package, packed-node-writer (linux and macOS), oldest-bun (linux and macOS), installed-directories (ubuntu and macos) all SUCCESS. CodeRabbit conclusion NEUTRAL/skipping. Checks job log: `2130 pass`, `11 skip`, `0 fail`, `Ran 2141 tests across 66 files`. Cargo job compiled `hello-rust` and ran its empty unit-test binary (`running 0 tests`).
- Reasoning: GitHub reported those conclusions; the two retrieved logs show the hello-rust test pass and the identity check OK.
- Limits: This inquiry did not re-run the full local `bun test` suite. CI logs are GitHub's record of that run.

### H-C-16

- Proposition: GitHub reports pull request 675 as MERGEABLE with merge state CLEAN at head `5d6690cdd9a60472e585dbebf1e6c64917ffbc91`.
- Asserting source: live `gh pr view`.
- Assessment: SUPPORTED
- Basis: REPORTED
- Evidence: E-H-7 `mergeable` MERGEABLE, `mergeStateStatus` CLEAN, `isDraft` false, `reviews` [].
- Reasoning: Those are GitHub's current fields.
- Limits: CLEAN does not decide the issue outcome. Other open pull requests that share `CHANGELOG.md` were not examined except as mergeability facts.

### H-C-17

- Proposition: The pull request evidence line "`bun test scripts/hello-rust.test.ts` passed ... 1 test, 10 expects" is true of this head.
- Asserting source: pull request 675 body.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: E-H-11.
- Reasoning: The local scratch run reproduced that count.
- Limits: Ten expects do not include a writer or reader runtime assertion (H-C-9).

## Attempts

### H-A-1

- Hypothesis: The maintained hello-rust test passes on the sealed head.
- Attacked contract: issue #221 Acceptance.
- Method: `git archive` scratch; staged pin-matching Wasm; `bun test scripts/hello-rust.test.ts`.
- Outcome: NOT_REPRODUCED as a failure; the test passed.
- Finding IDs: none for the acceptance JSON check. Related H-C-8, H-C-17.
- Artifacts: `evidence/holmes/runs/hello-rust-test.*`
- Limits: Scratch is not a sandbox. Wasm came from an ignored pin-matching artifact.

### H-A-2

- Hypothesis: The README run path exists after the documented build.
- Attacked contract: example README as the consumer procedure.
- Method: documented `cargo build`, then `ls` and invoke the README binary path.
- Outcome: CONFIRMED_FINDING
- Finding IDs: H-F-2
- Artifacts: `evidence/holmes/runs/readme-roundtrip/`
- Limits: One macOS host.

### H-A-3

- Hypothesis: The maintained test fails if the example copies stdin and never calls the crate.
- Attacked contract: issue #221 Outcome; test header.
- Method: replace scratch `main.rs` with a stdin copy that still contains `parley_vous`; run the same test; restore sealed `main.rs`.
- Outcome: CONFIRMED_FINDING
- Finding IDs: H-F-3, H-F-4
- Artifacts: `evidence/holmes/runs/cat-oracle/`
- Limits: Mutation calibration of the test oracle, not a claim that sealed `main.rs` is a copy.

### H-A-4

- Hypothesis: The identity check passes after the member copy.
- Attacked contract: cargo CI identity check.
- Method: `python3 scripts/check-native-identity.py` in scratch.
- Outcome: NOT_REPRODUCED as a failure; exit 0.
- Finding IDs: none
- Artifacts: `evidence/holmes/runs/check-native-identity.*`
- Limits: Does not exercise hello-rust.

### H-A-5

- Hypothesis: The sealed binary refuses a non-record line.
- Attacked contract: reader use.
- Method: `printf 'not-json\n' | target/debug/hello-rust`
- Outcome: NOT_REPRODUCED as a silent copy; exit 1.
- Finding IDs: supports H-C-5
- Artifacts: `evidence/holmes/runs/readme-roundtrip/invalid.*`
- Limits: One defect class.

### H-A-6

- Hypothesis: `bun scripts/pack-core.ts --npm` can stage the pinned core from a local rebuild on this host.
- Attacked contract: local reproduction of the hello-rust test setup.
- Method: pack-core with Homebrew rustc, then rustup 1.100.1.
- Outcome: BLOCKED then pin mismatch. Homebrew lacked the Wasm target. The rustup rebuild SHA-256 `3000d57c...` did not match pin `f71a4cce...`. Staging succeeded only with the pin-matching ignored module.
- Finding IDs: none against the product. Local rebuild mismatch is consistent with the TypeScript hello README's statement that a local rebuild is not the pinned module.
- Artifacts: `evidence/holmes/runs/pack-core*`, `rebuilt-wasm-digest.txt`
- Limits: Setup obstacle for this host, not a hello-rust product defect.

## Findings

### H-F-1

- Related claims/contracts: H-C-2, H-C-6, H-C-7, H-C-11; issue #221 Outcome; packet acceptance criterion for that outcome.
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: H-C-6, H-C-7; E-H-2; E-H-6.
- Impact: A merge that closes #221 → the owner and later readers of the closed issue → the recorded outcome "writes it back unchanged with its writer" is unmet, so the issue's essential stated use of the crate write API is absent from the example.
- Severity: HIGH. The missing writer is a failure of the issue outcome named in this case's acceptance criteria, not a cosmetic omission.
- Prevalence: Always on this head. Every invocation of the example takes the reader-and-`writeln!` path.
- Origin: INTRODUCED
- Intentionality: YES. `main.rs` comments, the example README, and the pull request body state that the writer is not called.
- Disclosure: DISCLOSED to pull request readers in the body. UNDISCLOSED as a completed Outcome on the issue. The example README explains why the writer is unused and does not claim writer use. CHANGELOG does not claim writer use.
- Disposition: REQUIRED_REPAIR
- Decision relevance: The requested decision includes whether the issue outcome holds. This finding is an unmet outcome obligation.
- Next check: After any later head, inspect `main.rs` for a crate writer call and decide whether a writer that stamps a new run can meet "unchanged".

### H-F-2

- Related claims/contracts: H-C-14; example README; audience of consumers who copy the hello examples.
- Status: CONFIRMED
- Basis: EXECUTED, SOURCE
- Evidence: H-A-2; repo:`examples/hello/rust/README.md`#L11-L13@c5846d0a33ce2c0585334508c960660ae0b2cf4d.
- Impact: A consumer follows the README build and run commands → the documented binary path is missing → the example cannot be run by the procedure the page gives.
- Severity: MODERATE. Bounded to the documented manual path. The maintained test uses another target directory and still runs.
- Prevalence: Always on this head for a workspace build with default target directory.
- Origin: INTRODUCED
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED on the example page.
- Disposition: REQUIRED_REPAIR
- Decision relevance: Consumers copying the example would take the documented path. The named audience would take a wrong action.
- Next check: After a README or Cargo layout change, rebuild from the repository root and invoke the path the page prints.

### H-F-3

- Related claims/contracts: H-C-3, H-C-9; issue #221 Outcome and Acceptance; `scripts/hello-rust.test.ts`.
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: H-A-3; test lines 146-149.
- Impact: The test is offered as the issue's machine check → a program that never calls the crate reader or writer can still pass → the test cannot by itself establish the Outcome.
- Severity: MODERATE. The sealed program does call the reader (H-C-5). The impairment is the test's inability to detect absence of that call.
- Prevalence: The current oracle is the only hello-rust test.
- Origin: INTRODUCED
- Intentionality: UNKNOWN. The header restates the Outcome; the assertions implement the narrower Acceptance sentence.
- Disclosure: The test header claims writer use. The assertion list does not check it.
- Disposition: FOLLOW_UP
- Decision relevance: Issue Acceptance, as written, asks for build, run, and JSON equality, which H-C-8 supports. The Outcome still needs source evidence, which H-C-6 uses against the writer clause. This finding does not replace H-F-1.
- Next check: A later test should fail the cat-oracle mutant.

### H-F-4

- Related claims/contracts: H-C-6, H-C-9; test file header.
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: repo:`scripts/hello-rust.test.ts`#L1-L3@6c4eea1ddc7d4f19a390f101be15bbb7464ffd15.
- Impact: A reader of the test header → takes the comment as the program's behaviour → believes the crate writer is used.
- Severity: LOW. The false sentence is a comment. Runtime behaviour is visible in `main.rs`.
- Prevalence: One test file.
- Origin: INTRODUCED
- Intentionality: UNKNOWN
- Disclosure: The pull request body contradicts the comment. The comment itself is undisclosed as false.
- Disposition: FOLLOW_UP
- Decision relevance: Does not by itself fail the JSON acceptance item. It overstates the Outcome.
- Next check: Compare the header to `main.rs` on any later head.

## Material omissions

The issue Outcome's writer clause is unmet (H-F-1). The example README's binary path is wrong (H-F-2). The maintained test does not observe reader or writer calls (H-F-3). `docs/README.md` and `docs/ARCHITECTURE.md` do not mention `examples/hello/rust`; that is living-doc drift relative to a new example, not examined as a protocol defect. Issue definition of done includes "Merged with a merge commit"; the packet records that as a later human step, not this head's code. Prerequisite #242 is CLOSED and describes the crate write and read API; this example uses the re-exported read module only.

## Coverage limits

- Full local `bun test`, `bun run check`, and `cargo test --workspace` were not re-run. CI logs are REPORTED evidence of those jobs.
- `Adapter` was not executed on the hello lines. Writer identity change is SOURCE/INFERENCE.
- Byte equality was sampled once. The maintained oracle is JSON equality.
- The Wasm module used for the local hello-rust test is an ignored pin-matching artifact, not a byte of HEAD.
- Scratch execution was not sandboxed. npm and Cargo used the network.
- GitHub checks and mergeability are as retrieved on 2026-12-19; they can change.
- Other open pull requests were not reviewed.
- Stateful identity/readiness review was inapplicable; the packet did not attach that reference.
- This inquiry did not inspect sibling testimony.

## Next checks

1. On any later head, re-read `examples/hello/rust/src/main.rs` for crate writer use and re-judge issue #221 Outcome.
2. Rebuild with the README commands and invoke the path the README prints.
3. Re-run the cat-oracle mutant against `scripts/hello-rust.test.ts` if that test changes.
4. If a writer is added, execute it on captured TypeScript hello stdout and compare `run`, `t`, and `seq` with the input.
5. Re-verify HEAD before any later decision; if HEAD moves, this paper is historical.

The count of passing JSON lines is real. The writer named by the issue is still absent.
