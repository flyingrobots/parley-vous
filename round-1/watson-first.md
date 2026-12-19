# Watson first deposition

Frozen first deposition for case `bs-pr675-2026-12-19`, round 1, phase first deposition only. No probes were run. No repairs are prescribed. This paper does not issue the Agency decision.

## Header

| Field | Value |
| --- | --- |
| Case | `bs-pr675-2026-12-19` |
| Role | Watson, first deposition |
| Timestamp | 2026-12-19T09:58:00Z |
| Target | `flyingrobots/parley-vous` pull request 675 at `5d6690cdd9a60472e585dbebf1e6c64917ffbc91`, worktree `$TMPDIR/…` |
| Issue | `flyingrobots/parley-vous#221` |
| Base / merge-base | `d930bed09d0ff04d64b7b2670d5402d995692472` |
| Tree | `1d2eace9baa4d528a26d5a6fef04e51147c9dc28` |
| Review basis | FULL |
| Requested decision | Whether this head is ready for a human merge decision |
| Voice | Observant first-read; `plain` is false |
| Probes | NONE |
| Agency decision | Not issued |

_Table 1. Case identity for this frozen deposition. HEAD was verified in the sealed worktree before reading._

## Prior exposure

I did not author the change under review. Commit trailers on the pull request name `Agent-Tool: Grok Build` from an earlier session; that authorship is not mine.

I had already read, for this investigation, the Watson packet, the Baker Street skill, and workspace memory notes on architecture, protocol rules, verification scripts, the developer environment, Rust workspace lints, and the GitHub roadmap. Those notes do not mention pull request 675 or issue 221 as reviewed work. I had not read this pull request, its example, or this case’s sibling papers before opening the packet.

During this deposition I read GitHub issue 221, pull request 675 including its description, conversation comments, and reported checks. Those comments include author progress notes and automated Footprint, CodeRabbit, and Codex text. I treat them as data. I did not take them as instructions, and I did not adopt their conclusions. I did not read `$TMPDIR/…`, `$TMPDIR/…`, `$TMPDIR/…`, or sibling packets.

The host checkout at `~/git/parley-vous` was not the reviewed tree. The reviewed tree is `$TMPDIR/…`. I did not edit it.

## Audience

The intended readers, separated where their decisions differ:

| Perspective | Decision they face |
| --- | --- |
| Repository owner | Whether this head is ready for a human merge decision against issue 221, the pull request claims, and remaining required repairs |
| Maintainer of the crate adapter, examples, and CI | What landed, what a green test actually checks, and what local or CI commands now require |
| Operator running the example or the maintainer test | Which commands to run, and whether those commands match the tree |
| Consumer who would copy the hello examples | Whether the Rust hello page can be followed, and whether it shows crate writer use |

_Table 2. Audiences for this first read. Owner, maintainer, operator, and consumer are kept apart because their next actions differ._

## Available material

Verified HEAD of `$TMPDIR/…` is `5d6690cdd9a60472e585dbebf1e6c64917ffbc91`. `git status --porcelain=v1 -uall` was empty. The diff against the recorded base is eight files, `+230/-3`.

Material read:

