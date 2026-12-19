#!/usr/bin/env python3
"""Independent Python 3.9+ test oracle for spec/parley-vous-v0.3.md §2.4 and §2.5.

Test construction only (RFC 0001 task T15a, flyingrobots/parley-vous#561); not production code.
Implements an iterative byte-level RFC 8259 JSON scanner, strict RFC 3629 UTF-8 validation,
the five-step receipt-bytes/1 framing grammar, schema-catalog assessment, and the closed
evidence-set/1 canonical manifest encoder.
"""
from __future__ import annotations

from dataclasses import dataclass, field
import hashlib
import json
import math
from pathlib import Path
import sys
from typing import Dict, List, Optional, Sequence, Set, Tuple

CP_RUN = [ord(c) for c in "run"]
CP_SCHEMA = [ord(c) for c in "_schema"]
CP_ID = [ord(c) for c in "id"]
CP_VERSION = [ord(c) for c in "version"]
CP_HEAD_ID = [ord(c) for c in "parley-vous.receipt.head"]
CP_END_ID = [ord(c) for c in "parley-vous.end"]

MAX_SAFE_INT = (1 << 53) - 1


@dataclass(frozen=True)
class OracleOptions:
    mode: str
    corpus_dir: Path
    catalog: str
    max_depth: Optional[int]
    allow_unbounded_numbers: bool
    allow_lone_surrogates: bool


@dataclass(frozen=True)
class ParsedValue:
    kind: str
    text: Optional[str] = None
    code_points: Optional[List[int]] = None
    raw_number: Optional[str] = None
    flag: Optional[bool] = None
    entries: Optional[Dict[str, "ParsedValue"]] = None
    items: Optional[List["ParsedValue"]] = None


@dataclass
class ScannedLine:
    status: str
    repeated_grammar_key: bool = False
    any_repeated_key: bool = False
    max_depth: int = 0
    has_unrepresentable_number: bool = False
    has_lone_surrogate: bool = False
    run_code_points: Optional[List[int]] = None
    run_is_string: bool = False
    schema_is_object: bool = False
    schema_id_code_points: Optional[List[int]] = None
    schema_id_is_string: bool = False
    schema_version_is_string: bool = False
    schema_version_code_points: Optional[List[int]] = None
    top_fields: Dict[str, ParsedValue] = field(default_factory=dict)


@dataclass
class ContainerFrame:
    kind: str
    depth: int
    expect: str
    is_top_level: bool
    is_top_schema: bool
    seen_keys: Set[Tuple[int, ...]]
    current_key: Optional[List[int]]
    obj_value: Optional[Dict[str, ParsedValue]]
    arr_value: Optional[List[ParsedValue]]


def domain_hash_hex(over: str, data: bytes) -> str:
    h = hashlib.sha256()
    h.update(("parley-vous:" + over).encode("ascii"))
    h.update(b"\x00")
    h.update(data)
    return h.hexdigest()


def is_valid_utf8(data: bytes) -> bool:
    try:
        data.decode("utf-8", errors="strict")
        return True
    except UnicodeDecodeError:
        return False


def is_ws(byte_val: int) -> bool:
    return byte_val in (0x20, 0x09, 0x0A, 0x0D)


def hex_val(byte_val: int) -> int:
    if 0x30 <= byte_val <= 0x39:
        return byte_val - 0x30
    if 0x41 <= byte_val <= 0x46:
        return byte_val - 0x41 + 10
    if 0x61 <= byte_val <= 0x66:
        return byte_val - 0x61 + 10
    return -1


def code_points_to_str(cps: Sequence[int]) -> str:
    return "".join(chr(cp) for cp in cps)


