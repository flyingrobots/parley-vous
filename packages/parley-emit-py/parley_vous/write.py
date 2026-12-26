"""Thin Python writer adapter over the Parley-vous WebAssembly core (flyingrobots/parley-vous#218).

This module holds no protocol rules, validators, redactors, or digesters. Every protocol decision
is delegated to the Rust core through ``Bridge``; missing capabilities or an unverified core fail
closed with no fallback to ``parley_emit.py``.
"""

from __future__ import annotations

import json
import math
import os
import traceback
from pathlib import Path
from typing import Any, Callable, Dict, List, Mapping, Optional, Sequence, Tuple

from .abi import MissingCapabilityError
from .bridge import Bridge, instantiate_bridge
from .core_loader import CoreIdentityError, load_bundled_core
from .ports import Ports

DEFAULT_CORE_DIR = Path(__file__).resolve().parent / "core"

REDACTION_CONFLICT_CODE = "write.redaction_conflict"
REDACTION_UNCHECKED_CODE = "write.redaction_unchecked"

SCHEMA_ERROR = {"id": "parley-vous.error", "version": "1.0.0"}
SCHEMA_WARNING = {"id": "parley-vous.warning", "version": "1.0.0"}
SCHEMA_STEP = {"id": "parley-vous.receipt.step", "version": "1.0.0"}


class RefusalError(RuntimeError):
    """Raised when the core refuses a writer operation."""

    def __init__(self, outcome: Mapping[str, Any], message: Optional[str] = None) -> None:
        code = str(outcome.get("code", "unknown"))
        if message is None:
            if code == "write.copies_disagree":
                message = "write.copies_disagree: a field in receiptExtra differs from the record's value"
            else:
                pointers = outcome.get("pointers") or []
                message = " ".join([code, *[str(p) for p in pointers]])
        super().__init__(message)
        self.code = code
        self.outcome = dict(outcome)


class RunClosedError(RuntimeError):
    """Raised when a writer call is attempted after the run has ended or closed."""

    def __init__(self, message: str = "the run is already closed") -> None:
        super().__init__(message)


class RedactionConflictError(RuntimeError):
    """Raised when the core withholds a record due to a redaction conflict."""

    def __init__(self, schema: Mapping[str, Any], at: Sequence[str], message: str) -> None:
        super().__init__(message)
        self.schema = dict(schema)
        self.at = list(at)


class RedactionUncheckedError(RuntimeError):
    """Raised when the core withholds a record whose schema cannot be checked."""

    def __init__(self, schema: Mapping[str, Any], redacted: Sequence[str],
                 construct: Optional[str], message: str) -> None:
        super().__init__(message)
        self.schema = dict(schema)
        self.redacted = list(redacted)
        self.construct = construct


def _check_json_value(value: Any) -> None:
    if value is None or isinstance(value, (bool, int, str)):
        return
    if isinstance(value, float):
        if not math.isfinite(value):
            raise TypeError("non-finite float cannot be encoded for the core")
        return
    if isinstance(value, (list, tuple)):
        for item in value:
            _check_json_value(item)
        return
    if isinstance(value, dict):
        for key, item in value.items():
            if not isinstance(key, str):
                raise TypeError(f"object key must be str, got {type(key).__name__}")
            _check_json_value(item)
        return
    raise TypeError(f"value of type {type(value).__name__} cannot be encoded for the core")


def encode_exact(value: Any) -> bytes:
    """Encode a JSON value to UTF-8 bytes without coercing non-finite numbers or non-string keys."""
    _check_json_value(value)
    return json.dumps(value, ensure_ascii=False, allow_nan=False, separators=(",", ":")).encode("utf-8")


def decode_exact(raw: bytes) -> Dict[str, Any]:
    """Decode a UTF-8 JSON object from the core, preserving exact arbitrary-precision integers."""
    def _reject_constant(token: str) -> Any:
        raise ValueError(f"non-finite JSON constant in core response: {token}")

    parsed = json.loads(raw.decode("utf-8", errors="strict"), parse_constant=_reject_constant)
    if not isinstance(parsed, dict):
        raise TypeError("core response is not a JSON object")
    return parsed


def load_writer_bridge(ports: Ports, core_dir: Optional[Path] = None) -> Bridge:
    """Load and identity-verify the bundled Wasm core, failing closed on any mismatch."""
    directory = Path(core_dir) if core_dir is not None else DEFAULT_CORE_DIR
    return load_bundled_core(directory, lambda module_bytes: instantiate_bridge(module_bytes, ports))


