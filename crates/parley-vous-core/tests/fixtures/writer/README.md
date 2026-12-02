# Lines written by this repository's writer

Real output of `packages/parley-vous/examples/count.ts`, run with Bun in a scratch directory, with
only the absolute paths rewritten so no machine's home directory is committed: the scratch
directory becomes `/work/count` and the state directory (the default one, under the home
directory) becomes `/work/state`. Every other byte is as the writer wrote it. They are input of
`crates/parley-vous-core/tests/messages.rs`, which reads each `parley-vous.*` line into its type
through `from_line` and requires the same JSON value back.

| File | Command |
| --- | --- |
| `files.stdout.jsonl` | `count.ts files`, stdout |
| `files.receipt.jsonl` | the receipt that run wrote |
| `startup-failed.stderr.jsonl` | `count.ts nonsense`, stderr: a startup failure goes to stderr, stdout is empty, exit 3 |
| `schema.jsonl` | `count.ts --schema` |
| `help.jsonl` | `count.ts files --help` |

Lines whose `_schema.id` is not `parley-vous.*` (here `count.result`) are the tool's own and have
no generated type; the test skips them.

## Which messages each source reaches

The tests read three sources, and only the first is program output.

| Source | Messages |
| --- | --- |
| This writer's output (here) | `command`, `end`, `receipt.head`, `receipt.step`, `run.bootstrap`, `schema`, `startup.failed` |
| The doctor's fixtures, `scripts/fixtures/doctor/` | Lines hand-modelled after the specification, not program output: `end`, `receipt.head`, `receipt.inputs`, `receipt.step`, `redaction`, `run.bootstrap`, `startup.failed`, `warning` |
| Complete examples in the spec and the docs | Hand-written, validated against the schemas by `bun run check`. The only source of `cache.hit`, `error`, `history.transform`, `lens`, `page`, `query` and `sidecar` |

_Table 1. Where each message's lines come from. A test pins the first row._
