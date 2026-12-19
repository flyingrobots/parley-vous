#!/usr/bin/env python3
"""Clean-room Python 3.9+ conformance oracle for Parley-vous evidence identities.

Implements spec/parley-vous-v0.3.md (§1.5, §2.1, §2.3, §2.4, §2.5, §4.7) and
docs/rfc/0001-contracts.md (Identity contracts) using only the Python 3.9+
standard library, with an iterative byte-level RFC 8259 JSON object scanner
and strict RFC 3629 UTF-8 validation.
"""

from __future__ import annotations

from dataclasses import dataclass
import hashlib
import json
import math
import os
import sys
from typing import Dict, List, Optional, Sequence, Set, Tuple, Union

MAX_SAFE_INT = 9007199254740991
DEFAULT_VALIDATION_DEPTH = 127

KEY_RUN: Tuple[int, ...] = tuple(ord(ch) for ch in "run")
KEY_SCHEMA: Tuple[int, ...] = tuple(ord(ch) for ch in "_schema")
KEY_ID: Tuple[int, ...] = tuple(ord(ch) for ch in "id")
KEY_VERSION: Tuple[int, ...] = tuple(ord(ch) for ch in "version")

CP_HEAD: Tuple[int, ...] = tuple(ord(ch) for ch in "parley-vous.receipt.head")
CP_END: Tuple[int, ...] = tuple(ord(ch) for ch in "parley-vous.end")
CP_SIDECAR: Tuple[int, ...] = tuple(ord(ch) for ch in "parley-vous.sidecar")

DEFAULT_CATALOG: Set[Tuple[str, str]] = {
    ("parley-vous.receipt.head", "1.0.0"),
    ("parley-vous.receipt.step", "1.0.0"),
    ("parley-vous.end", "1.0.0"),
    ("parley-vous.sidecar", "1.0.0"),
    ("parley-vous.receipt.inputs", "1.0.0"),
    ("parley-vous.error", "1.0.0"),
    ("parley-vous.warning", "1.0.0"),
    ("parley-vous.redaction", "1.0.0"),
}

CATALOG_WITH_999: Set[Tuple[str, str]] = DEFAULT_CATALOG | {
    ("parley-vous.end", "9.9.9"),
}

VALID_INVENTORY: Set[str] = {"established", "unknown"}
VALID_STABLE: Set[str] = {"stable", "unstable", "unknown"}
VALID_COPY: Set[str] = {"incomplete", "segment", "projected"}
VALID_DEFECT_CODE: Set[str] = {"unavailable", "invalid"}


# ---------------------------------------------------------------------------
# Digest helpers (spec §2.4)
# ---------------------------------------------------------------------------


def raw_sha256(data: bytes) -> str:
    """Return lowercase hexadecimal SHA-256 of raw bytes."""
    return hashlib.sha256(data).hexdigest()


def domain_sha256(over: str, data: bytes) -> str:
    """Return lowercase hex SHA-256(ASCII('parley-vous:' + over) || 0x00 || data)."""
    digest = hashlib.sha256()
    digest.update(("parley-vous:" + over).encode("ascii"))
    digest.update(b"\x00")
    digest.update(data)
    return digest.hexdigest()


# ---------------------------------------------------------------------------
# Strict RFC 3629 UTF-8 byte decoder
# ---------------------------------------------------------------------------


def decode_utf8_scalar(raw: bytes, pos: int) -> Optional[Tuple[int, int]]:
    """Decode one RFC 3629 UTF-8 scalar at raw[pos], returning (cp, next_pos) or None."""
    length = len(raw)
    if pos >= length:
        return None
    b0 = raw[pos]
    if b0 < 0x80:
        return (b0, pos + 1)
    if 0xC2 <= b0 <= 0xDF:
        if pos + 1 >= length:
            return None
        b1 = raw[pos + 1]
        if not (0x80 <= b1 <= 0xBF):
            return None
        return (((b0 & 0x1F) << 6) | (b1 & 0x3F), pos + 2)
    if b0 == 0xE0:
        if pos + 2 >= length:
            return None
        b1, b2 = raw[pos + 1], raw[pos + 2]
        if not (0xA0 <= b1 <= 0xBF and 0x80 <= b2 <= 0xBF):
            return None
        return (((b0 & 0x0F) << 12) | ((b1 & 0x3F) << 6) | (b2 & 0x3F), pos + 3)
    if (0xE1 <= b0 <= 0xEC) or (0xEE <= b0 <= 0xEF):
        if pos + 2 >= length:
            return None
        b1, b2 = raw[pos + 1], raw[pos + 2]
        if not (0x80 <= b1 <= 0xBF and 0x80 <= b2 <= 0xBF):
            return None
        return (((b0 & 0x0F) << 12) | ((b1 & 0x3F) << 6) | (b2 & 0x3F), pos + 3)
    if b0 == 0xED:
        # Excludes UTF-16 surrogates U+D800..U+DFFF (ED A0 80 .. ED BF BF).
        if pos + 2 >= length:
            return None
        b1, b2 = raw[pos + 1], raw[pos + 2]
        if not (0x80 <= b1 <= 0x9F and 0x80 <= b2 <= 0xBF):
            return None
        return (((b0 & 0x0F) << 12) | ((b1 & 0x3F) << 6) | (b2 & 0x3F), pos + 3)
    if b0 == 0xF0:
        if pos + 3 >= length:
            return None
        b1, b2, b3 = raw[pos + 1], raw[pos + 2], raw[pos + 3]
        if not (0x90 <= b1 <= 0xBF and 0x80 <= b2 <= 0xBF and 0x80 <= b3 <= 0xBF):
            return None
        cp = ((b0 & 0x07) << 18) | ((b1 & 0x3F) << 12) | ((b2 & 0x3F) << 6) | (b3 & 0x3F)
        return (cp, pos + 4)
    if 0xF1 <= b0 <= 0xF3:
        if pos + 3 >= length:
            return None
        b1, b2, b3 = raw[pos + 1], raw[pos + 2], raw[pos + 3]
        if not (0x80 <= b1 <= 0xBF and 0x80 <= b2 <= 0xBF and 0x80 <= b3 <= 0xBF):
            return None
        cp = ((b0 & 0x07) << 18) | ((b1 & 0x3F) << 12) | ((b2 & 0x3F) << 6) | (b3 & 0x3F)
        return (cp, pos + 4)
    if b0 == 0xF4:
        # Excludes code points above U+10FFFF.
        if pos + 3 >= length:
            return None
        b1, b2, b3 = raw[pos + 1], raw[pos + 2], raw[pos + 3]
        if not (0x80 <= b1 <= 0x8F and 0x80 <= b2 <= 0xBF and 0x80 <= b3 <= 0xBF):
            return None
        cp = ((b0 & 0x07) << 18) | ((b1 & 0x3F) << 12) | ((b2 & 0x3F) << 6) | (b3 & 0x3F)
        return (cp, pos + 4)
    return None


def decode_strict_utf8_bytes(raw: bytes) -> Optional[str]:
    """Validate raw as strict RFC 3629 UTF-8 and decode to a str, or return None."""
    chars: List[str] = []
    pos = 0
    length = len(raw)
    while pos < length:
        decoded = decode_utf8_scalar(raw, pos)
        if decoded is None:
            return None
        cp, pos = decoded
        chars.append(chr(cp))
    return "".join(chars)


# ---------------------------------------------------------------------------
# Byte-level iterative RFC 8259 JSON AST and scanner
# ---------------------------------------------------------------------------


@dataclass(frozen=True)
class JsonString:
    """Decoded JSON string stored as Unicode code points (including lone surrogates)."""

    codepoints: Tuple[int, ...]
    has_lone_surrogate: bool

    def as_scalar_str(self) -> Optional[str]:
        """Return a Python str when free of lone surrogates, else None."""
        if self.has_lone_surrogate:
            return None
        return "".join(chr(cp) for cp in self.codepoints)


@dataclass(frozen=True)
class JsonNumber:
    """Exact RFC 8259 number token with §1.5 integer classification."""

    raw: bytes
    exact_int: Optional[int]
    overflows_double: bool


@dataclass(frozen=True)
class JsonBool:
    """JSON boolean literal."""

    value: bool


@dataclass(frozen=True)
class JsonNull:
    """JSON null literal."""


JSON_NULL = JsonNull()


@dataclass(frozen=True)
class JsonArray:
    """JSON array node."""

    items: Tuple[JsonValue, ...]


@dataclass(frozen=True)
class JsonObject:
    """JSON object node preserving exact member list and duplicate-key flag."""

    members: Tuple[Tuple[JsonString, JsonValue], ...]
    by_key: Dict[Tuple[int, ...], JsonValue]
    has_duplicate: bool

    def get(self, key: str) -> Optional[JsonValue]:
        """Look up a member by ASCII/Unicode key string."""
        return self.by_key.get(tuple(ord(ch) for ch in key))

    def has(self, key: str) -> bool:
        """Return whether a member with the given key exists."""
        return tuple(ord(ch) for ch in key) in self.by_key


JsonValue = Union[JsonString, JsonNumber, JsonBool, JsonNull, JsonArray, JsonObject]


