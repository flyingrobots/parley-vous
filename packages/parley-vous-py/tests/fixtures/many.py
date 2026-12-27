#!/usr/bin/env python3
"""A test tool that emits N results, a warning in the middle and a step for each hundred, so the
Bun oracle can check one gapless seq counter across stdout, stderr and the receipt."""

from __future__ import annotations

import os
import sys
from pathlib import Path
from typing import Any, Dict, List

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from parley_vous import OpenedRun, PosixPorts, conduct_core_writer, load_writer_bridge  # noqa: E402

TOOL: Dict[str, Any] = {
    "name": "many",
    "version": "0.0.1",
    "commands": {
        "emit": {
            "intent": "Emit N results",
            "effects": {"reads": [], "writes": [], "network": False, "idempotent": True},
            "secrets": [],
            "emits": [{"id": "many.result", "version": "1.0.0"}],
        },
    },
    "retention": {"count": 10},
}


def emit(run: OpenedRun, args: List[str]) -> None:
    n = int(args[0])
    for i in range(n):
        if i % 100 == 0:
            run.step({
                "event": "receipt.step",
                "decision": f"reached {i}",
                "because": "a step every hundred results",
            })
        if i == n // 2:
            run.warning({
                "event": "warning",
                "code": "many.halfway",
                "problem": "half of the results are out",
            })
        run.result({"id": "many.result", "version": "1.0.0"}, {"event": "result", "i": i})


def main(argv: List[str]) -> int:
    cwd = os.getcwd()
    env = dict(os.environ)
    core_dir_env = env.get("PARLEY_VOUS_CORE_DIR")
    core_dir = Path(core_dir_env) if core_dir_env else None
    ports = PosixPorts(cwd=cwd, env=env, home=env.get("HOME"))
    bridge = load_writer_bridge(ports, core_dir=core_dir)
    return conduct_core_writer(bridge, TOOL, {"argv": argv}, emit, cwd=cwd)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