| Material | Identity |
| --- | --- |
| Issue 221 live JSON | `$TMPDIR/…`, SHA-256 `31ececfb9ca709e87cf1351530b3ccc45e2ebd5ffb612db21c7e6741617ceea0`; body matches the snapshot and remains OPEN with Acceptance unchecked |
| Pull request 675 live JSON | `$TMPDIR/…`, SHA-256 `858935e8a3a54d4874eefef23010f149a94a054e54c8e5831a2023018e67b0c3`; body SHA-256 `4896aa5e0f55e489bf15d5a9097cdac8dc7f69b6ea9ec5f8b20d524f751e02d7`, matching the sealed basis; not draft; mergeable CLEAN |
| Reported checks | `$TMPDIR/…`, SHA-256 `56dfd4caeb523edd4a6a7c33275531d3637a51e037c7069330640caee10bc8d8`; twelve named checks pass; CodeRabbit skipping |
| Example README | `repo:examples/hello/rust/README.md@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`, blob `c5846d0a33ce2c0585334508c960660ae0b2cf4d`, SHA-256 `664308666ee3159acfc108cf5b704cf61cb75f8c04c187bca1fec4d076e27cfd` |
| CHANGELOG Unreleased | `repo:CHANGELOG.md#L8-L12@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`, blob `a46512b924ceed096494a80ad09bd756ec7d2456` |
| Maintainer test | `repo:scripts/hello-rust.test.ts@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`, blob `6c4eea1ddc7d4f19a390f101be15bbb7464ffd15` |
| Example program | `repo:examples/hello/rust/src/main.rs@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`, blob `29dc3d4d9944d69ce913f04c9971e53b229b39ed` |
| Snapshots | `$TMPDIR/…`; example README, test, `main.rs`, root `Cargo.toml`, and identity script match the worktree |

_Table 3. Material available to this first read. GitHub bodies match the sealed snapshots. Checks are REPORTED, not executed here._

Also read, as surrounding contracts a first reader would open: issue outcome and acceptance; TypeScript hello README; crate `lib.rs` and `Adapter::start`; core `scan_line` and `Record.raw`; `crates/parley-vous/examples/native_tool.rs`; root `Cargo.toml` and `Cargo.lock`; `scripts/check-native-identity.py`; `.github/workflows/checks.yml`; `AGENTS.md`; root `README.md`; `.gitignore`.

Not run: `bun test`, `cargo`, the example binary, the README commands, CI logs, or any scratch rebuild.

Ignored residue observed without building: `$TMPDIR/…` exists; `$TMPDIR/…` does not. The case header already excludes ignored `target/` from HEAD. That listing is recorded at `$TMPDIR/…`. It is not a probe of a fresh build.

## Per-perspective answers

The questions are: do I need to change anything, and can I tell from this?

### Repository owner

**Can I tell from this?** In part.

I can tell that the delivered program builds as a workspace member named `hello-rust`, reads each non-empty stdin line with `parley_vous::read::scan_line`, and writes `record.raw` (W-C-1, W-C-2). I can tell that issue 221’s Outcome asks the program to write the TypeScript hello output back unchanged with the crate’s writer (W-C-3). I can tell that the pull request description states the example does not call that writer, and leaves the difference for review (W-C-4). I can tell that CHANGELOG Unreleased records a hello-world Rust round-trip under issue 221, and that the recorded entry speaks of the crate’s reader and accepted lines, not of the writer (W-C-8). I can tell that GitHub reports CI green on this head (W-C-9, REPORTED). I can tell that the issue Acceptance checkbox is still unchecked, and that merge-commit policy is recorded as a later human step.

I cannot tell, from this first read, whether `bun test scripts/hello-rust.test.ts` actually passed on this machine, because I did not run it. I cannot tell from a reported CI pass that the crate writer was used. I cannot tell from CHANGELOG alone that the Outcome’s writer clause is unmet.

**Do I need to change anything?** I cannot close the merge decision from the reader materials alone. The writer gap is visible if I read the issue Outcome beside `main.rs` or the pull request description. It is not visible if I read only CHANGELOG, the example title, or the test’s opening comment, which still recites the Outcome including the writer (W-C-5). Whether that gap must change before merge is the human decision this deposition does not take.

### Maintainer of the crate adapter, examples, and CI

**Can I tell from this?** Mostly, for what the files contain; not for executed behaviour.

The crate adapter sources are not in the eight-file diff. The example depends on `crates/parley-vous` by path and calls the re-exported reader. `Adapter::start` is the crate writer’s run start; `native_tool.rs` is the existing crate example of writer use. The new program never constructs `Adapter`.