@dataclass(frozen=True)
class ReaderLimits:
    """Optional reader resource bounds configured from CLI flags."""

    max_depth: Optional[int] = None
    no_unbounded_numbers: bool = False
    no_lone_surrogates: bool = False


@dataclass(frozen=True)
class ParsedLine:
    """Successfully parsed RFC 8259 JSON object line with metadata."""

    root: JsonObject
    grammar_repeat: bool
    any_duplicate_key: bool
    max_depth_seen: int
    has_lone_surrogate: bool
    has_overflow_number: bool


@dataclass(frozen=True)
class LineSyntaxError:
    """Line is not valid UTF-8 or does not match the RFC 8259 object grammar."""


@dataclass(frozen=True)
class LineLimitExceeded:
    """Line exceeded a configured reader limit before it could be decided."""

    limit: str


LineScanResult = Union[ParsedLine, LineSyntaxError, LineLimitExceeded]


class _ObjectFrame:
    """Mutable stack frame while iteratively parsing a JSON object."""

    def __init__(self, depth: int, is_root: bool, is_top_schema: bool) -> None:
        self.depth = depth
        self.is_root = is_root
        self.is_top_schema = is_top_schema
        self.members: List[Tuple[JsonString, JsonValue]] = []
        self.by_key: Dict[Tuple[int, ...], JsonValue] = {}
        self.seen_keys: Set[Tuple[int, ...]] = set()
        self.has_duplicate = False
        self.pending_key: Optional[JsonString] = None
        # States: "key_or_end", "key_only", "colon", "value", "comma_or_end"
        self.state = "key_or_end"


class _ArrayFrame:
    """Mutable stack frame while iteratively parsing a JSON array."""

    def __init__(self, depth: int) -> None:
        self.depth = depth
        self.items: List[JsonValue] = []
        # States: "value_or_end", "value_only", "comma_or_end"
        self.state = "value_or_end"


_StackFrame = Union[_ObjectFrame, _ArrayFrame]


def _skip_ws(raw: bytes, pos: int) -> int:
    """Advance past RFC 8259 whitespace bytes (0x20, 0x09, 0x0A, 0x0D)."""
    length = len(raw)
    while pos < length and raw[pos] in (0x20, 0x09, 0x0A, 0x0D):
        pos += 1
    return pos


def _parse_hex4(raw: bytes, pos: int) -> Optional[int]:
    """Parse exactly four ASCII hex digits at raw[pos:pos+4], or return None."""
    if pos + 4 > len(raw):
        return None
    acc = 0
    for idx in range(pos, pos + 4):
        byte = raw[idx]
        if 0x30 <= byte <= 0x39:
            digit = byte - 0x30
        elif 0x61 <= byte <= 0x66:
            digit = byte - 0x61 + 10
        elif 0x41 <= byte <= 0x46:
            digit = byte - 0x41 + 10
        else:
            return None
        acc = (acc << 4) | digit
    return acc


def _parse_string(raw: bytes, pos: int) -> Optional[Tuple[JsonString, int]]:
    """Parse an RFC 8259 string starting at the opening quote raw[pos]."""
    length = len(raw)
    if pos >= length or raw[pos] != 0x22:
        return None
    pos += 1
    codepoints: List[int] = []
    has_lone = False

    while pos < length:
        byte = raw[pos]
        if byte == 0x22:
            return (JsonString(tuple(codepoints), has_lone), pos + 1)
        if byte < 0x20:
            # Unescaped control character (including raw 0x00 NUL) is invalid JSON.
            return None
        if byte == 0x5C:
            pos += 1
            if pos >= length:
                return None
            esc = raw[pos]
            if esc == 0x22:
                codepoints.append(0x22)
                pos += 1
            elif esc == 0x5C:
                codepoints.append(0x5C)
                pos += 1
            elif esc == 0x2F:
                codepoints.append(0x2F)
                pos += 1
            elif esc == 0x62:
                codepoints.append(0x08)
                pos += 1
            elif esc == 0x66:
                codepoints.append(0x0C)
                pos += 1
            elif esc == 0x6E:
                codepoints.append(0x0A)
                pos += 1
            elif esc == 0x72:
                codepoints.append(0x0D)
                pos += 1
            elif esc == 0x74:
                codepoints.append(0x09)
                pos += 1
            elif esc == 0x75:
                u1 = _parse_hex4(raw, pos + 1)
                if u1 is None:
                    return None
                pos += 5
                if 0xD800 <= u1 <= 0xDBFF:
                    if pos + 6 <= length and raw[pos] == 0x5C and raw[pos + 1] == 0x75:
                        u2 = _parse_hex4(raw, pos + 2)
                        if u2 is not None and 0xDC00 <= u2 <= 0xDFFF:
                            scalar = 0x10000 + ((u1 - 0xD800) << 10) + (u2 - 0xDC00)
                            codepoints.append(scalar)
                            pos += 6
                            continue
                    codepoints.append(u1)
                    has_lone = True
                elif 0xDC00 <= u1 <= 0xDFFF:
                    codepoints.append(u1)
                    has_lone = True
                else:
                    codepoints.append(u1)
            else:
                return None
        elif byte < 0x80:
            codepoints.append(byte)
            pos += 1
        else:
            decoded = decode_utf8_scalar(raw, pos)
            if decoded is None:
                return None
            cp, pos = decoded
            codepoints.append(cp)

    return None


def _parse_number(raw: bytes, pos: int) -> Optional[Tuple[JsonNumber, int]]:
    """Parse an RFC 8259 number token starting at raw[pos]."""
    length = len(raw)
    start = pos
    if pos < length and raw[pos] == 0x2D:
        pos += 1
    if pos >= length:
        return None

    first_digit = raw[pos]
    if first_digit == 0x30:
        pos += 1
        # Leading zero must not be followed by another ASCII digit.
        if pos < length and 0x30 <= raw[pos] <= 0x39:
            return None
    elif 0x31 <= first_digit <= 0x39:
        pos += 1
        while pos < length and 0x30 <= raw[pos] <= 0x39:
            pos += 1
    else:
        return None

    has_frac = False
    if pos < length and raw[pos] == 0x2E:
        has_frac = True
        pos += 1
        if pos >= length or not (0x30 <= raw[pos] <= 0x39):
            return None
        while pos < length and 0x30 <= raw[pos] <= 0x39:
            pos += 1

    has_exp = False
    if pos < length and raw[pos] in (0x65, 0x45):
        has_exp = True
        pos += 1
        if pos < length and raw[pos] in (0x2B, 0x2D):
            pos += 1
        if pos >= length or not (0x30 <= raw[pos] <= 0x39):
            return None
        while pos < length and 0x30 <= raw[pos] <= 0x39:
            pos += 1

    token = raw[start:pos]
    token_ascii = token.decode("ascii")
    try:
        overflows = math.isinf(float(token_ascii))
    except OverflowError:
        overflows = True

    exact_int: Optional[int] = None
    if not has_frac and not has_exp and token != b"-0" and len(token) <= 17:
        val = int(token_ascii)
        if -MAX_SAFE_INT <= val <= MAX_SAFE_INT:
            exact_int = val

    return (JsonNumber(token, exact_int, overflows), pos)


def _attach_value(stack: List[_StackFrame], value: JsonValue) -> Optional[JsonObject]:
    """Attach a completed value to its parent frame, returning root when stack empties."""
    if not stack:
        if isinstance(value, JsonObject):
            return value
        return None
    parent = stack[-1]
    if isinstance(parent, _ObjectFrame):
        if parent.pending_key is None:
            return None
        key = parent.pending_key
        parent.members.append((key, value))
        parent.by_key[key.codepoints] = value
        parent.pending_key = None
        parent.state = "comma_or_end"
    else:
        parent.items.append(value)
        parent.state = "comma_or_end"
    return None


