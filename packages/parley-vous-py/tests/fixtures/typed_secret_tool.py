#!/usr/bin/env python3
"""A test tool whose result has a typed field a declared secret lands in (flyingrobots/parley#131):
`--token 8675309` and a result whose integer `value` is 8675309. The Bun oracle runs it as a real
process and asserts the exit status is 4, the result reaches no stream, and the doctor passes.

With `TYPED_SECRET_SCHEMA` set to a JSON Schema document, the result is declared under that
schema in place of the built-in one: the oracle passes schemas the writer cannot evaluate
(flyingrobots/parley#144)."""

from __future__ import annotations

import json
import os
import sys
from pathlib import Path
from typing import Any, Dict, List

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from parley_vous import OpenedRun, PosixPorts, conduct_core_writer, load_writer_bridge  # noqa: E402

SCHEMA: Dict[str, Any] = {"type": "object", "required": ["value"], "properties": {"value": {"type": "integer"}}}
if os.environ.get("TYPED_SECRET_SCHEMA"):
    SCHEMA = json.loads(os.environ["TYPED_SECRET_SCHEMA"])

TOOL: Dict[str, Any] = {
    "name": "typed-secret-tool",
    "version": "0.0.1",
    "commands": {
        "count": {
            "intent": "Echo a number that happens to be the token",
            "effects": {"reads": [], "writes": [], "network": False, "idempotent": True},
            "secrets": ["--token"],
            "emits": [{"id": "typed-secret-tool.count", "version": "1.0.0", "schema": SCHEMA}],
        },
    },
    "retention": {"count": 10},
}


def count(run: OpenedRun, args: List[str]) -> None:
    token = args[args.index("--token") + 1]
    run.result({"id": "typed-secret-tool.count", "version": "1.0.0"}, {"event": "result", "value": int(token)})


def main(argv: List[str]) -> int:
    cwd = os.getcwd()
    env = dict(os.environ)
    core_dir_env = env.get("PARLEY_VOUS_CORE_DIR")
    core_dir = Path(core_dir_env) if core_dir_env else None
    ports = PosixPorts(cwd=cwd, env=env, home=env.get("HOME"))
    bridge = load_writer_bridge(ports, core_dir=core_dir)
    return conduct_core_writer(bridge, TOOL, {"argv": argv}, count, cwd=cwd)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
