# parley-vous (Python)

Spec version `0.3.0`.

The thin Python adapter (`parley_vous`, PyPI distribution `parley-vous`) over the Parley-vous Rust/WebAssembly core for the [Parley-vous output protocol](https://github.com/flyingrobots/parley-vous/blob/main/spec/parley-vous-v0.3.md). It provides both a conforming writer and a conforming reader backed by the same identity-verified WebAssembly core (`parley_vous/core/parley-vous.wasm` and `identity.json`) as the Rust and TypeScript packages, together with generated PEP 561 `TypedDict` modules (`parley_vous_messages` and `parley_vous_bridge`).

All protocol rules — bootstrap lines, receipts, single-sequence numbering, `inv` derivation, secret redaction, schema validation, sidecars, retention, discovery, `--human` rendering, and receipt querying — run inside the Rust/WebAssembly core rather than a Python re-implementation. The retired standalone single-file writer has been removed; [CHANGELOG.md](https://github.com/flyingrobots/parley-vous/blob/main/packages/parley-vous-py/CHANGELOG.md) preserves the earlier release history.

## Purpose and when to choose something else

Use `parley-vous` in Python when a CLI tool must emit protocol-conforming JSON Lines with receipts, redaction, and exit statuses, or when a Python program must load, rank, fold, and query receipts produced by Parley-vous tools.

| Situation | Recommended choice | Reason |
| --- | --- | --- |
| Python 3.9+ CLI tool emitting Parley-vous JSON Lines | `parley_vous` (`conduct_core_writer`) | Delegates bootstrap, receipts, redaction, sidecars, retention, and `--human` rendering to the Rust/WebAssembly core. |
| Python 3.9+ program loading or querying receipts | `parley_vous` (`load_reader_bridge`, `load_receipts`, `read`) | Runs the core reader's loading, folding, ranking, and budgeted query rules over `PosixPorts`. |
| TypeScript or JavaScript tool on Bun 1.2.5+ or Node 22 | [`parley-vous` (npm)](https://github.com/flyingrobots/parley-vous/blob/main/packages/parley-vous/README.md) | First-class TypeScript/JavaScript writer and reader in the same repository. |
| One-off script with no agent consumer | Standard `logging` or plain JSON | Avoids receipt files, schemas, and protocol bookkeeping. |

_Table 1. When to use the Python `parley-vous` package and when another option fits better._

The package version (`0.4.0` in `pyproject.toml`) moves with this code, the spec version (`0.3.0`) moves when the protocol changes, and each message schema moves independently (spec §4.4).

## Prerequisites

Make sure your environment meets the runtime requirements before installing the wheel.

| Requirement | Needed for | Notes |
| --- | --- | --- |
| Python `>=3.9` | `parley_vous`, `parley_vous_messages`, `parley_vous_bridge` | Matches `requires-python = ">=3.9"` in `pyproject.toml`; CI gates on Python 3.9. |
| `wasmtime` | Running the bundled WebAssembly core | Installed automatically as a package dependency (`dependencies = ["wasmtime"]`); missing `wasmtime` raises `MissingCapabilityError`. |
| POSIX filesystem | `PosixPorts` | Uses `O_NOFOLLOW`, `O_DIRECTORY`, `O_CLOEXEC`, and ownership checks on macOS and Linux. |
| Bundled Wasm core | `load_writer_bridge`, `load_reader_bridge` | Staged into `parley_vous/core/{parley-vous.wasm,identity.json}` by wheel builds, or pointed to via `core_dir` / `PARLEY_VOUS_CORE_DIR` in a source checkout. |

_Table 2. Runtime and platform prerequisites for `parley-vous` on Python._

Every bridge load verifies the SHA-256 of `parley-vous.wasm` and the core's reported `core`, `schemaSetDigest`, and `bridgeSetDigest` against `identity.json`, failing closed with `CoreIdentityError` on any mismatch.

## Installation

Install `parley-vous` with `pip` (which also installs its `wasmtime` runtime dependency).

```bash
pip install parley-vous
```

_Listing 1. Install `parley-vous` and its `wasmtime` dependency from PyPI._

Publication to PyPI is tracked under the lockstep release workflow (`flyingrobots/parley-vous#224`); until the first public release is cut, build a wheel locally from a repository checkout and install it into your environment.

```bash
bun scripts/build-py-wheel.ts --out dist
pip install dist/parley_vous-*.whl
```

_Listing 2. Build the core-bundled wheel locally and install it with `pip`._

Building the wheel stages `parley_vous/core/parley-vous.wasm` and `parley_vous/core/identity.json` alongside PEP 561 sibling stubs (`parley_vous_messages.pyi`, `parley_vous_bridge.pyi`). See the [release workflow](https://github.com/flyingrobots/parley-vous/blob/main/docs/workflows/release-parley-vous-py/README.md) for release gating details.

## First result

Save the following runnable example as `count.py` (matching [`examples/count.py`](https://github.com/flyingrobots/parley-vous/blob/main/packages/parley-vous-py/examples/count.py)) and run `python3 count.py files` in a directory holding two regular files (`a.txt` and `b.txt`).

```python
import os
import sys
from pathlib import Path
from typing import Any, Dict, List, Optional

from parley_vous import (
    OpenedRun,
    PosixPorts,
    conduct_core_writer,
    invoke_writer_hook,
    load_writer_bridge,
)

COUNT: Dict[str, Any] = {
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "$id": "https://flyingrobots.dev/parley-emit/schemas/count.result/1.0.0",
    "type": "object",
    "required": ["event", "t", "seq", "run", "files", "_schema"],
    "properties": {
        "event": {"const": "result"},
        "files": {"type": "integer", "minimum": 0},
        "_schema": {
            "type": "object",
            "required": ["id", "version"],
            "additionalProperties": False,
            "properties": {"id": {"const": "count.result"}, "version": {"const": "1.0.0"}},
        },
    },
}

TOOL: Dict[str, Any] = {
    "name": "count",
    "version": "0.1.0",
    "commands": {
        "files": {
            "intent": "Count the regular files directly under the working directory",
            "effects": {"reads": ["<cwd>/*"], "writes": [], "network": False, "idempotent": True},
            "secrets": [],
            "emits": [{"id": "count.result", "version": "1.0.0", "schema": COUNT}],
        },
    },
    "retention": {"count": 50},
}


def render_human(record: Dict[str, Any]) -> Optional[str]:
    if record.get("event") == "result":
        return f"{record['files']} file(s)"
    return None


def interpret(args: List[str], command: str) -> Dict[str, Any]:
    if args:
        raise ValueError(f"{command} takes no arguments, and was given {len(args)}")
    return {"command": command, "args": []}


def files(run: OpenedRun, args: List[str]) -> None:
    names = sorted(n for n in os.listdir(run.cwd) if os.path.isfile(os.path.join(run.cwd, n)))
    run.step({
        "event": "receipt.step",
        "decision": f"counted {len(names)} regular file(s)",
        "because": "directories and special files are not files; only regular files count",
        "detail": {"names": names},
    })
    run.result({"id": "count.result", "version": "1.0.0"}, {"event": "result", "files": len(names)})


def main(argv: List[str]) -> int:
    cwd = os.getcwd()
    env = dict(os.environ)
    core_dir_env = env.get("PARLEY_VOUS_CORE_DIR")
    core_dir = Path(core_dir_env) if core_dir_env else None
    ports = PosixPorts(
        cwd=cwd,
        env=env,
        home=env.get("HOME"),
        invoke_callback=lambda slot, req: invoke_writer_hook(slot, req, human=render_human),
    )
    bridge = load_writer_bridge(ports, core_dir=core_dir)
    return conduct_core_writer(
        bridge,
        TOOL,
        {"argv": argv, "humanRenderer": {"slot": 1}},
        files,
        resolved=interpret,
        cwd=cwd,
    )


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
```

_Listing 3. Complete runnable `count.py` tool using `parley_vous` (source: `packages/parley-vous-py/examples/count.py`)._

Running `python3 count.py files` writes `stdout`, leaves `stderr` empty, and writes a receipt under `.parley-vous/receipts/<run>.jsonl` (falling back to `$XDG_STATE_HOME/parley-vous/<repo-hash>/receipts/` when needed). The captured lines below are representative observed output from `count files` in a directory holding two regular files (`a.txt` and `b.txt`); timestamps, run IDs, hostnames, and paths vary per run, and the `_schema` stamps and `.parley-vous` paths match spec `0.3.0`.

```jsonl
{"event":"run","t":1795397578129,"seq":0,"run":"01M830HVCGFWQPW9PME4HKH6HA","producer":{"tool":"count","v":"0.1.0","hostname":"mac-desk"},"tool":"count","v":"0.1.0","inv":"638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16","paths":{"receipt":"/private/tmp/parley-emit-py-readme.eSFw/work/.parley-vous/receipts/01M830HVCGFWQPW9PME4HKH6HA.jsonl"},"_schema":{"id":"parley-vous.run.bootstrap","version":"1.0.0"}}
{"event":"result","t":1795397578130,"seq":3,"run":"01M830HVCGFWQPW9PME4HKH6HA","files":2,"_schema":{"id":"count.result","version":"1.0.0"}}
{"event":"end","t":1795397578130,"seq":4,"run":"01M830HVCGFWQPW9PME4HKH6HA","producer":{"tool":"count","v":"0.1.0","hostname":"mac-desk"},"status":0,"receipt":"/private/tmp/parley-emit-py-readme.eSFw/work/.parley-vous/receipts/01M830HVCGFWQPW9PME4HKH6HA.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}
```

_Listing 4. Observed `stdout` lines from a conforming `count files` run with exit status `0`._

The receipt file named in `paths.receipt` records the complete sequence (`seq` `1` through `4`), including `receipt.head` and `receipt.step`.

```jsonl
{"event":"receipt.head","t":1795397578129,"seq":1,"run":"01M830HVCGFWQPW9PME4HKH6HA","producer":{"tool":"count","v":"0.1.0","hostname":"mac-desk"},"tool":"count","v":"0.1.0","inv":"638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16","argv":["count","files"],"resolved":{"command":"files","args":[]},"inputs":[],"effects":{"reads":["<cwd>/*"],"writes":[],"network":false,"idempotent":true,"bookkeeping":[{"op":"create","scope":"/private/tmp/parley-emit-py-readme.eSFw/work/.parley-vous/receipts/"},{"op":"create","scope":"/private/tmp/parley-emit-py-readme.eSFw/work/.parley-vous/.gitignore"},{"op":"delete","scope":"/private/tmp/parley-emit-py-readme.eSFw/work/.parley-vous/receipts/"},{"op":"create","scope":"/tmp/parley-emit-py-readme.eSFw/state/parley-vous/d1219762df8e6057/receipts/"},{"op":"delete","scope":"/tmp/parley-emit-py-readme.eSFw/state/parley-vous/d1219762df8e6057/receipts/"}]},"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}
{"event":"receipt.step","t":1795397578130,"seq":2,"run":"01M830HVCGFWQPW9PME4HKH6HA","producer":{"tool":"count","v":"0.1.0","hostname":"mac-desk"},"decision":"counted 2 regular file(s)","because":"directories and special files are not files; only regular files count","detail":{"names":["a.txt","b.txt"]},"_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}
{"event":"result","t":1795397578130,"seq":3,"run":"01M830HVCGFWQPW9PME4HKH6HA","files":2,"_schema":{"id":"count.result","version":"1.0.0"}}
{"event":"end","t":1795397578130,"seq":4,"run":"01M830HVCGFWQPW9PME4HKH6HA","producer":{"tool":"count","v":"0.1.0","hostname":"mac-desk"},"status":0,"receipt":"/private/tmp/parley-emit-py-readme.eSFw/work/.parley-vous/receipts/01M830HVCGFWQPW9PME4HKH6HA.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}
```

_Listing 5. Observed receipt file referenced by Listing 4._

Checking arguments in the `resolved` callback rejects bad usage before the bootstrap line: running `count files --frobnicate` writes nothing to `stdout`, leaves no receipt, exits `3`, and writes one `startup.failed` line to `stderr`.

```jsonl
{"event":"startup.failed","t":1795398208647,"seq":0,"run":"01M83153440W0A6PPFVMGRAK56","producer":{"tool":"count","v":"0.1.0","hostname":"mac-desk"},"tool":"count","v":"0.1.0","code":"startup.arguments_invalid","problem":"the arguments could not be interpreted: files takes no arguments, and was given 1","remedy":"fix the arguments; see the command's --help","_schema":{"id":"parley-vous.startup.failed","version":"1.0.0"}}
```

_Listing 6. Observed `stderr` line when `resolved` rejects arguments before bootstrap (exit status `3`)._

Running `python3 count.py files --human` prints `2 file(s)` on `stdout` and exits `0` while keeping the JSONL receipt unchanged.

## Reading receipts

`parley_vous` exposes the full core reader surface over the same `PosixPorts` host adapter, so Python consumers can load, rank, fold, and query receipts without invoking an external CLI. Both `load_receipts` and `query_receipts` require an explicit `ReadAuthority` selection; omitting `authority` refuses the read with `authority.policy_required` before touching the filesystem (`load_receipts` raises `RefusalError`, while `read`, `query_receipts`, and `open_records` return refusals in `answer["outcome"]`).

```python
import os
import time

from parley_vous import PosixPorts, load_reader_bridge, load_receipts, query_receipts
from parley_vous_bridge import ReadAuthority

cwd = os.getcwd()
ports = PosixPorts(cwd=cwd, env=dict(os.environ), home=os.environ.get("HOME"))
bridge = load_reader_bridge(ports)

authority: ReadAuthority = {
    "selection": {"kind": "named", "id": "local-user", "version": "1.0.0"},
    "host": {"kind": "established", "allowBuiltinDiscovery": True},
    "sources": {"builtinDiscovery": True},
}

loaded = load_receipts(bridge, authority=authority)
answer = query_receipts(
    bridge,
    {
        "asker": {"tool": "inspector"},
        "view": "what-ran",
        "budget": {"records": 20},
        "window": {"axis": "writer_t", "from": 0, "to": int(time.time() * 1000)},
    },
    authority=authority,
)
```

_Listing 7. Illustrative reader usage loading receipts and running a recorded ranked query through `parley_vous` with explicit `local-user@1.0.0` authority._

Valid `view` tokens are `"what-ran"`, `"what-failed"`, `"what-changed"`, `"how-it-decided"`, and `"everything"`. Use `open_records` (a convenience alias for `read` with a `records` list) for a recorded drill-down that opens specific `(run, seq)` records in full and writes a reader receipt. For non-recording planning or standalone rule evaluation without writing a reader receipt, use `plan_query`, `plan_open`, `rank_records`, `observe_outcomes`, `fold_records`, `decide_tool_owned`, `decide_failure_surface`, `decide_view_surface`, `decide_implies_change`, or `apply_reader_rule`.

## Exported Python API

Import runtime helpers from `parley_vous` and generated `TypedDict` definitions from `parley_vous_messages` and `parley_vous_bridge` (PEP 561 typed via `parley_vous/py.typed`).

| Symbol or module | Job |
| --- | --- |
| `load_writer_bridge(ports, core_dir=None)` / `load_reader_bridge(ports, core_dir=None)` | Load and identity-verify `parley-vous.wasm` against `identity.json` and return a `Bridge`. |
| `load_bundled_core` / `load_verified_core` / `instantiate_bridge` / `create_engine` / `Bridge` | Low-level verified core loading, `wasmtime` engine setup (safe on Apple Python 3.9), and bridge instantiation. |
| `PosixPorts`, `Ports`, `Ok`, `Err`, `FsError`, `EnvError`, `StreamError`, `ByteWindow`, `Entry`, `Link`, `EntryMetadata`, `FileMetadata`, `IfAbsent` | POSIX host implementation and port dataclasses for the 33 WIT port operations. |
| `conduct_core_writer(bridge, spec, configuration, handler, resolved=None, inputs=None, *, cwd=None)` | Drive the full writer lifecycle (plan, identify, reserve, resolve, bootstrap, capture, handler, `end`) and return the exit status. |
| `declare_tool(spec)` / `invoke_writer_hook(slot, request_bytes, human=..., history_transform=..., history_append=..., history_close=...)` | Encode tool declarations and dispatch core writer callbacks (`human_v1`, `history_v1`, `history_append_v1`, `history_close_v1`). |
| `OpenedRun` | Active run handle: `result`, `error`, `warning`, `step`, `progress`, `read_input`, `input`, `input_unreadable`, `digest_at_end`, `finalise_inputs`, `capture`, `report`, `end`, `abort`, `close`; properties `id`, `cwd`, `receipt_path`, `receipt_dir`, `dry_run`, `ended`, `status`, `sink_failed`, `redaction_refused`, `withheld_from_history`. |
| `load_receipts`, `read`, `query_receipts`, `open_records`, `plan_query`, `plan_open` | Standalone receipt loading (`load_receipts`), non-recording planning (`plan_query`, `plan_open`), and recorded reads or drill-downs (`read`, `query_receipts`, `open_records`, `QUERY_SCHEMA`). |
| `apply_reader_rule`, `rank_records`, `observe_outcomes`, `fold_records`, `decide_tool_owned`, `decide_failure_surface`, `decide_view_surface`, `decide_implies_change`, `invoke_reader_validator` | Standalone reader rules (`READER_OPERATIONS`) and reader validation callback dispatch (`validate_v1`, `integer_places_v1`). |
| `CoreIdentityError`, `MissingCapabilityError`, `BridgeError`, `RefusalError`, `RunClosedError`, `RedactionConflictError`, `RedactionUncheckedError` | Adapter exceptions for identity failures, missing `wasmtime`, discarded bridges, refusals, post-`end` writes, and withheld redactions. |
| `parley_vous_messages` / `parley_vous_bridge` | Generated `TypedDict` modules for protocol messages (`Line`, `RunBootstrap`, `End`, `SchemaRef`, ...) and bridge payloads (`StartConfiguration`, `DeclaredEffects`, `ReadAnswer`, ...). |

_Table 3. Public Python modules and exported symbols shipped by `parley-vous`._

Every value crossing the bridge uses exact JSON encoding and decoding: arbitrary-precision Python `int` and `Decimal` values stay exact, while non-finite floats and unsafe integral floats outside `±(2^53 - 1)` raise `TypeError` instead of losing precision.

## Declared inputs and redaction

Pass an `inputs` callback to `conduct_core_writer` to declare file, `tree`, or `stdin` inputs, and read declared files through `run.read_input(path)` so the receipt records the SHA-256 of the exact bytes the handler consumed.

```python
import os
import sys
from pathlib import Path
from typing import Any, Dict, List

from parley_vous import OpenedRun, PosixPorts, conduct_core_writer, load_writer_bridge

TOOL: Dict[str, Any] = {
    "name": "upcase",
    "version": "0.1.0",
    "commands": {
        "file": {
            "intent": "Rewrite a file in upper case, in place",
            "effects": {"reads": ["<file>"], "writes": ["<file>"], "network": False, "idempotent": True},
            "secrets": [],
            "emits": [],
        },
    },
    "retention": {"count": 50},
}


def handler(run: OpenedRun, args: List[str]) -> None:
    path = args[0]
    before = run.read_input(path).decode("utf-8")
    with open(os.path.join(run.cwd, path), "w", encoding="utf-8") as handle:
        handle.write(before.upper())
    run.step({
        "event": "receipt.step",
        "decision": f"rewrote {path} in upper case",
        "because": "the receipt records the bytes read, not the bytes written",
        "detail": {"bytes": len(before)},
    })


def main(argv: List[str]) -> int:
    cwd = os.getcwd()
    env = dict(os.environ)
    core_dir_env = env.get("PARLEY_VOUS_CORE_DIR")
    core_dir = Path(core_dir_env) if core_dir_env else None
    bridge = load_writer_bridge(PosixPorts(cwd=cwd, env=env, home=env.get("HOME")), core_dir=core_dir)
    return conduct_core_writer(
        bridge,
        TOOL,
        {"argv": argv},
        handler,
        resolved=lambda args, command: {"command": command, "file": args[0]},
        inputs=lambda args, command: [{"path": args[0]}],
        cwd=cwd,
    )


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
```

_Listing 8. Illustrative tool using `run.read_input(path)` so the receipt hashes the pre-edit bytes._

When `upcase file input.txt` reads the six bytes `before` and rewrites the file to `BEFORE`, `receipt.inputs` records the SHA-256 of `before` (`6db7d803…`) and derives `inv` from those consumed bytes.

```jsonl
{"event":"receipt.inputs","t":1795528119808,"seq":3,"run":"01M86X1NFY1HEVS7BT4XE8PKJP","producer":{"tool":"upcase","v":"0.1.0","hostname":"mac-desk"},"inputs":[{"path":"input.txt","sha256":"6db7d803e74f1ffa7d8f5adc0bf95b3e15bf4c8373fffadf546227cc6c6742cb"}],"inv":"14084fa18df646f47e9511399468cb1d043d792a4f943c46b2a37f233d8fed4e","_schema":{"id":"parley-vous.receipt.inputs","version":"1.0.0"}}
```

_Listing 9. Observed `receipt.inputs` line recording the SHA-256 of the consumed bytes._

If redacting a declared secret turns a tool-emitted record invalid under its declared schema, or changes a record whose declared schema the core cannot evaluate, the core withholds the record before publishing it, emits an error on `stderr` and in the receipt, forces exit status `4`, and raises `RedactionConflictError` or `RedactionUncheckedError`.

```json
{"event":"error","t":1795548595145,"seq":2,"run":"01M87GJGY87QGJ02SQAM5Z52B4","producer":{"tool":"t","v":"0.1.0","hostname":"mac-desk"},"code":"redaction.schema_conflict","problem":"the result record was not published: replacing a declared secret at /value left it invalid under t.count@1.0.0 at /value","remedy":"keep a declared secret out of any field whose schema the literal [redacted] cannot satisfy: leave the field out, or declare it as an unconstrained string; the run will close with status 4","detail":{"schema":{"id":"t.count","version":"1.0.0"},"at":["/value"],"redacted":["/value"]},"_schema":{"id":"parley-vous.error","version":"1.0.0"}}
```

_Listing 10. Observed `redaction.schema_conflict` error emitted when redaction invalidates a typed field (exit status `4`)._

```json
{"event":"error","t":1795557571263,"seq":2,"run":"01M87S4ENYYYWADQGBV2WDDCZ6","producer":{"tool":"t","v":"0.1.0","hostname":"mac-desk"},"code":"redaction.schema_unchecked","problem":"the result record was not published because it could not be checked: a declared secret was replaced at /value, and this writer cannot evaluate the schema document it holds for t.count@1.0.0, so the redacted record was not validated against it","remedy":"keep the type's declared schema within the keywords this writer's checker evaluates (its README lists them), or keep declared secrets out of records of this type; the record was not shown to be invalid, and the value was replaced, not exposed; the run will close with status 4","detail":{"schema":{"id":"t.count","version":"1.0.0"},"redacted":["/value"]},"_schema":{"id":"parley-vous.error","version":"1.0.0"}}
```

_Listing 11. Observed `redaction.schema_unchecked` error emitted when a redacted record's schema uses an unevaluable construct (exit status `4`)._

Keep declared secrets out of constrained fields (or declare them as unconstrained strings) so redaction never triggers status `4`.

## Everyday use and failure recovery

The core writer handles `--help`, `-h`, `--schema`, `--dry-run`, `--human`, and `--humanize` before the first `--`, and captures stray writes to `sys.stdout` and `sys.stderr` into the receipt while `conduct_core_writer` runs. Use the exit status and diagnostic code to diagnose failures.

| Exit status | Typical code | Meaning | Recovery |
| --- | --- | --- | --- |
| `0` | — | Run succeeded and `end` was written. | Read the `result` line or receipt path. |
| `2` | `uncaught.exception`, `uncaught.exit`, or tool error | Handler raised, called `sys.exit(non-zero)`, or emitted an error after bootstrap. | Inspect the receipt `error` record (tracebacks stay in the receipt copy only). |
| `3` | `startup.arguments_invalid` or `startup.unknown_command` | Command selection or `resolved`/`inputs` failed before bootstrap. | Fix the invocation arguments; no receipt was kept. |
| `3` | `startup.receipt_unwritable` or `startup.secret_in_path` | Neither the working directory nor `$XDG_STATE_HOME` could hold a safe receipt. | Run from a writable directory whose path contains no declared secret value. |
| `4` | `redaction.schema_conflict`, `redaction.schema_unchecked`, or `sink.sidecar_failed` | Output or sidecar writing failed, or redaction withheld a record. | Fix the failing sink or keep declared secrets out of constrained fields and re-run. |

_Table 4. Common exit statuses, diagnostic codes, and recovery actions._

Direct writes to file descriptors `1` or `2` (for example from C extensions, `os.write`, or subprocesses inheriting stdout/stderr), pre-existing stream handlers, and hard signals bypass Python stream capture (spec §6); pass `stdout=subprocess.PIPE` or `DEVNULL` to child processes.

## Testing

Run the Python adapter's unit suite directly with `unittest`, and run the Bun integration oracle from the repository root when the WebAssembly core and `wasmtime` are available.

```bash
cd packages/parley-vous-py
python3 -m unittest discover -s tests
```

_Listing 12. Run the Python adapter unit test suite._

The Bun test suite (`bun test packages/parley-vous-py/test/parley-emit-py.test.ts`) runs the Python `unittest` suite and, when `parley_vous/core` (or `PARLEY_VOUS_CORE_DIR`) and `wasmtime` are present, runs `examples/count.py` and the fixture tools through the repository doctor and reader loader.

## Where to go next

Read the full protocol specification, Python adapter reference, and repository workflows using the links below (all resolve on PyPI and GitHub).

| Resource | What it covers |
| --- | --- |
| [Parley-vous spec v0.3](https://github.com/flyingrobots/parley-vous/blob/main/spec/parley-vous-v0.3.md) | Normative protocol specification. |
| [Python adapter topic reference](https://github.com/flyingrobots/parley-vous/blob/main/docs/topics/parley-emit-py/README.md) | Detailed writer/reader lifecycle, input rules, redaction, exact JSON transport, and packaging notes. |
| [Python test plan](https://github.com/flyingrobots/parley-vous/blob/main/docs/topics/parley-emit-py/test-plan.md) | Contract ledger and evidence mapping. |
| [Hello-world Python example](https://github.com/flyingrobots/parley-vous/blob/main/examples/hello/python/README.md) | End-to-end Python tool with Wesley SDL, generated TypedDicts, and doctor verification. |
| [Architecture](https://github.com/flyingrobots/parley-vous/blob/main/docs/ARCHITECTURE.md) | Shared Rust/WebAssembly core, WIT ports, and per-language adapters. |
| [Releasing parley-vous-py](https://github.com/flyingrobots/parley-vous/blob/main/docs/workflows/release-parley-vous-py/README.md) | Wheel building, release gating, and lockstep publication workflow. |
| [Releasing the spec and schemas](https://github.com/flyingrobots/parley-vous/blob/main/docs/workflows/release-spec/README.md) | Schema versioning and snapshot pin policy. |
| [CHANGELOG.md](https://github.com/flyingrobots/parley-vous/blob/main/packages/parley-vous-py/CHANGELOG.md) | Package release history. |

_Table 5. Canonical documentation links for the Python `parley-vous` package._

The topic reference and hello-world example cover complete end-to-end usage beyond this README.

## License

Apache-2.0. See [LICENSE](https://github.com/flyingrobots/parley-vous/blob/main/packages/parley-vous-py/LICENSE) and [NOTICE](https://github.com/flyingrobots/parley-vous/blob/main/packages/parley-vous-py/NOTICE).
