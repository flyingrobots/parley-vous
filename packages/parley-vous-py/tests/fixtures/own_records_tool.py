#!/usr/bin/env python3
"""A test tool for the records the writer raises on its own account: `uncaught.exception`, the
retention step and the captured-output step (spec sections 3.3 and 5.3,
flyingrobots/parley#161). Its one argument after the command picks what the handler does:
`throw` raises, `step-throw` records a step of its own and then raises, `print` writes a line to
stdout that carries the declared secret, and `quiet` does nothing, so that a retention count of 1
makes the writer record its own retention step on the second run. The Bun oracle runs it as a real
process with a declared secret equal to each field name of those records, and validates every line
against the released snapshot of its exact pair with ajv."""

from __future__ import annotations

import os
import sys
from pathlib import Path
from typing import Any, Dict, List

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from parley_vous import OpenedRun, PosixPorts, conduct_core_writer, load_writer_bridge  # noqa: E402

TOOL: Dict[str, Any] = {
    "name": "own-records-tool",
    "version": "0.0.1",
    "commands": {
        "count": {
            "intent": "Do what the first argument says",
            "effects": {"reads": [], "writes": [], "network": False, "idempotent": True},
            "secrets": ["--token"],
            "emits": [{"id": "own-records-tool.count", "version": "1.0.0"}],
        },
    },
    "retention": {"count": 1},
}


def count(run: OpenedRun, args: List[str]) -> None:
    mode = args[0]
    secret = args[args.index("--token") + 1] if "--token" in args else ""
    if mode == "step-throw":
        run.step({"event": "receipt.step", "decision": "d", "because": "b"})
    if mode in ("throw", "step-throw"):
        raise RuntimeError("boom")
    if mode == "print":
        print("a library says " + secret)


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
        resolved=lambda args, command: {"command": command, "mode": args[0]},
        cwd=cwd,
    )


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