def scan_json_object_line(raw: bytes, limits: ReaderLimits) -> LineScanResult:
    """Iteratively scan raw bytes as one RFC 8259 JSON object with strict UTF-8."""
    length = len(raw)
    pos = _skip_ws(raw, 0)
    if pos >= length or raw[pos] != 0x7B:
        return LineSyntaxError()

    if limits.max_depth is not None and 1 > limits.max_depth:
        return LineLimitExceeded("max_depth")

    pos += 1
    stack: List[_StackFrame] = [_ObjectFrame(depth=1, is_root=True, is_top_schema=False)]
    max_depth_seen = 1
    grammar_repeat = False
    any_duplicate_key = False
    has_lone_surrogate = False
    has_overflow_number = False
    root_obj: Optional[JsonObject] = None

    while stack:
        pos = _skip_ws(raw, pos)
        if pos >= length:
            return LineSyntaxError()
        frame = stack[-1]
        byte = raw[pos]

        if isinstance(frame, _ObjectFrame):
            if frame.state in ("key_or_end", "key_only"):
                if byte == 0x7D and frame.state == "key_or_end":
                    pos += 1
                    stack.pop()
                    completed = JsonObject(
                        tuple(frame.members),
                        frame.by_key,
                        frame.has_duplicate,
                    )
                    maybe_root = _attach_value(stack, completed)
                    if maybe_root is not None:
                        root_obj = maybe_root
                    continue
                if byte != 0x22:
                    return LineSyntaxError()
                parsed_key = _parse_string(raw, pos)
                if parsed_key is None:
                    return LineSyntaxError()
                key_node, pos = parsed_key
                if key_node.has_lone_surrogate:
                    has_lone_surrogate = True
                if key_node.codepoints in frame.seen_keys:
                    frame.has_duplicate = True
                    any_duplicate_key = True
                    if frame.is_root and key_node.codepoints in (KEY_RUN, KEY_SCHEMA):
                        grammar_repeat = True
                    elif frame.is_top_schema and key_node.codepoints in (KEY_ID, KEY_VERSION):
                        grammar_repeat = True
                else:
                    frame.seen_keys.add(key_node.codepoints)
                frame.pending_key = key_node
                frame.state = "colon"
                continue

            if frame.state == "colon":
                if byte != 0x3A:
                    return LineSyntaxError()
                pos += 1
                frame.state = "value"
                continue

            if frame.state == "comma_or_end":
                if byte == 0x2C:
                    pos += 1
                    frame.state = "key_only"
                    continue
                if byte == 0x7D:
                    pos += 1
                    stack.pop()
                    completed = JsonObject(
                        tuple(frame.members),
                        frame.by_key,
                        frame.has_duplicate,
                    )
                    maybe_root = _attach_value(stack, completed)
                    if maybe_root is not None:
                        root_obj = maybe_root
                    continue
                return LineSyntaxError()

            # frame.state == "value": parse value into this object member.
            if byte == 0x7B:
                new_depth = len(stack) + 1
                if limits.max_depth is not None and new_depth > limits.max_depth:
                    return LineLimitExceeded("max_depth")
                if new_depth > max_depth_seen:
                    max_depth_seen = new_depth
                is_schema_child = (
                    frame.is_root
                    and frame.pending_key is not None
                    and frame.pending_key.codepoints == KEY_SCHEMA
                )
                pos += 1
                stack.append(_ObjectFrame(depth=new_depth, is_root=False, is_top_schema=is_schema_child))
                continue
            if byte == 0x5B:
                new_depth = len(stack) + 1
                if limits.max_depth is not None and new_depth > limits.max_depth:
                    return LineLimitExceeded("max_depth")
                if new_depth > max_depth_seen:
                    max_depth_seen = new_depth
                pos += 1
                stack.append(_ArrayFrame(depth=new_depth))
                continue
        else:
            # _ArrayFrame
            if frame.state == "comma_or_end":
                if byte == 0x2C:
                    pos += 1
                    frame.state = "value_only"
                    continue
                if byte == 0x5D:
                    pos += 1
                    stack.pop()
                    completed_arr = JsonArray(tuple(frame.items))
                    _attach_value(stack, completed_arr)
                    continue
                return LineSyntaxError()

            if byte == 0x5D and frame.state == "value_or_end":
                pos += 1
                stack.pop()
                completed_arr = JsonArray(tuple(frame.items))
                _attach_value(stack, completed_arr)
                continue

            if byte == 0x7B:
                new_depth = len(stack) + 1
                if limits.max_depth is not None and new_depth > limits.max_depth:
                    return LineLimitExceeded("max_depth")
                if new_depth > max_depth_seen:
                    max_depth_seen = new_depth
                pos += 1
                stack.append(_ObjectFrame(depth=new_depth, is_root=False, is_top_schema=False))
                continue
            if byte == 0x5B:
                new_depth = len(stack) + 1
                if limits.max_depth is not None and new_depth > limits.max_depth:
                    return LineLimitExceeded("max_depth")
                if new_depth > max_depth_seen:
                    max_depth_seen = new_depth
                pos += 1
                stack.append(_ArrayFrame(depth=new_depth))
                continue

        # Parse scalar value (string, number, true, false, null).
        if byte == 0x22:
            parsed_str = _parse_string(raw, pos)
            if parsed_str is None:
                return LineSyntaxError()
            str_node, pos = parsed_str
            if str_node.has_lone_surrogate:
                has_lone_surrogate = True
            _attach_value(stack, str_node)
        elif byte == 0x2D or (0x30 <= byte <= 0x39):
            parsed_num = _parse_number(raw, pos)
            if parsed_num is None:
                return LineSyntaxError()
            num_node, pos = parsed_num
            if num_node.overflows_double:
                has_overflow_number = True
            _attach_value(stack, num_node)
        elif raw[pos : pos + 4] == b"true":
            pos += 4
            _attach_value(stack, JsonBool(True))
        elif raw[pos : pos + 5] == b"false":
            pos += 5
            _attach_value(stack, JsonBool(False))
        elif raw[pos : pos + 4] == b"null":
            pos += 4
            _attach_value(stack, JSON_NULL)
        else:
            return LineSyntaxError()

    pos = _skip_ws(raw, pos)
    if pos != length or root_obj is None:
        return LineSyntaxError()

    if limits.no_unbounded_numbers and has_overflow_number:
        return LineLimitExceeded("unbounded_numbers")
    if limits.no_lone_surrogates and has_lone_surrogate:
        return LineLimitExceeded("lone_surrogates")

    return ParsedLine(
        root=root_obj,
        grammar_repeat=grammar_repeat,
        any_duplicate_key=any_duplicate_key,
        max_depth_seen=max_depth_seen,
        has_lone_surrogate=has_lone_surrogate,
        has_overflow_number=has_overflow_number,
    )


# ---------------------------------------------------------------------------
# Spec §4.7 string format validators
# ---------------------------------------------------------------------------


def is_sha256_cps(cps: Tuple[int, ...]) -> bool:
    """Validate parley-vous-sha256: exactly 64 lowercase hex ASCII characters."""
    if len(cps) != 64:
        return False
    for cp in cps:
        if not ((0x30 <= cp <= 0x39) or (0x61 <= cp <= 0x66)):
            return False
    return True


def is_sha256_str(text: str) -> bool:
    """Validate parley-vous-sha256 on a Python str."""
    return is_sha256_cps(tuple(ord(ch) for ch in text))


def is_code_cps(cps: Tuple[int, ...]) -> bool:
    """Validate parley-vous-code: >=2 dot-separated [a-z0-9_]+ segments."""
    segments: List[List[int]] = [[]]
    for cp in cps:
        if cp == 0x2E:
            segments.append([])
        elif (0x61 <= cp <= 0x7A) or (0x30 <= cp <= 0x39) or cp == 0x5F:
            segments[-1].append(cp)
        else:
            return False
    if len(segments) < 2:
        return False
    return all(len(seg) >= 1 for seg in segments)


def is_absolute_path_cps(cps: Tuple[int, ...]) -> bool:
    """Validate parley-vous-absolute-path: first character is '/'."""
    return len(cps) >= 1 and cps[0] == 0x2F


def is_relative_path_cps(cps: Tuple[int, ...]) -> bool:
    """Validate parley-vous-relative-path per spec §4.7 ('\\' is allowed)."""
    if not cps or cps[0] == 0x2F:
        return False
    for cp in cps:
        if cp < 0x20:
            return False
    segments: List[List[int]] = [[]]
    for cp in cps:
        if cp == 0x2F:
            segments.append([])
        else:
            segments[-1].append(cp)
    for seg in segments:
        if not seg:
            return False
        if seg == [0x2E] or seg == [0x2E, 0x2E]:
            return False
    return True


def is_relative_path_str(text: str) -> bool:
    """Validate parley-vous-relative-path on a Python str."""
    return is_relative_path_cps(tuple(ord(ch) for ch in text))


def is_json_pointer_cps(cps: Tuple[int, ...]) -> bool:
    """Validate json-pointer per RFC 6901 §3 and spec §4.7."""
    if not cps:
        return True
    if cps[0] != 0x2F:
        return False
    idx = 1
    length = len(cps)
    while idx < length:
        if cps[idx] == 0x7E:
            if idx + 1 >= length or cps[idx + 1] not in (0x30, 0x31):
                return False
            idx += 2
        else:
            idx += 1
    return True


# ---------------------------------------------------------------------------
# Schema validators for the active receipt catalog
# ---------------------------------------------------------------------------


def _is_nonempty_str(val: Optional[JsonValue]) -> bool:
    return isinstance(val, JsonString) and len(val.codepoints) >= 1


def _is_exact_int(val: Optional[JsonValue], lo: int, hi: int) -> bool:
    return (
        isinstance(val, JsonNumber)
        and val.exact_int is not None
        and lo <= val.exact_int <= hi
    )


def _str_equals(val: Optional[JsonValue], expected: str) -> bool:
    return isinstance(val, JsonString) and val.codepoints == tuple(ord(ch) for ch in expected)


def _validate_input_descriptors(val: Optional[JsonValue]) -> bool:
    if not isinstance(val, JsonArray):
        return False
    for item in val.items:
        if not isinstance(item, JsonObject):
            return False
        if not _is_nonempty_str(item.get("path")):
            return False
        if item.has("role") and not _is_nonempty_str(item.get("role")):
            return False
        has_sha = item.has("sha256")
        has_err = item.has("error")
        if has_sha:
            sha_val = item.get("sha256")
            if not (isinstance(sha_val, JsonString) and is_sha256_cps(sha_val.codepoints)):
                return False
        if has_err:
            err_val = item.get("error")
            if not (isinstance(err_val, JsonString) and is_code_cps(err_val.codepoints)):
                return False
        if has_sha and has_err:
            return False
    return True


