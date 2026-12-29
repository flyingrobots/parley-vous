# parley-vous (Python adapter)

The Python adapter lives in `packages/parley-vous-py` and ships as the PyPI distribution `parley-vous` (import package `parley_vous`, plus generated PEP 561 `TypedDict` modules `parley_vous_messages` and `parley_vous_bridge`). It targets Python 3.9 or later with `wasmtime` as its runtime dependency, delegating all writer and reader protocol rules to the bundled Rust/WebAssembly core (`parley_vous/core/parley-vous.wasm` and `identity.json`).

This page is the living reference for how the Python adapter works on `main`; the package [README](../../../packages/parley-vous-py/README.md) is the front door with installation steps and captured runs, [examples/hello/python](../../../examples/hello/python/README.md) is the end-to-end SDL example, and the [test plan](test-plan.md) beside this page is the contract ledger.

## Architecture and fail-closed loading

`parley_vous` holds no protocol rules, JSON Schema validators, secret redactors, or receipt rankers in Python. Every protocol decision crosses `Bridge` into the Rust/WebAssembly core through the 33 WIT port operations implemented by `PosixPorts`.

| Component | Module | Role |
| --- | --- | --- |
| Core verification | `parley_vous/core_loader.py` | Verifies `parley-vous.wasm` SHA-256 and matches the core's reported `core`, `schemaSetDigest`, and `bridgeSetDigest` against `identity.json`, raising `CoreIdentityError` on mismatch. |
| ABI and bridge | `parley_vous/abi.py`, `parley_vous/bridge.py` | Bounds-checks WIT enum/variant tags, guards against re-entrant guest calls, discards poisoned instances on trap/exception, and releases tracked directory handles. |
| POSIX host ports | `parley_vous/posix_host.py`, `parley_vous/ports.py` | Enforces normalised absolute paths, `O_NOFOLLOW | O_DIRECTORY | O_CLOEXEC`, ownership checks, and symlink refusal. |
| Writer adapter | `parley_vous/write.py` | Exposes `load_writer_bridge`, `declare_tool`, `invoke_writer_hook`, `conduct_core_writer`, and `OpenedRun`. |
| Reader adapter | `parley_vous/read.py` | Exposes `load_reader_bridge`, `load_receipts`, `read`, `query_receipts`, `open_records`, `plan_query`, `plan_open`, `apply_reader_rule`, and `invoke_reader_validator`. |
| Generated types | `parley_vous_messages.py`, `parley_vous_bridge.py` | Wesley-generated `TypedDict` definitions (bundled with `parley_vous/py.typed` and sibling `.pyi` stubs in wheels). |

_Table 1. Modules in `packages/parley-vous-py` and their responsibilities._

Missing `wasmtime` raises `MissingCapabilityError`, and a missing or mismatched core raises `CoreIdentityError`, failing closed with no legacy fallback.

## Writer lifecycle, as `conduct_core_writer` performs it

`conduct_core_writer(bridge, spec, configuration, handler, resolved=None, inputs=None, *, cwd=None)` drives the core writer through its staged startup and completion sequence.

