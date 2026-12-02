# Lines written by this repository's writer

Real output of `packages/parley-vous/examples/count.ts`, run with Bun in a scratch directory, with
only the absolute paths rewritten (the scratch directory to `/work/count`, the state directory to
`/work/state`) so no machine's home directory is committed. Every other byte is as the writer wrote
it. They are the input of `crates/parley-vous-core/tests/messages.rs`, which parses each
`parley-vous.*` line into its generated type and requires the same JSON value back.

| File | Command |
| --- | --- |
| `files.stdout.jsonl` | `count.ts files` (stdout) |
| `files.receipt.jsonl` | the receipt that run wrote |
| `startup-failed.jsonl` | `count.ts nonsense` (a startup failure, exit 3) |
| `schema.jsonl` | `count.ts --schema` |
| `help.jsonl` | `count.ts files --help` |

Lines whose `_schema.id` is not `parley-vous.*` (here `count.result`) are the tool's own and have
no generated type; the test skips them.
