# Runner tool-record schemas

The Parley-vous command runner ([ADR 0012](../../adr/0012-instrumented-command-runner.md),
[RFC 0002](../../rfc/0002-instrumented-command-runner.md)) owns three tool-level record schemas.
They live under `runner/schemas/` rather than `schemas/`: they are **not** protocol schemas, are
not generated from `spec/parley-vous.graphql`, do not appear in `generated/manifest.json`, and do
not touch the 17 protocol messages or the protocol changelog.

All three schemas are JSON Schema draft 2020-12 documents written strictly inside the Parley-vous
core writer's schema subset (`crates/parley-vous-core/src/schema/declared.rs`: no `pattern`, no
`$ref`, no `$defs`), open everywhere except `_schema` (spec §4.5), and using only spec §4.7 format
names (`parley-vous-sha256`, `parley-vous-absolute-path`, `parley-vous-relative-path`).

| Schema | Version | Event | Emitted when | File |
| --- | --- | --- | --- | --- |
| `parley_runner.started` | `1.0.0` | `runner.started` | After child spawn | [`runner/schemas/parley_runner.started.schema.json`](../../../runner/schemas/parley_runner.started.schema.json) |
| `parley_runner.artifact` | `1.0.0` | `runner.artifact` | Per stream at disposition | [`runner/schemas/parley_runner.artifact.schema.json`](../../../runner/schemas/parley_runner.artifact.schema.json) |
| `parley_runner.completed` | `1.0.0` | `runner.completed` | Once child termination is observed | [`runner/schemas/parley_runner.completed.schema.json`](../../../runner/schemas/parley_runner.completed.schema.json) |

_Table 1. Runner-owned tool record schemas. Their field contracts remain draft until Phase 0 compatibility fixtures validate them against the writer and readers. The wrapper-to-recorder fixture suite now checks that the core writer can hold these schemas, emit redacted instances, and warn on an invalid one; it does not freeze the field contracts or cover readers. See [the wrapper-to-recorder boundary](../runner-boundary/README.md)._

## `parley_runner.started` (`1.0.0`)

Emitted only after the child process has spawned. Carries the safely represented request
(`literal`, `redacted`, `non_utf8`, or `withheld`), optional observed resolution, canonical `cwd`,
local `project` identity keyed by SHA-256, optional `git` probes (omitted outside Git or when
unavailable), effective `capture_policy`, and sourced invocation `links` (`triggered_by`,
`inherited_env_ancestor`, or `correlated_with` with an explicit `basis`). Never carries a child
`exit_code`.

```json
{
  "event": "runner.started",
  "t": 1766091600000,
  "seq": 2,
  "run": "01MA6E00000000000000000001",
  "request": {
    "executable": { "state": "literal", "value": "cargo" },
    "args": [
      { "state": "literal", "value": "test" },
      { "state": "redacted", "value": "[redacted]", "reason": "declared_secret" }
    ]
  },
  "resolved": {
    "path": "/usr/local/bin/cargo",
    "method": "path_lookup",
    "redacted": false
  },
  "cwd": "/workspace/wesley",
  "project": {
    "key": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
    "scope": "git_common_dir",
    "name": "wesley",
    "worktree": "/workspace/wesley",
    "common_dir": "/workspace/wesley/.git"
  },
  "git": {
    "probe_method": "git_cli",
    "head_oid": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "branch": "main",
    "detached": false,
    "dirty": false
  },
  "capture_policy": {
    "mode": "pipes",
    "stdout": "on_failure",
    "stderr": "on_failure",
    "max_bytes": 16777216,
    "head_bytes": 4194304,
    "tail_bytes": 12582912,
    "heuristics": "enabled",
    "declared_redactions": 1,
    "strict_receipt": false
  },
  "links": [
    {
      "relation": "triggered_by",
      "target_run": "01MA6D00000000000000000001",
      "source_seq": 4,
      "declared_by": "wesley-xtask"
    }
  ],
  "pid": 4242,
  "_schema": { "id": "parley_runner.started", "version": "1.0.0" }
}
```

## `parley_runner.artifact` (`1.0.0`)