def scan_json_string(
    data: bytes, start: int, allow_lone_surrogates: bool
) -> Tuple[str, int, List[int], bool]:
    n = len(data)
    if start >= n or data[start] != 0x22:
        return ("invalid", start, [], False)
    i = start + 1
    cps: List[int] = []
    has_lone = False

    def parse_hex4(pos: int) -> int:
        if pos + 4 > n:
            return -1
        h0 = hex_val(data[pos])
        h1 = hex_val(data[pos + 1])
        h2 = hex_val(data[pos + 2])
        h3 = hex_val(data[pos + 3])
        if h0 < 0 or h1 < 0 or h2 < 0 or h3 < 0:
            return -1
        return (h0 << 12) | (h1 << 8) | (h2 << 4) | h3

    while i < n:
        b = data[i]
        if b == 0x22:
            return ("ok", i + 1, cps, has_lone)
        if b < 0x20:
            return ("invalid", i, [], False)
        if b == 0x5C:
            i += 1
            if i >= n:
                return ("invalid", i, [], False)
            esc = data[i]
            if esc in (0x22, 0x5C, 0x2F):
                cps.append(esc)
                i += 1
            elif esc == 0x62:
                cps.append(0x08)
                i += 1
            elif esc == 0x66:
                cps.append(0x0C)
                i += 1
            elif esc == 0x6E:
                cps.append(0x0A)
                i += 1
            elif esc == 0x72:
                cps.append(0x0D)
                i += 1
            elif esc == 0x74:
                cps.append(0x09)
                i += 1
            elif esc == 0x75:
                u1 = parse_hex4(i + 1)
                if u1 < 0:
                    return ("invalid", i, [], False)
                i += 5
                if 0xD800 <= u1 <= 0xDBFF:
                    if i + 5 < n and data[i] == 0x5C and data[i + 1] == 0x75:
                        u2 = parse_hex4(i + 2)
                        if 0xDC00 <= u2 <= 0xDFFF:
                            cps.append(0x10000 + ((u1 - 0xD800) << 10) + (u2 - 0xDC00))
                            i += 6
                            continue
                    has_lone = True
                    if not allow_lone_surrogates:
                        return ("undecided", i, [], True)
                    cps.append(u1)
                elif 0xDC00 <= u1 <= 0xDFFF:
                    has_lone = True
                    if not allow_lone_surrogates:
                        return ("undecided", i, [], True)
                    cps.append(u1)
                else:
                    cps.append(u1)
            else:
                return ("invalid", i, [], False)
            continue

        if b <= 0x7F:
            cps.append(b)
            i += 1
        elif b <= 0xDF:
            cps.append(((b & 0x1F) << 6) | (data[i + 1] & 0x3F))
            i += 2
        elif b <= 0xEF:
            cps.append(((b & 0x0F) << 12) | ((data[i + 1] & 0x3F) << 6) | (data[i + 2] & 0x3F))
            i += 3
        else:
            cps.append(
                ((b & 0x07) << 18)
                | ((data[i + 1] & 0x3F) << 12)
                | ((data[i + 2] & 0x3F) << 6)
                | (data[i + 3] & 0x3F)
            )
            i += 4
    return ("invalid", i, [], False)


def scan_json_number(data: bytes, start: int) -> Tuple[bool, int, str]:
    n = len(data)
    i = start
    if i < n and data[i] == 0x2D:
        i += 1
    if i >= n:
        return (False, start, "")
    b = data[i]
    if b == 0x30:
        i += 1
    elif 0x31 <= b <= 0x39:
        i += 1
        while i < n and 0x30 <= data[i] <= 0x39:
            i += 1
    else:
        return (False, start, "")
    if i < n and data[i] == 0x2E:
        i += 1
        frac_start = i
        while i < n and 0x30 <= data[i] <= 0x39:
            i += 1
        if i == frac_start:
            return (False, start, "")
    if i < n and data[i] in (0x65, 0x45):
        i += 1
        if i < n and data[i] in (0x2B, 0x2D):
            i += 1
        exp_start = i
        while i < n and 0x30 <= data[i] <= 0x39:
            i += 1
        if i == exp_start:
            return (False, start, "")
    return (True, i, data[start:i].decode("ascii"))


