#!/usr/bin/env python3
"""Source falsification of issue 585 acceptance at the sealed head."""
from __future__ import annotations

import json
import subprocess
from pathlib import Path

ROOT = Path("$TMPDIR/…")
HEAD = "4fd72e9b83c6aa71165293650f31c25a1d1483a9"
BASE = "0507d440ae680ef42aba9169544f0288f15a2a97"
OUT = Path("$TMPDIR/…")


def git(*args: str) -> str:
    return subprocess.check_output(["git", "-C", str(ROOT), *args], text=True)


def table_rows(text: str) -> list[str]:
    lines = text.splitlines()
    rows: list[str] = []
    capture = False
    for line in lines:
        if "How a reader treats a line it cannot fully read" in line:
            capture = True
            continue
        if capture:
            if line.startswith("|"):
                rows.append(line)
            elif rows:
                break
    return rows


def cells(row: str) -> list[str]:
    return [part.strip() for part in row.strip().strip("|").split("|")]


def main() -> None:
    head = git("rev-parse", "HEAD").strip()
    spec = (ROOT / "spec/parley-vous-v0.3.md").read_text()
    contracts = (ROOT / "docs/rfc/0001-contracts.md").read_text()
    changelog = (ROOT / "CHANGELOG.md").read_text()
    spec_rows = table_rows(spec)
    contract_rows = table_rows(contracts)
    results: dict = {
        "head": head,
        "head_matches_seal": head == HEAD,
        "attempts": [],
    }

    # M-A-1 last column strengthened
    strengthened = []
    if len(spec_rows) != 7 or len(contract_rows) != 7:
        strengthened.append({"error": "row count", "spec": len(spec_rows), "contracts": len(contract_rows)})
    else:
        for i in range(2, 7):
            c_last = cells(contract_rows[i])[-1]
            s_last = cells(spec_rows[i])[-1]
            c_rule = c_last.replace(" (Codex 16)", "")
            if s_last != c_rule:
                strengthened.append({"row": i, "contracts": c_last, "spec": s_last})
            # permission widening heuristics
            if c_rule == "No" and s_last != "No":
                strengthened.append({"row": i, "widened_no": s_last})
    results["attempts"].append({
        "id": "M-A-1",
        "hypothesis": "A last column was strengthened or a No was relaxed",
        "outcome": "NOT_REPRODUCED" if not strengthened else "CONFIRMED_FINDING",
        "detail": strengthened,
    })

    # M-A-2 parsing read as offering
    section = []
    lines = spec.splitlines()
    start = next(i for i, line in enumerate(lines) if line.startswith("### 4.8 "))
    for line in lines[start:]:
        if line.startswith("## ") and not line.startswith("### 4.8"):
            break
        section.append(line)
    text_48 = "\n".join(section)
    offering_as_parsing = []
    # Collapse wrapping so a sentence split across lines is still one sentence.
    lowered = " ".join(text_48.lower().split())
    if "parsing a capability's members is not offering it" not in lowered:
        offering_as_parsing.append("required sentence missing")
    if "the first release advertises no capability" not in lowered:
        offering_as_parsing.append("first-release sentence missing")
    # phrases that would treat parsing as offering
    bad_phrases = [
        "parsing a capability's members is offering",
        "parsing is offering",
        "parses the fields, it offers",
        "because it parses the fields it advertises",
    ]
    for phrase in bad_phrases:
        if phrase in lowered:
            offering_as_parsing.append(phrase)
    if "does not advertise a capability because it parses the fields" not in lowered:
        offering_as_parsing.append("parse-is-not-advertise sentence missing")
    results["attempts"].append({
        "id": "M-A-2",
        "hypothesis": "Added text reads parsing as offering or omits the required sentences",
        "outcome": "NOT_REPRODUCED" if not offering_as_parsing else "CONFIRMED_FINDING",
        "section_4_8": text_48,
        "detail": offering_as_parsing,
    })

    # M-A-3 missing or extra data row
    spec_lines = [cells(r)[0] for r in spec_rows[2:]] if spec_rows else []
    contract_lines = [cells(r)[0] for r in contract_rows[2:]] if contract_rows else []
    results["attempts"].append({
        "id": "M-A-3",
        "hypothesis": "A contracts data row is missing or an extra row was added",
        "outcome": "NOT_REPRODUCED" if spec_lines == contract_lines else "CONFIRMED_FINDING",
        "spec_lines": spec_lines,
        "contract_lines": contract_lines,
    })

    # M-A-4 validation status changed
    status_mismatch = []
    if len(spec_rows) == 7 and len(contract_rows) == 7:
        for i in range(2, 7):
            if cells(spec_rows[i])[1] != cells(contract_rows[i])[1]:
                status_mismatch.append({"row": i, "spec": cells(spec_rows[i])[1], "contracts": cells(contract_rows[i])[1]})
    results["attempts"].append({
        "id": "M-A-4",
        "hypothesis": "A validation status was changed in transcription",
        "outcome": "NOT_REPRODUCED" if not status_mismatch else "CONFIRMED_FINDING",
        "detail": status_mismatch,
    })

    # M-A-5 changelog or spec claims a schema move
    names = git("diff", "--name-only", f"{BASE}...{HEAD}").splitlines()
    schema_like = [n for n in names if n.startswith(("schemas/", "generated/", "packages/", "crates/"))]
    results["attempts"].append({
        "id": "M-A-5",
        "hypothesis": "The change moved a schema, generated file, package, or crate",
        "outcome": "NOT_REPRODUCED" if not schema_like else "CONFIRMED_FINDING",
        "changed": names,
        "schema_like": schema_like,
    })

    # M-A-6 changelog Unreleased records the spec draft
    unreleased = changelog.split("## [Unreleased]", 1)[1].split("\n## ", 1)[0]
    recorded = "The first release advertises no capability" in unreleased or "advertises no capability" in unreleased
    results["attempts"].append({
        "id": "M-A-6",
        "hypothesis": "CHANGELOG Unreleased does not record the spec draft",
        "outcome": "NOT_REPRODUCED" if recorded and "extension table" in unreleased else "CONFIRMED_FINDING",
        "recorded": recorded,
    })

    # M-A-7 reserved-open undefined in spec (observation, not acceptance failure by itself)
    spec_reserved = spec.count("reserved-open")
    results["attempts"].append({
        "id": "M-A-7",
        "hypothesis": "The specification uses reserved-open without defining it",
        "outcome": "CONFIRMED_FINDING" if spec_reserved >= 1 and "Reserved-open" not in spec and "reserved-open |" not in spec else "NOT_REPRODUCED",
        "spec_reserved_open_count": spec_reserved,
        "note": "Observation for reader completeness; issue acceptance asks that the spec hold the table.",
    })

    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "falsify_acceptance.json").write_text(json.dumps(results, indent=2) + "\n")
    print(json.dumps({a["id"]: a["outcome"] for a in results["attempts"]}, indent=2))


if __name__ == "__main__":
    main()
