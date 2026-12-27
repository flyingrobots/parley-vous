#!/usr/bin/env python3
"""A test tool that declares a secret and lets it surface everywhere a tool might leak it: a step,
a result, a warning and an error. The Bun oracle runs it and asserts the value reaches none of the
three streams, and that the doctor passes on the run."""

from __future__ import annotations

import os
import sys
from pathlib import Path
from typing import Any, Dict, List

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from parley_vous import OpenedRun, PosixPorts, conduct_core_writer, load_writer_bridge  # noqa: E402

TOOL: Dict[str, Any] = {
    "name": "secret-tool",
    "version": "0.0.1",
    "commands": {
        "fetch": {
            "intent": "Pretend to fetch something with a token",
            "effects": {"reads": [], "writes": [], "network": False, "idempotent": True},
            "secrets": ["--token", "SECRET_TOOL_TOKEN"],
            "emits": [{"id": "secret-tool.fetched", "version": "1.0.0"}],
        },
    },
    "retention": {"count": 10},
}


def fetch(run: OpenedRun, args: List[str]) -> None:
    token = args[args.index("--token") + 1] if "--token" in args else os.environ.get("SECRET_TOOL_TOKEN", "")
    run.step({
        "event": "receipt.step",
        "decision": "fetched with the token",
        "because": "the token came from the command line",
        "detail": {"url": "https://example.invalid/?t=" + token},
    })
    print("a library logged the token " + token)
    run.warning({
        "event": "warning",
        "code": "fetch.slow",
        "problem": "the fetch with " + token + " was slow",
    })
    run.result(
        {"id": "secret-tool.fetched", "version": "1.0.0"},
        {"event": "result", "token_was": token, "nested": {token: [token]}},
    )
    run.error({
        "event": "error",
        "code": "fetch.partial",
        "problem": "the fetch with " + token + " returned part of the answer",
    })


def main(argv: List[str]) -> int:
    cwd = os.getcwd()
    env = dict(os.environ)
    core_dir_env = env.get("PARLEY_VOUS_CORE_DIR")
    core_dir = Path(core_dir_env) if core_dir_env else None
    ports = PosixPorts(cwd=cwd, env=env, home=env.get("HOME"))
    bridge = load_writer_bridge(ports, core_dir=core_dir)
    return conduct_core_writer(bridge, TOOL, {"argv": argv}, fetch, cwd=cwd)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
