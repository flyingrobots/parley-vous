#!/usr/bin/env python3
"""A test tool for a declared secret that coincides with a word the writer itself emits, such as
`--token create` beside the bookkeeping `op` `create` (spec section 5.3). It declares a file, a
`stdin`, a `tree` and a missing input, so every writer-built record is exercised. The Bun oracle
runs it as a real process under `--help`, `--schema` and as an ordinary command, and validates
every line it emits against the released snapshot of its exact pair with ajv."""

from __future__ import annotations

import os
import sys
from pathlib import Path
from typing import Any, Dict, List

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from parley_vous import OpenedRun, PosixPorts, conduct_core_writer, load_writer_bridge  # noqa: E402

COUNT_SCHEMA: Dict[str, Any] = {
    "type": "object",
    "required": ["event", "value"],
    "properties": {
        "event": {"const": "result"},
        "value": {"type": "integer"},
    },
}

TOOL: Dict[str, Any] = {
    "name": "coincide-tool",
    "version": "0.0.1",
    "commands": {
        "count": {
            "intent": "Count the things under the working directory",
            "effects": {"reads": ["<cwd>/**"], "writes": [], "network": False, "idempotent": True},
            "secrets": ["--token"],
            "emits": [{"id": "coincide-tool.count", "version": "1.0.0", "schema": COUNT_SCHEMA}],
        },
    },
    "retention": {"count": 10},
}


def count(run: OpenedRun, args: List[str]) -> None:
    run.input("-", "x")
    try:
        run.read_input("missing.txt")
    except OSError:
        pass  # recorded as input.unreadable
    run.result({"id": "coincide-tool.count", "version": "1.0.0"}, {"event": "result", "value": 1})


def main(argv: List[str]) -> int:
    cwd = os.getcwd()
    env = dict(os.environ)
    core_dir_env = env.get("PARLEY_VOUS_CORE_DIR")
    core_dir = Path(core_dir_env) if core_dir_env else None
    ports = PosixPorts(cwd=cwd, env=env, home=env.get("HOME"))
    bridge = load_writer_bridge(ports, core_dir=core_dir)
    return conduct_core_writer(
        bridge,
        TOOL,
        {"argv": argv},
        count,
        inputs=lambda args, command: [
            {"path": "a.txt"},
            {"path": "-", "role": "stdin"},
            {"path": ".", "role": "tree"},
            {"path": "missing.txt"},
        ],
        resolved=lambda args, command: {"command": command, "zq": args[-1]},
        cwd=cwd,
    )


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
