"""Verify the bundled module and generated types before a package hands out a bridge (ADR 0001)."""

import hashlib
import json
import re
from pathlib import Path
from typing import Callable, Protocol, TypeVar


class CoreIdentityError(ValueError):
    """A stable adapter-local refusal before a run has started."""

    def __init__(self, code: str, problem: str):
        super().__init__(problem)
        self.code = code


class _Bridge(Protocol):
    def identity(self) -> bytes: ...


T = TypeVar("T", bound=_Bridge)
_DIGEST = re.compile(r"[0-9a-f]{64}")


def _record(pairs):
    fields = dict(pairs)
    if len(fields) != len(pairs) or any(not isinstance(value, str) for value in fields.values()):
        raise ValueError("expected one identity record with unique string members")
    return fields


def load_verified_core(module: bytes, pins: object, instantiate: Callable[[bytes], T]) -> T:
    """Supply the verified immutable snapshot to the host and call only identity before returning."""
    snapshot = bytes(module)
    if (not isinstance(pins, dict) or pins.get("coreSha256") != hashlib.sha256(snapshot).hexdigest()):
        raise CoreIdentityError("bridge.core_digest_mismatch", "The bundled module differs from its package's SHA-256.")
    if len(pins) != 4 or not isinstance(pins.get("core"), str) or not pins["core"]:
        raise CoreIdentityError("bridge.schema_set_mismatch", "The package needs the pinned core version.")
    for name in ("schemaSetDigest", "bridgeSetDigest"):
        if not isinstance(pins.get(name), str) or _DIGEST.fullmatch(pins[name]) is None:
            raise CoreIdentityError("bridge.schema_set_mismatch", "The package needs both generated schema-set digests.")
    bridge = instantiate(snapshot)
    raw = bridge.identity()
    try:
        identity = json.loads(raw.decode("utf-8"), object_pairs_hook=_record)
    except (ValueError, UnicodeError) as exc:
        raise CoreIdentityError("bridge.schema_set_mismatch", "The core returned an unreadable identity.") from exc
    if not isinstance(identity, dict) or len(identity) != 3 or any(
        identity.get(name) != pins[name] for name in ("core", "schemaSetDigest", "bridgeSetDigest")
    ):
        raise CoreIdentityError("bridge.schema_set_mismatch", "The core version or its schema sets differ from the package's pins.")
    return bridge


def load_bundled_core(directory: Path, instantiate: Callable[[bytes], T]) -> T:
    """Open the two installed core resources, then prove their agreement with the loaded core."""
    try:
        pins = json.loads((directory / "identity.json").read_text(encoding="utf-8"), object_pairs_hook=_record)
        module = (directory / "parley-vous.wasm").read_bytes()
    except (OSError, ValueError, UnicodeError) as exc:
        raise CoreIdentityError("bridge.core_digest_mismatch", "The package's core or identity file is missing or unreadable.") from exc
    return load_verified_core(module, pins, instantiate)