1. Encode the tool declaration with `declare_tool(spec)` and call `bridge.plan_invocation` to parse writer flags (`--human`, `--humanize`, `--dry-run`, `--schema`, `--help`, `-h`) before the first `--` and select the command (spec §4.1, §4.2, §4.3; `flyingrobots/parley#101`, `flyingrobots/parley#103`). Unknown commands delegate to `bridge.start` for a `startup.failed` line and exit `3`.
2. Call `bridge.identify_start` to classify declared secrets across commands, collect values, choose a secret-free run ID, and validate `session` identity (spec §3.2, §5.3).
3. Call `bridge.reserve_start` to secure `.parley-vous/.gitignore` and reserve `.parley-vous/receipts/<run>.jsonl`, or relocate to `$XDG_STATE_HOME/parley-vous/<repo-hash>/receipts/` when required (spec §3.1, §5, §5.2).
4. Install `_CallbackCapture` over `sys.stdout` and `sys.stderr` (spec §1.2), then invoke the tool's `resolved` and `inputs` callbacks for non-discovery runs. Exceptions raised there are passed as `argumentFailure` to `bridge.complete_start`, producing `startup.arguments_invalid`, removing the reserved receipt, and returning exit `3`.
5. Call `bridge.complete_start` so the core redacts `argv`, `resolved`, and input descriptors, computes `inv` when no inputs are declared (spec §2.2), emits the bootstrap line (`seq: 0`, stdout) and receipt head (`seq: 1`, receipt), reports relocation warnings, and runs per-tool retention (spec §5.1).
6. Attach the `OpenedRun` handle to `_CallbackCapture` so captured stray output drains into `bridge.capture`, then invoke `handler(run, args)`.
7. Translate uncaught handler outcomes: non-zero `SystemExit` reports `exit_v1` (`uncaught.exit`), `RedactionConflictError` / `RedactionUncheckedError` are already reported by the core and pass through to `end`, and any other `BaseException` reports `uncaught_v1` with the formatted traceback kept in the receipt copy only (spec §6).
8. Flush remaining captured output, call `run.end()` (finalising inputs, enforcing status `2` after errors or `4` after sink/redaction failures), close or abort the handle, and restore `sys.stdout` and `sys.stderr` in `finally`.

Every run that reaches the bootstrap line closes with an `end` line and releases its core handle before `conduct_core_writer` returns.

## Reader surface

`parley_vous` exposes the Rust core's reader operations through `load_reader_bridge(ports, core_dir=None)` so Python programs can load, validate, fold, rank, and query receipts using the same rules as `parley-vous/read`.

| Function | Core operation | Purpose |
| --- | --- | --- |
| `load_receipts(bridge, *, file=None, where=None, options=None, authority=None)` | `load-receipts` | Load a named receipt file or discover and merge repository/state/history receipts; raises `RefusalError` (carrying structured `refusals`) on any outcome other than `read.loaded`. |
| `plan_query(bridge, request)` / `plan_open(bridge, request)` | `plan-query` / `plan-open` | Validate a ranked query or drill-down open request without touching host I/O; returns `query.planned`/`query.refused` (or `open.planned`/`open.refused`) directly and raises `RefusalError` on other bridge refusals. |
| `read(bridge, query, *, reader=None, load=None, complete=None, authority=None)` | `read` | Execute a recorded query (`parley-vous.query@2.0.0`, `QUERY_SCHEMA`) and return a `ReadAnswer` (with any query, authority, or bridge refusal in `ReadAnswer["outcome"]`, never raising `RefusalError`); `query_receipts` and `open_records` are convenience aliases. |
| `apply_reader_rule(bridge, operation, records, ...)` | `rank-standalone` | Invoke one of `READER_OPERATIONS` (`rank`, `outcomes`, `fold`, `tool-owned`, `failure-surface`, `view-surface`, `implies-change`), also wrapped as `rank_records`, `observe_outcomes`, `fold_records`, `decide_tool_owned`, `decide_failure_surface`, `decide_view_surface`, and `decide_implies_change`; raises `RefusalError` on any outcome other than `read.rule_applied`. |
| `invoke_reader_validator(slot, request_bytes, *, validate=None, integer_places=None)` | Host callback slot `1` | Dispatch `validate_v1` and `integer_places_v1` validation callbacks while capturing callback stdout/stderr. |

_Table 2. Python reader adapter functions and the core bridge calls they wrap._

