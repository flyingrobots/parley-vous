#!/usr/bin/env python3
"""Scan emitted JSON Lines for T7a members. Oracle: those keys must be absent."""
import json
import sys
from pathlib import Path

KEYS = {
    "from",
    "origin",
    "inv_derivation",
    "triggered_by",
    "inputs_complete",
}

def walk(value, path, hits):
    if isinstance(value, dict):
        for k, v in value.items():
            here = f"{path}.{k}" if path else k
            if k in KEYS or k == "complete":
                hits.append(here)
            walk(v, here, hits)
    elif isinstance(value, list):
        for i, item in enumerate(value):
            walk(item, f"{path}[{i}]", hits)

def main() -> int:
    hits = []
    lines = 0
    for raw in sys.stdin:
        raw = raw.strip()
        if not raw:
            continue
        rec = json.loads(raw)
        lines += 1
        walk(rec, "", hits)
    # Also scan receipt files named on argv.
    for arg in sys.argv[1:]:
        p = Path(arg)
        if p.is_file():
            for raw in p.read_text().splitlines():
                raw = raw.strip()
                if not raw:
                    continue
                rec = json.loads(raw)
                lines += 1
                walk(rec, f"{p.name}", hits)
        elif p.is_dir():
            for child in sorted(p.rglob("*.jsonl")):
                for raw in child.read_text().splitlines():
                    raw = raw.strip()
                    if not raw:
                        continue
                    rec = json.loads(raw)
                    lines += 1
                    walk(rec, f"{child}", hits)
    print(json.dumps({"lines": lines, "hits": hits, "ok": hits == []}, indent=2))
    return 0 if hits == [] else 1

if __name__ == "__main__":
    raise SystemExit(main())