def scan_line(data: bytes, opts: OracleOptions) -> ScannedLine:
    if not is_valid_utf8(data):
        return ScannedLine(status="invalid_json")

    n = len(data)
    pos = 0
    while pos < n and is_ws(data[pos]):
        pos += 1
    if pos >= n or data[pos] != 0x7B:
        return ScannedLine(status="invalid_json")

    if opts.max_depth is not None and 1 > opts.max_depth:
        return ScannedLine(status="undecided")

    result = ScannedLine(status="ok", max_depth=1)
    run_count = 0
    schema_count = 0
    schema_id_count = 0
    schema_version_count = 0

    pos += 1
    stack: List[ContainerFrame] = [
        ContainerFrame(
            kind="object",
            depth=1,
            expect="key_or_end",
            is_top_level=True,
            is_top_schema=False,
            seen_keys=set(),
            current_key=None,
            obj_value=result.top_fields,
            arr_value=None,
        )
    ]

    def attach(parent: ContainerFrame, val: Optional[ParsedValue]) -> None:
        if parent.kind == "object":
            if parent.obj_value is not None and parent.current_key is not None and val is not None:
                parent.obj_value[code_points_to_str(parent.current_key)] = val
            parent.current_key = None
            parent.expect = "comma_or_end"
        else:
            if parent.arr_value is not None and val is not None:
                parent.arr_value.append(val)
            parent.expect = "comma_or_end"

    while stack:
        while pos < n and is_ws(data[pos]):
            pos += 1
        if pos >= n:
            return ScannedLine(status="invalid_json")
        frame = stack[-1]
        b = data[pos]

        if frame.kind == "object":
            if frame.expect == "key_or_end" and b == 0x7D:
                pos += 1
                stack.pop()
                if stack:
                    attach(
                        stack[-1],
                        ParsedValue(kind="object", entries=frame.obj_value) if frame.obj_value is not None else None,
                    )
                continue
            if frame.expect in ("key_or_end", "key"):
                if b != 0x22:
                    return ScannedLine(status="invalid_json")
                st, pos, cps, has_lone = scan_json_string(data, pos, opts.allow_lone_surrogates)
                if st != "ok":
                    return ScannedLine(status="undecided" if st == "undecided" else "invalid_json")
                if has_lone:
                    result.has_lone_surrogate = True
                key_tuple = tuple(cps)
                if key_tuple in frame.seen_keys:
                    result.any_repeated_key = True
                else:
                    frame.seen_keys.add(key_tuple)
                if frame.is_top_level:
                    if cps == CP_RUN:
                        run_count += 1
                        if run_count > 1:
                            result.repeated_grammar_key = True
                    elif cps == CP_SCHEMA:
                        schema_count += 1
                        if schema_count > 1:
                            result.repeated_grammar_key = True
                elif frame.is_top_schema:
                    if cps == CP_ID:
                        schema_id_count += 1
                        if schema_id_count > 1:
                            result.repeated_grammar_key = True
                    elif cps == CP_VERSION:
                        schema_version_count += 1
                        if schema_version_count > 1:
                            result.repeated_grammar_key = True
                frame.current_key = cps
                frame.expect = "colon"
                continue
            if frame.expect == "colon":
                if b != 0x3A:
                    return ScannedLine(status="invalid_json")
                pos += 1
                frame.expect = "value"
                continue
            if frame.expect == "comma_or_end":
                if b == 0x2C:
                    pos += 1
                    frame.expect = "key"
                    continue
                if b == 0x7D:
                    pos += 1
                    stack.pop()
                    if stack:
                        attach(
                            stack[-1],
                            ParsedValue(kind="object", entries=frame.obj_value)
                            if frame.obj_value is not None
                            else None,
                        )
                    continue
                return ScannedLine(status="invalid_json")
        else:
            if frame.expect == "value_or_end" and b == 0x5D:
                pos += 1
                stack.pop()
                if stack:
                    attach(
                        stack[-1],
                        ParsedValue(kind="array", items=frame.arr_value) if frame.arr_value is not None else None,
                    )
                continue
            if frame.expect == "comma_or_end":
                if b == 0x2C:
                    pos += 1
                    frame.expect = "value"
                    continue
                if b == 0x5D:
                    pos += 1
                    stack.pop()
                    if stack:
                        attach(
                            stack[-1],
                            ParsedValue(kind="array", items=frame.arr_value) if frame.arr_value is not None else None,
                        )
                    continue
                return ScannedLine(status="invalid_json")

        is_top_run = frame.kind == "object" and frame.is_top_level and frame.current_key == CP_RUN
        is_top_schema = frame.kind == "object" and frame.is_top_level and frame.current_key == CP_SCHEMA
        is_schema_id = frame.kind == "object" and frame.is_top_schema and frame.current_key == CP_ID
        is_schema_version = frame.kind == "object" and frame.is_top_schema and frame.current_key == CP_VERSION
        capture = frame.depth <= 2 and (frame.obj_value is not None or frame.arr_value is not None)

        if b == 0x7B:
            next_depth = frame.depth + 1
            if next_depth > result.max_depth:
                result.max_depth = next_depth
            if opts.max_depth is not None and next_depth > opts.max_depth:
                return ScannedLine(status="undecided")
            if is_top_schema:
                result.schema_is_object = True
            pos += 1
            stack.append(
                ContainerFrame(
                    kind="object",
                    depth=next_depth,
                    expect="key_or_end",
                    is_top_level=False,
                    is_top_schema=is_top_schema,
                    seen_keys=set(),
                    current_key=None,
                    obj_value={} if capture else None,
                    arr_value=None,
                )
            )
        elif b == 0x5B:
            next_depth = frame.depth + 1
            if next_depth > result.max_depth:
                result.max_depth = next_depth
            if opts.max_depth is not None and next_depth > opts.max_depth:
                return ScannedLine(status="undecided")
            pos += 1
            stack.append(
                ContainerFrame(
                    kind="array",
                    depth=next_depth,
                    expect="value_or_end",
                    is_top_level=False,
                    is_top_schema=False,
                    seen_keys=set(),
                    current_key=None,
                    obj_value=None,
                    arr_value=[] if capture else None,
                )
            )
        elif b == 0x22:
            st, pos, cps, has_lone = scan_json_string(data, pos, opts.allow_lone_surrogates)
            if st != "ok":
                return ScannedLine(status="undecided" if st == "undecided" else "invalid_json")
            if has_lone:
                result.has_lone_surrogate = True
            if is_top_run and run_count == 1:
                result.run_is_string = True
                result.run_code_points = cps
            if is_schema_id and schema_id_count == 1:
                result.schema_id_is_string = True
                result.schema_id_code_points = cps
            if is_schema_version and schema_version_count == 1:
                result.schema_version_is_string = True
                result.schema_version_code_points = cps
            attach(
                frame,
                ParsedValue(kind="string", text=code_points_to_str(cps), code_points=cps) if capture else None,
            )
        elif b == 0x74:
            if data[pos : pos + 4] != b"true":
                return ScannedLine(status="invalid_json")
            pos += 4
            attach(frame, ParsedValue(kind="boolean", flag=True) if capture else None)
        elif b == 0x66:
            if data[pos : pos + 5] != b"false":
                return ScannedLine(status="invalid_json")
            pos += 5
            attach(frame, ParsedValue(kind="boolean", flag=False) if capture else None)
        elif b == 0x6E:
            if data[pos : pos + 4] != b"null":
                return ScannedLine(status="invalid_json")
            pos += 4
            attach(frame, ParsedValue(kind="null") if capture else None)
        elif b == 0x2D or 0x30 <= b <= 0x39:
            ok, pos, raw_num = scan_json_number(data, pos)
            if not ok:
                return ScannedLine(status="invalid_json")
            try:
                fval = float(raw_num)
                finite = math.isfinite(fval)
            except OverflowError:
                finite = False
            if not finite:
                result.has_unrepresentable_number = True
                if not opts.allow_unbounded_numbers:
                    return ScannedLine(status="undecided")
            attach(frame, ParsedValue(kind="number", raw_number=raw_num) if capture else None)
        else:
            return ScannedLine(status="invalid_json")

    while pos < n and is_ws(data[pos]):
        pos += 1
    if pos != n:
        return ScannedLine(status="invalid_json")
    return result


