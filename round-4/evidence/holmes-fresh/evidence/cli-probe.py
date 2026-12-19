#!/usr/bin/env python3
"""Bounded CLI probe of the packed hello-typescript example at the sealed head."""
from __future__ import annotations

import hashlib
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

REPO = Path("$TMPDIR/…")
EV = Path("$TMPDIR/…")
WASM = Path("$TMPDIR/…")
EXAMPLE = REPO / "examples/hello/typescript"

CASES = [
    ("greet-name-world", ["greet", "--name", "world"]),
    ("greet-default", ["greet"]),
    ("greet-name-eq-world", ["greet", "--name=world"]),
    ("greet-name-alice", ["greet", "--name", "alice"]),
    ("greet-help", ["greet", "--help"]),
    ("greet-h", ["greet", "-h"]),
    ("help-bare", ["--help"]),
    ("h-bare", ["-h"]),
    ("schema-bare", ["--schema"]),
    ("greet-schema", ["greet", "--schema"]),
    ("greet-nope", ["greet", "--nope"]),
    ("greet-name-missing", ["greet", "--name"]),
    ("greet-name-empty", ["greet", "--name="]),
    ("greet-nope-help", ["greet", "--nope", "--help"]),
    ("greet-nope-schema", ["greet", "--nope", "--schema"]),
    ("greet-nope-h", ["greet", "--nope", "-h"]),
    ("greet-name-help", ["greet", "--name", "--help"]),
    ("greet-dashdash-help", ["greet", "--", "--help"]),
    ("greet-help-schema", ["greet", "--help", "--schema"]),
    ("greet-schema-help", ["greet", "--schema", "--help"]),
    ("no-args", []),
]


def run(cmd, cwd, env, timeout=60):
    p = subprocess.run(cmd, cwd=cwd, env=env, text=True, capture_output=True, timeout=timeout)
    return p.returncode, p.stdout, p.stderr