All reader calls enforce exact JSON transport. Refusal handling differs by entry point: `load_receipts` and `apply_reader_rule` (plus its seven wrappers) raise `RefusalError` on any non-success outcome; `plan_query` and `plan_open` return `query.refused` and `open.refused` directly while raising `RefusalError` on other bridge refusals; and `read`, `query_receipts`, and `open_records` return every core outcome — including query, authority, and bridge refusals — in `ReadAnswer["outcome"]` (and optional `ReadAnswer["refusals"]`) rather than raising `RefusalError` (raising `TypeError` only if the core response lacks a valid outcome object).

## Declared file inputs

`run.read_input(path)` is the preferred way for a handler to read a declared file input: the core reads the file through `PosixPorts`, returns the exact `bytes`, and records their SHA-256 for `receipt.inputs` and `inv` regardless of later edits to the file.

| Handler action for a declared file | What `receipt.inputs` records |
| --- | --- |
| `run.read_input(path)` | Digest of the bytes returned (`OSError` raised and `input.unreadable` recorded if unreadable). |
| `run.input(path, data)` | Digest of the supplied `bytes` or UTF-8 `str`. |
| `run.input_unreadable(path, code=...)` | `error` with that code, no digest, no `inv`. |
| `run.digest_at_end(path)` | Marks the input as intentional digest-at-end acquisition before finalisation. |
| None of the above | Digest of the file sampled at `run.finalise_inputs()` or `end`, or `error: input.unreadable` if unreadable then. |

_Table 3. Declared file input methods on `OpenedRun` and their effect on `receipt.inputs`._

The last call for a given path determines the recorded descriptor; attempting to update inputs after finalisation or `end` raises `RefusalError` or `RunClosedError`.

### Decided, not yet implemented: default warning for a file left to finalisation

