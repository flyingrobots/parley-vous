# Explicit project placement fixtures

Hand-written receipts and history segments for flyingrobots/parley-vous#630. They sit in the RFC 0002 §6 layout `$XDG_STATE_HOME/parley-vous/projects/<project-key>/` and carry the runner tool records from `runner/schemas/`. Native tools keep `.parley-vous/` placement.

| File | Role |
| --- | --- |
| `golden.jsonl` | One complete runner receipt: `parley_runner.started`, `parley_runner.artifact`, `parley_runner.completed` |
| `mixed.jsonl` | The same tool records beside `parley-vous.warning` and `parley-vous.error` |
| `history.jsonl` | A complete daily history segment for the golden run |
| `truncated.jsonl` | The same run with a final line that has no newline |
| `conflict.jsonl` | Two copies of `(run, seq)` 2 that disagree |

The project key is the fixture value `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa`. These files do not discover a Git common directory and do not change native default placement.

## Observed reader limits

The Rust core reader (`LocateOptions`, `LoadOptions`, `QueryOptions`) and the TypeScript reader (`LocateOptions`, `LoadOptions`, `QueryOptions`) have `cwd` and named `history` segments. Neither entry point takes an explicit project directory. Default discovery therefore does not find receipts under `projects/<project-key>/receipts/`. A caller can still load a named receipt file and a named history segment. That missing project-directory parameter is the gap for R0-4.

A named history segment that cannot be opened is `history.unreadable`, and a query over that load does not report `loss.bound` `none`. A truncated final history line is `line.unterminated`, and the run is unavailable for reuse. The same query still reports `loss.bound` `none` when every loaded record fits in the budget, because `loss.bound` currently follows unread sources and excluded records, not a quarantined fragment. Conflicting duplicate `(run, seq)` copies surface `copies.disagree`; a query over that load also still reports `loss.bound` `none`. These coverage claims are recorded for the Phase 0 ruling.
