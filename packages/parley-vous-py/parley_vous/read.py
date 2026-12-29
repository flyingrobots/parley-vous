"""Thin Python reader adapter over the Parley-vous WebAssembly core (flyingrobots/parley-vous#220).

This module holds no reader rules, parsers, rankers, folders, or validators. Every reader decision
is delegated to the Rust core through ``Bridge``; missing capabilities or an unverified core fail
closed with no fallback to ``parley_emit.py``.
"""

from __future__ import annotations

import contextlib
import io
import traceback
from pathlib import Path
from typing import Any, Callable, Dict, List, Literal, Mapping, Optional, Sequence, Union, cast

from parley_vous_bridge import (
    OpenPlanOutcome,
    OpenPlanRequest,
    QueryPlanOutcome,
    QueryPlanRequest,
    ReadAnswer,
    ReadAuthority,
    ReaderPackage,
    ReaderPath,
    ReaderPathStep,
    ReadLoadOptions,
    ReadLoadOutcome,
    ReadLoadRequest,
    ReadRequest,
    StandaloneRankOutcome,
    StandaloneRankRecord,
    StandaloneRankRequest,
)

from .bridge import Bridge, instantiate_bridge
from .core_loader import CoreIdentityError, load_bundled_core
from .ports import Ports
from .write import DEFAULT_CORE_DIR, RefusalError, decode_exact, encode_exact

QUERY_SCHEMA: Dict[str, str] = {"id": "parley-vous.query", "version": "2.0.0"}

ReaderOperation = Literal[
    "rank",
    "outcomes",
    "fold",
    "tool-owned",
    "failure-surface",
    "view-surface",
    "implies-change",
]
READER_OPERATIONS: Sequence[ReaderOperation] = (
    "rank",
    "outcomes",
    "fold",
    "tool-owned",
    "failure-surface",
    "view-surface",
    "implies-change",
)

Where = Literal["repo", "state", "history", "other"]
PathStep = Union[str, int]


def load_reader_bridge(ports: Ports, core_dir: Optional[Path] = None) -> Bridge:
    """Load and identity-verify the bundled Wasm core, failing closed on any mismatch."""
    directory = Path(core_dir) if core_dir is not None else DEFAULT_CORE_DIR
    return load_bundled_core(directory, lambda module_bytes: instantiate_bridge(module_bytes, ports))


def _require_outcome(parsed: Dict[str, Any]) -> Dict[str, Any]:
    outcome = parsed.get("outcome")
    if not isinstance(outcome, dict) or not isinstance(outcome.get("code"), str):
        raise TypeError("core response is missing a valid outcome object")
    return outcome


def plan_query(bridge: Bridge, request: Mapping[str, Any]) -> QueryPlanOutcome:
    """Plan and validate a ranked query through the core without touching host I/O."""
    payload: QueryPlanRequest = {"request": dict(request)}
    parsed = decode_exact(bridge.plan_query(encode_exact(payload)))
    outcome = _require_outcome(parsed)
    if outcome["code"] not in ("query.planned", "query.refused"):
        raise RefusalError(outcome)
    # Invariant: outcome.code is query.planned or query.refused, matching QueryPlanOutcome.
    return cast(QueryPlanOutcome, parsed)


def plan_open(bridge: Bridge, request: Mapping[str, Any]) -> OpenPlanOutcome:
    """Plan and validate a drill-down open request through the core without touching host I/O."""
    payload: OpenPlanRequest = {"request": dict(request)}
    parsed = decode_exact(bridge.plan_open(encode_exact(payload)))
    outcome = _require_outcome(parsed)
    if outcome["code"] not in ("open.planned", "open.refused"):
        raise RefusalError(outcome)
    # Invariant: outcome.code is open.planned or open.refused, matching OpenPlanOutcome.
    return cast(OpenPlanOutcome, parsed)


def load_receipts(
    bridge: Bridge,
    *,
    file: Optional[str] = None,
    where: Optional[Where] = None,
    options: Optional[ReadLoadOptions] = None,
    authority: Optional[ReadAuthority] = None,
) -> ReadLoadOutcome:
    """Load one named receipt file or discover and merge receipts through the core."""
    payload: ReadLoadRequest = {}
    if file is not None:
        payload["file"] = file
    if where is not None:
        payload["where"] = where
    if options is not None:
        payload["load"] = dict(options)  # type: ignore[typeddict-item]
    if authority is not None:
        payload["authority"] = dict(authority)  # type: ignore[typeddict-item]
    parsed = decode_exact(bridge.load_receipts(encode_exact(payload)))
    outcome = _require_outcome(parsed)
    if outcome["code"] != "read.loaded":
        raw_refusals = parsed.get("refusals")
        refusals = raw_refusals if isinstance(raw_refusals, list) else None
        raise RefusalError(outcome, refusals=refusals)
    # Invariant: outcome.code is read.loaded, matching ReadLoadOutcome.
    return cast(ReadLoadOutcome, parsed)


