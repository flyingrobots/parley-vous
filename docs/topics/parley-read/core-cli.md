# The `parley-vous` command: query, open and doctor

The crate `parley-vous` builds a command, `parley-vous`, that reads the working directory's receipts from a shell: `query` answers a question with a digest, `open` opens the records a digest names, and `doctor` checks a captured run. It is a thin front over the core: every canonical line it prints is a line the core wrote, and it builds none of its own; `--human` (or `--humanize`) post-composes human-readable prose onto those lines at the stream boundary while keeping every receipt canonical JSON Lines (spec §1.2, §1.6). This page is the reference for its flags, its output and its exit statuses. It is part of flyingrobots/parley-vous#138 and flyingrobots/parley-vous#436.

## Running it

The command is built with the workspace and is not published (flyingrobots/parley-vous#224). Build it and run a read in a directory that has receipts:

```sh
cargo build -p parley-vous --bin parley-vous
target/debug/parley-vous query --asker my-agent --view what-failed
target/debug/parley-vous open 01M93B0VGTTSNVHEGMATDQ9V12:1 --asker my-agent --view what-failed
target/debug/parley-vous doctor --stdout stdout.jsonl --stderr stderr.jsonl --receipt receipt.jsonl
target/debug/parley-vous --schema
```

The first line `query` prints is its bootstrap line, which names the read's own receipt; the digest is its `lens` line, and `end` closes it. The ids `open` takes are the `run` and `seq` pairs a `lens` names.

## Flags

`query` and `open` take the question as flags, and `doctor` takes the capture files as flags. Each flag is given once and followed by its value. Table 1 lists them.

| Flag | Command | Becomes | Default |
| --- | --- | --- | --- |
| `--asker TOOL` | both | `asker.tool` | None: the core refuses a read that names no asker (spec §2.1) |
| `--task TASK` | both | `asker.task` | None; the core never infers it |
| `--view VIEW` | both | `view`: `everything`, `what-ran`, `what-failed`, `how-it-decided` or `what-changed` | None: the core refuses a read with no view |
| `--from MS`, `--to MS` | both | `window`, in milliseconds since the epoch | `0` and `9007199254740991`: the whole history, each bound defaulted on its own |
| `--records N` | `query` | `budget.records` | The core's default of 20 |
| `--bytes N`, `--ms N` | both | `budget.bytes`, `budget.ms` | None. With either and no `--records`, `query` states the core's 20, since a stated budget needs `records` |
| `--fold BOOL` | `query` | `fold` | None: the core folds |
| `--note TEXT` | both | `note` | None |
| `--human`, `--humanize` | both | Human prose stream rendering (spec §1.2, §1.6); the receipt stays canonical JSON Lines | Off: JSON Lines |
| `RUN:SEQ ...` | `open` | `records`, in the order given, split at the last colon | None: the core refuses a drill-down with no ids |
| `--stdout FILE` | `doctor` | the captured stdout | None: the stream was not kept |
| `--stderr FILE` | `doctor` | the captured stderr | None: the stream was not kept |
| `--receipt FILE` | `doctor` | the receipt; a path that is not there is a finding (spec §3.1) | None: only the streams are checked |

_Table 1. The flags._ The working directory is the asker's `cwd`, as the core infers it. `doctor` needs at least one of its three files.

The command checks only the shape of its arguments: a flag it does not know, a flag with no value, a flag given twice, a positional argument to `query`, or an id with no colon. Whether a value is acceptable is the core's decision (`read::plan_query`, `read::plan_open`, [core-query.md](core-query.md), Table 1): a number or a boolean is passed to the core as JSON when the text reads as one, and as text otherwise, so `--records many` is the core's `query.budget_invalid`.

## Output

The command prints what the core writes, and nothing else. `query` and `open` are the bridge's `read` (`Adapter::read`), with `ReadRequest.reader` naming `parley-vous` and the crate's version, so the read is recorded as a run of `parley-vous`, not of `parley-vous-core`. `--schema` and `--help` are the core's discovery of the command's declaration (`Adapter::start`, spec §4.1, §4.2). Table 2 lists the lines.

| Invocation | stdout | stderr |
| --- | --- | --- |
| `query` | `run` (bootstrap), `query`, `lens`, `end` ([core-query.md](core-query.md), step 3; [core-digest.md](core-digest.md), step 8) | A `warning` `read.beyond_reader_limit` when the load held lines back, `read.source_unreadable` when it could not read a source, or `receipt.relocated` when the read's receipt went to the state directory; an `error` on a decline, on receipts that cannot be located, or on a failed sink |
| `open` | `run` (bootstrap), `query` naming the ids, `end` ([core-drilldown.md](core-drilldown.md), step 3) | A `warning` `receipt.relocated` when the read's receipt went to the state directory; an `error`, as for `query` |
| `doctor` | `run` (bootstrap), one `doctor.violation` per finding, one `doctor.summary`, `end` ([core-doctor.md](core-doctor.md)) | A `warning` `receipt.relocated` when the doctor's own receipt went to the state directory |
| `--schema`, `--help`, `<command> --help` | `run`, a `command` line for each command described, a `schema` line for each type, `end` | None |
| A refusal | None | One `startup.failed` |

_Table 2. What each invocation prints._ Each command declares exactly these as its `emits`, so `--schema` describes every line it can print.

`open` prints no protocol line carrying the records it opened. The core's drill-down records each id's outcome in its receipt, in a `receipt.step` whose `detail` counts `asked`, `opened` and the other outcomes, and returns the records in the bridge's answer, which is not a protocol line. Under `--human` / `--humanize`, `open` renders each returned outcome and record body as human prose on stdout while keeping the receipt canonical JSON Lines; printing them as JSON Lines needs a line the core builds (see [What is not done](#what-is-not-done)).

Under `--human` / `--humanize`, `query` renders the core's `lens` digest (view, asker, query id, window, budget, coverage and snapshot coordinates with Table 3a-v fallbacks, non-zero validation count, effective authority, loss, runs with `2.0.0` `reported` and `assessment` outcomes, and records) as prose on stdout, suppresses `run`, `query`, and a zero-status `end`, formats `error`, `warning`, and `startup.failed` lines as prose on stderr, and prints a non-zero `end` summary on stdout. Every stream write propagates sink failures so status `4` still outranks `2` and `3` (spec §3.4).

## Refusals and exit statuses

The command checks its arguments before the bootstrap line, so a usage error is a startup failure: one `startup.failed` line on stderr, nothing on stdout, no receipt, and status 3 (spec §3.2). The line is the core's, written by `write::reserve_run` with the failure as `StartConfig::early_failure`. A question the core refuses writes nothing, so the command reports it the same way, naming the core's code and the flag that stated the refused member:

```json
{"event":"startup.failed","t":1796482297362,"seq":0,"run":"01M93B0VGJM8SYA129G1ZW2A76","producer":{"tool":"parley-vous","v":"0.0.0","hostname":"mac-desk"},"tool":"parley-vous","v":"0.0.0","code":"startup.arguments_invalid","problem":"the arguments could not be interpreted: the read refused them as query.view_unknown: see --view","remedy":"fix the arguments; see the command's --help","_schema":{"id":"parley-vous.startup.failed","version":"1.0.0"}}
```

Table 3 gives every status.

| Case | Line | Status |
| --- | --- | --- |
| The read answered | The read's own | `0`, or `4` when a sink failed |
| The capture conforms | The doctor's own | `0`, or `4` when a sink failed |
| The capture has a violation | The doctor's own | `1`, or `4` when a sink failed |
| The read declined on its budget, or could not locate the receipts | The read's own, with its `error` | `2`, or `4` when a sink failed |
| `--schema` or `--help` | The core's discovery | `0`, or `4` when a sink failed |
| No command named | The core's `startup.unknown_command` | `3`, or `4` when stderr refused the line (spec §3.4) |
| An argument the command cannot take, `--dry-run`, or a question the core refuses | The core's `startup.arguments_invalid` | `3`, or `4` when stderr refused the line (spec §3.4) |
| The read's own run could not start | The core's `startup.failed` | `3`, or `4` when stderr refused the line (spec §3.4) |
| The working directory could not be read | The core's `startup.failed` (`startup.receipt_unwritable`, flyingrobots/parley-vous#427) | `3`, or `4` when stderr refused the line (spec §3.4) |
| The clock gave a time no line can hold | None: no line can be written | `4` |

_Table 3. Exit statuses._ The status of a read that ran is the read's own, as the core's answer gives it.

## What is not done

`doctor --history` is not built ([core-doctor.md](core-doctor.md)). `open` cannot print the records it opened as JSON Lines until the core writes a line that carries them (flyingrobots/parley-vous#426, a decision); `--human` renders the bridge's opened records as prose. The host authority-context check for `local-user` ([host-context.md](host-context.md), flyingrobots/parley-vous#580) exists in `parley_vous::host_context`, and wiring it into read refusal before acquisition is flyingrobots/parley-vous#581.