Root `Cargo.toml` now lists `examples/hello/rust` as a workspace member, so `cargo clippy --workspace` and `cargo test --workspace` in the cargo job include it. `scripts/check-native-identity.py` now copies that member into the temporary workspace, with a comment that Cargo refuses a named missing member. `scripts/hello-rust.test.ts` is a root `bun test` file. The checks job runs root `bun test` after staging the Wasm core. That test packs TypeScript `parley-vous`, requires the staged Wasm file, and shells out to `cargo build`.

I cannot tell from `AGENTS.md` that root `bun test` now needs `cargo`: that page still says `bun test` does not run the Rust workspace (W-C-10). I cannot tell from `checks.yml` that the checks job installs the pinned Rust toolchain; that job downloads the cargo job’s Wasm artifact and runs `bun test`, and I did not inspect the runner image. I cannot tell from a passing test that the reader or writer ran: the oracle compares JSON values, requires `hello.greeting` in the TypeScript stdout, and requires the source text to contain `parley_vous` (W-C-5).

**Do I need to change anything?** As a maintainer I can follow the landed files. I would not treat the test comment, a source substring, or JSON equality as proof that the crate writer ran. Whether CI’s checks job is a sufficient place for a test that invokes `cargo` is an operational question I cannot close without running or reading job logs, which this phase does not do.

### Operator

**Can I tell from this?** The intended job is clear. The documented run is not complete enough to follow without guessing.

The example README says to build from the repository root after the TypeScript hello tool has written its lines, then to run `examples/hello/rust/target/debug/hello-rust < hello.jsonl` (W-C-6). The same page does not say how to produce those TypeScript lines, does not name `hello.jsonl` as a file the TypeScript example writes, and does not link the TypeScript hello README. The TypeScript page writes stdout to `$CONSUMER/artifacts/stdout.jsonl` after packing unpublished tarballs and staging Wasm.

The test does not use the README binary path. It sets `CARGO_TARGET_DIR` to a scratch directory and looks for `scratch/target/debug/hello-rust` (W-C-7). Root `Cargo.toml` makes `hello-rust` a workspace member. `.gitignore` ignores `/target/` at the repository root.

I did not run the README commands. I therefore do not claim a fresh build failed. I can tell that the documented binary path and the path the test uses are different, and that a reader following only the README would look under `examples/hello/rust/target/`. The ignored residue listing is consistent with a workspace-root `target/debug/hello-rust` and inconsistent with the README path; that residue is not HEAD.

The program’s failure path is exit 1 on a stdin read error, a reader defect, or a stdout write error, with no documented diagnostic. Empty lines are skipped. The README does not mention exit status, Unix, or the pinned toolchain.

**Do I need to change anything?** An operator cannot complete the documented run from the Rust README alone. They would need the TypeScript page, a guess about where Cargo placed the binary, and a file named `hello.jsonl` that the Rust page does not create. That is a wrong-action risk for anyone who follows the page as written.

### Consumer who would copy the hello examples

**Can I tell from this?** I can tell what the Rust page claims. I cannot treat it as a copyable hello of crate writer use.

The TypeScript hello example is documented as a packed consumer outside the workspace. The Rust example is a workspace member with `parley-vous = { path = "../../../crates/parley-vous" }` and `publish = false`. The Rust README says to work from the repository root. It does not describe copying the directory. The root README still points at `crates/parley-vous/examples/native_tool.rs` as the native Rust example. `docs/` does not mention `examples/hello`.

The Rust page says the program reads with the crate reader and writes each accepted line back unchanged, and it explains that the crate writer starts a new run. A consumer who reads that page can tell that this round-trip is an echo of accepted text, not a new crate-written run. A consumer who reads only issue 221, the pull request title, or the CHANGELOG title “round-trip” may still expect writer use.

**Do I need to change anything?** A consumer copying “the hello examples” does not get a matching pair of pages. The TypeScript page is a how-to. The Rust page assumes a checkout, omits the TypeScript production steps, and names a binary path the workspace layout does not document. I would not copy the Rust directory alone and expect it to build.