def parse_exact_int(val: Optional[ParsedValue], lo: int, hi: int) -> Optional[int]:
    if val is None or val.kind != "number" or val.raw_number is None:
        return None
    raw = val.raw_number
    if raw == "0":
        n = 0
    else:
        digits = raw[1:] if raw.startswith("-") else raw
        if not digits or digits[0] == "0" or not all("0" <= c <= "9" for c in digits):
            return None
        n = int(raw)
    if n < lo or n > hi:
        return None
    return n


def is_valid_relative_sidecar_path(path_str: str) -> bool:
    if not path_str or path_str.startswith("/") or path_str.startswith("\\"):
        return False
    if any(ord(ch) < 0x20 for ch in path_str):
        return False
    for seg in path_str.split("/"):
        if seg in ("", ".", ".."):
            return False
    return True


def is_hex64_lower(text: str) -> bool:
    return len(text) == 64 and all(("0" <= c <= "9") or ("a" <= c <= "f") for c in text)


def assess_receipt_file(
    file_path: Path, opts: OracleOptions, expected_commitment: Optional[str]
) -> Dict[str, object]:
    data = file_path.read_bytes()
    raw_sha256 = hashlib.sha256(data).hexdigest()
    artifact_bytes_1 = domain_hash_hex("artifact-bytes/1", data)

    def not_framed(step: int) -> Dict[str, object]:
        return {
            "bytes": len(data),
            "raw_sha256": raw_sha256,
            "artifact_bytes_1": artifact_bytes_1,
            "framing": "not_framed",
            "failed_step": step,
            "receipt_bytes_1": None,
            "structural_validity": "invalid",
            "reuse_eligible": False,
        }

    # Step 1: non-empty, final byte LF, at least 2 lines.
    if not data or data[-1] != 0x0A:
        return not_framed(1)
    lines = data[:-1].split(b"\n")
    if len(lines) < 2:
        return not_framed(1)

    # Step 2: every line is a byte-level JSON object with equal `run` string and no repeated grammar-read keys.
    scanned: List[ScannedLine] = []
    expected_run: Optional[List[int]] = None
    for idx, line_bytes in enumerate(lines):
        res = scan_line(line_bytes, opts)
        if res.status == "undecided":
            return {
                "bytes": len(data),
                "raw_sha256": raw_sha256,
                "artifact_bytes_1": artifact_bytes_1,
                "framing": "undecided",
                "failed_step": None,
                "receipt_bytes_1": None,
                "structural_validity": "undecided",
                "reuse_eligible": False,
            }
        if (
            res.status != "ok"
            or res.repeated_grammar_key
            or not res.run_is_string
            or res.run_code_points is None
        ):
            return not_framed(2)
        if idx == 0:
            expected_run = res.run_code_points
        elif res.run_code_points != expected_run:
            return not_framed(2)
        scanned.append(res)

    # Step 3: first line is parley-vous.receipt.head with string version.
    first = scanned[0]
    if (
        not first.schema_is_object
        or not first.schema_id_is_string
        or first.schema_id_code_points != CP_HEAD_ID
        or not first.schema_version_is_string
    ):
        return not_framed(3)

    # Step 4: last line is parley-vous.end with string version.
    last = scanned[-1]
    if (
        not last.schema_is_object
        or not last.schema_id_is_string
        or last.schema_id_code_points != CP_END_ID
        or not last.schema_version_is_string
    ):
        return not_framed(4)

    # Step 5: no earlier line has _schema.id == parley-vous.end.
    for cur in scanned[:-1]:
        if cur.schema_is_object and cur.schema_id_is_string and cur.schema_id_code_points == CP_END_ID:
            return not_framed(5)

    receipt_bytes_1 = domain_hash_hex("receipt-bytes/1", data)

    known_schemas = {
        "parley-vous.receipt.head@1.0.0",
        "parley-vous.receipt.step@1.0.0",
        "parley-vous.end@1.0.0",
        "parley-vous.sidecar@1.0.0",
        "parley-vous.receipt.inputs@1.0.0",
        "parley-vous.error@1.0.0",
        "parley-vous.warning@1.0.0",
        "parley-vous.redaction@1.0.0",
    }
    if opts.catalog == "with-9.9.9":
        known_schemas.add("parley-vous.end@9.9.9")

    has_depth_exceeded = False
    has_invalid = False
    has_unknown_schema = False
    end_status: Optional[int] = None
    end_redacted: Optional[bool] = None
    sidecar_all_verified = True

    for idx, cur in enumerate(scanned):
        if cur.max_depth > 127:
            has_depth_exceeded = True
            continue
        if cur.any_repeated_key or cur.has_unrepresentable_number or cur.has_lone_surrogate:
            has_invalid = True
            continue
        t_val = parse_exact_int(cur.top_fields.get("t"), 0, MAX_SAFE_INT)
        seq_val = parse_exact_int(cur.top_fields.get("seq"), 1, MAX_SAFE_INT)
        if t_val is None or seq_val is None or seq_val != idx + 1:
            has_invalid = True
            continue
        if not cur.schema_is_object or not cur.schema_id_is_string or not cur.schema_version_is_string:
            has_invalid = True
            continue
        id_str = code_points_to_str(cur.schema_id_code_points or [])
        ver_str = code_points_to_str(cur.schema_version_code_points or [])
        if (id_str + "@" + ver_str) not in known_schemas:
            has_unknown_schema = True
            continue

        ev = cur.top_fields.get("event")
        if id_str == "parley-vous.receipt.head":
            tool = cur.top_fields.get("tool")
            v = cur.top_fields.get("v")
            argv = cur.top_fields.get("argv")
            resolved = cur.top_fields.get("resolved")
            inputs = cur.top_fields.get("inputs")
            if (
                ev is None
                or ev.kind != "string"
                or ev.text != "receipt.head"
                or tool is None
                or tool.kind != "string"
                or not tool.text
                or v is None
                or v.kind != "string"
                or not v.text
                or argv is None
                or argv.kind != "array"
                or resolved is None
                or resolved.kind != "object"
                or inputs is None
                or inputs.kind != "array"
            ):
                has_invalid = True
        elif id_str == "parley-vous.receipt.step":
            decision = cur.top_fields.get("decision")
            because = cur.top_fields.get("because")
            if (
                ev is None
                or ev.kind != "string"
                or ev.text != "receipt.step"
                or decision is None
                or decision.kind != "string"
                or because is None
                or because.kind != "string"
            ):
                has_invalid = True
        elif id_str == "parley-vous.end":
            status = parse_exact_int(cur.top_fields.get("status"), 0, 255)
            receipt = cur.top_fields.get("receipt")
            redacted = cur.top_fields.get("redacted")
            if (
                ev is None
                or ev.kind != "string"
                or ev.text != "end"
                or status is None
                or receipt is None
                or receipt.kind != "string"
                or redacted is None
                or redacted.kind != "boolean"
            ):
                has_invalid = True
            else:
                end_status = status
                end_redacted = redacted.flag
        elif id_str == "parley-vous.sidecar":
            sc_path = cur.top_fields.get("path")
            sc_bytes = parse_exact_int(cur.top_fields.get("bytes"), 0, MAX_SAFE_INT)
            sc_sha = cur.top_fields.get("sha256")
            if (
                ev is None
                or ev.kind != "string"
                or ev.text != "sidecar"
                or sc_path is None
                or sc_path.kind != "string"
                or sc_path.text is None
                or not is_valid_relative_sidecar_path(sc_path.text)
                or sc_bytes is None
                or sc_sha is None
                or sc_sha.kind != "string"
                or sc_sha.text is None
                or not is_hex64_lower(sc_sha.text)
            ):
                has_invalid = True
            else:
                resolved_sc = file_path.parent / sc_path.text
                if not resolved_sc.is_file():
                    sidecar_all_verified = False
                else:
                    sc_data = resolved_sc.read_bytes()
                    if len(sc_data) != sc_bytes or hashlib.sha256(sc_data).hexdigest() != sc_sha.text:
                        sidecar_all_verified = False

    if has_depth_exceeded:
        validity = "undecided"
    elif has_invalid:
        validity = "invalid"
    elif has_unknown_schema:
        validity = "partial"
    else:
        validity = "valid"

    commitment_ok = expected_commitment is None or receipt_bytes_1 == expected_commitment
    reuse_eligible = (
        validity == "valid"
        and end_status == 0
        and end_redacted is False
        and commitment_ok
        and sidecar_all_verified
    )
    return {
        "bytes": len(data),
        "raw_sha256": raw_sha256,
        "artifact_bytes_1": artifact_bytes_1,
        "framing": "framed",
        "failed_step": None,
        "receipt_bytes_1": receipt_bytes_1,
        "structural_validity": validity,
        "reuse_eligible": reuse_eligible,
    }


