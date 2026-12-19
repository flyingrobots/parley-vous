> *SHA-lock HOLMES set the issue beside the program.* “The Outcome asks that the lines be written back with the crate’s writer. The source reads with `scan_line` and writes `record.raw`. The inference that a passing JSON check supplies the missing writer has taken a liberty.”

**F-1 — HIGH — CONFIRMED — REQUIRED_REPAIR.** Issue flyingrobots/parley-vous#221 requires `examples/hello/rust` to build, read the TypeScript hello tool’s output with the crate’s reader, and write it back unchanged with its writer. The sealed program reads with `parley_vous::read::scan_line` and writes the accepted text with `writeln!`. It never constructs `Adapter`. Closed prerequisite flyingrobots/parley-vous#242 is the crate adapter’s write and read API. `EmitRequest.record` is documented as having no `t`, `seq`, or `run`, which the run gives it. A writer probe that emitted a new greeting produced a different run id from the captured hello stream. The pull request body discloses that the writer is unused. Disclosure does not meet the Outcome.

Evidence: `examples/hello/rust/src/main.rs` at `5d6690cdd9a60472e585dbebf1e6c64917ffbc91`; issue 221 Outcome; `crates/parley-vous-core/src/bridge/generated.rs` `EmitRequest`; archived writer-probe comparison.

**R-1.** Make the example write with the crate writer while still reading with the crate reader. If that write API cannot emit the input lines unchanged, the owner must change issue 221 or the write API. A stdout echo is not this repair. After R-1, rewrite the Unreleased CHANGELOG bullet so it matches the delivered behaviour (**R-3**).

> *Watson followed the printed path from the repository root.* “The page tells the reader to run a binary under the example directory. After the documented build, that file is not there. A consumer who obeys the page cannot complete the run.”

**F-2 — MODERATE — CONFIRMED — REQUIRED_REPAIR.** `examples/hello/rust/README.md` says to run `examples/hello/rust/target/debug/hello-rust < hello.jsonl` after `cargo build --manifest-path examples/hello/rust/Cargo.toml --locked`. `hello-rust` is a workspace member. `cargo metadata` places the debug binary at the workspace `target/debug/hello-rust`. The documented run exited 127. The page also does not say how to produce the TypeScript hello stdout or `hello.jsonl`.

Evidence: the example README; root `Cargo.toml` members; archived path listing and exit 127.

**R-2.** Repair the README so the printed run path is the workspace binary unless `CARGO_TARGET_DIR` is set, and so the page says how to produce the TypeScript hello stdout. Re-run the printed commands.

## Follow-ups

**F-3 — MODERATE — CONFIRMED — FOLLOW_UP.** `scripts/hello-rust.test.ts` checks JSON equality, `hello.greeting`, and the substring `parley_vous`. An echo mutant that never called the crate still passed. Issue Acceptance asks for build, run, and JSON equality, which held on the sealed program.

**F-4 — LOW — CONFIRMED — FOLLOW_UP.** CRLF, blank lines, and an unterminated last line are not written back unchanged. The captured TypeScript hello stream was byte-equal.

**F-5 — LOW — CONFIRMED — FOLLOW_UP.** The test header recites the Outcome, including crate writer use. The program does not call that writer.

**F-6 — LOW — CONFIRMED — FOLLOW_UP.** Root `bun test` now runs `cargo build` for this example. `AGENTS.md` still says `bun test` does not run the Rust workspace.

## Checks

Passed, as examined: issue Acceptance JSON equality on the sealed program; crate reader use; Unreleased CHANGELOG entry present; identity check copies the new member; twelve workflow checks reported green on this head; pull request body correctly states that the writer is unused.

Failed: issue 221 Outcome writer clause; README documented run path.

Unexamined or limited: full local `bun test` and `cargo test --workspace` were not re-run; original hello envelope lines were not passed to `Adapter::emit`; local hello-rust tests used a pin-matching ignored Wasm artifact; scratch execution was not sandboxed; merge-commit policy is a later human step.

## Reproduction

From a checkout of `5d6690cdd9a60472e585dbebf1e6c64917ffbc91`:

1. Read `examples/hello/rust/src/main.rs`. Confirm it imports `scan_line` and writes `record.raw`, with no `Adapter` call.
2. Run `cargo build --manifest-path examples/hello/rust/Cargo.toml --locked` from the repository root, then `examples/hello/rust/target/debug/hello-rust`. The second command fails because the workspace binary is `target/debug/hello-rust`.
3. `bun test scripts/hello-rust.test.ts` can pass while those two facts remain true.