def sha256_file(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def canon(obj):
    if isinstance(obj, dict):
        return "{" + ",".join(json.dumps(k) + ":" + canon(obj[k]) for k in sorted(obj)) + "}"
    if isinstance(obj, list):
        return "[" + ",".join(canon(x) for x in obj) + "]"
    return json.dumps(obj, ensure_ascii=False, separators=(",", ":"))


def expected_inv(head: dict) -> str | None:
    if "inv" not in head:
        return None
    pre = {
        "tool": head["tool"],
        "v": head["v"],
        "command": head["resolved"]["command"],
        "resolved": head["resolved"],
        "inputs": head.get("inputs", []),
    }
    return hashlib.sha256(canon(pre).encode()).hexdigest()


def main() -> int:
    if EV.exists():
        shutil.rmtree(EV)
    EV.mkdir(parents=True)
    scratch = EV / "work"
    tarballs = scratch / "tarballs"
    consumer = scratch / "consumer"
    run_dir = scratch / "run"
    tarballs.mkdir(parents=True)
    run_dir.mkdir(parents=True)

    env = os.environ.copy()
    env.update(
        {
            "HOME": str(scratch / "home"),
            "XDG_STATE_HOME": str(scratch / "state"),
            "PARLEY_VOUS_HISTORY": "off",
            "npm_config_cache": str(scratch / "npm-cache"),
            "npm_config_userconfig": str(scratch / "user.npmrc"),
            "npm_config_globalconfig": str(scratch / "global.npmrc"),
            "PARLEY_VOUS_WASM_MODULE": str(WASM),
        }
    )
    (scratch / "home").mkdir()

    log = []

    def step(name, cmd, cwd, timeout=60):
        code, out, err = run(cmd, cwd, env, timeout)
        rec = {"name": name, "cmd": cmd, "cwd": str(cwd), "exit": code, "stdout": out, "stderr": err}
        (EV / f"{name}.json").write_text(json.dumps(rec, indent=2) + "\n")
        log.append({"name": name, "exit": code})
        if code != 0:
            raise SystemExit(f"{name} failed: {code}\n{out}\n{err}")
        return out

    step("pack-core", ["bun", "scripts/pack-core.ts", "--npm"], REPO)
    step(
        "pack-parley",
        ["npm", "pack", "--ignore-scripts", "--workspace", "parley-vous", "--pack-destination", str(tarballs)],
        REPO,
    )
    step(
        "pack-shapes",
        ["npm", "pack", "--ignore-scripts", "--workspace", "@flyingrobots/secret-shapes", "--pack-destination", str(tarballs)],
        REPO,
    )
    shutil.copytree(EXAMPLE, consumer)
    tgz = sorted(tarballs.glob("*.tgz"))
    if len(tgz) != 2:
        raise SystemExit(f"expected 2 tarballs, got {tgz}")
    step(
        "npm-install",
        ["npm", "install", "--ignore-scripts", "--no-audit", "--no-fund", "--prefer-offline", *[str(p) for p in tgz]],
        consumer,
        timeout=60,
    )
    installed = consumer / "node_modules/parley-vous"
    install_facts = {
        "is_symlink": installed.is_symlink(),
        "realpath": str(installed.resolve()),
        "within_repo": str(installed.resolve()).startswith(str(REPO) + os.sep) or installed.resolve() == REPO,
        "wasm_sha256": sha256_file(installed / "core/parley-vous.wasm"),
        "identity": json.loads((installed / "core/identity.json").read_text()),
    }
    (EV / "install-facts.json").write_text(json.dumps(install_facts, indent=2) + "\n")
    step("build", ["bun", "run", "build"], consumer)
    built = consumer / "dist/hello.js"
    if not built.exists():
        raise SystemExit("build produced no dist/hello.js")

    results = []
    for name, args in CASES:
        case_dir = EV / "cases" / name
        case_dir.mkdir(parents=True)
        cwd = run_dir
        code, out, err = run(["bun", "run", str(built), *args], cwd, env, timeout=30)
        (case_dir / "stdout.txt").write_text(out)
        (case_dir / "stderr.txt").write_text(err)
        rec = {
            "name": name,
            "argv": args,
            "exit": code,
            "stdout_empty": out == "",
            "stderr_empty": err == "",
            "stdout_lines": [json.loads(line) for line in out.splitlines() if line.strip()] if out.strip() else [],
            "stderr_lines": [json.loads(line) for line in err.splitlines() if line.strip()] if err.strip() else [],
        }
        receipt = None
        head = None
        if rec["stdout_lines"]:
            first = rec["stdout_lines"][0]
            rec["bootstrap_event"] = first.get("event")
            rec["bootstrap_inv"] = first.get("inv")
            receipt = (first.get("paths") or {}).get("receipt")
        rec["receipt"] = receipt
        rec["receipt_exists"] = bool(receipt) and Path(receipt).exists()
        if rec["receipt_exists"]:
            text = Path(receipt).read_text()
            (case_dir / "receipt.jsonl").write_text(text)
            head = json.loads(text.splitlines()[0])
            rec["head_inv"] = head.get("inv")
            rec["head_resolved"] = head.get("resolved")
            rec["head_inputs"] = head.get("inputs")
            rec["head_tool"] = head.get("tool")
            rec["head_v"] = head.get("v")
            rec["recomputed_inv"] = expected_inv(head)
            rec["inv_matches_recompute"] = rec["recomputed_inv"] == head.get("inv")
            stdout_file = case_dir / "stdout.jsonl"
            stderr_file = case_dir / "stderr.jsonl"
            stdout_file.write_text(out)
            stderr_file.write_text(err)
            dcode, dout, derr = run(
                [
                    "bun",
                    "run",
                    "scripts/doctor.ts",
                    "--stdout",
                    str(stdout_file),
                    "--stderr",
                    str(stderr_file),
                    "--receipt",
                    receipt,
                ],
                REPO,
                env,
            )
            rec["doctor_exit"] = dcode
            rec["doctor_stdout"] = dout
            rec["doctor_stderr"] = derr
            try:
                rec["doctor_summary"] = json.loads(dout.strip().splitlines()[-1])
            except Exception as exc:  # noqa: BLE001
                rec["doctor_summary_error"] = str(exc)
        if rec["stderr_lines"]:
            rec["startup"] = rec["stderr_lines"][0]
        (case_dir / "summary.json").write_text(json.dumps(rec, indent=2) + "\n")
        results.append(
            {
                "name": name,
                "argv": args,
                "exit": code,
                "stdout_empty": rec["stdout_empty"],
                "events": [line.get("event") for line in rec["stdout_lines"]],
                "stderr_event": (rec.get("startup") or {}).get("event"),
                "stderr_code": (rec.get("startup") or {}).get("code"),
                "startup_inv": (rec.get("startup") or {}).get("inv", "ABSENT"),
                "receipt_exists": rec["receipt_exists"],
                "resolved": rec.get("head_resolved"),
                "inv": rec.get("head_inv"),
                "inv_matches_recompute": rec.get("inv_matches_recompute"),
                "doctor_passed": (rec.get("doctor_summary") or {}).get("passed"),
            }
        )

    (EV / "matrix.json").write_text(json.dumps({"install": install_facts, "cases": results, "setup": log}, indent=2) + "\n")
    print(json.dumps(results, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