def encode_canonical_string(text: str) -> Optional[str]:
    out: List[str] = ['"']
    for ch in text:
        cp = ord(ch)
        if 0xD800 <= cp <= 0xDFFF:
            return None
        if cp == 0x22:
            out.append('\\"')
        elif cp == 0x5C:
            out.append("\\\\")
        elif cp == 0x08:
            out.append("\\b")
        elif cp == 0x09:
            out.append("\\t")
        elif cp == 0x0A:
            out.append("\\n")
        elif cp == 0x0C:
            out.append("\\f")
        elif cp == 0x0D:
            out.append("\\r")
        elif cp < 0x20:
            out.append("\\u00" + format(cp, "02x"))
        else:
            out.append(ch)
    out.append('"')
    return "".join(out)


def decode_code_units(raw_units: object) -> Tuple[Optional[str], Optional[str]]:
    if not isinstance(raw_units, list) or not all(isinstance(n, int) for n in raw_units):
        return (None, "invalid_code_units")
    chars: List[str] = []
    i = 0
    while i < len(raw_units):
        cu = raw_units[i]
        if 0xD800 <= cu <= 0xDBFF:
            if i + 1 < len(raw_units) and 0xDC00 <= raw_units[i + 1] <= 0xDFFF:
                scalar = 0x10000 + ((cu - 0xD800) << 10) + (raw_units[i + 1] - 0xDC00)
                chars.append(chr(scalar))
                i += 2
                continue
            return (None, "unpaired_surrogate")
        if 0xDC00 <= cu <= 0xDFFF:
            return (None, "unpaired_surrogate")
        chars.append(chr(cu))
        i += 1
    return ("".join(chars), None)


