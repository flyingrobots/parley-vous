#!/usr/bin/env python3
"""Minimal hello-world tool built on the Parley-vous Python adapter (#219).

Emits one tool-owned result message (``hello.greeting@1.0.0``) declared in
``schema/hello.graphql`` using ``parley_vous`` and the generated TypedDicts in
``parley_vous_messages`` and ``parley_vous_bridge``.
"""

from __future__ import annotations

import json
import os
import sys
from pathlib import Path
from typing import Any, Dict, List, Tuple

from parley_vous import (
    OpenedRun,
    PosixPorts,
    conduct_core_writer,
    invoke_writer_hook,
    load_writer_bridge,
)
from parley_vous_bridge import DeclaredEffects, DeclaredType, StartConfiguration
from parley_vous_messages import SchemaRef

DEFAULT_TARGET = "world"
SCHEMA_PATH = Path(__file__).resolve().parent / "greeting.schema.json"
GREETING_SCHEMA: SchemaRef = {
    "id": "hello.greeting",
    "version": "1.0.0",
}
GREETING_DOCUMENT: Dict[str, Any] = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
GREETING_EFFECTS: DeclaredEffects = {
    "reads": [],
    "writes": [],
    "network": False,
    "idempotent": True,
}
GREETING_EMIT: DeclaredType = {
    "id": GREETING_SCHEMA["id"],
    "version": GREETING_SCHEMA["version"],
    "schema": GREETING_DOCUMENT,
}

TOOL: Dict[str, Any] = {
    "name": "hello-python",
    "version": "0.1.0",
    "retention": {"count": 10},
    "commands": {
        "greet": {
            "intent": "Emit one hello.greeting result for the requested target",
            "effects": GREETING_EFFECTS,
            "secrets": [],
            "emits": [GREETING_EMIT],
        },
    },
}


def parse_target(args: List[str]) -> Tuple[bool, str]:
    """Parse ``greet`` arguments, returning ``(ok, target_or_problem)``."""
    target = DEFAULT_TARGET
    index = 0
    while index < len(args):
        arg = args[index]
        if arg == "--name":
            if index + 1 >= len(args) or not args[index + 1]:
                return (False, "--name requires a non-empty target")
            target = args[index + 1]
            index += 2
        elif arg.startswith("--name="):
            value = arg[len("--name="):]
            if not value:
                return (False, "--name requires a non-empty target")
            target = value
            index += 1
        else:
            return (False, f"unrecognised argument {json.dumps(arg)}")
    return (True, target)


def interpret_greet(args: List[str], command: str) -> Dict[str, Any]:
    """Validate arguments before the bootstrap line and return the resolved interpretation.

    A usage error raises before the bootstrap line is emitted: exit 3, one
    ``startup.failed`` line on stderr, and no receipt (spec §3.2). The resolved
    target is recorded after the default ``world`` is applied, and enters ``inv``
    (spec §2.2, §5).
    """
    ok, value = parse_target(args)
    if not ok:
        raise ValueError(value)
    return {"command": command, "target": value}


def greet(run: OpenedRun, args: List[str]) -> None:
    """Emit one ``hello.greeting@1.0.0`` result for the parsed target."""
    resolved = interpret_greet(args, "greet")
    target = resolved["target"]
    run.result(
        GREETING_SCHEMA,
        {
            "event": "result",
            "greeting": f"hello, {target}",
            "target": target,
        },
    )


def main(argv: List[str]) -> int:
    """Run ``hello-python`` with ``argv`` (excluding ``argv[0]``)."""
    cwd = os.getcwd()
    env = dict(os.environ)
    core_dir_env = env.get("PARLEY_VOUS_CORE_DIR")
    core_dir = Path(core_dir_env) if core_dir_env else None
    ports = PosixPorts(
        cwd=cwd,
        env=env,
        home=env.get("HOME"),
        invoke_callback=lambda slot, req: invoke_writer_hook(slot, req),
    )
    bridge = load_writer_bridge(ports, core_dir=core_dir)
    configuration: StartConfiguration = {"argv": list(argv)}
    return conduct_core_writer(
        bridge,
        TOOL,
        configuration,
        greet,
        resolved=interpret_greet,
        cwd=cwd,
    )


def cli() -> int:
    return main(sys.argv[1:])


if __name__ == "__main__":
    sys.exit(cli())