def _validate_head_redacted(val: Optional[JsonValue]) -> bool:
    if not isinstance(val, JsonObject) or len(val.by_key) < 1:
        return False
    has_nonempty_branch = False

    if val.has("argv"):
        arr = val.get("argv")
        if not isinstance(arr, JsonArray):
            return False
        if any(not _is_exact_int(item, 0, MAX_SAFE_INT) for item in arr.items):
            return False
        if len(arr.items) >= 1:
            has_nonempty_branch = True

    if val.has("resolved"):
        arr = val.get("resolved")
        if not isinstance(arr, JsonArray):
            return False
        for item in arr.items:
            if not (
                isinstance(item, JsonString)
                and len(item.codepoints) >= 1
                and is_json_pointer_cps(item.codepoints)
            ):
                return False
        if len(arr.items) >= 1:
            has_nonempty_branch = True

    if val.has("env"):
        arr = val.get("env")
        if not isinstance(arr, JsonArray):
            return False
        if any(not _is_nonempty_str(item) for item in arr.items):
            return False
        if len(arr.items) >= 1:
            has_nonempty_branch = True

    if val.has("inputs"):
        arr = val.get("inputs")
        if not isinstance(arr, JsonArray):
            return False
        if any(not _is_exact_int(item, 0, MAX_SAFE_INT) for item in arr.items):
            return False
        if len(arr.items) >= 1:
            has_nonempty_branch = True

    if val.has("sources"):
        arr = val.get("sources")
        if not isinstance(arr, JsonArray):
            return False
        if any(not _is_nonempty_str(item) for item in arr.items):
            return False
        if len(arr.items) >= 1:
            has_nonempty_branch = True

    return has_nonempty_branch


def _validate_effects(val: Optional[JsonValue]) -> bool:
    if not isinstance(val, JsonObject):
        return False
    for key in ("reads", "writes"):
        if val.has(key):
            arr = val.get(key)
            if not isinstance(arr, JsonArray):
                return False
            if any(not isinstance(item, JsonString) for item in arr.items):
                return False
    for key in ("network", "idempotent"):
        if val.has(key) and not isinstance(val.get(key), JsonBool):
            return False
    return True


def _validate_known_schema(obj: JsonObject, schema_id: str, schema_version: str) -> bool:
    """Validate obj against one of the known catalog message schemas."""
    schema_obj = obj.get("_schema")
    if not isinstance(schema_obj, JsonObject):
        return False
    # _schema has additionalProperties: false (only id and version).
    if len(schema_obj.by_key) != 2:
        return False
    if not (_str_equals(schema_obj.get("id"), schema_id) and _str_equals(schema_obj.get("version"), schema_version)):
        return False

    if not _is_exact_int(obj.get("t"), 0, MAX_SAFE_INT):
        return False
    if not _is_exact_int(obj.get("seq"), 1, MAX_SAFE_INT):
        return False
    if not _is_nonempty_str(obj.get("run")):
        return False

    if schema_id == "parley-vous.receipt.head":
        if not _str_equals(obj.get("event"), "receipt.head"):
            return False
        if not (_is_nonempty_str(obj.get("tool")) and _is_nonempty_str(obj.get("v"))):
            return False
        if obj.has("inv") and not _is_nonempty_str(obj.get("inv")):
            return False
        if obj.has("session") and not _is_nonempty_str(obj.get("session")):
            return False
        argv = obj.get("argv")
        if not isinstance(argv, JsonArray) or any(not isinstance(it, JsonString) for it in argv.items):
            return False
        if not isinstance(obj.get("resolved"), JsonObject):
            return False
        if not _validate_input_descriptors(obj.get("inputs")):
            return False
        if obj.has("effects") and not _validate_effects(obj.get("effects")):
            return False
        if obj.has("redacted") and not _validate_head_redacted(obj.get("redacted")):
            return False
        if obj.has("dry_run") and not isinstance(obj.get("dry_run"), JsonBool):
            return False
        return True

    if schema_id == "parley-vous.receipt.step":
        if not _str_equals(obj.get("event"), "receipt.step"):
            return False
        if not (_is_nonempty_str(obj.get("decision")) and _is_nonempty_str(obj.get("because"))):
            return False
        if obj.has("detail") and not isinstance(obj.get("detail"), JsonObject):
            return False
        return True

    if schema_id == "parley-vous.end":
        if not _str_equals(obj.get("event"), "end"):
            return False
        status = obj.get("status")
        if not _is_exact_int(status, 0, 255):
            return False
        if isinstance(status, JsonNumber) and status.exact_int == 3:
            return False
        receipt_val = obj.get("receipt")
        if not (
            isinstance(receipt_val, JsonString)
            and len(receipt_val.codepoints) >= 2
            and is_absolute_path_cps(receipt_val.codepoints)
        ):
            return False
        if not isinstance(obj.get("redacted"), JsonBool):
            return False
        return True

    if schema_id == "parley-vous.sidecar":
        if not _str_equals(obj.get("event"), "sidecar"):
            return False
        if not _is_exact_int(obj.get("source"), 1, MAX_SAFE_INT):
            return False
        path_val = obj.get("path")
        if not (
            isinstance(path_val, JsonString)
            and len(path_val.codepoints) >= 1
            and is_relative_path_cps(path_val.codepoints)
        ):
            return False
        if not _is_exact_int(obj.get("bytes"), 0, MAX_SAFE_INT):
            return False
        sha_val = obj.get("sha256")
        if not (isinstance(sha_val, JsonString) and is_sha256_cps(sha_val.codepoints)):
            return False
        return True

    if schema_id == "parley-vous.receipt.inputs":
        if not _str_equals(obj.get("event"), "receipt.inputs"):
            return False
        if not _validate_input_descriptors(obj.get("inputs")):
            return False
        if obj.has("inv") and not _is_nonempty_str(obj.get("inv")):
            return False
        return True

    if schema_id == "parley-vous.error":
        if not _str_equals(obj.get("event"), "error"):
            return False
        code_val = obj.get("code")
        if not (isinstance(code_val, JsonString) and is_code_cps(code_val.codepoints)):
            return False
        if not _is_nonempty_str(obj.get("problem")):
            return False
        if obj.has("remedy") and not isinstance(obj.get("remedy"), JsonString):
            return False
        if obj.has("remedy_target") and not isinstance(obj.get("remedy_target"), JsonString):
            return False
        if obj.has("retryable") and not isinstance(obj.get("retryable"), JsonBool):
            return False
        return True

    if schema_id == "parley-vous.warning":
        if not _str_equals(obj.get("event"), "warning"):
            return False
        code_val = obj.get("code")
        if not (isinstance(code_val, JsonString) and is_code_cps(code_val.codepoints)):
            return False
        if not _is_nonempty_str(obj.get("problem")):
            return False
        if obj.has("remedy") and not isinstance(obj.get("remedy"), JsonString):
            return False
        if obj.has("remedy_target") and not isinstance(obj.get("remedy_target"), JsonString):
            return False
        return True

    if schema_id == "parley-vous.redaction":
        if not _str_equals(obj.get("event"), "redaction"):
            return False
        if not _is_exact_int(obj.get("in"), 1, MAX_SAFE_INT):
            return False
        at_val = obj.get("at")
        if not (
            isinstance(at_val, JsonString)
            and len(at_val.codepoints) >= 1
            and is_json_pointer_cps(at_val.codepoints)
        ):
            return False
        return True

    return False


# ---------------------------------------------------------------------------
# Receipt framing, structural assessment, and reuse eligibility
# ---------------------------------------------------------------------------


def _extract_schema_pair(obj: JsonObject) -> Optional[Tuple[JsonString, JsonString]]:
    schema_val = obj.by_key.get(KEY_SCHEMA)
    if not isinstance(schema_val, JsonObject):
        return None
    id_val = schema_val.by_key.get(KEY_ID)
    ver_val = schema_val.by_key.get(KEY_VERSION)
    if not isinstance(id_val, JsonString) or not isinstance(ver_val, JsonString):
        return None
    return (id_val, ver_val)