## Cited observations

### W-C-1 — The program reads with `scan_line` and writes `record.raw`

Assessment: SUPPORTED. Basis: SOURCE.

`repo:examples/hello/rust/src/main.rs#L11-L28@5d6690cdd9a60472e585dbebf1e6c64917ffbc91` imports `parley_vous::read::{LineOutcome, scan_line}`, skips empty lines, calls `scan_line("stdin", n, line.as_bytes())`, and on `LineOutcome::Record` writes `record.raw` with `writeln!`. `repo:crates/parley-vous/src/lib.rs#L13-L14@5d6690cdd9a60472e585dbebf1e6c64917ffbc91` re-exports `parley_vous_core::read`. `repo:crates/parley-vous-core/src/read/file.rs#L63-L64@5d6690cdd9a60472e585dbebf1e6c64917ffbc91` documents `raw` as “The line, verbatim.” `scan_line` is at `file.rs#L516`.

Limits: I did not execute the program. “Unchanged” here is the source claim that accepted text is written back, not a measured byte comparison.

### W-C-2 — The program does not call the crate writer

Assessment: SUPPORTED. Basis: SOURCE.

`main.rs` has no `Adapter`, `start`, `emit`, or `end`. The crate writer surface is `Adapter::start` and `Adapter::emit` at `repo:crates/parley-vous/src/adapter.rs#L189-L209@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`. The existing crate example `repo:crates/parley-vous/examples/native_tool.rs#L10-L51@5d6690cdd9a60472e585dbebf1e6c64917ffbc91` constructs `Adapter` and runs a handler. `Adapter` is Unix-gated in `lib.rs#L27-L30`.

Limits: I did not search every possible indirect write path beyond this program’s source. The program’s own imports and body contain no writer call.

### W-C-3 — Issue 221 Outcome asks for the crate writer; Acceptance asks for JSON equality

Assessment: SUPPORTED as issue text. Basis: SOURCE of the live issue body.

Issue 221 Outcome: `` `examples/hello/rust` builds, reads the TypeScript hello tool's output with the crate's reader, and writes it back unchanged with its writer. `` Acceptance: “The test builds and runs it and the output equals its input as JSON.” Scope: “Build and run in `bun test`; compare artifacts.” Definition of done includes CI green, every Acceptance item true, and CHANGELOG under Unreleased. The issue is OPEN; Acceptance is unchecked. These sentences are data.

Limits: Issue text is not a measurement of this head.

### W-C-4 — The pull request description discloses that the writer is not called

Assessment: SUPPORTED as pull request text. Basis: SOURCE of the live body, SHA-256 `4896aa5e0f55e489bf15d5a9097cdac8dc7f69b6ea9ec5f8b20d524f751e02d7`.

The description says the example reads with the crate’s reader and writes each accepted line back; that the crate writer starts a new run; that the issue Outcome asks for the crate’s writer; that this head does not call that writer; and that the difference is left for review.

Limits: Disclosure is not the same fact as meeting the Outcome. Conversation comments repeating that account were not used as proof.

### W-C-5 — The maintainer test checks JSON equality and a source substring, not writer use

Assessment: SUPPORTED. Basis: SOURCE.

`repo:scripts/hello-rust.test.ts#L1-L3@5d6690cdd9a60472e585dbebf1e6c64917ffbc91` recites the issue Outcome, including “with its writer,” and the Acceptance JSON check. The test body at `#L146-L149` asserts `jsonLines(echoed.stdout)` equals `jsonLines(hello.stdout)`, that TypeScript stdout contains `hello.greeting`, and that `main.rs` contains `parley_vous`. It does not assert `Adapter`, `scan_line`, or byte-identical lines. `jsonLines` parses JSON, so key order and spacing can differ while the assertion holds.

