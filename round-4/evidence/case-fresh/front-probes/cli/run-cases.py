#!/usr/bin/env python3
"""Run the packed hello CLI cases after a successful pack/build. Isolation is directory-only."""
from __future__ import annotations

import json
import os
import pathlib
import subprocess

CASE = pathlib.Path("$TMPDIR/…")
OUT = CASE / "front/probes/cli"
WORKDIR = OUT / "work-20261219T0905"
ENTRY = WORKDIR / "tool/dist/hello.js"
CASES = [
    ("greet-name", ["greet", "--name", "world"]),
    ("greet-default", ["greet"]),
    ("greet-nope", ["greet", "--nope"]),
    ("greet-h", ["greet", "-h"]),
    ("greet-nope-h", ["greet", "--nope", "-h"]),
    ("greet-nope-help", ["greet", "--nope", "--help"]),
    ("greet-nope-schema", ["greet", "--nope", "--schema"]),
    ("greet-dashdash-help", ["greet", "--", "--help"]),
    ("schema-only", ["--schema"]),
    ("help-only", ["--help"]),
    ("h-only", ["-h"]),
]


def run_case(name: str, argv: list[str]) -> dict:
    case_dir = OUT / "cases" / name
    rundir = WORKDIR / f"run-{name}"
    case_dir.mkdir(parents=True, exist_ok=True)
    rundir.mkdir(parents=True, exist_ok=True)
    env = os.environ.copy()
    env["HOME"] = str(WORKDIR / "home")
    env["XDG_CONFIG_HOME"] = str(WORKDIR / "xdg-config")
    env["XDG_STATE_HOME"] = str(WORKDIR / "xdg-state")
    env["PARLEY_VOUS_HISTORY"] = "off"
    proc = subprocess.run(
        ["bun", "run", str(ENTRY), *argv],
        cwd=rundir,
        env=env,
        capture_output=True,
        text=True,
        timeout=30,
    )
    (case_dir / "stdout.jsonl").write_text(proc.stdout)
    (case_dir / "stderr.jsonl").write_text(proc.stderr)
    (case_dir / "exit").write_text(f"{proc.returncode}\n")
    summary: dict = {
        "name": name,
        "argv": argv,
        "exit": proc.returncode,
        "stdout_bytes": len(proc.stdout.encode()),
        "stderr_bytes": len(proc.stderr.encode()),
        "stdout_first": proc.stdout.splitlines()[0] if proc.stdout.splitlines() else None,
        "stderr_first": proc.stderr.splitlines()[0] if proc.stderr.splitlines() else None,
        "command": ["bun", "run", str(ENTRY), *argv],
        "cwd": str(rundir),
    }
    inv = None
    resolved = None
    receipt_path = None
    if proc.stdout.splitlines():
        try:
            boot = json.loads(proc.stdout.splitlines()[0])
            receipt_path = (boot.get("paths") or {}).get("receipt")
            inv = boot.get("inv")
        except Exception as exc:  # noqa: BLE001
            summary["stdout_parse_error"] = str(exc)
    if receipt_path and pathlib.Path(receipt_path).exists():
        head = json.loads(pathlib.Path(receipt_path).read_text().splitlines()[0])
        resolved = head.get("resolved")
        inv = head.get("inv", inv)
        summary["receipt_exists"] = True
    else:
        summary["receipt_exists"] = False
    summary["receipt_path"] = receipt_path
    summary["inv"] = inv
    summary["resolved"] = resolved
    if proc.stderr.splitlines():
        try:
            summary["startup"] = json.loads(proc.stderr.splitlines()[0])
        except Exception:
            pass
    (case_dir / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    return summary


def main() -> None:
    rows = [run_case(name, argv) for name, argv in CASES]
    (OUT / "matrix.json").write_text(json.dumps(rows, indent=2) + "\n")
    for row in rows:
        print(
            json.dumps(
                {
                    "name": row["name"],
                    "exit": row["exit"],
                    "inv": row["inv"],
                    "resolved": row["resolved"],
                    "receipt_exists": row["receipt_exists"],
                    "stderr_first": row["stderr_first"],
                    "startup_code": (row.get("startup") or {}).get("code"),
                    "startup_inv": (row.get("startup") or {}).get("inv"),
                },
                ensure_ascii=False,
            )
        )


if __name__ == "__main__":
    main()