def _check_sidecars_intact(
    parsed_lines: Sequence[ParsedLine],
    receipt_file_path: str,
    expected_run: Optional[Tuple[int, ...]],
    catalog: Set[Tuple[str, str]],
    limits: ReaderLimits,
    validation_depth_limit: int,
) -> bool:
    """Verify every declared sidecar file exists beside receipt with matching bytes, digest, and restored record."""
    if expected_run is None:
        return False
    base_dir = os.path.dirname(os.path.abspath(receipt_file_path))
    base_real = os.path.realpath(base_dir)

    for pl in parsed_lines:
        pair = _extract_schema_pair(pl.root)
        if pair is None or pair[0].codepoints != CP_SIDECAR:
            continue
        source_val = pl.root.get("source")
        path_val = pl.root.get("path")
        bytes_val = pl.root.get("bytes")
        sha_val = pl.root.get("sha256")
        if not (
            isinstance(source_val, JsonNumber)
            and source_val.exact_int is not None
            and isinstance(path_val, JsonString)
            and isinstance(bytes_val, JsonNumber)
            and bytes_val.exact_int is not None
            and isinstance(sha_val, JsonString)
        ):
            return False
        rel_path = path_val.as_scalar_str()
        expected_sha = sha_val.as_scalar_str()
        if rel_path is None or expected_sha is None:
            return False
        joined = os.path.join(base_dir, rel_path)
        if not os.path.isfile(joined):
            return False
        target_real = os.path.realpath(joined)
        try:
            common = os.path.commonpath([base_real, target_real])
        except ValueError:
            return False
        if common != base_real or target_real == base_real:
            return False
        try:
            with open(target_real, "rb") as handle:
                content = handle.read()
        except OSError:
            return False
        if len(content) != bytes_val.exact_int:
            return False
        if raw_sha256(content) != expected_sha:
            return False

        # Validate restored sidecar record (spec §5 & §5.3): must parse as one JSON object
        # matching run and source seq, with valid known schema and no sticky redaction.
        sc_scan = scan_json_object_line(content, limits)
        if not isinstance(sc_scan, ParsedLine):
            return False
        if (
            sc_scan.any_duplicate_key
            or sc_scan.has_lone_surrogate
            or sc_scan.max_depth_seen > validation_depth_limit
        ):
            return False
        sc_obj = sc_scan.root
        sc_run = sc_obj.by_key.get(KEY_RUN)
        if not isinstance(sc_run, JsonString) or sc_run.codepoints != expected_run:
            return False
        if not _is_exact_int(sc_obj.get("t"), 0, MAX_SAFE_INT):
            return False
        sc_seq = sc_obj.get("seq")
        if not isinstance(sc_seq, JsonNumber) or sc_seq.exact_int != source_val.exact_int:
            return False
        sc_ev = sc_obj.get("event")
        if not _is_nonempty_str(sc_ev) or not isinstance(sc_ev, JsonString):
            return False
        if sc_ev.as_scalar_str() == "redaction":
            return False
        sc_pair = _extract_schema_pair(sc_obj)
        sc_schema = sc_obj.by_key.get(KEY_SCHEMA)
        if (
            sc_pair is None
            or not isinstance(sc_schema, JsonObject)
            or len(sc_schema.by_key) != 2
        ):
            return False
        sc_id = sc_pair[0].as_scalar_str()
        sc_ver = sc_pair[1].as_scalar_str()
        if sc_id is None or sc_ver is None:
            return False
        if sc_id in (
            "parley-vous.sidecar",
            "parley-vous.receipt.head",
            "parley-vous.end",
            "parley-vous.redaction",
        ):
            return False
        if (sc_id, sc_ver) not in catalog:
            return False
        if not _validate_known_schema(sc_obj, sc_id, sc_ver):
            return False

    return True


def assess_receipt_file(
    file_path: str,
    name: str,
    catalog: Set[Tuple[str, str]],
    limits: ReaderLimits,
    expected_commitment: Optional[str] = None,
) -> Dict[str, object]:
    """Assess framing, digests, structural validity, and reuse eligibility for a file."""
    with open(file_path, "rb") as handle:
        raw_bytes = handle.read()

    byte_len = len(raw_bytes)
    raw_hex = raw_sha256(raw_bytes)
    artifact_hex = domain_sha256("artifact-bytes/1", raw_bytes)

    def make_result(
        framing: str,
        failed_step: Optional[int],
        receipt_hex: Optional[str],
        structural_validity: str,
        reuse_eligible: bool,
    ) -> Dict[str, object]:
        return {
            "oracle": "python",
            "name": name,
            "bytes": byte_len,
            "raw_sha256": raw_hex,
            "artifact_bytes_1": artifact_hex,
            "framing": framing,
            "failed_step": failed_step,
            "receipt_bytes_1": receipt_hex,
            "structural_validity": structural_validity,
            "reuse_eligible": reuse_eligible,
        }

    # Step 1: non-empty, final byte is LF, at least two LF-terminated lines.
    if byte_len == 0 or raw_bytes[-1] != 0x0A:
        return make_result("not_framed", 1, None, "invalid", False)
    lines = raw_bytes[:-1].split(b"\x0A")
    if len(lines) < 2:
        return make_result("not_framed", 1, None, "invalid", False)

    # Step 2: every line is an RFC 8259 JSON object in valid UTF-8, no grammar-read
    # repeats, top-level string `run` equal on every line.
    scanned: List[Optional[ParsedLine]] = []
    any_undecided = False
    step2_failed = False
    first_run: Optional[Tuple[int, ...]] = None

    for line_bytes in lines:
        res = scan_json_object_line(line_bytes, limits)
        if isinstance(res, LineSyntaxError):
            step2_failed = True
            scanned.append(None)
            continue
        if isinstance(res, LineLimitExceeded):
            any_undecided = True
            scanned.append(None)
            continue
        if res.grammar_repeat:
            step2_failed = True
            scanned.append(None)
            continue
        run_val = res.root.by_key.get(KEY_RUN)
        if not isinstance(run_val, JsonString):
            step2_failed = True
            scanned.append(None)
            continue
        if first_run is None:
            first_run = run_val.codepoints
        elif run_val.codepoints != first_run:
            step2_failed = True
            scanned.append(res)
            continue
        scanned.append(res)

    # Spec §2.4: a line this reader cannot decide makes the file undecided, never not framed.
    if any_undecided:
        return make_result("undecided", None, None, "undecided", False)
    if step2_failed:
        return make_result("not_framed", 2, None, "invalid", False)

    # Step 3: first line has _schema.id == "parley-vous.receipt.head" and string version.
    first_line = scanned[0]
    if first_line is not None:
        head_pair = _extract_schema_pair(first_line.root)
        if head_pair is None or head_pair[0].codepoints != CP_HEAD:
            return make_result("not_framed", 3, None, "invalid", False)

    # Step 4: last line has _schema.id == "parley-vous.end" and string version.
    last_line = scanned[-1]
    if last_line is not None:
        end_pair = _extract_schema_pair(last_line.root)
        if end_pair is None or end_pair[0].codepoints != CP_END:
            return make_result("not_framed", 4, None, "invalid", False)

    # Step 5: no line before the last has _schema.id == "parley-vous.end".
    for idx in range(len(scanned) - 1):
        interior = scanned[idx]
        if interior is None:
            continue
        schema_val = interior.root.by_key.get(KEY_SCHEMA)
        if isinstance(schema_val, JsonObject):
            id_val = schema_val.by_key.get(KEY_ID)
            if isinstance(id_val, JsonString) and id_val.codepoints == CP_END:
                return make_result("not_framed", 5, None, "invalid", False)

    # Narrow list: all entries are ParsedLine now that any_undecided is False.
    parsed_lines: List[ParsedLine] = [pl for pl in scanned if pl is not None]
    receipt_hex = domain_sha256("receipt-bytes/1", raw_bytes)

    # Structural validation (framing == "framed").
    validation_depth_limit = (
        DEFAULT_VALIDATION_DEPTH if limits.max_depth is None else limits.max_depth
    )
    has_invalid = False
    has_undecided = False
    has_partial = False
    seen_redaction = False
    end_redacted: Optional[bool] = None
    receipt_seqs: Set[int] = set()
    sidecar_sources: Set[int] = set()
    prev_seq: Optional[int] = None
    last_seq: Optional[int] = None

    for line_index_1_based, pl in enumerate(parsed_lines, start=1):
        # Spec §1.5: reader limits report undecided, never invalid.
        if (
            pl.max_depth_seen > validation_depth_limit
            or pl.has_lone_surrogate
            or (limits.no_unbounded_numbers and pl.has_overflow_number)
        ):
            has_undecided = True
            continue

        obj = pl.root

        if pl.any_duplicate_key:
            has_invalid = True

        run_val = obj.by_key.get(KEY_RUN)
        if not _is_nonempty_str(run_val):
            has_invalid = True

        if not _is_exact_int(obj.get("t"), 0, MAX_SAFE_INT):
            has_invalid = True

        seq_val = obj.get("seq")
        line_seq: Optional[int] = None
        if not _is_exact_int(seq_val, 1, MAX_SAFE_INT):
            has_invalid = True
        elif isinstance(seq_val, JsonNumber) and seq_val.exact_int is not None:
            line_seq = seq_val.exact_int
            if line_index_1_based == 1 and line_seq != 1:
                has_invalid = True
            if prev_seq is not None and line_seq <= prev_seq:
                has_invalid = True
            prev_seq = line_seq
            last_seq = line_seq
            receipt_seqs.add(line_seq)

        event_val = obj.get("event")
        if not _is_nonempty_str(event_val):
            has_invalid = True

        pair = _extract_schema_pair(obj)
        if pair is None:
            has_invalid = True
        else:
            id_str = pair[0].as_scalar_str()
            ver_str = pair[1].as_scalar_str()
            if id_str is not None and ver_str is not None:
                if id_str == "parley-vous.receipt.head" and obj.has("redacted"):
                    seen_redaction = True
                if id_str == "parley-vous.redaction":
                    seen_redaction = True
                if (id_str, ver_str) in catalog:
                    if not _validate_known_schema(obj, id_str, ver_str):
                        has_invalid = True
                    elif id_str == "parley-vous.end":
                        red_val = obj.get("redacted")
                        if isinstance(red_val, JsonBool):
                            end_redacted = red_val.value
                    elif id_str == "parley-vous.sidecar":
                        src_val = obj.get("source")
                        if (
                            line_seq is None
                            or not isinstance(src_val, JsonNumber)
                            or src_val.exact_int is None
                            or src_val.exact_int <= 1
                            or src_val.exact_int >= line_seq
                            or src_val.exact_int in receipt_seqs
                            or src_val.exact_int in sidecar_sources
                        ):
                            has_invalid = True
                        else:
                            sidecar_sources.add(src_val.exact_int)
                else:
                    has_partial = True
            else:
                has_undecided = True

    # Spec §1.3 & §5: receipt line seqs plus sidecar source records must cover 1..=end.seq
    # without gaps or repeats.
    if not has_undecided and not has_invalid and not has_partial:
        if last_seq is None or len(receipt_seqs) + len(sidecar_sources) != last_seq:
            has_invalid = True

    # Spec §5.3: redaction is sticky; if head carried redacted or any redaction event appeared,
    # end MUST carry redacted: true and reuse is refused.
    if seen_redaction and end_redacted is False:
        has_invalid = True

    if has_invalid:
        structural_validity = "invalid"
    elif has_undecided:
        structural_validity = "undecided"
    elif has_partial:
        structural_validity = "partial"
    else:
        structural_validity = "valid"

    # Reuse eligibility (spec §2.3, §5, README).
    reuse_eligible = False
    if structural_validity == "valid":
        end_obj = parsed_lines[-1].root
        status_val = end_obj.get("status")
        redacted_val = end_obj.get("redacted")
        status_ok = isinstance(status_val, JsonNumber) and status_val.exact_int == 0
        redacted_ok = (not seen_redaction) and isinstance(redacted_val, JsonBool) and redacted_val.value is False
        commitment_ok = expected_commitment is None or receipt_hex == expected_commitment
        if status_ok and redacted_ok and commitment_ok:
            reuse_eligible = _check_sidecars_intact(
                parsed_lines,
                file_path,
                first_run,
                catalog,
                limits,
                validation_depth_limit,
            )

    return make_result("framed", None, receipt_hex, structural_validity, reuse_eligible)