def read(
    bridge: Bridge,
    query: Mapping[str, Any],
    *,
    reader: Optional[ReaderPackage] = None,
    load: Optional[ReadLoadOptions] = None,
    complete: Optional[bool] = None,
    authority: Optional[ReadAuthority] = None,
) -> ReadAnswer:
    """Execute a recorded read (ranked query or drill-down open) through the core bridge."""
    query_record: Dict[str, Any] = {
        "event": "query",
        "_schema": dict(QUERY_SCHEMA),
        **dict(query),
    }
    payload: ReadRequest = {"query": query_record}
    if reader is not None:
        payload["reader"] = dict(reader)  # type: ignore[typeddict-item]
    if load is not None:
        payload["load"] = dict(load)  # type: ignore[typeddict-item]
    if complete is not None:
        payload["complete"] = complete
    if authority is not None:
        payload["authority"] = dict(authority)  # type: ignore[typeddict-item]
    parsed = decode_exact(bridge.read(encode_exact(payload)))
    _require_outcome(parsed)
    # Invariant: parsed is a JSON object with a valid outcome, matching ReadAnswer.
    return cast(ReadAnswer, parsed)


def query_receipts(
    bridge: Bridge,
    request: Mapping[str, Any],
    *,
    reader: Optional[ReaderPackage] = None,
    load: Optional[ReadLoadOptions] = None,
    complete: Optional[bool] = None,
    authority: Optional[ReadAuthority] = None,
) -> ReadAnswer:
    """Execute a recorded ranked query through ``bridge.read``."""
    return read(bridge, request, reader=reader, load=load, complete=complete, authority=authority)


def open_records(
    bridge: Bridge,
    request: Mapping[str, Any],
    *,
    reader: Optional[ReaderPackage] = None,
    load: Optional[ReadLoadOptions] = None,
    complete: Optional[bool] = None,
    authority: Optional[ReadAuthority] = None,
) -> ReadAnswer:
    """Execute a recorded drill-down open through ``bridge.read``."""
    return read(bridge, request, reader=reader, load=load, complete=complete, authority=authority)


def apply_reader_rule(
    bridge: Bridge,
    operation: ReaderOperation,
    records: Sequence[StandaloneRankRecord],
    *,
    view: Optional[str] = None,
    outcomes: Optional[Mapping[str, Any]] = None,
    held_back: Optional[Sequence[str]] = None,
) -> StandaloneRankOutcome:
    """Invoke a standalone reader rule (rank, outcomes, fold, or decide) in the core."""
    if operation not in READER_OPERATIONS:
        raise ValueError(f"unsupported reader operation: {operation!r}")
    payload: StandaloneRankRequest = {
        "operation": operation,
        "records": [dict(record) for record in records],  # type: ignore[misc]
    }
    if view is not None:
        payload["view"] = view
    if outcomes is not None:
        payload["outcomes"] = dict(outcomes)
    if held_back is not None:
        payload["heldBack"] = list(held_back)
    parsed = decode_exact(bridge.rank_standalone(encode_exact(payload)))
    outcome = _require_outcome(parsed)
    if outcome["code"] != "read.rule_applied":
        raise RefusalError(outcome)
    # Invariant: outcome.code is read.rule_applied, matching StandaloneRankOutcome.
    return cast(StandaloneRankOutcome, parsed)


def rank_records(
    bridge: Bridge,
    records: Sequence[StandaloneRankRecord],
    *,
    view: Optional[str] = None,
    outcomes: Optional[Mapping[str, Any]] = None,
    held_back: Optional[Sequence[str]] = None,
) -> StandaloneRankOutcome:
    """Rank loaded records using the core's ``rank`` rule."""
    return apply_reader_rule(
        bridge,
        "rank",
        records,
        view=view,
        outcomes=outcomes,
        held_back=held_back,
    )


def observe_outcomes(
    bridge: Bridge,
    records: Sequence[StandaloneRankRecord],
    *,
    held_back: Optional[Sequence[str]] = None,
) -> StandaloneRankOutcome:
    """Compute observed run outcomes using the core's ``outcomes`` rule."""
    return apply_reader_rule(bridge, "outcomes", records, held_back=held_back)


def fold_records(
    bridge: Bridge,
    records: Sequence[StandaloneRankRecord],
    *,
    view: Optional[str] = None,
    outcomes: Optional[Mapping[str, Any]] = None,
    held_back: Optional[Sequence[str]] = None,
) -> StandaloneRankOutcome:
    """Fold loaded records using the core's ``fold`` rule."""
    return apply_reader_rule(bridge, "fold", records, view=view, outcomes=outcomes, held_back=held_back)


def decide_tool_owned(
    bridge: Bridge,
    records: Sequence[StandaloneRankRecord],
) -> StandaloneRankOutcome:
    """Apply the core's ``tool-owned`` decision rule."""
    return apply_reader_rule(bridge, "tool-owned", records)


