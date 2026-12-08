# The core's doctor: checking a captured run

The Rust core checks a captured run against the specification in `parley_vous_core::doctor`: given the bytes a program wrote to stdout and stderr and its receipt, or the receipt alone, `doctor::check` returns each violation by rule, section, stream and line, and a summary. It is the migration of `scripts/doctor.ts` (flyingrobots/parley-vous#436), with that script's verdicts as the oracle, except where the specification says the script is wrong. The `parley-vous doctor` command that prints these findings is not built yet: see [What is not done](#what-is-not-done).

## The rules

The rules are the TypeScript doctor's, R1 to R10, applied in the same order, so the findings come out in the same order. Table 1 lists them and where each lives.

| Rule | What it checks | Spec | Module |
| --- | --- | --- | --- |
| R1 | What is not a line or not a protocol line: an unterminated fragment, a blank line, a line that is not a JSON object, a line whose text §1.5 makes invalid | §1, §1.1, §1.4, §1.5, §5.4 | `doctor/lines.rs` |
| R2 | The envelope: `event`, `t`, `seq`, `run` and `_schema` on every line; `t` and `seq` integers from 0 to 2^53-1; `_schema` a pair of strings | §1.3, §1.5 | `doctor/envelope.rs` |
| R3 | A repository pair validated against the schema for exactly that pair, by the core reader's `Validator`; a pair the core ships no schema for is reported, never validated | §4.5, §4.6, §4.7 | `doctor/envelope.rs` |
| R4 | The bootstrap line first on stdout at `seq` 0, never in the receipt; or a startup failure alone, at `seq` 0 | §3.1, §3.2 | `doctor/start.rs` |
| R5 | The receipt exists, and its head is first and names the bootstrap's run, tool and version | §3.1, §5 | `doctor/start.rs` |
| R6 | One run and one counter: every line names the run, and copies of one `(run, seq)` agree and appear once per stream | §1.3 | `doctor/copies.rs` |
| R7 | The terminal event: stdout and the receipt end with the named run's `end`, at the final `seq`, nothing after it, and a status that agrees with the errors | §3.3, §3.4 | `doctor/terminal.rs` |
| R8 | `end.redacted` agrees with the head's `redacted` and the `redaction` events, failing closed only with status 4 | §3.3 | `doctor/terminal.rs` |
| R9 | Each of the named run's lines on the streams has a copy or a sidecar in the receipt | §5 | `doctor/terminal.rs` |
| R10 | A discovery run that succeeded lists the `parley-vous.startup.failed` schema | §4.2 | `doctor/terminal.rs` |

_Table 1. The doctor's rules. A receipt read alone gets R1 to R3 and its own R5 to R8 (`doctor/alone.rs`); R4 and R9 need the streams._

Each complete line goes through the core reader's `read::scan_line`, so the doctor quarantines exactly what every reader of the core quarantines. A JSON object with no usable `run` and `seq` is still a protocol line here, and R2 says what it lacks. A line beyond the reader's limits, such as one nested deeper than 127 levels, is not invalid (§1.5): it is not judged and is counted in the summary's `partial`, beside the tool-owned and unknown pairs R3 did not validate.

## The oracle and the divergences

`scripts/doctor-oracle.ts` builds 56 captured runs from `scripts/fixtures/doctor/`, each a change to a conforming run, a startup failure or a `parley-vous open --help` run of the crate's command, and writes each under `crates/parley-vous-core/tests/fixtures/doctor/<case>/` with `oracle.json`, what `scripts/doctor.ts` says of it. `scripts/doctor-oracle.test.ts`, in `bun test`, fails when a committed case is not what the script writes, and `crates/parley-vous-core/tests/doctor_oracle.rs` holds the core to every `oracle.json`: the same violations in the same order, by rule, section, stream and line, and the same summary. A case where the specification rules against the TypeScript doctor carries a hand-written `divergence.json` with the section and the core's verdict, and the test fails if the oracle ever agrees with it. Table 2 lists them.

| Case | TypeScript doctor | Core | Spec |
| --- | --- | --- | --- |
| `repeated-member-name`: a stderr line that repeats `code` | Parses it, keeps the last value, reports nothing | `R1.invalid_line`: the line is quarantined and is no evidence | §1.5 rule 2 |
| `t-written-with-a-fraction`: `t` written `1795326412370.0` | Reads the integer, reports nothing | `R1.invalid_line`: an integer field with a fraction is not an integer on a line | §1.5 rule 1 |
| `t-above-the-largest-integer`: a tool's own result with `t` 9007199254740993 | Reports nothing: JavaScript rounds it to a double | `R2.t` on both copies | §1.3, §1.5 rule 1 |
| `end-receipt-not-absolute`: `end.receipt` a relative path | Accepts any value for a `parley-vous-*` format | `R3.invalid` on both copies: the core decides the format | §4.7 |
| `seq-below-zero`: a stderr warning at `seq` -1 | `R2.seq`, `R3.invalid` and `R9.not_retained` | `R1.invalid_line` only: the core reader quarantines a line its `seq` cannot place, so it is no evidence for later rules | §1.3, §1.5 |
| `alone-negative-seqs`: a receipt alone whose head and end have negative `seq` | `R2.seq` and `R3.invalid` on each, and the run judged | `R1.invalid_line` on each, then `R5.head_first` and `R7.receipt_no_end`: no protocol line is left | §1.3, §1.5 |

_Table 2. Where the core is not the TypeScript doctor. Each is the core reader's ruling on a line, applied before any rule of the doctor; the problem texts differ too, and are not compared._

The wording of a finding's `problem` is the core's and is not held to the TypeScript doctor's: the oracle compares rules, sections, streams, lines and the summary.

## What is not done

The rules are in the core; three things are not, and one of them needs the owner. Table 3 lists them.

| Piece | Why not yet |
| --- | --- |
| The `parley-vous doctor` command and its output lines | Every line the command prints must be built by the core and valid against a published schema. The TypeScript doctor's `parley-vous.tooling.doctor` lines cannot be: the core treats every `parley-vous.` id as the repository's own, so it neither holds nor publishes a tool's document for one (`bridge/start.rs`, `bridge/asked.rs`), and the core reader would report the doctor's own lines as an unknown repository pair. The output needs a decision: a new message in the SDL, a tool-owned id outside the `parley-vous.` prefix, or the existing `warning` and `error` lines |
| `--history SEGMENT` | The segment inspection (`inspectSegment`: projections, gaps, torn lines) is not ported |
| `--human` | Prose rendering waits for the core's `--human` decision |

_Table 3. The doctor's remaining work under flyingrobots/parley-vous#436._

Until the command lands, `scripts/doctor.ts` remains the doctor a release runs (flyingrobots/parley-vous#224).