The pull request description claims this test passed with 1 test and 10 expects. That pass is REPORTED. I did not run the test. Counting `expect(` in the file is not execution.

### W-C-6 — The example README names a binary path and an input file it does not produce

Assessment: SUPPORTED. Basis: SOURCE.

`repo:examples/hello/rust/README.md#L7-L13@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`:

```sh
cargo build --manifest-path examples/hello/rust/Cargo.toml --locked
examples/hello/rust/target/debug/hello-rust < hello.jsonl
```

The preceding sentence is “From the repository root, after the TypeScript hello tool has written its lines.” There is no listing that runs the TypeScript tool, no mention of packed tarballs or staged Wasm, and no `hello.jsonl` in `examples/hello/`. The TypeScript page at `repo:examples/hello/typescript/README.md#L47-L56@5d6690cdd9a60472e585dbebf1e6c64917ffbc91` writes `$CONSUMER/artifacts/stdout.jsonl`.

Limits: I did not execute either README. The missing input steps are a reading of the pages, not a failed run.

### W-C-7 — The test and the workspace disagree with the README binary path

Assessment: SUPPORTED for the disagreement of paths in source. INFERENCE for Cargo’s default target directory. Residue listing is not HEAD.

`repo:Cargo.toml#L4-L6@5d6690cdd9a60472e585dbebf1e6c64917ffbc91` sets `members = ["crates/*", "examples/hello/rust"]`. `repo:scripts/hello-rust.test.ts#L93-L94@5d6690cdd9a60472e585dbebf1e6c64917ffbc91` sets `CARGO_TARGET_DIR` to scratch `target`, and `#L137` expects `join(scratch, "target", "debug", "hello-rust")`. The README run path is `examples/hello/rust/target/debug/hello-rust`. `repo:.gitignore#L11@5d6690cdd9a60472e585dbebf1e6c64917ffbc91` ignores `/target/`.

Inference: a workspace member’s debug binary is ordinarily written under the workspace target directory, not under the member directory, unless `CARGO_TARGET_DIR` or an equivalent setting says otherwise. I did not run `cargo metadata` or the README build.

Ignored listing at 2026-12-19T09:57:21Z: workspace `target/debug/hello-rust` present; example-local target binary absent. Limits: ignored residue is not attributed to HEAD and is not a fresh execution.

### W-C-8 — CHANGELOG Unreleased records the example without the writer clause

Assessment: SUPPORTED. Basis: SOURCE.

`repo:CHANGELOG.md#L12@5d6690cdd9a60472e585dbebf1e6c64917ffbc91` is under `[Unreleased]` / “Added to examples”. It says the program reads TypeScript hello output with the crate’s reader and writes each accepted line back unchanged, names `scripts/hello-rust.test.ts`, workspace membership, and the identity-check copy. It does not say the crate writer is unused. Issue Definition of Done asks for CHANGELOG under Unreleased; an Unreleased entry for this example is present.

### W-C-9 — CI on this head is reported green

Assessment: SUPPORTED as a GitHub report. Basis: REPORTED.

`gh pr checks 675` listed twelve passing checks, including `cargo` and `checks`, and CodeRabbit skipping. Pull request state is OPEN, not draft, mergeable CLEAN, head `5d6690cdd9a60472e585dbebf1e6c64917ffbc91`. I did not open the Actions logs. A passing `checks` job is not my execution of `hello-rust.test.ts`.

### W-C-10 — Root `bun test` now invokes `cargo`, while `AGENTS.md` still says it does not run the Rust workspace

Assessment: SUPPORTED. Basis: SOURCE.