Emitted per stream (`stdout`, `stderr`, or `pty`) at disposition (`retained`, `discarded`,
`disabled`, or `unavailable`). Separates `observed_bytes`, `sanitized_bytes`, `retained_bytes`, and
`omitted_bytes` so replacement length changes are never conflated with truncation, and leaves
unobserved counts omitted rather than inventing zeroes.

- When `disposition` is `"retained"`, `storage` must be `"artifact_file"`, `retained_ranges` is
  present, and `artifact` carries a run-scoped relative path (`parley-vous-relative-path`),
  `sha256` (`parley-vous-sha256`), and `bytes`.
- When `disposition` is `"discarded"`, `"disabled"`, or `"unavailable"`, `storage` must be
  `"none"`, `counts.retained_bytes` must be `0`, `loss_reasons` is required, and no `artifact` or
  `gap` may appear.
- Any `counts.omitted_bytes >= 1` requires `loss_reasons`, and any `gap` requires two
  `retained_ranges` and `gap.omitted_bytes >= 1`.
- Raw stream bytes are never placed in protocol sidecars (`storage` excludes `"protocol_sidecar"`,
  and `sidecar` / `raw_bytes` fields are forbidden).

```json
{
  "event": "runner.artifact",
  "t": 1766091601300,
  "seq": 3,
  "run": "01MA6E00000000000000000001",
  "stream": "stdout",
  "mode": "pipes",
  "disposition": "retained",
  "storage": "artifact_file",
  "filter": {
    "heuristics": "enabled",
    "declared_secrets_applied": true,
    "replacements": 2,
    "complete": true
  },
  "counts": {
    "observed_bytes": 20971540,
    "sanitized_bytes": 20971520,
    "retained_bytes": 16777216,
    "omitted_bytes": 4194304,
    "complete": true
  },
  "retained_ranges": [
    { "start": 0, "end": 4194304 },
    { "start": 8388608, "end": 20971520 }
  ],
  "gap": {
    "start": 4194304,
    "end": 8388608,
    "omitted_bytes": 4194304
  },
  "loss_reasons": ["truncated_budget"],
  "artifact": {
    "path": "stdout.log",
    "sha256": "4444444444444444444444444444444444444444444444444444444444444444",
    "bytes": 16777216
  },
  "_schema": { "id": "parley_runner.artifact", "version": "1.0.0" }
}
```

## `parley_runner.completed` (`1.0.0`)

Emitted once child termination is observed. Carries monotonic `duration_ms`, a tagged `termination`
union (`exit_code` or `signal`, never both), optional `interruption` observations (distinguishing
a forwarded interrupt from the termination actually observed), and optional sourced `correlations`.
A launch failure uses the structured protocol `parley-vous.error` path and never emits
`parley_runner.completed` or a synthetic child exit code.

```json
{
  "event": "runner.completed",
  "t": 1766091602200,
  "seq": 5,
  "run": "01MA6E00000000000000000001",
  "duration_ms": 3012,
  "termination": {
    "kind": "signal",
    "signal": "SIGTERM",
    "signal_number": 15,
    "core_dumped": false
  },
  "interruption": {
    "observed": true,
    "signals_received": ["SIGTERM"],
    "forwarded": true,
    "escalated": false,
    "grace_expired": false,
    "drain_truncated": false,
    "child_handled": false
  },
  "_schema": { "id": "parley_runner.completed", "version": "1.0.0" }
}
```

## Verification

`bun test scripts/runner-schemas.test.ts` validates all three schemas against strict JSON Schema
2020-12 with spec §4.7 format validators, the Parley-vous writer-subset invariants, protocol
catalog isolation, positive and negative fixture tables under `runner/fixtures/`, and every fenced
`parley_runner.*` example in this document.

`cargo test -p parley-vous-core --test wrapper_recorder --locked --offline` holds the same three schemas in a simulated wrapper run against the core writer. That suite checks dedicated protocol sinks, redaction, `output.record_invalid` on an invalid `parley_runner.started`, and the RFC 0002 exit split. It does not spawn a child, and it does not show that the native adapter can bind sinks other than process stdout and stderr. The observed boundary is in [the wrapper-to-recorder reference](../runner-boundary/README.md).
