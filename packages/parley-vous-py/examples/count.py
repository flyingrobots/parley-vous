#!/usr/bin/env python3
"""The smallest conforming tool: count the regular files directly under the working directory.

The Python twin of packages/parley-vous/examples/count.ts, running directly on the Rust/Wasm core
through the thin `parley_vous` adapter. Run it as `python3 examples/count.py files` from any
directory once `parley-vous.wasm` and `identity.json` are staged in `parley_vous/core/` (or pointed
to by `PARLEY_VOUS_CORE_DIR`).
"""

from __future__ import annotations

import os
import sys
from pathlib import Path
from typing import Any, Dict, List, Optional

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from parley_vous import (  # noqa: E402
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


def _render_human(record: Dict[str, Any]) -> Optional[str]:
    if record.get("event") == "result":
        return f"{record['files']} file(s)"
    return None


def interpret(args: List[str], command: str) -> Dict[str, Any]:
    """The resolved interpretation, and the argument check. It runs before the bootstrap line, so a
    usage error is a startup failure: exit 3, one startup.failed line, no receipt (spec section 3.2,
    flyingrobots/parley#91). A mistaken call did no work, and a receipt of it would be noise."""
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
        invoke_callback=lambda slot, req: invoke_writer_hook(slot, req, human=_render_human),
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