# ---------------------------------------------------------------------------
# Closed canonical manifest encoder (spec §2.5, contracts Tables 8–9)
# ---------------------------------------------------------------------------


class _ManifestRefusal(Exception):
    """Internal refusal signal carrying the exact normative refusal reason."""

    def __init__(self, reason: str) -> None:
        super().__init__(reason)
        self.reason = reason


def _encode_canonical_string(text: str) -> bytes:
    """Encode a Unicode string per spec §2.5 rule 4 as UTF-8 JSON string bytes."""
    parts: List[str] = ['"']
    for ch in text:
        cp = ord(ch)
        if 0xD800 <= cp <= 0xDFFF:
            raise _ManifestRefusal("unpaired_surrogate")
        if cp == 0x22:
            parts.append('\\"')
        elif cp == 0x5C:
            parts.append("\\\\")
        elif cp == 0x08:
            parts.append("\\b")
        elif cp == 0x09:
            parts.append("\\t")
        elif cp == 0x0A:
            parts.append("\\n")
        elif cp == 0x0C:
            parts.append("\\f")
        elif cp == 0x0D:
            parts.append("\\r")
        elif cp < 0x20:
            parts.append(f"\\u{cp:04x}")
        else:
            parts.append(ch)
    parts.append('"')
    return "".join(parts).encode("utf-8")


def _decode_unit_code_units(raw_units: object) -> str:
    """Decode a list of UTF-16 code units, refusing unpaired surrogates."""
    if not isinstance(raw_units, list):
        raise _ManifestRefusal("unpaired_surrogate")
    chars: List[str] = []
    idx = 0
    length = len(raw_units)
    while idx < length:
        cu = raw_units[idx]
        if not isinstance(cu, int) or isinstance(cu, bool) or not (0 <= cu <= 0xFFFF):
            raise _ManifestRefusal("unpaired_surrogate")
        if 0xD800 <= cu <= 0xDBFF:
            if idx + 1 < length:
                lo = raw_units[idx + 1]
                if isinstance(lo, int) and not isinstance(lo, bool) and 0xDC00 <= lo <= 0xDFFF:
                    scalar = 0x10000 + ((cu - 0xD800) << 10) + (lo - 0xDC00)
                    chars.append(chr(scalar))
                    idx += 2
                    continue
            raise _ManifestRefusal("unpaired_surrogate")
        if 0xDC00 <= cu <= 0xDFFF:
            raise _ManifestRefusal("unpaired_surrogate")
        chars.append(chr(cu))
        idx += 1
    return "".join(chars)


def _resolve_unit_field(obj: Dict[str, object], is_sidecar: bool) -> str:
    """Resolve unit from unit_state, unit_hex, unit_code_units, or unit."""
    unit_state = obj.get("unit_state")
    if unit_state == "missing":
        raise _ManifestRefusal("sidecar_path_missing")
    if unit_state == "empty":
        raise _ManifestRefusal("sidecar_path_empty")
    if unit_state == "not_string":
        raise _ManifestRefusal("sidecar_path_not_string")

    if "unit_hex" in obj:
        raw_hex = obj["unit_hex"]
        if not isinstance(raw_hex, str):
            raise _ManifestRefusal("unit_not_utf8")
        try:
            raw_bytes = bytes.fromhex(raw_hex)
        except ValueError as err:
            raise _ManifestRefusal("unit_not_utf8") from err
        decoded = decode_strict_utf8_bytes(raw_bytes)
        if decoded is None:
            raise _ManifestRefusal("unit_not_utf8")
        if not decoded:
            raise _ManifestRefusal("sidecar_path_empty" if is_sidecar else "invalid_defect")
        return decoded

    if "unit_code_units" in obj:
        decoded = _decode_unit_code_units(obj["unit_code_units"])
        if not decoded:
            raise _ManifestRefusal("sidecar_path_empty" if is_sidecar else "invalid_defect")
        return decoded

    if "unit" not in obj:
        raise _ManifestRefusal("sidecar_path_missing" if is_sidecar else "invalid_defect")

    unit_val = obj["unit"]
    if not isinstance(unit_val, str):
        raise _ManifestRefusal("sidecar_path_not_string" if is_sidecar else "invalid_defect")
    if not unit_val:
        raise _ManifestRefusal("sidecar_path_empty" if is_sidecar else "invalid_defect")
    for ch in unit_val:
        if 0xD800 <= ord(ch) <= 0xDFFF:
            raise _ManifestRefusal("unpaired_surrogate")
    return unit_val


def _require_nonempty_str(value: object, error_reason: str) -> str:
    if not isinstance(value, str) or not value:
        raise _ManifestRefusal(error_reason)
    for ch in value:
        if 0xD800 <= ord(ch) <= 0xDFFF:
            raise _ManifestRefusal("unpaired_surrogate")
    return value


def _encode_commitment(id_obj: object, expected_over: str, error_reason: str) -> bytes:
    if not isinstance(id_obj, dict):
        raise _ManifestRefusal(error_reason)
    over = id_obj.get("over")
    alg = id_obj.get("alg")
    hex_val = id_obj.get("hex")
    if over != expected_over or alg != "sha256" or not isinstance(hex_val, str) or not is_sha256_str(hex_val):
        raise _ManifestRefusal(error_reason)
    return (
        b'{"over":'
        + _encode_canonical_string(over)
        + b',"alg":"sha256","hex":'
        + _encode_canonical_string(hex_val)
        + b"}"
    )


def _is_valid_inventory_unit(unit: str) -> bool:
    """Validate relative logical inventory unit coordinate (spec §2.5: no absolute path or traversal)."""
    if not unit or unit.startswith("/"):
        return False
    if len(unit) >= 3 and unit[0].isascii() and unit[0].isalpha() and unit[1] == ":" and unit[2] in ("/", "\\"):
        return False
    for seg in unit.split("/"):
        if seg in ("", ".", ".."):
            return False
    return True