def evaluate_manifest_vector(inp: Dict[str, object], opts: OracleOptions) -> Dict[str, object]:
    entries_raw = inp.get("entries")
    if not isinstance(entries_raw, list):
        entries_raw = []

    referenced_receipt_id: Optional[str] = None
    has_receipt_ref = False
    for raw_entry in entries_raw:
        if isinstance(raw_entry, dict) and isinstance(raw_entry.get("file"), str):
            has_receipt_ref = True
            assessed = assess_receipt_file(opts.corpus_dir / raw_entry["file"], opts, None)
            rb1 = assessed["receipt_bytes_1"]
            referenced_receipt_id = rb1 if isinstance(rb1, str) else None

    def fail(reason: str) -> Dict[str, object]:
        res: Dict[str, object] = {
            "built": False,
            "reason": reason,
            "manifest_bytes": None,
            "evidence_set_1_hex": None,
            "lens_identity_disclosing": "unidentified",
            "lens_identity_withholding": "withheld",
        }
        if has_receipt_ref:
            res["receipt_bytes_1"] = referenced_receipt_id
        return res

    sources_raw = inp.get("sources")
    inventory = inp.get("inventory")
    stable = inp.get("stable")
    inv_units_raw = inp.get("inventory_units")
    if (
        not isinstance(sources_raw, list)
        or not isinstance(inventory, str)
        or not isinstance(stable, str)
        or not isinstance(inv_units_raw, list)
    ):
        return fail("invalid_manifest_input")

    expected_inv_pairs: Set[Tuple[str, str]] = set()
    for item in inv_units_raw:
        if not isinstance(item, dict) or not isinstance(item.get("source"), str):
            return fail("invalid_inventory_unit")
        src_key = item["source"]
        if isinstance(item.get("unit_hex"), str):
            raw_bytes = bytes.fromhex(item["unit_hex"])
            if not is_valid_utf8(raw_bytes):
                return fail("unit_not_utf8")
            unit_str = raw_bytes.decode("utf-8")
        elif "unit_code_units" in item:
            decoded, err = decode_code_units(item["unit_code_units"])
            if err is not None or decoded is None:
                return fail(err or "unpaired_surrogate")
            unit_str = decoded
        elif isinstance(item.get("unit"), str):
            if encode_canonical_string(item["unit"]) is None:
                return fail("unpaired_surrogate")
            unit_str = item["unit"]
        else:
            return fail("invalid_inventory_unit")
        expected_inv_pairs.add((src_key, unit_str))

    encoded_sources: List[Tuple[bytes, str]] = []
    for src in sources_raw:
        if (
            not isinstance(src, dict)
            or not isinstance(src.get("key"), str)
            or not isinstance(src.get("kind"), str)
            or not isinstance(src.get("location"), str)
        ):
            return fail("invalid_source")
        ek = encode_canonical_string(src["key"])
        ekind = encode_canonical_string(src["kind"])
        eloc = encode_canonical_string(src["location"])
        if ek is None or ekind is None or eloc is None:
            return fail("unpaired_surrogate")
        text = '{"key":' + ek + ',"kind":' + ekind + ',"location":' + eloc + "}"
        encoded_sources.append((text.encode("utf-8"), text))
    encoded_sources.sort(key=lambda pair: pair[0])

    covered_inv_pairs: Set[Tuple[str, str]] = set()
    seen_sidecars: Set[Tuple[str, str, str, str]] = set()
    encoded_entries: List[Tuple[bytes, str]] = []

    for entry in entries_raw:
        if not isinstance(entry, dict):
            return fail("invalid_entry")
        kind = entry.get("kind")
        origin = entry.get("origin")
        source = entry.get("source")
        if not isinstance(kind, str) or not isinstance(origin, str) or not isinstance(source, str):
            return fail("invalid_entry")

        if origin == "inventory":
            if "receipt_unit" in entry:
                return fail("inventory_entry_forbids_receipt_unit")
            if isinstance(entry.get("unit_hex"), str):
                raw_bytes = bytes.fromhex(entry["unit_hex"])
                if not is_valid_utf8(raw_bytes):
                    return fail("unit_not_utf8")
                unit_str = raw_bytes.decode("utf-8")
            elif "unit_code_units" in entry:
                decoded, err = decode_code_units(entry["unit_code_units"])
                if err is not None or decoded is None:
                    return fail(err or "unpaired_surrogate")
                unit_str = decoded
            elif isinstance(entry.get("unit"), str):
                if encode_canonical_string(entry["unit"]) is None:
                    return fail("unpaired_surrogate")
                unit_str = entry["unit"]
            else:
                return fail("invalid_unit")
            covered_inv_pairs.add((source, unit_str))

            e_source = encode_canonical_string(source)
            e_unit = encode_canonical_string(unit_str)
            if e_source is None or e_unit is None:
                return fail("unpaired_surrogate")

            if kind == "receipt":
                cid = entry.get("id")
                if (
                    not isinstance(cid, dict)
                    or not isinstance(cid.get("over"), str)
                    or not isinstance(cid.get("alg"), str)
                    or not isinstance(cid.get("hex"), str)
                ):
                    return fail("invalid_commitment")
                e_over = encode_canonical_string(cid["over"])
                e_alg = encode_canonical_string(cid["alg"])
                e_hex = encode_canonical_string(cid["hex"])
                if e_over is None or e_alg is None or e_hex is None:
                    return fail("unpaired_surrogate")
                text = (
                    '{"kind":"receipt","source":'
                    + e_source
                    + ',"unit":'
                    + e_unit
                    + ',"id":{"over":'
                    + e_over
                    + ',"alg":'
                    + e_alg
                    + ',"hex":'
                    + e_hex
                    + "}}"
                )
                encoded_entries.append((text.encode("utf-8"), text))
            elif kind == "artifact":
                copy_kind = entry.get("copy")
                cid = entry.get("id")
                if (
                    not isinstance(copy_kind, str)
                    or not isinstance(cid, dict)
                    or not isinstance(cid.get("over"), str)
                    or not isinstance(cid.get("alg"), str)
                    or not isinstance(cid.get("hex"), str)
                ):
                    return fail("invalid_artifact")
                e_copy = encode_canonical_string(copy_kind)
                e_over = encode_canonical_string(cid["over"])
                e_alg = encode_canonical_string(cid["alg"])
                e_hex = encode_canonical_string(cid["hex"])
                if e_copy is None or e_over is None or e_alg is None or e_hex is None:
                    return fail("unpaired_surrogate")
                text = (
                    '{"kind":"artifact","source":'
                    + e_source
                    + ',"unit":'
                    + e_unit
                    + ',"copy":'
                    + e_copy
                    + ',"id":{"over":'
                    + e_over
                    + ',"alg":'
                    + e_alg
                    + ',"hex":'
                    + e_hex
                    + "}}"
                )
                encoded_entries.append((text.encode("utf-8"), text))
            elif kind == "defect":
                code = entry.get("code")
                if not isinstance(code, str):
                    return fail("invalid_defect")
                e_code = encode_canonical_string(code)
                if e_code is None:
                    return fail("unpaired_surrogate")
                text = '{"kind":"defect","source":' + e_source + ',"unit":' + e_unit + ',"code":' + e_code + "}"
                encoded_entries.append((text.encode("utf-8"), text))
            else:
                return fail("invalid_kind")
        elif origin == "sidecar":
            receipt_unit = entry.get("receipt_unit")
            code = entry.get("code")
            if kind != "defect" or not isinstance(receipt_unit, str) or not isinstance(code, str):
                return fail("invalid_sidecar_defect")
            unit_state = entry.get("unit_state")
            unit_val = entry.get("unit")
            if unit_state == "missing" or ("unit" not in entry and unit_state != "not_string"):
                return fail("sidecar_path_missing")
            if unit_state == "not_string" or not isinstance(unit_val, str):
                return fail("sidecar_path_not_string")
            if unit_state == "empty" or unit_val == "":
                return fail("sidecar_path_empty")
            if not is_valid_relative_sidecar_path(unit_val):
                return fail("sidecar_path_escapes")
            dedup_key = (source, receipt_unit, unit_val, code)
            if dedup_key in seen_sidecars:
                continue
            seen_sidecars.add(dedup_key)

            e_source = encode_canonical_string(source)
            e_ru = encode_canonical_string(receipt_unit)
            e_unit = encode_canonical_string(unit_val)
            e_code = encode_canonical_string(code)
            if e_source is None or e_ru is None or e_unit is None or e_code is None:
                return fail("unpaired_surrogate")
            text = (
                '{"kind":"defect","source":'
                + e_source
                + ',"receipt_unit":'
                + e_ru
                + ',"unit":'
                + e_unit
                + ',"code":'
                + e_code
                + "}"
            )
            encoded_entries.append((text.encode("utf-8"), text))
        else:
            return fail("invalid_origin")

    if not expected_inv_pairs.issubset(covered_inv_pairs):
        return fail("inventory_unit_unopened")

    encoded_entries.sort(key=lambda pair: pair[0])
    for idx in range(1, len(encoded_entries)):
        if encoded_entries[idx - 1][0] == encoded_entries[idx][0]:
            return fail("duplicate_entry_bytes")

    e_inv = encode_canonical_string(inventory)
    e_stab = encode_canonical_string(stable)
    if e_inv is None or e_stab is None:
        return fail("unpaired_surrogate")

    manifest_text = (
        '{"manifest":"evidence-set/1","sources":['
        + ",".join(text for _, text in encoded_sources)
        + '],"inventory":'
        + e_inv
        + ',"stable":'
        + e_stab
        + ',"entries":['
        + ",".join(text for _, text in encoded_entries)
        + "]}"
    )
    digest = domain_hash_hex("evidence-set/1", manifest_text.encode("utf-8"))
    res: Dict[str, object] = {
        "built": True,
        "reason": None,
        "manifest_bytes": manifest_text,
        "evidence_set_1_hex": digest,
        "lens_identity_disclosing": "identified",
        "lens_identity_withholding": "withheld",
    }
    if has_receipt_ref:
        res["receipt_bytes_1"] = referenced_receipt_id
    return res


