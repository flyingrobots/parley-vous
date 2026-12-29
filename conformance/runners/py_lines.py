#!/usr/bin/env python3
"""Thin conformance runner for the Python reader adapter (`packages/parley-vous-py`).

Implements the runner contract in `conformance/README.md`:
reads JSON Lines cases from `sys.argv[1]`, runs each line through
`parley_vous.load_receipts(bridge, file=...)` backed by the Rust Wasm core, and
prints `<name><TAB>accepted` or `<name><TAB>refused` in file order with nothing
else on stdout. Exits 0 when every case ran (whatever the verdicts) and 2 when
it could not.
"""

from __future__ import annotations

import json
import os
import sys
import tempfile
from pathlib import Path
from typing import Any, Dict, List, Optional

REPO_ROOT = Path(__file__).resolve().parents[2]
PY_PACKAGE_DIR = REPO_ROOT / "packages" / "parley-vous-py"


def fail(message: str) -> None:
    sys.stderr.write(f"py_lines: {message}\n")
    raise SystemExit(2)


def _format_exact_int(value: Any) -> Optional[str]:
    if isinstance(value, bool):
        return None
    if isinstance(value, int):
        return str(value)
    return None


def _load_bridge(parley_vous: Any, ports: Any) -> Any:
    wasm_env = os.environ.get("PARLEY_VOUS_WASM_MODULE", "").strip()
    if wasm_env:
        wasm_path = Path(wasm_env)
        if not wasm_path.is_file():
            fail(f"PARLEY_VOUS_WASM_MODULE does not exist: {wasm_path}")
        module_bytes = wasm_path.read_bytes()
        return parley_vous.instantiate_bridge(module_bytes, ports)
    try:
        return parley_vous.load_reader_bridge(ports)
    except Exception as exc:
        fail(f"cannot load reader Wasm core: {exc}")


def main(argv: List[str]) -> int:
    if len(argv) != 2:
        fail("usage: python3 conformance/runners/py_lines.py <cases.jsonl>")

    cases_path = Path(argv[1])
    try:
        raw = cases_path.read_text(encoding="utf-8")
    except OSError as exc:
        fail(f"cannot read {cases_path}: {exc}")

    # Allow running directly from the repository checkout as well as installed wheel.
    if str(PY_PACKAGE_DIR) not in sys.path:
        sys.path.insert(0, str(PY_PACKAGE_DIR))

    try:
        import parley_vous
    except Exception as exc:
        fail(f"cannot import parley_vous: {exc}")

    lines = [line for line in raw.splitlines() if line]
    with tempfile.TemporaryDirectory(prefix="pv-conformance-py-") as tmp:
        work_dir = Path(tmp)
        env = {
            **os.environ,
            "HOME": str(work_dir),
            "XDG_STATE_HOME": str(work_dir / "state"),
            "PARLEY_VOUS_HISTORY": "off",
        }
        ports = parley_vous.PosixPorts(cwd=str(work_dir), env=env, home=str(work_dir))
        bridge = _load_bridge(parley_vous, ports)

        for index, raw_line in enumerate(lines, start=1):
            try:
                case = json.loads(raw_line)
            except json.JSONDecodeError as exc:
                fail(f"line {index}: invalid JSON: {exc}")
            if not isinstance(case, dict):
                fail(f"line {index}: expected JSON object")
            name = case.get("name")
            line_text = case.get("line")
            if not isinstance(name, str) or not name or not isinstance(line_text, str):
                fail(f"line {index}: case must have string 'name' and 'line' fields")

            receipt_file = work_dir / f"case-{index}.jsonl"
            receipt_file.write_text(f"{line_text}\n", encoding="utf-8")

            try:
                outcome = parley_vous.load_receipts(
                    bridge,
                    file=str(receipt_file),
                    authority={
                        "selection": {"kind": "named", "id": "local-user", "version": "1.0.0"},
                        "host": {"kind": "established", "allowBuiltinDiscovery": True},
                        "sources": {"explicitSources": [str(receipt_file)]},
                    },
                )
            except Exception as exc:
                fail(f"line {index} ({name}): load_receipts failed: {exc}")

            load_result: Dict[str, Any] = outcome.get("load") or {}
            bundles = load_result.get("bundles") or []
            quarantined = load_result.get("quarantined") or []
            records: List[Dict[str, Any]] = []
            defects: List[Dict[str, Any]] = []
            for bundle in bundles:
                records.extend(bundle.get("records") or [])
                for defect in bundle.get("defects") or []:
                    if defect.get("code") != "line.quarantined":
                        defects.append(defect)

            pair = case.get("pair")
            accepted = (
                len(quarantined) == 0
                and len(records) == 1
                and (records[0].get("validation") or {}).get("state") != "invalid"
                and all(
                    pair == "unknown" and defect.get("code") == "record.unknown_pair"
                    for defect in defects
                )
            )

            field = case.get("field")
            expected_value = case.get("value")
            if accepted and isinstance(field, str) and isinstance(expected_value, str):
                record_obj = records[0].get("record") or {}
                if _format_exact_int(record_obj.get(field)) != expected_value:
                    accepted = False

            sys.stdout.write(f"{name}\t{'accepted' if accepted else 'refused'}\n")

    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