def declare_tool(spec: Mapping[str, Any]) -> bytes:
    """Encode a tool declaration payload for ``Bridge.plan_invocation`` / ``identify_start``."""
    def _types(declared: Sequence[Mapping[str, Any]]) -> List[Dict[str, Any]]:
        out: List[Dict[str, Any]] = []
        for entry in declared:
            pair: Dict[str, Any] = {"id": entry["id"], "version": entry["version"]}
            if "schema" in entry and entry["schema"] is not None:
                try:
                    if isinstance(entry["schema"], dict):
                        encode_exact(entry["schema"])
                        pair["schema"] = entry["schema"]
                    else:
                        pair["schemaUnreadable"] = True
                except (TypeError, ValueError, RecursionError, UnicodeEncodeError):
                    pair["schemaUnreadable"] = True
            out.append(pair)
        return out

    commands: List[Dict[str, Any]] = []
    for name, cmd in spec["commands"].items():
        item: Dict[str, Any] = {
            "name": name,
            "intent": cmd["intent"],
            "effects": cmd["effects"],
            "secrets": list(cmd.get("secrets") or ()),
            "emits": _types(cmd["emits"]),
        }
        if "errors" in cmd and cmd["errors"] is not None:
            item["errors"] = _types(cmd["errors"])
        commands.append(item)

    declaration: Dict[str, Any] = {
        "tool": spec["name"],
        "version": spec["version"],
        "retention": spec["retention"],
        "commands": commands,
    }
    return encode_exact(declaration)


def invoke_writer_hook(
    slot: int,
    request_bytes: bytes,
    human: Optional[Callable[[Dict[str, Any]], Optional[str]]] = None,
    history_transform: Optional[Callable[[Dict[str, Any]], Optional[Dict[str, Any]]]] = None,
    history_append: Optional[Callable[[str, Optional[str], Optional[bool]], None]] = None,
    history_close: Optional[Callable[[], None]] = None,
) -> bytes:
    """Dispatch a core callback request to the registered Python host hook."""
    request = decode_exact(request_bytes)
    contract = request.get("contract")
    record = request.get("record")
    if not isinstance(contract, str) or not isinstance(record, dict):
        raise TypeError("invalid core callback request")
    try:
        if slot == 3 and contract == "history_append_v1" and history_append is not None:
            line = record.get("line")
            if isinstance(line, str):
                path = record.get("path") if isinstance(record.get("path"), str) else None
                create = record.get("create") if isinstance(record.get("create"), bool) else None
                history_append(line, path, create)
                return encode_exact({"contract": contract, "action": "accepted"})
        if slot == 3 and contract == "history_close_v1" and history_close is not None:
            history_close()
            return encode_exact({"contract": contract, "action": "accepted"})
        if slot == 1 and contract == "human_v1" and human is not None:
            text = human(record)
            if text is None:
                return encode_exact({"contract": contract, "action": "default_prose"})
            if isinstance(text, str):
                return encode_exact({"contract": contract, "action": "render", "text": text})
            return encode_exact({"contract": contract, "action": "failed"})
        if slot == 2 and contract == "history_v1" and history_transform is not None:
            projected = history_transform(record)
            if projected is None:
                return encode_exact({"contract": contract, "action": "withhold"})
            if not isinstance(projected, dict):
                return encode_exact({"contract": contract, "action": "failed"})
            body = {k: v for k, v in projected.items() if k not in ("event", "t", "seq", "run", "_schema")}
            try:
                _check_json_value(body)
            except TypeError:
                return encode_exact({"contract": contract, "action": "nonfinite_number"})
            return encode_exact({"contract": contract, "action": "project", "record": body})
        raise TypeError(f"unregistered callback slot {slot} or contract {contract!r}")
    except Exception:
        return encode_exact({"contract": contract, "action": "failed"})