It was decided on 2026-12-04 ([#141](https://github.com/flyingrobots/parley-vous/issues/141)) that the core writer will warn by default when a declared file input is left to finalisation without an opt-out (`crates/parley-vous-core/src/write/inputs.rs`, tracked in [#333](https://github.com/flyingrobots/parley-vous/issues/333)).

| Part | What was decided |
| --- | --- |
| The warning | Emit one warning per declared file input digested by fallback at finalisation unless an opt-out declares digest-at-end acquisition. |
| Fallback read failure | Emit only `error: input.unreadable` and no warning, because no digest stands for unread bytes. |
| Inputs covered | Declared files only: `tree` inputs are out of scope ([#333](https://github.com/flyingrobots/parley-vous/issues/333)), and an unsupplied `stdin` input records `error: input.unread` with no `inv`. |
| Schemas | No new version of `receipt.inputs` or `receipt.head`. |

_Table 4. Summary of the #141/#333 fallback-digest warning ruling._

`OpenedRun.digest_at_end(path)` already forwards the `digest_at_end` action to the core bridge so Python tools stay aligned as the core rule lands.

## A record redaction made invalid

Spec §5.3 forbids publishing a tool-emitted record that redaction made invalid under its declared schema (`flyingrobots/parley#131`), and withholds a redacted record whose declared schema cannot be evaluated (`flyingrobots/parley#144`). The Rust core performs all scrubbing and validation before any byte reaches `stdout`, `stderr`, or the receipt, and `OpenedRun._emit` translates core refusals into typed Python exceptions.

| Core outcome code | Python exception | Fields carried | Exit status |
| --- | --- | --- | --- |
| `redaction.schema_conflict` | `RedactionConflictError` | `schema`, `at` (JSON Pointers), scrubbed message | `4` (`run.redaction_refused` is `True`) |
| `redaction.schema_unchecked` | `RedactionUncheckedError` | `schema`, `redacted` (JSON Pointers), `construct` (optional, exception-only) | `4` (`run.redaction_refused` is `True`) |

_Table 5. Redaction refusal outcomes mapped by `OpenedRun`._

`conduct_core_writer` does not convert `RedactionConflictError` or `RedactionUncheckedError` into `uncaught.exception`, because the core has already emitted the diagnostic error line; handlers may catch either exception and continue, and `end` still closes with status `4`.

## Exit status

Exit statuses are decided by the core and returned by `conduct_core_writer` (and `run.end`).

| Status | When |
| --- | --- |
| `0` | The command completed and reported no error. |
| `2` | The command reported an error, an exception escaped the handler (`uncaught.exception`), the handler called `sys.exit` with a non-zero code (`uncaught.exit`), or the writer failed after bootstrap (`uncaught.writer_failure`). |
| `3` | The run could not bootstrap: one `startup.failed` line on `stderr`, no receipt. |
| `4` | `stdout`, `stderr`, the receipt, or a sidecar could not be written; a record was withheld under `redaction.schema_conflict` or `redaction.schema_unchecked`; or a failure report could not be written. |
| Other `u8` | What the tool passed to `run.end(status)` (`0..=255` other than `3`, never `0` after an error). |

_Table 6. Exit statuses produced by the core writer through `parley_vous`._

Every run that emits a bootstrap line closes with an `end` line carrying its final status.

## Discovery, retention, and stray output

Discovery (`--schema` and `<command> --help`) and per-tool retention (`retention={"count": N}`) are executed inside the Rust core (`flyingrobots/parley#75`, `flyingrobots/parley#92`, `flyingrobots/parley#112`, `flyingrobots/parley#113`), so the Python adapter matches the Rust and TypeScript writers on command discovery, error-type listings (`parley-vous.error` and `parley-vous.startup.failed`), and bundle retention.

While `conduct_core_writer` runs, `_CallbackCapture` replaces `sys.stdout` and `sys.stderr` with `_StreamCapture` (and binary `_BufferCapture`) objects whose `fileno()` raises `io.UnsupportedOperation`, forwarding stray text into the receipt via `bridge.capture`. Direct writes to descriptors `1` or `2` (C extensions, `os.write`, inherited subprocess streams), handlers holding pre-existing stream references, writes after `end`, and hard crashes or signals remain documented spec §6 boundaries.

## Exact JSON transport and numbers

`parley_vous/write.py` transports payloads across the bridge with `encode_exact` and `decode_exact` rather than lossy floating-point JSON round-trips.

| Value kind | `encode_exact` behaviour | `decode_exact` behaviour |
| --- | --- | --- |
| `int` (arbitrary precision) | Serialised with every digit via `str(value)`. | Parsed as exact Python `int`. |
| `Decimal` (finite) | Serialised via `str(value)`. | Non-integer JSON numbers are parsed as `Decimal`. |
| `float` (finite, safe) | Serialised via `json.dumps(value, allow_nan=False)`. | — |
| Integral `float` outside `±(2^53 - 1)` | Raises `TypeError` (`bridge.number_unsafe`); pass `int` instead. | — |
| Non-finite `float` or `Decimal` (`NaN`, `±Infinity`) | Raises `TypeError` (`bridge.number_not_finite`). | Raises `ValueError`. |

_Table 7. Numeric transport rules enforced at the Python-to-core bridge boundary._

This guarantees that exact integers and decimals survive the Python-to-Wasm bridge without silent double-precision rounding.

## Packaging and wheel builds

`packages/parley-vous-py/pyproject.toml` defines the `parley-vous` distribution (`packages = ["parley_vous"]`, `py-modules = ["parley_vous_messages", "parley_vous_bridge"]`, `dependencies = ["wasmtime"]`). `scripts/build-py-wheel.ts` stages `parley_vous/core/parley-vous.wasm` and `parley_vous/core/identity.json`, builds the wheel with `uv build --wheel`, injects byte-identical PEP 561 sibling stubs (`parley_vous_messages.pyi` and `parley_vous_bridge.pyi`), updates `RECORD`, and verifies the wheel archive against `packages/parley-vous-py/artifact-inventory.json`.

See [Releasing parley-vous-py](../../workflows/release-parley-vous-py/README.md) for the lockstep release pipeline and gating steps.
