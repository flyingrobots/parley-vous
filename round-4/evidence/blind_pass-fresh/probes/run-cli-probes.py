#!/usr/bin/env python3
"""Bounded CLI probes of packed hello-typescript greet, rejection, and discovery."""
from __future__ import annotations

import hashlib
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

WRITE = Path("$TMPDIR/…")
REPO = WRITE / "scratch" / "repo"
OUT = WRITE / "evidence" / "probes"
CONSUMER_ROOT = WRITE / "scratch" / "cli-consumer"
PIN = "80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4"


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    h.update(path.read_bytes())
    return h.hexdigest()


def canonical(value) -> str:
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def compute_inv(tool: str, v: str, command, resolved, inputs) -> str:
    pre = {"tool": tool, "v": v, "command": command, "resolved": resolved, "inputs": inputs}
    return hashlib.sha256(canonical(pre).encode("utf-8")).hexdigest()


def run(cmd, cwd, env, timeout=60):
    p = subprocess.run(cmd, cwd=cwd, env=env, text=True, capture_output=True, timeout=timeout)
    return p


def isolate_env(base: dict, home: Path, state: Path, tmp: Path) -> dict:
    env = dict(base)
    env["HOME"] = str(home)
    env["XDG_STATE_HOME"] = str(state)
    env["TMPDIR"] = str(tmp)
    env["PARLEY_VOUS_HISTORY"] = "off"
    env["npm_config_cache"] = str(home / "npm-cache")
    env["npm_config_userconfig"] = str(home / "user.npmrc")
    env["npm_config_globalconfig"] = str(home / "global.npmrc")
    return env


def doctor(stdout: Path, stderr: Path, receipt: Path | None, env: dict) -> dict:
    cmd = ["bun", "run", "scripts/doctor.ts", "--stdout", str(stdout), "--stderr", str(stderr)]
    if receipt is not None:
        cmd.extend(["--receipt", str(receipt)])
    p = run(cmd, REPO, env, timeout=30)
    summary = None
    lines = [ln for ln in p.stdout.splitlines() if ln.strip()]
    if lines:
        try:
            summary = json.loads(lines[-1])
        except json.JSONDecodeError:
            summary = {"parse_error": lines[-1]}
    return {
        "exit": p.returncode,
        "stdout": p.stdout,
        "stderr": p.stderr,
        "summary": summary,
    }


def receipts_under(cwd: Path) -> list[Path]:
    found = []
    for root in [cwd / ".parley-vous" / "receipts", Path(os.environ["XDG_STATE_HOME"])]:
        if root.exists():
            found.extend(sorted(root.rglob("*.jsonl")))
    return found