class OpenedRun:
    """Handle to a run started by the Parley-vous core."""

    def __init__(self, bridge: Bridge, start: Mapping[str, Any]) -> None:
        handle = start.get("run")
        run_id = start.get("runId")
        receipt_path = start.get("receiptPath")
        if not isinstance(handle, int) or isinstance(handle, bool) or not isinstance(run_id, str) or not isinstance(receipt_path, str):
            raise TypeError("core returned an incomplete open run")
        self._bridge = bridge
        self._handle = handle
        self._released = False
        self._final_status: Optional[int] = None
        self.id = run_id
        self.receipt_path = receipt_path
        self.receipt_dir = os.path.dirname(receipt_path)
        self._delivery = self._observe_delivery()

    def _observe_delivery(self) -> Dict[str, Any]:
        state = decode_exact(self._bridge.run_state(self._handle))
        outcome = state.get("outcome") or {}
        if outcome.get("code") != "run.state":
            raise RefusalError(outcome)
        return {
            "sinkFailed": bool(state["sinkFailed"]),
            "redactionRefused": bool(state["redactionRefused"]),
            "withheldFromHistory": int(state["withheldFromHistory"]),
        }

    @property
    def sink_failed(self) -> bool:
        return self._delivery["sinkFailed"]

    @property
    def redaction_refused(self) -> bool:
        return self._delivery["redactionRefused"]

    @property
    def withheld_from_history(self) -> int:
        return self._delivery["withheldFromHistory"]

    @property
    def ended(self) -> bool:
        return self._final_status is not None

    @property
    def status(self) -> Optional[int]:
        return self._final_status

    def _require_open(self) -> None:
        if self.ended or self._released:
            raise RunClosedError()

    def _observe_input(self, request: Dict[str, Any], success: str) -> Dict[str, Any]:
        self._require_open()
        result = decode_exact(self._bridge.input(self._handle, encode_exact(request)))
        self._delivery = self._observe_delivery()
        outcome = result.get("outcome") or {}
        code = outcome.get("code")
        if code == "input.read_failed":
            raise OSError(f"cannot read declared input {request.get('path')!r}: {result.get('readError')}")
        if code != success:
            raise RefusalError(outcome)
        return result

    def input(self, path: str, data: Any) -> None:
        content = data.encode("utf-8") if isinstance(data, str) else bytes(data)
        self._observe_input({"action": "supply", "path": path, "hex": content.hex()}, "input.supplied")

    def read_input(self, path: str) -> bytes:
        res = self._observe_input({"action": "read", "path": path}, "input.read")
        hex_data = res.get("hex")
        if not isinstance(hex_data, str):
            raise TypeError("invalid input bytes from core")
        return bytes.fromhex(hex_data)

    def input_unreadable(self, path: str, code: str = "input.unreadable") -> None:
        self._observe_input({"action": "unreadable", "path": path, "code": code}, "input.marked_unreadable")

    def digest_at_end(self, path: str) -> None:
        self._observe_input({"action": "digest_at_end", "path": path}, "input.marked_at_end")

    def finalise_inputs(self) -> List[Dict[str, Any]]:
        if self.ended:
            return []
        res = self._observe_input({"action": "finalise"}, "input.finalised")
        inputs = res.get("inputs")
        if not isinstance(inputs, list):
            raise TypeError("missing settled inputs from core")
        return inputs

    def _emit(
        self,
        route: str,
        schema: Mapping[str, str],
        record: Mapping[str, Any],
        receipt_extra: Optional[Mapping[str, Any]] = None,
    ) -> int:
        self._require_open()
        if "_schema" in record:
            raise TypeError("a record must not supply its own _schema")
        payload: Dict[str, Any] = {
            "route": route,
            "record": {**dict(record), "_schema": {"id": schema["id"], "version": schema["version"]}},
        }
        if receipt_extra is not None:
            if not isinstance(receipt_extra, Mapping):
                raise TypeError("receipt_extra must be a mapping")
            payload["receiptExtra"] = dict(receipt_extra)
        result = decode_exact(self._bridge.emit(self._handle, encode_exact(payload)))
        self._delivery = self._observe_delivery()
        outcome = result.get("outcome") or {}
        code = outcome.get("code")
        if code in (REDACTION_CONFLICT_CODE, REDACTION_UNCHECKED_CODE):
            withheld = result.get("withheld")
            if not isinstance(withheld, dict):
                raise TypeError("the core omitted the withheld record diagnostic")
            if code == REDACTION_CONFLICT_CODE:
                raise RedactionConflictError(
                    withheld["schema"], withheld["at"], f"{withheld['problem']}; reported as {code}"
                )
            construct = withheld.get("construct")
            reason = withheld["problem"] if construct is None else f"{withheld['problem']}: the schema uses {construct}"
            raise RedactionUncheckedError(
                withheld["schema"], withheld["redacted"], construct, f"{reason}; reported as {code}"
            )
        if code not in ("write.written", "write.unconfirmed"):
            raise RefusalError(outcome)
        line = result.get("line")
        seq = line.get("seq") if isinstance(line, dict) else None
        if not isinstance(seq, int) or isinstance(seq, bool):
            raise TypeError("core emit returned no sequence")
        return seq

    def result(self, schema: Mapping[str, str], record: Mapping[str, Any],
               receipt_extra: Optional[Mapping[str, Any]] = None) -> int:
        return self._emit("stdout", schema, record, receipt_extra)

    def error(self, record: Mapping[str, Any], schema: Mapping[str, str] = SCHEMA_ERROR,
              receipt_extra: Optional[Mapping[str, Any]] = None) -> int:
        return self._emit("stderr", schema, record, receipt_extra)

    def warning(self, record: Mapping[str, Any], schema: Mapping[str, str] = SCHEMA_WARNING,
                receipt_extra: Optional[Mapping[str, Any]] = None) -> int:
        return self._emit("stderr", schema, record, receipt_extra)

    def step(self, record: Mapping[str, Any], schema: Mapping[str, str] = SCHEMA_STEP,
             receipt_extra: Optional[Mapping[str, Any]] = None) -> int:
        return self._emit("receipt", schema, record, receipt_extra)

    def progress(self, record: Mapping[str, Any], schema: Mapping[str, str] = SCHEMA_STEP,
                 receipt_extra: Optional[Mapping[str, Any]] = None) -> int:
        return self._emit("receipt", schema, record, receipt_extra)

    def capture(self, contract: str, text: str, method: Optional[str] = None) -> None:
        self._require_open()
        req: Dict[str, Any] = {"contract": contract, "text": text}
        if method is not None:
            req["method"] = method
        res = decode_exact(self._bridge.capture(self._handle, encode_exact(req)))
        self._delivery = self._observe_delivery()
        outcome = res.get("outcome") or {}
        if outcome.get("code") not in ("write.written", "write.unconfirmed"):
            raise RefusalError(outcome)

    def report(self, request: Dict[str, Any]) -> None:
        self._require_open()
        res = decode_exact(self._bridge.uncaught(self._handle, encode_exact(request)))
        self._delivery = self._observe_delivery()
        outcome = res.get("outcome") or {}
        if outcome.get("code") not in ("write.written", "write.unconfirmed", "write.failure_recorded"):
            raise RefusalError(outcome)

    def end(self, requested_status: Optional[int] = None) -> int:
        if self._final_status is not None:
            return self._final_status
        status = 0 if requested_status is None else requested_status
        if isinstance(status, bool) or not isinstance(status, int) or not 0 <= status <= 255:
            raise ValueError(f"exit status must be a u8, got {status!r}")
        res = decode_exact(self._bridge.end(self._handle, status))
        self._delivery = self._observe_delivery()
        outcome = res.get("outcome") or {}
        if (
            requested_status is None
            and status == 0
            and outcome.get("code") == "write.status_contradicts_error"
        ):
            res = decode_exact(self._bridge.end(self._handle, 2))
            self._delivery = self._observe_delivery()
            outcome = res.get("outcome") or {}
        if outcome.get("code") not in ("run.ended", "write.unconfirmed"):
            raise RefusalError(outcome)
        final = res.get("status")
        if not isinstance(final, int) or isinstance(final, bool):
            raise TypeError("core end returned no exit status")
        self._final_status = final
        return final

    def abort(self) -> List[str]:
        if self._released:
            return []
        self._released = True
        res = decode_exact(self._bridge.abort(self._handle))
        left = res.get("left")
        return list(left) if isinstance(left, list) else []

    def close(self) -> None:
        if self._released:
            return
        res = decode_exact(self._bridge.close(self._handle))
        outcome = res.get("outcome") or {}
        if outcome.get("code") not in ("run.closed", "bridge.unknown_handle"):
            raise RefusalError(outcome)
        self._released = True


