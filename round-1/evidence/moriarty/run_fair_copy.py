#!/usr/bin/env python3
"""Fair-copy mutant trial used because run_mutant.py refused repository symlinks."""
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tarfile
import time
from pathlib import Path

CASE = Path("$TMPDIR/…")
REPO = Path("$TMPDIR/…")
HEAD = "2cea068f2a2b596b7f66772272c61f563463b81c"


def main() -> int:
    name = sys.argv[1]
    record = json.loads((CASE / f"{name}.json").read_text())
    patch_path = CASE / record["patch"]["path"]
    patch = patch_path.read_bytes()
    digest = hashlib.sha256(patch).hexdigest()
    if digest != record["patch"]["sha256"]:
        raise SystemExit(f"patch digest mismatch: {digest}")
    out = CASE / "evidence/moriarty/mutants" / name / "fair"
    if out.exists():
        raise SystemExit(f"output exists: {out}")
    tree = out / "tree"
    tree.mkdir(parents=True)
    archive = subprocess.check_output(
        ["git", "-C", str(REPO), "archive", "--format=tar", HEAD]
    )
    tar_path = out / "export.tar"
    tar_path.write_bytes(archive)
    with tarfile.open(tar_path, "r:") as tf:
        tf.extractall(tree)
    apply_env = os.environ.copy()
    for key in list(apply_env):
        if key.startswith("GIT_"):
            del apply_env[key]
    apply = subprocess.run(
        ["git", "apply", "-p1", str(patch_path)],
        cwd=str(tree.resolve()),
        capture_output=True,
        text=True,
        env=apply_env,
    )
    (out / "apply.stdout").write_text(apply.stdout)
    (out / "apply.stderr").write_text(apply.stderr)
    if apply.returncode != 0:
        result = {
            "name": name,
            "outcome": "BLOCKED",
            "reason": "git apply failed",
            "apply_exit": apply.returncode,
        }
        (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")
        print(json.dumps(result))
        return 2
    env = os.environ.copy()
    env["PATH"] = (
        "~/.rustup/toolchains/1.100.1-aarch64-apple-darwin/bin:"
        + env.get("PATH", "")
    )
    env["HOME"] = "~"
    env["CARGO_HOME"] = "~/.cargo"
    env["RUSTUP_HOME"] = "~/.rustup"
    env["CARGO_TARGET_DIR"] = str(CASE / "scratch/mutant-target")
    start = time.time()
    proc = subprocess.run(
        record["command"],
        cwd=str(tree),
        capture_output=True,
        text=True,
        env=env,
        timeout=180,
    )
    elapsed = time.time() - start
    (out / "stdout.txt").write_text(proc.stdout)
    (out / "stderr.txt").write_text(proc.stderr)
    outcome = "PASSED" if proc.returncode == 0 else "FAILED"
    result = {
        "name": name,
        "base_head": HEAD,
        "patch_sha256": digest,
        "command": record["command"],
        "exit_code": proc.returncode,
        "elapsed_seconds": elapsed,
        "outcome": outcome,
        "expected_red": record["expected_red"],
        "instrument": "manual fair copy; run_mutant.py BLOCKED on archive symlinks",
        "cwd": str(tree),
    }
    (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