def _observe_named_receipt(file_path: str) -> Tuple[Optional[str], str]:
    """Return the live receipt digest, or None when the file does not frame, and the sidecar outcome.

    Sidecar outcome is one of: none, resolved, unavailable, invalid, unusable_path.
    Resolution does not depend on reuse eligibility.
    """
    assessed = assess_receipt_file(file_path=file_path, name="file", catalog=set(), limits=ReaderLimits())
    digest_obj = assessed.get("receipt_bytes_1")
    digest = digest_obj if isinstance(digest_obj, str) else None
    if digest is None:
        return None, "none"
    try:
        with open(file_path, "rb") as handle:
            raw = handle.read()
    except OSError:
        return digest, "unavailable"
    if not raw.endswith(b"\n"):
        return digest, "none"
    outcome = "none"
    base_dir = os.path.dirname(os.path.abspath(file_path))
    base_real = os.path.realpath(base_dir)
    for line in raw[:-1].split(b"\n"):
        scanned = scan_json_object_line(line, ReaderLimits())
        if not isinstance(scanned, ParsedLine):
            continue
        pair = _extract_schema_pair(scanned.root)
        if pair is None or pair[0].as_scalar_str() != "parley-vous.sidecar":
            continue
        path_val = scanned.root.get("path")
        bytes_val = scanned.root.get("bytes")
        sha_val = scanned.root.get("sha256")
        if path_val is None:
            return digest, "path_missing"
        if not isinstance(path_val, JsonString):
            return digest, "path_not_string"
        rel_path = path_val.as_scalar_str()
        if rel_path is None:
            return digest, "path_not_string"
        if rel_path == "":
            return digest, "path_empty"
        if not is_relative_path_str(rel_path):
            return digest, "path_escapes"
        joined = os.path.join(base_dir, rel_path)
        if not os.path.isfile(joined):
            outcome = "unavailable"
            continue
        target_real = os.path.realpath(joined)
        try:
            common = os.path.commonpath([base_real, target_real])
        except ValueError:
            return digest, "path_escapes"
        if common != base_real or target_real == base_real:
            return digest, "path_escapes"
        try:
            with open(target_real, "rb") as handle:
                content = handle.read()
        except OSError:
            outcome = "unavailable"
            continue
        expected_sha = sha_val.as_scalar_str() if isinstance(sha_val, JsonString) else None
        expected_len = bytes_val.exact_int if isinstance(bytes_val, JsonNumber) else None
        if expected_sha is None or expected_len is None or len(content) != expected_len or raw_sha256(content) != expected_sha:
            if outcome != "unavailable":
                outcome = "invalid"
            continue
        if outcome == "none":
            outcome = "resolved"
    return digest, outcome


def _build_canonical_manifest(
    inp: Dict[str, object],
    live_receipt_hex: Optional[str] = None,
    sidecar_resolved: bool = False,
    file_digests: Optional[Dict[str, str]] = None,
    sidecar_outcomes: Optional[Dict[Tuple[str, str], str]] = None,
) -> bytes:
    """Build canonical evidence-set/1 manifest UTF-8 bytes or raise _ManifestRefusal."""
    raw_sources = inp.get("sources")
    if not isinstance(raw_sources, list) or len(raw_sources) == 0:
        raise _ManifestRefusal("empty_sources")

    source_keys: Set[str] = set()
    encoded_sources: List[bytes] = []
    for src in raw_sources:
        if not isinstance(src, dict):
            raise _ManifestRefusal("empty_sources")
        key = _require_nonempty_str(src.get("key"), "empty_sources")
        kind = _require_nonempty_str(src.get("kind"), "empty_sources")
        location = _require_nonempty_str(src.get("location"), "empty_sources")
        if key in source_keys:
            raise _ManifestRefusal("duplicate_source_key")
        source_keys.add(key)
        encoded_sources.append(
            b'{"key":'
            + _encode_canonical_string(key)
            + b',"kind":'
            + _encode_canonical_string(kind)
            + b',"location":'
            + _encode_canonical_string(location)
            + b"}"
        )
    encoded_sources.sort()

    inventory = inp.get("inventory")
    if not isinstance(inventory, str) or inventory not in VALID_INVENTORY:
        raise _ManifestRefusal("invalid_inventory")

    stable = inp.get("stable")
    if not isinstance(stable, str) or stable not in VALID_STABLE:
        raise _ManifestRefusal("invalid_stable")

    raw_inventory_units = inp.get("inventory_units")
    if not isinstance(raw_inventory_units, list):
        raise _ManifestRefusal("invalid_inventory")

    required_units: Set[Tuple[str, str]] = set()
    for inv_item in raw_inventory_units:
        if not isinstance(inv_item, dict):
            raise _ManifestRefusal("invalid_inventory_unit")
        inv_source = _require_nonempty_str(inv_item.get("source"), "invalid_inventory_unit")
        if inv_source not in source_keys:
            raise _ManifestRefusal("invalid_inventory_unit")
        inv_unit = _resolve_unit_field(inv_item, is_sidecar=False)
        if not _is_valid_inventory_unit(inv_unit):
            raise _ManifestRefusal("invalid_inventory_unit")
        required_units.add((inv_source, inv_unit))

    raw_entries = inp.get("entries")
    if not isinstance(raw_entries, list):
        raise _ManifestRefusal("invalid_defect")

    covered_units: Set[Tuple[str, str]] = set()
    receipt_pairs: Set[Tuple[str, str]] = set()
    sidecar_receipt_refs: List[Tuple[str, str]] = []
    seen_sidecars: Set[Tuple[str, str, str, str]] = set()
    encoded_entries: List[bytes] = []

    for entry in raw_entries:
        if not isinstance(entry, dict):
            raise _ManifestRefusal("invalid_defect")
        kind = entry.get("kind")
        origin = entry.get("origin", "inventory")
        if origin not in ("inventory", "sidecar"):
            raise _ManifestRefusal("invalid_origin")
        is_sidecar = origin == "sidecar"

        if not is_sidecar:
            if "receipt_unit" in entry:
                raise _ManifestRefusal("inventory_entry_forbids_receipt_unit")
        else:
            if kind != "defect":
                raise _ManifestRefusal("invalid_sidecar_defect")

        source = _require_nonempty_str(
            entry.get("source"),
            "invalid_sidecar_defect" if is_sidecar else "invalid_defect",
        )
        if source not in source_keys:
            raise _ManifestRefusal("invalid_sidecar_defect" if is_sidecar else "invalid_defect")

        unit = _resolve_unit_field(entry, is_sidecar=is_sidecar)

        if is_sidecar:
            receipt_unit = _require_nonempty_str(entry.get("receipt_unit"), "invalid_sidecar_defect")
            observed = None if sidecar_outcomes is None else sidecar_outcomes.get((source, receipt_unit))
            # A resolved sidecar does not enter the manifest (contracts Table 3).
            if observed == "resolved" or (observed is None and sidecar_resolved):
                continue
            if observed == "path_missing":
                raise _ManifestRefusal("sidecar_path_missing")
            if observed == "path_empty":
                raise _ManifestRefusal("sidecar_path_empty")
            if observed == "path_not_string":
                raise _ManifestRefusal("sidecar_path_not_string")
            if observed == "path_escapes":
                raise _ManifestRefusal("sidecar_path_escapes")
            if not is_relative_path_str(unit):
                raise _ManifestRefusal("sidecar_path_escapes")
            code = entry.get("code")
            if observed in ("unavailable", "invalid"):
                code = observed
            if not isinstance(code, str) or code not in VALID_DEFECT_CODE:
                raise _ManifestRefusal("invalid_sidecar_defect")
            sidecar_receipt_refs.append((source, receipt_unit))
            dedup_key = (source, receipt_unit, unit, code)
            if dedup_key in seen_sidecars:
                continue
            seen_sidecars.add(dedup_key)
            encoded_entries.append(
                b'{"kind":"defect","source":'
                + _encode_canonical_string(source)
                + b',"receipt_unit":'
                + _encode_canonical_string(receipt_unit)
                + b',"unit":'
                + _encode_canonical_string(unit)
                + b',"code":'
                + _encode_canonical_string(code)
                + b"}"
            )
            continue

        if not _is_valid_inventory_unit(unit):
            raise _ManifestRefusal("invalid_inventory_unit")
        if (source, unit) not in required_units:
            raise _ManifestRefusal("unlisted_inventory_unit")
        covered_units.add((source, unit))

        if kind == "receipt":
            id_value: object = entry.get("id")
            if isinstance(entry.get("file"), str) and isinstance(id_value, dict):
                live_hex = None if file_digests is None else file_digests.get(entry["file"])
                if file_digests is not None and live_hex is None:
                    raise _ManifestRefusal("invalid_commitment")
                if isinstance(live_hex, str):
                    id_value = {**id_value, "hex": live_hex}
                elif isinstance(live_receipt_hex, str):
                    id_value = {**id_value, "hex": live_receipt_hex}
            id_bytes = _encode_commitment(id_value, "receipt-bytes/1", "invalid_commitment")
            receipt_pairs.add((source, unit))
            encoded_entries.append(
                b'{"kind":"receipt","source":'
                + _encode_canonical_string(source)
                + b',"unit":'
                + _encode_canonical_string(unit)
                + b',"id":'
                + id_bytes
                + b"}"
            )
        elif kind == "artifact":
            copy_val = entry.get("copy")
            if not isinstance(copy_val, str) or copy_val not in VALID_COPY:
                raise _ManifestRefusal("invalid_artifact")
            id_bytes = _encode_commitment(entry.get("id"), "artifact-bytes/1", "invalid_artifact")
            encoded_entries.append(
                b'{"kind":"artifact","source":'
                + _encode_canonical_string(source)
                + b',"unit":'
                + _encode_canonical_string(unit)
                + b',"copy":'
                + _encode_canonical_string(copy_val)
                + b',"id":'
                + id_bytes
                + b"}"
            )
        elif kind == "defect":
            code = entry.get("code")
            if not isinstance(code, str) or code not in VALID_DEFECT_CODE:
                raise _ManifestRefusal("invalid_defect")
            encoded_entries.append(
                b'{"kind":"defect","source":'
                + _encode_canonical_string(source)
                + b',"unit":'
                + _encode_canonical_string(unit)
                + b',"code":'
                + _encode_canonical_string(code)
                + b"}"
            )
        else:
            raise _ManifestRefusal("invalid_defect")

    if not required_units.issubset(covered_units):
        raise _ManifestRefusal("inventory_unit_unopened")

    for ref in sidecar_receipt_refs:
        if ref not in receipt_pairs:
            raise _ManifestRefusal("unknown_sidecar_receipt")

    encoded_entries.sort()
    for idx in range(1, len(encoded_entries)):
        if encoded_entries[idx] == encoded_entries[idx - 1]:
            raise _ManifestRefusal("duplicate_entry_bytes")

    return (
        b'{"manifest":"evidence-set/1","sources":['
        + b",".join(encoded_sources)
        + b'],"inventory":'
        + _encode_canonical_string(inventory)
        + b',"stable":'
        + _encode_canonical_string(stable)
        + b',"entries":['
        + b",".join(encoded_entries)
        + b"]}"
    )


