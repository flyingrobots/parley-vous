#!/usr/bin/env python3
"""Bounded CLI probes for PR 661 --human rendering. Writes only under the case evidence dir."""
from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

CLI = Path("$TMPDIR/…")
SEED_BIN = Path(
    "$TMPDIR/…"
    "d14dfe0d6f173330/out/cli_human-d14dfe0d6f173330"
)
OUT = Path("$TMPDIR/…")
SEED_ENV = "PARLEY_VOUS_CLI_HUMAN_TEST_SEED"


def run(cwd: Path, env: dict[str, str], args: list[str], stdin=None) -> dict:
    proc = subprocess.run(
        [str(CLI), *args],
        cwd=cwd,
        env=env,
        input=stdin,
        capture_output=True,
        timeout=30,
    )
    return {
        "args": args,
        "status": proc.returncode,
        "stdout": proc.stdout.decode("utf-8", "replace"),
        "stderr": proc.stderr.decode("utf-8", "replace"),
    }


def receipts(work: Path) -> list[dict]:
    directory = work / ".parley-vous" / "receipts"
    if not directory.is_dir():
        return []
    found = []
    for path in sorted(directory.glob("*.jsonl")):
        lines = [json.loads(line) for line in path.read_text().splitlines() if line]
        found.append({"path": str(path.name), "lines": lines})
    return found


def main() -> int:
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="pr661-probe-", dir="$TMPDIR/…"))
    work = root / "work"
    home = root / "home"
    state = root / "state"
    for d in (work, home, state):
        d.mkdir()
    env = {
        "HOME": str(home),
        "XDG_STATE_HOME": str(state),
        "PATH": os.environ.get("PATH", "/usr/bin:/bin"),
    }
    seed_env = dict(env)
    seed_env[SEED_ENV] = "1"
    seed = subprocess.run(
        [str(SEED_BIN), "--exact", "the_seed_child_writes_one_sample_run"],
        cwd=work,
        env=seed_env,
        capture_output=True,
        timeout=30,
    )
    (OUT / "seed.json").write_text(
        json.dumps(
            {
                "status": seed.returncode,
                "stdout": seed.stdout.decode("utf-8", "replace"),
                "stderr": seed.stderr.decode("utf-8", "replace"),
            },
            indent=2,
        )
        + "\n"
    )
    if seed.returncode != 0:
        print("seed failed", seed.returncode, file=sys.stderr)
        return 2

    recs = receipts(work)
    sample = None
    for rec in recs:
        head = rec["lines"][0]
        if head.get("tool") == "sample":
            sample = head["run"]
    if not sample:
        print("no sample run", recs, file=sys.stderr)
        return 2

    cases = {
        "query_default": ["query", "--asker", "cli-test", "--view", "everything"],
        "query_human": ["query", "--human", "--asker", "cli-test", "--task", "audit-1", "--view", "everything"],
        "query_humanize": ["query", "--humanize", "--asker", "cli-test", "--view", "what-ran"],
        "query_what_ran_default": ["query", "--asker", "cli-test", "--view", "what-ran"],
        "query_what_ran_human": ["query", "--human", "--asker", "cli-test", "--view", "what-ran"],
        "open_default": ["open", f"{sample}:1", f"{sample}:999", "--asker", "cli-test", "--view", "everything"],
        "open_human": ["open", "--human", f"{sample}:1", f"{sample}:999", "--asker", "cli-test", "--view", "everything"],
        "query_help": ["query", "--help"],
        "query_help_human": ["query", "--help", "--human"],
        "query_schema": ["query", "--schema"],
        "query_schema_human": ["query", "--schema", "--human"],
        "top_help": ["--help"],
        "top_help_human": ["--help", "--human"],
        "query_human_unknown_view": ["query", "--human", "--asker", "cli-test", "--view", "no-such-view"],
        "query_default_unknown_view": ["query", "--asker", "cli-test", "--view", "no-such-view"],
        "query_human_budget": ["query", "--human", "--asker", "cli-test", "--view", "everything", "--bytes", "1"],
        "query_dashdash_human": ["query", "--", "--human", "--asker", "cli-test", "--view", "everything"],
        "query_human_and_humanize": ["query", "--human", "--humanize", "--asker", "cli-test", "--view", "everything"],
        "open_humanize": ["open", "--humanize", f"{sample}:1", "--asker", "cli-test", "--view", "everything"],
        "query_human_no_asker": ["query", "--human", "--view", "everything"],
    }

    results = {"sample": sample, "cases": {}}
    for name, args in cases.items():
        results["cases"][name] = run(work, env, args)

    # Receipts after the human query: inspect argv/tool of parley-vous reads.
    results["receipts_after"] = receipts(work)

    (OUT / "probe_cli.json").write_text(json.dumps(results, indent=2) + "\n")

    # Compact human-readable extracts
    extracts = []
    for name, case in results["cases"].items():
        extracts.append(f"===== {name} status={case['status']} =====")
        extracts.append("--- stdout ---")
        extracts.append(case["stdout"] if case["stdout"] else "<empty>")
        extracts.append("--- stderr ---")
        extracts.append(case["stderr"] if case["stderr"] else "<empty>")
        extracts.append("")
    (OUT / "probe_cli.txt").write_text("\n".join(extracts))
    print(f"wrote {OUT / 'probe_cli.json'}")
    print(f"sample={sample}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
