# The core's doctor: checking a captured run

The Rust core checks a captured run against the specification in `parley_vous_core::doctor`: given the bytes a program wrote to stdout and stderr and its receipt, or the receipt alone, `doctor::check` returns each violation by rule, section, stream and line, and a summary. It is the migration of `scripts/doctor.ts` (flyingrobots/parley-vous#436), with that script's verdicts as the oracle, except where the specification says the script is wrong. The `parley-vous doctor` command prints one `parley-vous.doctor.violation` line per finding and one `parley-vous.doctor.summary` line, built by [`doctor::records`](../../../crates/parley-vous-core/src/doctor/records.rs).

## The rules

The rules are the TypeScript doctor's, R1 to R10, applied in the same order, so the findings come out in the same order. Table 1 lists them and where each lives.

| Rule | What it checks | Spec | Module |
| --- | --- | --- | --- |
| R1 | What is not a line or not a protocol line: an unterminated fragment, a blank line, a line that is not a JSON object, a line whose text §1.5 makes invalid | §1, §1.1, §1.4, §1.5, §5.4 | `doctor/lines.rs` |
| R2 | The envelope: `event`, `t`, `seq`, `run`, `producer` and `_schema` on every line; `t` and `seq` integers from 0 to 2^53-1; `producer` shape; `_schema` a pair of strings | §1.3, §1.5 | `doctor/envelope.rs` |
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

## The lines the command prints

The owner chose option A on flyingrobots/parley-vous#554: the command's findings are repository messages, declared in the SDL and generated with the others. Each line is a record `doctor::records` builds, and the writer adds `t`, `seq`, `run` and the rest of the envelope. The line's `run` is the doctor's own execution. The run the capture is about is `capture`, absent when the capture names none. `status` is the capture's end status when that status is an integer, and absent otherwise. Neither is written as null.

A clean capture prints the summary and no violation:

```json
{"event":"doctor.summary","t":1797662466546,"seq":2,"run":"01MA6GGRFFMRVN1CX8ZJXCKFCY","producer":{"tool":"parley-vous","v":"0.1.0","hostname":"host"},"passed":true,"verdict":"PARTIAL","claim":"run.conformance","inputs":{"stdout":true,"stderr":true,"receipt":"present"},"obligations":{"checked":["R1.lines","R2.envelope","R4.bootstrap","R5.receipt_head","R6.one_run","R7.terminal","R8.redacted","R9.retention","R10.discovery"],"skipped":[{"obligation":"R3.schema","reason":"2 line(s) not validated in full (tool-owned, unknown schema pair, or beyond reader limits)"},{"obligation":"exit_status.agrees","reason":"no captured process exit status given"}]},"limitations":["R3.schema: 2 line(s) not validated in full (tool-owned, unknown schema pair, or beyond reader limits)","exit_status.agrees: no captured process exit status given"],"violations":0,"lines":{"stdout":3,"stderr":1,"receipt":7},"capture":"01JD3KN8A3B6C1D4E9F2G7H5J8","status":0,"partial":2,"_schema":{"id":"parley-vous.doctor.summary","version":"2.0.0"}}
```

A capture with several violations prints each one, then a summary whose `violations` is that count:

```json
{"event":"doctor.violation","t":1797662466558,"seq":2,"run":"01MA6GGRFWXJ6WRKVAB4PM3ME7","producer":{"tool":"parley-vous","v":"0.1.0","hostname":"host"},"rule":"R2.envelope","section":"§1.3","stream":"receipt","line":4,"problem":"missing run","_schema":{"id":"parley-vous.doctor.violation","version":"1.0.0"}}
```

```json
{"event":"doctor.summary","t":1797662466561,"seq":5,"run":"01MA6GGRFWXJ6WRKVAB4PM3ME7","producer":{"tool":"parley-vous","v":"0.1.0","hostname":"host"},"passed":false,"verdict":"NON_CONFORMING","claim":"run.conformance","inputs":{"stdout":true,"stderr":true,"receipt":"present"},"obligations":{"checked":["R1.lines","R2.envelope","R4.bootstrap","R5.receipt_head","R6.one_run","R7.terminal","R8.redacted","R9.retention","R10.discovery"],"skipped":[{"obligation":"R3.schema","reason":"2 line(s) not validated in full (tool-owned, unknown schema pair, or beyond reader limits)"},{"obligation":"exit_status.agrees","reason":"no captured process exit status given"}]},"limitations":["R3.schema: 2 line(s) not validated in full (tool-owned, unknown schema pair, or beyond reader limits)","exit_status.agrees: no captured process exit status given"],"violations":3,"lines":{"stdout":3,"stderr":1,"receipt":7},"capture":"01JD3KN8A3B6C1D4E9F2G7H5J8","status":0,"partial":2,"_schema":{"id":"parley-vous.doctor.summary","version":"2.0.0"}}
```

The command exits 0 only when `verdict` is `CONFORMS` and 1 when it is `PARTIAL` or `NON_CONFORMING`. A usage error is the core's `startup.failed` with status 3 (spec §3.2), which is not the TypeScript doctor's exit 2. The flags and the statuses are in [the command's reference](core-cli.md).

## What is not done

| Piece | Why not yet |
| --- | --- |
| `--history SEGMENT` | The segment inspection (`inspectSegment`: projections, gaps, torn lines) is not ported |

_Table 3. The doctor's remaining work. `--history` is outside flyingrobots/parley-vous#436._

## The claim model and `--human` (RFC 0001 C10, OG-32)

Every `parley-vous.doctor.summary` names the `claim` it checked, the `inputs` it was given (`stdout`, `stderr`, `receipt`, optional `exit_status`), the `obligations` it checked and skipped (with reasons), and any material `limitations` (flyingrobots/parley-vous#592).

- `verdict` is `CONFORMS` only when `violations` is `0` and every obligation required by `claim` was checked in full on the inputs given.
- `verdict` is `PARTIAL` when `violations` is `0` but at least one obligation required by `claim` was skipped or left unvalidated (`partial > 0` for claims that require `R3.schema`).
- `verdict` is `NON_CONFORMING` when `violations` is greater than `0`, including `R7.exit_status_mismatch` (§3.3) when `--exit-status N` disagrees with the delivered `end.status`.
- Supported claims (`--claim`): `run.conformance` (default), `receipt.conformance`, `schema.validation`, and `protocol.envelope`. A narrower claim can report `CONFORMS` (exit `0`) on the same inputs where a broader claim reports `PARTIAL` (exit `1`), while explicitly listing every un-checked obligation as skipped.
- `--human` / `--humanize` renders prose directly from the `doctor.violation` and `doctor.summary` JSON records, so the human and JSON outputs of one run state the exact same verdict, claim, inputs, obligations, and limitations. Receipts on disk remain canonical JSON Lines.

Hand-written fixtures for OG-32 live under `conformance/og/OG-32/`.

`scripts/doctor.ts` remains the doctor a release runs until a release ships the command (flyingrobots/parley-vous#224). Both new schema versions are drafts under `Unreleased` until that release freezes them.