def conduct_core_writer(
    bridge: Bridge,
    spec: Mapping[str, Any],
    configuration: Mapping[str, Any],
    handler: Callable[[OpenedRun, List[str]], None],
    resolved: Optional[Callable[[List[str], str], Dict[str, Any]]] = None,
    inputs: Optional[Callable[[List[str], str], List[Dict[str, Any]]]] = None,
) -> int:
    """Drive the full core writer lifecycle for one invocation."""
    declaration = declare_tool(spec)
    config = dict(configuration)
    argv = list(config.get("argv", []))
    config["argv"] = argv
    config["sourceMemberOrder"] = True

    plan = decode_exact(bridge.plan_invocation(declaration, encode_exact({"argv": argv})))
    plan_outcome = plan.get("outcome") or {}
    plan_code = plan_outcome.get("code")
    if plan_code == "startup.unknown_command":
        started = decode_exact(bridge.start(declaration, encode_exact(config)))
        start_outcome = started.get("outcome") or {}
        if isinstance(started.get("status"), int) and not isinstance(started.get("status"), bool):
            return started["status"]
        raise RefusalError(start_outcome)
    if plan_code != "invocation.planned" or not plan.get("selection"):
        raise RefusalError(plan_outcome)
    selection = plan["selection"]

    run: Optional[OpenedRun] = None
    pending_start: Optional[int] = None
    try:
        identified = decode_exact(bridge.identify_start(declaration, encode_exact(config)))
        id_outcome = identified.get("outcome") or {}
        if id_outcome.get("code") != "run.identified" or not isinstance(identified.get("run"), int):
            if isinstance(identified.get("status"), int) and not isinstance(identified.get("status"), bool):
                return identified["status"]
            raise RefusalError(id_outcome)
        pending_start = identified["run"]

        reserved = decode_exact(bridge.reserve_start(pending_start))
        res_outcome = reserved.get("outcome") or {}
        if res_outcome.get("code") != "run.reserved":
            if isinstance(reserved.get("status"), int) and not isinstance(reserved.get("status"), bool):
                return reserved["status"]
            raise RefusalError(res_outcome)

        resolution: Dict[str, Any] = {}
        command = selection.get("command")
        args = list(selection.get("args") or [])
        if selection.get("discovery") is None and isinstance(command, str):
            try:
                if resolved is not None:
                    resolution["resolved"] = resolved(args, command)
                if inputs is not None:
                    resolution["inputs"] = inputs(args, command)
            except Exception as exc:
                resolution.pop("resolved", None)
                resolution.pop("inputs", None)
                resolution["argumentFailure"] = str(exc)

        started = decode_exact(bridge.complete_start(pending_start, encode_exact(resolution)))
        start_outcome = started.get("outcome") or {}
        if start_outcome.get("code") != "run.started":
            if isinstance(started.get("status"), int) and not isinstance(started.get("status"), bool):
                return started["status"]
            raise RefusalError(start_outcome)

        run = OpenedRun(bridge, started)
        pending_start = None
        if run.sink_failed:
            return run.end()

        try:
            handler(run, list(args))
        except SystemExit as exc:
            if run.ended:
                return run.status if run.status is not None else 4
            code = exc.code
            if code not in (None, 0):
                try:
                    run.report({
                        "contract": "exit_v1",
                        "problem": f"the tool called sys.exit({code!r}) inside its handler instead of returning or calling run.end",
                        "remedy": "end the run with run.end(status) and return; the writer owns the exit status (spec section 3.4)",
                    })
                except Exception:
                    run.report({"contract": "unreported_v1"})
        except RedactionConflictError:
            pass
        except BaseException as exc:
            if run.ended:
                return 4
            remedy = f"this is a defect in the tool; report it with the receipt at {run.receipt_path}"
            try:
                run.report({
                    "contract": "uncaught_v1",
                    "problem": str(exc) or type(exc).__name__,
                    "stack": traceback.format_exc(),
                    "remedy": remedy,
                })
            except Exception:
                run.report({"contract": "unreported_v1"})
        return run.end()
    except Exception:
        if run is None:
            raise
        if run.ended:
            return 4
        try:
            run.report({
                "contract": "writer_failure_v1",
                "problem": "the writer itself failed",
                "remedy": f"this is a defect in parley-vous; report it with the receipt at {run.receipt_path}",
            })
            return run.end()
        except Exception:
            return 4
    finally:
        try:
            if run is not None and run.ended:
                run.close()
            elif run is not None:
                run.abort()
            elif pending_start is not None:
                bridge.abort(pending_start)
        except Exception:
            pass


__all__ = [
    "CoreIdentityError",
    "DEFAULT_CORE_DIR",
    "MissingCapabilityError",
    "OpenedRun",
    "RedactionConflictError",
    "RedactionUncheckedError",
    "RefusalError",
    "RunClosedError",
    "SCHEMA_ERROR",
    "SCHEMA_STEP",
    "SCHEMA_WARNING",
    "conduct_core_writer",
    "declare_tool",
    "decode_exact",
    "encode_exact",
    "invoke_writer_hook",
    "load_writer_bridge",
]