def evaluate_manifest_vector(
    vector: Dict[str, object],
    corpus_dir: str,
    catalog: Set[Tuple[str, str]],
    limits: ReaderLimits,
) -> Dict[str, object]:
    """Evaluate one row from manifest-vectors.jsonl and return its output record."""
    name = vector.get("name")
    if not isinstance(name, str):
        raise ValueError("manifest vector missing string name")
    inp = vector.get("input")
    if not isinstance(inp, dict):
        raise ValueError(f"manifest vector {name!r} missing input object")

    receipt_file_digest: Optional[str] = None
    sidecar_resolved = False
    has_file_entry = False
    file_digests: Dict[str, str] = {}
    sidecar_outcomes: Dict[Tuple[str, str], str] = {}
    raw_entries = inp.get("entries")
    if isinstance(raw_entries, list):
        for entry in raw_entries:
            if isinstance(entry, dict) and isinstance(entry.get("file"), str):
                has_file_entry = True
                rel_file = entry["file"]
                assert_path = os.path.join(corpus_dir, rel_file)
                digest, outcome = _observe_named_receipt(assert_path)
                if receipt_file_digest is None:
                    receipt_file_digest = digest
                if digest is not None:
                    file_digests[rel_file] = digest
                source = entry.get("source")
                unit = entry.get("unit")
                if isinstance(source, str) and isinstance(unit, str):
                    sidecar_outcomes[(source, unit)] = outcome
                if outcome == "resolved":
                    sidecar_resolved = True

    try:
        manifest_raw = _build_canonical_manifest(
            inp, receipt_file_digest, sidecar_resolved, file_digests, sidecar_outcomes
        )
    except _ManifestRefusal as refusal:
        out: Dict[str, object] = {
            "oracle": "python",
            "name": name,
            "built": False,
            "reason": refusal.reason,
            "manifest_bytes": None,
            "evidence_set_1_hex": None,
            "lens_identity_disclosing": "unidentified",
            "lens_identity_withholding": "withheld",
        }
    else:
        out = {
            "oracle": "python",
            "name": name,
            "built": True,
            "reason": None,
            "manifest_bytes": manifest_raw.decode("utf-8"),
            "evidence_set_1_hex": domain_sha256("evidence-set/1", manifest_raw),
            "lens_identity_disclosing": "identified",
            "lens_identity_withholding": "withheld",
        }

    if has_file_entry:
        out["receipt_bytes_1"] = receipt_file_digest
    return out


# ---------------------------------------------------------------------------
# CLI runner
# ---------------------------------------------------------------------------


@dataclass(frozen=True)
class CliConfig:
    """Validated CLI arguments."""

    mode: str
    target_file: Optional[str]
    corpus_dir: str
    catalog: Set[Tuple[str, str]]
    limits: ReaderLimits


def _default_corpus_dir() -> str:
    return os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def _parse_args(argv: Sequence[str]) -> CliConfig:
    mode: Optional[str] = None
    target_file: Optional[str] = None
    corpus_dir = _default_corpus_dir()
    catalog_name = "default"
    max_depth: Optional[int] = None
    no_unbounded_numbers = False
    no_lone_surrogates = False

    idx = 0
    length = len(argv)
    while idx < length:
        arg = argv[idx]
        if arg == "--corpus":
            if idx + 1 >= length:
                raise ValueError("--corpus requires a directory argument")
            corpus_dir = argv[idx + 1]
            idx += 2
        elif arg == "--catalog":
            if idx + 1 >= length:
                raise ValueError("--catalog requires default or with-9.9.9")
            catalog_name = argv[idx + 1]
            idx += 2
        elif arg == "--max-depth":
            if idx + 1 >= length:
                raise ValueError("--max-depth requires a positive integer")
            try:
                parsed_depth = int(argv[idx + 1], 10)
            except ValueError as err:
                raise ValueError("--max-depth must be an integer") from err
            if parsed_depth < 1:
                raise ValueError("--max-depth must be >= 1")
            max_depth = parsed_depth
            idx += 2
        elif arg == "--no-unbounded-numbers":
            no_unbounded_numbers = True
            idx += 1
        elif arg == "--no-lone-surrogates":
            no_lone_surrogates = True
            idx += 1
        elif arg.startswith("-"):
            raise ValueError(f"unknown option: {arg}")
        elif mode is None:
            if arg not in ("receipts", "manifests", "all", "assess-file"):
                raise ValueError(f"unknown mode: {arg}")
            mode = arg
            idx += 1
            if mode == "assess-file":
                if idx >= length:
                    raise ValueError("assess-file requires a FILE path")
                target_file = argv[idx]
                idx += 1
        else:
            raise ValueError(f"unexpected positional argument: {arg}")

    if mode is None:
        mode = "all"

    if catalog_name == "default":
        catalog = DEFAULT_CATALOG
    elif catalog_name == "with-9.9.9":
        catalog = CATALOG_WITH_999
    else:
        raise ValueError(f"unknown catalog: {catalog_name}")

    return CliConfig(
        mode=mode,
        target_file=target_file,
        corpus_dir=corpus_dir,
        catalog=catalog,
        limits=ReaderLimits(
            max_depth=max_depth,
            no_unbounded_numbers=no_unbounded_numbers,
            no_lone_surrogates=no_lone_surrogates,
        ),
    )


def _emit_json_line(record: Dict[str, object]) -> None:
    payload = (json.dumps(record, separators=(",", ":"), ensure_ascii=False) + "\n").encode("utf-8")
    sys.stdout.buffer.write(payload)
    sys.stdout.buffer.flush()


def _load_jsonl_objects(path: str) -> List[Dict[str, object]]:
    records: List[Dict[str, object]] = []
    with open(path, "rb") as handle:
        raw_bytes = handle.read()
    text = raw_bytes.decode("utf-8")
    for line_no, line in enumerate(text.split("\n"), start=1):
        stripped = line.strip()
        if not stripped:
            continue
        parsed: object = json.loads(stripped)
        if not isinstance(parsed, dict):
            raise ValueError(f"{path}:{line_no}: expected JSON object")
        records.append(parsed)
    return records


def _run_receipts(cfg: CliConfig) -> None:
    vectors_path = os.path.join(cfg.corpus_dir, "receipt-vectors.jsonl")
    for vec in _load_jsonl_objects(vectors_path):
        name = vec.get("name")
        rel_file = vec.get("file")
        if not isinstance(name, str) or not isinstance(rel_file, str):
            raise ValueError("receipt vector missing string name or file")
        exp_commit_obj = vec.get("expected_commitment")
        exp_commit = exp_commit_obj if isinstance(exp_commit_obj, str) else None
        result = assess_receipt_file(
            file_path=os.path.join(cfg.corpus_dir, rel_file),
            name=name,
            catalog=cfg.catalog,
            limits=cfg.limits,
            expected_commitment=exp_commit,
        )
        _emit_json_line(result)


def _run_manifests(cfg: CliConfig) -> None:
    vectors_path = os.path.join(cfg.corpus_dir, "manifest-vectors.jsonl")
    for vec in _load_jsonl_objects(vectors_path):
        result = evaluate_manifest_vector(
            vector=vec,
            corpus_dir=cfg.corpus_dir,
            catalog=cfg.catalog,
            limits=cfg.limits,
        )
        _emit_json_line(result)


def main(argv: Optional[Sequence[str]] = None) -> int:
    """Entry point for CLI execution."""
    args = list(sys.argv[1:] if argv is None else argv)
    try:
        cfg = _parse_args(args)
        if cfg.mode == "receipts":
            _run_receipts(cfg)
        elif cfg.mode == "manifests":
            _run_manifests(cfg)
        elif cfg.mode == "all":
            _run_receipts(cfg)
            _run_manifests(cfg)
        elif cfg.mode == "assess-file":
            if cfg.target_file is None:
                raise ValueError("assess-file requires a FILE path")
            result = assess_receipt_file(
                file_path=cfg.target_file,
                name="file",
                catalog=cfg.catalog,
                limits=cfg.limits,
            )
            _emit_json_line(result)
    except (ValueError, OSError) as err:
        sys.stderr.write(f"oracle.py: {err}\n")
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