def parse_args(argv: Sequence[str]) -> OracleOptions:
    default_corpus = Path(__file__).resolve().parent.parent
    mode = "all"
    corpus_dir = default_corpus
    catalog = "default"
    max_depth: Optional[int] = None
    allow_unbounded_numbers = True
    allow_lone_surrogates = True

    i = 0
    if argv and argv[0] in ("receipts", "manifests", "all"):
        mode = argv[0]
        i = 1
    while i < len(argv):
        arg = argv[i]
        if arg == "--corpus":
            if i + 1 >= len(argv):
                raise ValueError("--corpus requires a path")
            corpus_dir = Path(argv[i + 1]).resolve()
            i += 2
        elif arg == "--catalog":
            if i + 1 >= len(argv) or argv[i + 1] not in ("default", "with-9.9.9"):
                raise ValueError("unknown --catalog value")
            catalog = argv[i + 1]
            i += 2
        elif arg == "--max-depth":
            if i + 1 >= len(argv) or not argv[i + 1].isdigit() or int(argv[i + 1]) <= 0:
                raise ValueError("--max-depth requires a positive integer")
            max_depth = int(argv[i + 1])
            i += 2
        elif arg == "--no-unbounded-numbers":
            allow_unbounded_numbers = False
            i += 1
        elif arg == "--no-lone-surrogates":
            allow_lone_surrogates = False
            i += 1
        else:
            raise ValueError("unknown argument: " + arg)

    return OracleOptions(
        mode=mode,
        corpus_dir=corpus_dir,
        catalog=catalog,
        max_depth=max_depth,
        allow_unbounded_numbers=allow_unbounded_numbers,
        allow_lone_surrogates=allow_lone_surrogates,
    )


def main(argv: Sequence[str]) -> int:
    opts = parse_args(argv)
    if opts.mode in ("receipts", "all"):
        raw = (opts.corpus_dir / "receipt-vectors.jsonl").read_text(encoding="utf-8")
        for line in raw.splitlines():
            if not line.strip():
                continue
            row = json.loads(line)
            expected_commitment = row.get("expected_commitment")
            if not isinstance(expected_commitment, str):
                expected_commitment = None
            res = assess_receipt_file(opts.corpus_dir / row["file"], opts, expected_commitment)
            out: Dict[str, object] = {"oracle": "python", "name": row["name"]}
            out.update(res)
            sys.stdout.write(json.dumps(out, ensure_ascii=False, separators=(",", ":")) + "\n")

    if opts.mode in ("manifests", "all"):
        raw = (opts.corpus_dir / "manifest-vectors.jsonl").read_text(encoding="utf-8")
        for line in raw.splitlines():
            if not line.strip():
                continue
            row = json.loads(line)
            res = evaluate_manifest_vector(row["input"], opts)
            out = {"oracle": "python", "name": row["name"]}
            out.update(res)
            sys.stdout.write(json.dumps(out, ensure_ascii=False, separators=(",", ":")) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