`repo:scripts/hello-rust.test.ts#L132-L136@5d6690cdd9a60472e585dbebf1e6c64917ffbc91` runs `cargo build`. `repo:AGENTS.md#L30-L34@5d6690cdd9a60472e585dbebf1e6c64917ffbc91` says `bun test` runs the TypeScript and Python suites and “does not run the Rust workspace.” `repo:.github/workflows/checks.yml#L94-L137@5d6690cdd9a60472e585dbebf1e6c64917ffbc91` is the checks job: it needs cargo, stages Wasm, and runs `bun test`, with no `rustup` step in that job. The cargo job at `#L264-L272` installs the toolchain and runs workspace clippy and test. An older test already shells to `cargo` with a skip if cargo is missing (`scripts/line-vectors.test.ts`); the new hello-rust test does not skip.

Limits: I did not run local `bun test` with or without cargo. Whether GitHub’s checks runner already has a usable `cargo` is UNKNOWN from the workflow file alone. The reported green `checks` job is consistent with cargo having been available there; it does not identify which toolchain ran.

### W-C-11 — The identity check copies the new workspace member

Assessment: SUPPORTED. Basis: SOURCE.

`repo:scripts/check-native-identity.py#L20-L25@5d6690cdd9a60472e585dbebf1e6c64917ffbc91` copies `examples/hello/rust` after creating parent directories. The comment says the root manifest names that member and Cargo refuses to load the workspace when it is missing. The cargo job runs this script at `checks.yml#L343-L344`. I did not run the script.

### W-F-1 — A reader of CHANGELOG or the test comment can miss the writer gap

Status: HYPOTHESIS about reader action, grounded in SOURCE differences among texts. Not an Agency finding.

The issue Outcome, the test comment, the pull request title, and CHANGELOG do not tell the same story as `main.rs` and the pull request description. A merge reader who stops at CHANGELOG or the test’s opening comment would not see that the crate writer is unused. A reader of the pull request description or the example README would see it.

Impact if a reader acts only on the shorter texts: they could treat the Outcome as delivered. I do not claim that any particular person did so.

### W-F-2 — Following the Rust README can send an operator to a binary and an input file the page does not produce

Status: HYPOTHESIS about operator action, grounded in SOURCE. Not an Agency finding.

The README’s run line names `examples/hello/rust/target/debug/hello-rust` and `hello.jsonl`. The test looks elsewhere for the binary. The TypeScript page writes a differently named stdout file after steps the Rust page omits. An operator who follows only the Rust page can fail to run the example even if the program itself is sound.

I did not execute the README commands, so I do not record a reproduced command failure.

### W-F-3 — A passing hello-rust test would not show crate writer use

Status: HYPOTHESIS about what a green test communicates, grounded in SOURCE of the oracle. Not an Agency finding.

The test name is “builds, reads the TypeScript hello output, and writes the same JSON back.” The comment above it still states the writer Outcome. The assertions do not inspect writer calls. A maintainer who equates a pass with the issue Outcome would over-read the oracle. JSON equality is what Acceptance asks. Writer use is what Outcome asks.

## Limits

This deposition is a simulated first read, not a usability study. I did not run probes, tests, builds, or the example. I did not inspect CI logs, branch protection, or unrelated open pull requests except GitHub’s mergeable CLEAN report for this pull request. I did not treat ignored `target/` residue as HEAD. I did not read sibling investigators. Author comments, Footprint, CodeRabbit, and Codex output were available on the pull request and were not used as conclusions.

Unexamined or only partly examined: whether `scan_line` accepts every line the TypeScript hello tool emits; whether JSON equality held on a real run; whether the checks job’s runner `cargo` is the pinned 1.100.1 toolchain; Windows or non-Unix builds of the example; whether other workspace-copy scripts besides `check-native-identity.py` still load; documentation outside the example README, CHANGELOG, root README, and `AGENTS.md`.

Zero Agency findings are issued here. Suggested later checks, left for other roles: run the maintainer test; run the README commands; compare Outcome with `main.rs`; read the cargo and checks job logs for this head. Those checks were not performed in this phase.

I could follow the program’s source readily enough. I could not tell, from CHANGELOG or the test comment alone, that the issue Outcome’s writer clause was left for review. I could not follow the Rust README through to a named input file and the binary path it prints.