def main() -> int:
    OUT.mkdir(parents=True, exist_ok=True)
    if CONSUMER_ROOT.exists():
        shutil.rmtree(CONSUMER_ROOT)
    tarballs = CONSUMER_ROOT / "tarballs"
    tool = CONSUMER_ROOT / "tool"
    tarballs.mkdir(parents=True)
    tool.mkdir(parents=True)

    home = WRITE / "iso-home"
    state = WRITE / "iso-xdg"
    tmp = WRITE / "tmp"
    env = isolate_env(os.environ, home, state, tmp)

    wasm = REPO / "packages" / "parley-vous" / "core" / "parley-vous.wasm"
    ident = json.loads((REPO / "packages" / "parley-vous" / "core" / "identity.json").read_text())
    wasm_digest = sha256_file(wasm)
    setup = {
        "wasm_digest": wasm_digest,
        "coreSha256": ident["coreSha256"],
        "pin": PIN,
        "match": wasm_digest == ident["coreSha256"] == PIN,
    }
    (OUT / "pack-setup.json").write_text(json.dumps(setup, indent=2) + "\n")
    if not setup["match"]:
        print("WASM pin mismatch", file=sys.stderr)
        return 2

    pack_cmds = [
        ["npm", "pack", "--ignore-scripts", "--workspace", "parley-vous", "--pack-destination", str(tarballs)],
        ["npm", "pack", "--ignore-scripts", "--workspace", "@flyingrobots/secret-shapes", "--pack-destination", str(tarballs)],
    ]
    pack_log = []
    for cmd in pack_cmds:
        p = run(cmd, REPO, env, timeout=60)
        pack_log.append({"cmd": cmd, "exit": p.returncode, "stdout": p.stdout, "stderr": p.stderr})
        if p.returncode != 0:
            (OUT / "pack.json").write_text(json.dumps(pack_log, indent=2) + "\n")
            print("pack failed", cmd, p.stderr, file=sys.stderr)
            return 2
    (OUT / "pack.json").write_text(json.dumps(pack_log, indent=2) + "\n")

    tgz = sorted(tarballs.glob("*.tgz"))
    parley = next(p for p in tgz if p.name.startswith("parley-vous-"))
    shapes = next(p for p in tgz if "secret-shapes" in p.name)
    shutil.copytree(REPO / "examples" / "hello" / "typescript", tool, dirs_exist_ok=True)

    inst = run(
        [
            "npm",
            "install",
            "--ignore-scripts",
            "--no-audit",
            "--no-fund",
            "--prefer-offline",
            str(parley),
            str(shapes),
        ],
        tool,
        env,
        timeout=60,
    )
    (OUT / "install.stdout").write_text(inst.stdout)
    (OUT / "install.stderr").write_text(inst.stderr)
    if inst.returncode != 0:
        print("install failed", inst.stderr, file=sys.stderr)
        return 2

    installed = tool / "node_modules" / "parley-vous"
    install_facts = {
        "exists": installed.exists(),
        "is_symlink": installed.is_symlink(),
        "realpath": str(installed.resolve()),
        "inside_repo": str(installed.resolve()).startswith(str(REPO.resolve()) + os.sep) or installed.resolve() == REPO.resolve(),
        "wasm_digest": sha256_file(installed / "core" / "parley-vous.wasm"),
        "identity": json.loads((installed / "core" / "identity.json").read_text()),
        "lock_integrity": json.loads((tool / "package-lock.json").read_text())["packages"]["node_modules/parley-vous"].get("integrity"),
        "tarball_sha512_b64": __import__("base64").b64encode(hashlib.sha512(parley.read_bytes()).digest()).decode(),
    }
    install_facts["integrity_match"] = install_facts["lock_integrity"] == "sha512-" + install_facts["tarball_sha512_b64"]
    install_facts["wasm_pin_match"] = install_facts["wasm_digest"] == PIN
    (OUT / "install-facts.json").write_text(json.dumps(install_facts, indent=2) + "\n")

    build = run(["bun", "run", "build"], tool, env, timeout=30)
    (OUT / "build.stdout").write_text(build.stdout)
    (OUT / "build.stderr").write_text(build.stderr)
    if build.returncode != 0:
        print("build failed", build.stderr, file=sys.stderr)
        return 2
    built = tool / "dist" / "hello.js"
    if not built.exists():
        print("missing dist/hello.js", file=sys.stderr)
        return 2

    cases = [
        ("greet-name-world", ["greet", "--name", "world"]),
        ("greet-default", ["greet"]),
        ("omit-command-default", []),
        ("omit-command-name", ["--name", "world"]),
        ("name-equals", ["greet", "--name=world"]),
        ("name-alice", ["greet", "--name", "alice"]),
        ("reject-nope", ["greet", "--nope"]),
        ("reject-name-missing", ["greet", "--name"]),
        ("reject-name-empty-equals", ["greet", "--name="]),
        ("reject-positional", ["greet", "world"]),
        ("reject-unknown-first", ["nope"]),
        ("help-bare", ["--help"]),
        ("help-greet", ["greet", "--help"]),
        ("help-short", ["greet", "-h"]),
        ("schema-bare", ["--schema"]),
        ("schema-greet", ["greet", "--schema"]),
        ("help-with-nope", ["greet", "--nope", "--help"]),
        ("schema-with-nope", ["greet", "--nope", "--schema"]),
        ("help-steals-name-value", ["greet", "--name", "--help"]),
        ("schema-wins-over-help", ["greet", "--help", "--schema"]),
        ("help-after-dashdash", ["greet", "--", "--help"]),
        ("dry-run-greet", ["greet", "--dry-run"]),
        ("human-greet", ["greet", "--human"]),
        ("name-value-dry-run-stolen", ["greet", "--name", "--dry-run"]),
    ]

    results = []
    for case_id, argv in cases:
        case_dir = OUT / case_id
        if case_dir.exists():
            shutil.rmtree(case_dir)
        run_cwd = case_dir / "cwd"
        run_cwd.mkdir(parents=True)
        stdout_path = case_dir / "stdout.jsonl"
        stderr_path = case_dir / "stderr.jsonl"
        p = run(["bun", "run", str(built), *argv], run_cwd, env, timeout=30)
        stdout_path.write_text(p.stdout)
        stderr_path.write_text(p.stderr)
        recs = receipts_under(run_cwd)
        rec_info = []
        for rec in recs:
            dest = case_dir / rec.name
            shutil.copy2(rec, dest)
            lines = [json.loads(ln) for ln in rec.read_text().splitlines() if ln.strip()]
            head = lines[0] if lines else {}
            rec_info.append(
                {
                    "path": str(rec),
                    "saved": str(dest),
                    "head_event": head.get("event"),
                    "argv": head.get("argv"),
                    "resolved": head.get("resolved"),
                    "inv": head.get("inv"),
                    "tool": head.get("tool"),
                    "v": head.get("v"),
                    "inputs": head.get("inputs"),
                    "command_for_inv": (head.get("resolved") or {}).get("command") if isinstance(head.get("resolved"), dict) else None,
                }
            )
            if rec_info[-1]["inv"] and rec_info[-1]["resolved"] is not None:
                command = rec_info[-1]["command_for_inv"]
                recomputed = compute_inv(head.get("tool"), head.get("v"), command, head.get("resolved"), head.get("inputs") or [])
                rec_info[-1]["inv_recomputed"] = recomputed
                rec_info[-1]["inv_match"] = recomputed == head.get("inv")

        stdout_events = []
        for ln in p.stdout.splitlines():
            if not ln.strip():
                continue
            try:
                stdout_events.append(json.loads(ln).get("event"))
            except json.JSONDecodeError:
                stdout_events.append("NON_JSON")
        stderr_events = []
        stderr_objs = []
        for ln in p.stderr.splitlines():
            if not ln.strip():
                continue
            try:
                obj = json.loads(ln)
                stderr_objs.append(obj)
                stderr_events.append(obj.get("event"))
            except json.JSONDecodeError:
                stderr_events.append("NON_JSON")

        doctor_receipt = Path(rec_info[0]["saved"]) if rec_info else None
        d = doctor(stdout_path, stderr_path, doctor_receipt, env)
        (case_dir / "doctor.stdout").write_text(d["stdout"])
        (case_dir / "doctor.stderr").write_text(d["stderr"])

        results.append(
            {
                "id": case_id,
                "argv": argv,
                "exit": p.returncode,
                "stdout_empty": p.stdout == "",
                "stderr_empty": p.stderr == "",
                "stdout_events": stdout_events,
                "stderr_events": stderr_events,
                "stderr_first": stderr_objs[0] if stderr_objs else None,
                "receipt_count": len(recs),
                "receipts": rec_info,
                "doctor_exit": d["exit"],
                "doctor_summary": d["summary"],
            }
        )

    (OUT / "cli-results.json").write_text(json.dumps(results, indent=2) + "\n")
    print(json.dumps({"cases": len(results), "install": install_facts, "setup": setup}, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