def decide_failure_surface(
    bridge: Bridge,
    records: Sequence[StandaloneRankRecord],
) -> StandaloneRankOutcome:
    """Apply the core's ``failure-surface`` decision rule."""
    return apply_reader_rule(bridge, "failure-surface", records)


def decide_view_surface(
    bridge: Bridge,
    records: Sequence[StandaloneRankRecord],
    *,
    view: Optional[str] = None,
) -> StandaloneRankOutcome:
    """Apply the core's ``view-surface`` decision rule."""
    return apply_reader_rule(bridge, "view-surface", records, view=view)


def decide_implies_change(
    bridge: Bridge,
    records: Sequence[StandaloneRankRecord],
    *,
    view: str,
) -> StandaloneRankOutcome:
    """Apply the core's ``implies-change`` decision rule."""
    return apply_reader_rule(bridge, "implies-change", records, view=view)


def _decode_path(raw: Any) -> List[PathStep]:
    if not isinstance(raw, dict):
        return []
    steps = raw.get("steps")
    if not isinstance(steps, list):
        return []
    decoded: List[PathStep] = []
    for step in steps:
        if not isinstance(step, dict):
            continue
        if "member" in step and isinstance(step["member"], str):
            decoded.append(step["member"])
        elif "index" in step and isinstance(step["index"], int) and not isinstance(step["index"], bool):
            decoded.append(step["index"])
    return decoded


def _encode_path(path: Sequence[PathStep]) -> ReaderPath:
    steps: List[ReaderPathStep] = []
    for part in path:
        if isinstance(part, str):
            steps.append({"member": part})
        elif isinstance(part, int) and not isinstance(part, bool):
            steps.append({"index": part})
        else:
            raise TypeError(f"path step must be str or int, got {type(part).__name__}")
    return {"steps": steps}


def invoke_reader_validator(
    slot: int,
    request_bytes: bytes,
    *,
    validate: Optional[Callable[[Dict[str, Any]], Dict[str, Any]]] = None,
    integer_places: Optional[Callable[[str, List[List[PathStep]]], Sequence[Sequence[PathStep]]]] = None,
) -> bytes:
    """Dispatch a core reader validation callback (``validate_v1`` or ``integer_places_v1``)."""
    if slot != 1:
        return b""
    request = decode_exact(request_bytes)
    contract = request.get("contract")
    if not isinstance(contract, str):
        raise TypeError("invalid reader validation callback request")
    stdout_buf = io.StringIO()
    stderr_buf = io.StringIO()

    def _captured() -> List[Dict[str, str]]:
        items: List[Dict[str, str]] = []
        out_text = stdout_buf.getvalue()
        if out_text:
            items.append({"contract": "stdout_v1", "text": out_text})
        err_text = stderr_buf.getvalue()
        if err_text:
            items.append({"contract": "stderr_v1", "text": err_text})
        return items

    try:
        if contract == "validate_v1":
            record = request.get("record")
            if validate is None or not isinstance(record, dict):
                return b""
            with contextlib.redirect_stdout(stdout_buf), contextlib.redirect_stderr(stderr_buf):
                validation = validate(record)
            reply: Dict[str, Any] = {"contract": contract, "validation": validation}
            captured = _captured()
            if captured:
                reply["captured"] = captured
            return encode_exact(reply)
        if contract == "integer_places_v1":
            source = request.get("source")
            raw_places = request.get("places")
            if integer_places is None or not isinstance(source, str) or not isinstance(raw_places, list):
                return b""
            places = [_decode_path(item) for item in raw_places]
            with contextlib.redirect_stdout(stdout_buf), contextlib.redirect_stderr(stderr_buf):
                selected = integer_places(source, places)
            reply = {
                "contract": contract,
                "places": [_encode_path(path) for path in selected],
            }
            captured = _captured()
            if captured:
                reply["captured"] = captured
            return encode_exact(reply)
        return b""
    except Exception as exc:
        reply = {
            "contract": contract,
            "problem": str(exc) or type(exc).__name__,
        }
        captured = _captured()
        if captured:
            reply["captured"] = captured
        if contract == "validate_v1":
            reply["stack"] = traceback.format_exc()
        return encode_exact(reply)


__all__ = [
    "CoreIdentityError",
    "DEFAULT_CORE_DIR",
    "QUERY_SCHEMA",
    "READER_OPERATIONS",
    "RefusalError",
    "apply_reader_rule",
    "decide_failure_surface",
    "decide_implies_change",
    "decide_tool_owned",
    "decide_view_surface",
    "decode_exact",
    "encode_exact",
    "fold_records",
    "invoke_reader_validator",
    "load_reader_bridge",
    "load_receipts",
    "observe_outcomes",
    "open_records",
    "plan_open",
    "plan_query",
    "query_receipts",
    "rank_records",
    "read",
]
