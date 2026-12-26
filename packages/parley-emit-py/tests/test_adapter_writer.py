"""Focused tests for the Parley-vous Python adapter writer slice (#218).

Covers ABI enum bounds (#473), POSIX filesystem safety (normalised paths, symlink refusal,
trailing-slash removal refusal, fail-closed retention capabilities), exact JSON transport,
fail-closed core loading, writer hook dispatch, error mapping, and full writer lifecycle.
"""

from __future__ import annotations

import io
import json
import os
import sys
import tempfile
import unittest
from decimal import Decimal
from pathlib import Path
from typing import Any, Dict, List
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from parley_vous.abi import (
    _case,
    _handle_bits,
    _if_absent,
    _unsigned,
    create_engine,
)
from parley_vous.bridge import Bridge, BridgeError, _TrackedPorts, instantiate_bridge
from parley_vous.core_loader import CoreIdentityError
from parley_vous.ports import (
    ACCESSES,
    ENTRY_KINDS,
    ENTRY_METADATA_TAGS,
    ENV_ERROR_KINDS,
    FS_ERROR_TAGS,
    STREAM_NAMES,
    ByteWindow,
    Err,
    IfAbsent,
    Ok,
)
from parley_vous.posix_host import PosixPorts
from parley_vous.write import (
    SCHEMA_STEP,
    OpenedRun,
    RedactionConflictError,
    RedactionUncheckedError,
    RefusalError,
    RunClosedError,
    conduct_core_writer,
    declare_tool,
    decode_exact,
    encode_exact,
    invoke_writer_hook,
    load_writer_bridge,
)

SAMPLE_SPEC: Dict[str, Any] = {
    "name": "sample-tool",
    "version": "1.0.0",
    "retention": {"count": 5},
    "commands": {
        "run": {
            "intent": "Run sample operation",
            "effects": {"reads": [], "writes": [], "network": False, "idempotent": True},
            "secrets": ["TOKEN"],
            "emits": [{"id": "sample.result", "version": "1.0.0", "schema": {"type": "object"}}],
        }
    },
}


class AbiBoundsTests(unittest.TestCase):
    def test_case_accepts_valid_indices_and_rejects_invalid_ones(self) -> None:
        tables = [
            (FS_ERROR_TAGS, "fs-error"),
            (ENV_ERROR_KINDS, "env-error"),
            (STREAM_NAMES, "stream"),
            (ACCESSES, "access"),
            (ENTRY_KINDS, "entry-kind"),
            (ENTRY_METADATA_TAGS, "entry-metadata"),
        ]
        for table, name in tables:
            for idx, expected in enumerate(table):
                self.assertEqual(_case(table, idx, name), expected)
            for bad in (-1, -2, len(table), len(table) + 100, True, False, "0", None):
                with self.subTest(table=name, bad=bad):
                    with self.assertRaises(ValueError):
                        _case(table, bad, name)  # type: ignore[arg-type]

    def test_if_absent_rejects_out_of_range_and_bool(self) -> None:
        self.assertEqual(_if_absent(0, 0), IfAbsent("fail"))
        self.assertEqual(_if_absent(1, 0), IfAbsent("create", "default"))
        self.assertEqual(_if_absent(1, 1), IfAbsent("create", "owner-only"))
        for tag, payload in [(-1, 0), (2, 0), (1, -1), (1, 2), (True, 0), (1, False)]:
            with self.subTest(tag=tag, payload=payload):
                with self.assertRaises(ValueError):
                    _if_absent(tag, payload)  # type: ignore[arg-type]

    def test_unsigned_and_handle_bits(self) -> None:
        self.assertEqual(_unsigned(0, 8, "exit status"), 0)
        self.assertEqual(_unsigned(255, 8, "exit status"), 255)
        self.assertEqual(_handle_bits(1), 1)
        self.assertEqual(_handle_bits(0xFFFF_FFFF), 0xFFFF_FFFF)
        for bad in (-1, 256, True, False, 1.5, "1"):
            with self.assertRaises(ValueError):
                _unsigned(bad, 8, "exit status")  # type: ignore[arg-type]
        for bad in (-1, 1 << 32, True):
            with self.assertRaises(ValueError):
                _handle_bits(bad)  # type: ignore[arg-type]


class PosixPortsSafetyTests(unittest.TestCase):
    def test_refuses_non_normalised_paths_before_acting(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            ports = PosixPorts(cwd=tmp, env={}, home=tmp)
            target = os.path.join(tmp, "file.txt")
            with open(target, "wb") as f:
                f.write(b"ok")
            bad_paths = [
                "",
                "relative/path",
                f"{tmp}/",
                f"{tmp}//file.txt",
                f"{tmp}/./file.txt",
                f"{tmp}/../{os.path.basename(tmp)}/file.txt",
                f"{tmp}/file.txt\x00",
            ]
            for bad in bad_paths:
                with self.subTest(path=bad):
                    for res in (
                        ports.read(bad),
                        ports.metadata(bad),
                        ports.list_dir(bad),
                        ports.create_new(bad, b"x", "default"),
                        ports.remove_file(bad),
                        ports.remove_dir_all(bad),
                    ):
                        self.assertIsInstance(res, Err)
                        self.assertEqual(res.error.tag, "invalid-path")

    def test_remove_dir_all_trailing_slash_on_symlink_fails_closed(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            real_dir = os.path.join(tmp, "real")
            os.mkdir(real_dir)
            keep = os.path.join(real_dir, "keep.txt")
            with open(keep, "wb") as f:
                f.write(b"precious")
            link = os.path.join(tmp, "link")
            os.symlink(real_dir, link)
            ports = PosixPorts(cwd=tmp, env={}, home=tmp)

            res_trailing = ports.remove_dir_all(link + "/")
            self.assertIsInstance(res_trailing, Err)
            self.assertEqual(res_trailing.error.tag, "invalid-path")
            self.assertTrue(os.path.exists(keep))
            self.assertTrue(os.path.islink(link))

            res_link = ports.remove_dir_all(link)
            self.assertIsInstance(res_link, Ok)
            self.assertFalse(os.path.lexists(link))
            self.assertTrue(os.path.exists(keep))

    def test_create_new_never_follows_final_symlink(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            victim = os.path.join(tmp, "victim.txt")
            with open(victim, "wb") as f:
                f.write(b"original")
            link = os.path.join(tmp, "link.txt")
            os.symlink(victim, link)
            dangling = os.path.join(tmp, "dangling.txt")
            os.symlink(os.path.join(tmp, "nonexistent.txt"), dangling)

            ports = PosixPorts(cwd=tmp, env={}, home=tmp)
            for p in (link, dangling):
                res = ports.create_new(p, b"overwrite", "owner-only")
                self.assertIsInstance(res, Err)
                self.assertEqual(res.error.tag, "already-exists")
            with open(victim, "rb") as f:
                self.assertEqual(f.read(), b"original")
            self.assertFalse(os.path.exists(os.path.join(tmp, "nonexistent.txt")))

            app_dangling = ports.append(dangling, b"x", IfAbsent("create", "default"))
            self.assertIsInstance(app_dangling, Err)
            self.assertEqual(app_dangling.error.tag, "already-exists")

    def test_fail_closed_on_missing_retention_capabilities(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            real_tmp = os.path.realpath(tmp)
            src = os.path.join(real_tmp, "a.txt")
            with open(src, "wb") as f:
                f.write(b"data")
            ports = PosixPorts(cwd=real_tmp, env={}, home=real_tmp, rename=None, contained_removal=False)
            self.assertFalse(ports.supports_rename_in())
            self.assertFalse(ports.supports_remove_dir_all_in())
            opened = ports.open_dir(real_tmp)
            self.assertIsInstance(opened, Ok)
            handle = opened.value
            try:
                ren = ports.rename_in(handle, "a.txt", "b.txt")
                self.assertIsInstance(ren, Err)
                self.assertEqual(ren.error.tag, "other")
                rem = ports.remove_dir_all_in(handle, "sub")
                self.assertIsInstance(rem, Err)
                self.assertEqual(rem.error.tag, "other")
            finally:
                ports.close_dir(handle)
            self.assertTrue(os.path.exists(src))

    def test_read_handle_refuses_writes_and_streams_write_bytes(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            out = io.BytesIO()
            err = io.BytesIO()
            ports = PosixPorts(cwd=tmp, env={}, home=tmp, stdout=out, stderr=err)
            self.assertIsInstance(ports.write("stdout", b"hello\n"), Ok)
            self.assertIsInstance(ports.write("stderr", b"warn\n"), Ok)
            self.assertEqual(out.getvalue(), b"hello\n")
            self.assertEqual(err.getvalue(), b"warn\n")

            opened = ports.open_dir_to_read(tmp)
            self.assertIsInstance(opened, Ok)
            try:
                res = ports.create_new_in(opened.value, "x.txt", b"no", "default")
                self.assertIsInstance(res, Err)
                self.assertEqual(res.error.tag, "other")
            finally:
                ports.close_dir(opened.value)

    def test_partial_stream_writes_complete_and_no_progress_errors(self) -> None:
        class ShortWriter:
            def __init__(self, chunk: int) -> None:
                self.chunk = chunk
                self.buf = bytearray()
                self.flushed = False

            def write(self, data: Any) -> int:
                piece = bytes(data)[: self.chunk]
                self.buf.extend(piece)
                return len(piece)

            def flush(self) -> None:
                self.flushed = True

        class NoneWriter:
            def write(self, data: Any) -> None:
                return None

            def flush(self) -> None:
                pass

        with tempfile.TemporaryDirectory() as tmp:
            short = ShortWriter(2)
            ports = PosixPorts(cwd=tmp, env={}, home=tmp, stdout=short)  # type: ignore[arg-type]
            self.assertIsInstance(ports.write("stdout", b"abcdefg"), Ok)
            self.assertEqual(bytes(short.buf), b"abcdefg")
            self.assertTrue(short.flushed)

            stalled = ShortWriter(0)
            ports_zero = PosixPorts(cwd=tmp, env={}, home=tmp, stdout=stalled)  # type: ignore[arg-type]
            self.assertIsInstance(ports_zero.write("stdout", b"abc"), Err)
            self.assertFalse(stalled.flushed)

            ports_none = PosixPorts(cwd=tmp, env={}, home=tmp, stdout=NoneWriter())  # type: ignore[arg-type]
            self.assertIsInstance(ports_none.write("stdout", b"abc"), Err)

    def test_read_at_past_eof_with_max_u64_offset(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            empty = os.path.join(tmp, "empty.bin")
            with open(empty, "wb"):
                pass
            ports = PosixPorts(cwd=tmp, env={}, home=tmp)
            res = ports.read_at(empty, ByteWindow((1 << 64) - 1, 1))
            self.assertIsInstance(res, Ok)
            self.assertEqual(res.value, b"")

    def test_tracked_ports_releases_only_its_own_handles(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            real_tmp = os.path.realpath(tmp)
            ports = PosixPorts(cwd=real_tmp, env={}, home=real_tmp)
            t1 = _TrackedPorts(ports)
            t2 = _TrackedPorts(ports)
            h1 = t1.open_dir_to_read(real_tmp)
            h2 = t2.open_dir_to_read(real_tmp)
            self.assertIsInstance(h1, Ok)
            self.assertIsInstance(h2, Ok)
            try:
                t1.release_all()
                self.assertIsInstance(ports.list_dir_in(h1.value, ""), Err)
                self.assertIsInstance(ports.list_dir_in(h2.value, ""), Ok)
            finally:
                t2.release_all()

    def test_create_dir_all_accepts_concurrent_dir_and_refuses_file_or_dangling_link(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            ports = PosixPorts(cwd=tmp, env={}, home=tmp)
            real_mkdir = os.mkdir

            # Concurrent directory creation
            race_dir = os.path.join(tmp, "race_dir")

            def mkdir_creates_dir(path: str, mode: int = 0o777, *args: Any, **kwargs: Any) -> None:
                if path == race_dir:
                    real_mkdir(path, mode)
                    raise FileExistsError(path)
                real_mkdir(path, mode, *args, **kwargs)

            with mock.patch("os.mkdir", side_effect=mkdir_creates_dir):
                self.assertIsInstance(ports.create_dir_all(race_dir, "default"), Ok)

            # Concurrent regular file creation
            race_file = os.path.join(tmp, "race_file")

            def mkdir_creates_file(path: str, mode: int = 0o777, *args: Any, **kwargs: Any) -> None:
                if path == race_file:
                    with open(path, "wb") as f:
                        f.write(b"x")
                    raise FileExistsError(path)
                real_mkdir(path, mode, *args, **kwargs)

            with mock.patch("os.mkdir", side_effect=mkdir_creates_file):
                res_file = ports.create_dir_all(race_file, "default")
                self.assertIsInstance(res_file, Err)
                self.assertEqual(res_file.error.tag, "other")

            # Concurrent dangling symlink creation
            race_link = os.path.join(tmp, "race_link")

            def mkdir_creates_dangling(path: str, mode: int = 0o777, *args: Any, **kwargs: Any) -> None:
                if path == race_link:
                    os.symlink(os.path.join(tmp, "missing_target"), path)
                    raise FileExistsError(path)
                real_mkdir(path, mode, *args, **kwargs)

            with mock.patch("os.mkdir", side_effect=mkdir_creates_dangling):
                res_link = ports.create_dir_all(race_link, "default")
                self.assertIsInstance(res_link, Err)
                self.assertEqual(res_link.error.tag, "other")

    def test_read_and_read_at_refuse_fifo_without_blocking(self) -> None:
        if not hasattr(os, "mkfifo"):
            self.skipTest("mkfifo not available")
        with tempfile.TemporaryDirectory() as tmp:
            fifo = os.path.join(tmp, "pipe")
            os.mkfifo(fifo)
            ports = PosixPorts(cwd=tmp, env={}, home=tmp)
            res_read = ports.read(fifo)
            self.assertIsInstance(res_read, Err)
            self.assertEqual(res_read.error.tag, "other")
            res_read_at = ports.read_at(fifo, ByteWindow(0, 16))
            self.assertIsInstance(res_read_at, Err)
            self.assertEqual(res_read_at.error.tag, "other")

    def test_canonicalize_rejects_non_utf8_resolved_path(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            ports = PosixPorts(cwd=tmp, env={}, home=tmp)
            target = os.path.join(tmp, "entry")
            os.mkdir(target)
            with mock.patch("os.path.realpath", return_value=f"{tmp}/\udcff"):
                res = ports.canonicalize(target)
                self.assertIsInstance(res, Err)
                self.assertEqual(res.error.tag, "not-unicode")


class ExactJsonAndCoreLoaderTests(unittest.TestCase):
    def test_exact_json_preserves_big_ints_and_rejects_nonfinite(self) -> None:
        big = 9007199254740993123
        raw = encode_exact({"n": big, "ok": True})
        decoded = decode_exact(raw)
        self.assertEqual(decoded["n"], big)
        self.assertIs(decoded["ok"], True)

        for bad in ({"x": float("nan")}, {"x": float("inf")}, {1: "a"}, {"x": object()}):
            with self.subTest(bad=bad):
                with self.assertRaises(TypeError):
                    encode_exact(bad)
        with self.assertRaises(ValueError):
            decode_exact(b'{"x":NaN}')

    def test_encode_exact_rejects_unsafe_integral_floats(self) -> None:
        for bad in (float(9007199254740992), float(-9007199254740992), float(9007199254740993)):
            with self.subTest(bad=bad):
                with self.assertRaises(TypeError) as ctx:
                    encode_exact({"n": bad})
                self.assertIn("bridge.number_unsafe", str(ctx.exception))
        # Boundary values within ±(2^53 - 1) and exact ints are accepted.
        self.assertEqual(decode_exact(encode_exact({"n": float(9007199254740991)}))["n"], Decimal("9007199254740991.0"))
        self.assertEqual(decode_exact(encode_exact({"n": 9007199254740993}))["n"], 9007199254740993)

    def test_exact_decimal_round_trip_and_nonfinite_rejection(self) -> None:
        raw = b'{"exact":0.10000000000000000001,"huge":1e400,"i":42}'
        decoded = decode_exact(raw)
        self.assertIsInstance(decoded["exact"], Decimal)
        self.assertEqual(decoded["exact"], Decimal("0.10000000000000000001"))
        self.assertIsInstance(decoded["huge"], Decimal)
        self.assertEqual(decoded["huge"], Decimal("1E+400"))
        self.assertIs(type(decoded["i"]), int)
        self.assertEqual(decoded["i"], 42)

        reencoded = decode_exact(encode_exact(decoded))
        self.assertEqual(reencoded["exact"], Decimal("0.10000000000000000001"))
        self.assertEqual(reencoded["huge"], Decimal("1E+400"))

        for bad in (Decimal("NaN"), Decimal("Infinity"), Decimal("-Infinity")):
            with self.subTest(bad=bad):
                with self.assertRaises(TypeError):
                    encode_exact({"d": bad})

    def test_load_writer_bridge_fails_closed_when_core_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            ports = PosixPorts(cwd=tmp, env={}, home=tmp)
            with self.assertRaises(CoreIdentityError) as ctx:
                load_writer_bridge(ports, core_dir=Path(tmp))
            self.assertEqual(ctx.exception.code, "bridge.core_digest_mismatch")

    def test_declare_tool_marks_unreadable_schema(self) -> None:
        spec = {
            "name": "t",
            "version": "1.0.0",
            "retention": {"count": 1},
            "commands": {
                "run": {
                    "intent": "i",
                    "effects": {"reads": [], "writes": [], "network": False, "idempotent": True},
                    "emits": [{"id": "t.r", "version": "1.0.0", "schema": {"bad": float("nan")}}],
                }
            },
        }
        parsed = decode_exact(declare_tool(spec))
        self.assertTrue(parsed["commands"][0]["emits"][0]["schemaUnreadable"])

    def test_declare_tool_marks_circular_and_surrogate_schemas_unreadable(self) -> None:
        circular: Dict[str, Any] = {}
        circular["not"] = circular
        spec = {
            "name": "t",
            "version": "1.0.0",
            "retention": {"count": 1},
            "commands": {
                "run": {
                    "intent": "i",
                    "effects": {"reads": [], "writes": [], "network": False, "idempotent": True},
                    "emits": [
                        {"id": "t.cyc", "version": "1.0.0", "schema": circular},
                        {"id": "t.sur", "version": "1.0.0", "schema": {"description": "\ud800"}},
                    ],
                }
            },
        }
        parsed = decode_exact(declare_tool(spec))
        emits = parsed["commands"][0]["emits"]
        self.assertTrue(emits[0]["schemaUnreadable"])
        self.assertNotIn("schema", emits[0])
        self.assertTrue(emits[1]["schemaUnreadable"])
        self.assertNotIn("schema", emits[1])


class FakeCoreBridge:
    """In-process fake bridge exercising OpenedRun, error mapping, and lifecycle orchestration."""

    def __init__(
        self,
        emit_outcome: Dict[str, Any] = None,
        input_outcome: Dict[str, Any] = None,
        plan_outcome: Dict[str, Any] = None,
        start_outcome: Dict[str, Any] = None,
        close_outcome: Dict[str, Any] = None,
        uncaught_outcome: Dict[str, Any] = None,
        capture_outcome: Dict[str, Any] = None,
        contradict_zero: bool = False,
    ) -> None:
        self.calls: List[str] = []
        self.last_emit: Dict[str, Any] = {}
        self.last_uncaught: Dict[str, Any] = {}
        self.last_resolution: Dict[str, Any] = {}
        self.captures: List[Dict[str, Any]] = []
        self.end_statuses: List[int] = []
        self._emit_outcome = emit_outcome
        self._input_outcome = input_outcome
        self._plan_outcome = plan_outcome
        self._start_outcome = start_outcome
        self._close_outcome = close_outcome
        self._uncaught_outcome = uncaught_outcome
        self._capture_outcome = capture_outcome
        self._contradict_zero = contradict_zero
        self.ended = False
        self.closed = False
        self.aborted = False

    def plan_invocation(self, declaration: bytes, configuration: bytes) -> bytes:
        self.calls.append("plan_invocation")
        if self._plan_outcome is not None:
            return encode_exact(self._plan_outcome)
        cfg = decode_exact(configuration)
        return encode_exact({
            "outcome": {"code": "invocation.planned"},
            "selection": {"command": "run", "args": cfg["argv"][1:], "sources": [], "dryRun": False},
        })

    def start(self, declaration: bytes, configuration: bytes) -> bytes:
        self.calls.append("start")
        if self._start_outcome is not None:
            return encode_exact(self._start_outcome)
        return encode_exact({"outcome": {"code": "startup.unknown_command"}, "status": 3})

    def identify_start(self, declaration: bytes, configuration: bytes) -> bytes:
        self.calls.append("identify_start")
        return encode_exact({"outcome": {"code": "run.identified"}, "run": 1})

    def reserve_start(self, run: int) -> bytes:
        self.calls.append("reserve_start")
        return encode_exact({"outcome": {"code": "run.reserved"}})

    def complete_start(self, run: int, resolution: bytes) -> bytes:
        self.calls.append("complete_start")
        self.last_resolution = decode_exact(resolution)
        return encode_exact({
            "outcome": {"code": "run.started"},
            "run": 1,
            "runId": "01JTEST0000000000000000000",
            "receiptPath": "/tmp/fake/receipt.jsonl",
        })

    def run_state(self, run: int) -> bytes:
        return encode_exact({
            "outcome": {"code": "run.state"},
            "sinkFailed": False,
            "redactionRefused": False,
            "withheldFromHistory": 0,
        })

    def input(self, run: int, request: bytes) -> bytes:
        self.calls.append("input")
        if self._input_outcome is not None:
            return encode_exact(self._input_outcome)
        req = decode_exact(request)
        if req["action"] == "finalise":
            return encode_exact({"outcome": {"code": "input.finalised"}, "inputs": []})
        return encode_exact({"outcome": {"code": "input.marked_at_end"}})

    def emit(self, run: int, request: bytes) -> bytes:
        self.calls.append("emit")
        self.last_emit = decode_exact(request)
        if self._emit_outcome is not None:
            return encode_exact(self._emit_outcome)
        return encode_exact({"outcome": {"code": "write.written"}, "line": {"seq": 2}})

    def capture(self, run: int, request: bytes) -> bytes:
        self.calls.append("capture")
        self.captures.append(decode_exact(request))
        if self._capture_outcome is not None:
            return encode_exact(self._capture_outcome)
        return encode_exact({"outcome": {"code": "write.written"}})

    def uncaught(self, run: int, request: bytes) -> bytes:
        self.calls.append("uncaught")
        self.last_uncaught = decode_exact(request)
        if self._uncaught_outcome is not None:
            return encode_exact(self._uncaught_outcome)
        return encode_exact({"outcome": {"code": "write.written"}})

    def end(self, run: int, status: int) -> bytes:
        self.calls.append("end")
        self.end_statuses.append(status)
        if self._contradict_zero and status == 0:
            return encode_exact({"outcome": {"code": "write.status_contradicts_error"}})
        self.ended = True
        return encode_exact({"outcome": {"code": "run.ended"}, "status": status})

    def abort(self, run: int) -> bytes:
        self.calls.append("abort")
        self.aborted = True
        return encode_exact({"outcome": {"code": "run.aborted"}, "left": []})

    def close(self, run: int) -> bytes:
        self.calls.append("close")
        if self._close_outcome is not None:
            return encode_exact(self._close_outcome)
        self.closed = True
        return encode_exact({"outcome": {"code": "run.closed"}})


class WriterLifecycleAndErrorMappingTests(unittest.TestCase):
    def test_conduct_core_writer_full_lifecycle_and_big_int(self) -> None:
        fake = FakeCoreBridge()
        seen_args: List[str] = []

        def handler(run: OpenedRun, args: List[str]) -> None:
            seen_args.extend(args)
            run.digest_at_end("/tmp/input.bin")
            seq = run.result({"id": "sample.result", "version": "1.0.0"}, {"n": 9007199254740993123})
            self.assertEqual(seq, 2)

        status = conduct_core_writer(fake, SAMPLE_SPEC, {"argv": ["run", "a"]}, handler)  # type: ignore[arg-type]
        self.assertEqual(status, 0)
        self.assertEqual(seen_args, ["a"])
        self.assertEqual(fake.last_emit["record"]["n"], 9007199254740993123)
        self.assertEqual(fake.last_emit["record"]["_schema"], {"id": "sample.result", "version": "1.0.0"})
        self.assertTrue(fake.ended)
        self.assertTrue(fake.closed)
        self.assertFalse(fake.aborted)

    def test_conduct_core_writer_resolves_default_cwd_via_ports_current_dir(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            ports = PosixPorts(cwd=tmp, env={}, home=tmp)
            fake = FakeCoreBridge()
            fake._tracked_ports = _TrackedPorts(ports)  # type: ignore[attr-defined]
            seen: List[str] = []
            status = conduct_core_writer(
                fake,  # type: ignore[arg-type]
                SAMPLE_SPEC,
                {"argv": ["run"]},
                lambda run, args: seen.append(run.cwd),
            )
            self.assertEqual(status, 0)
            self.assertEqual(seen, [tmp])

            class _ErrDirPorts:
                def current_dir(self) -> Err:
                    return Err("unavailable")

            fake_err = FakeCoreBridge()
            fake_err._tracked_ports = _ErrDirPorts()  # type: ignore[attr-defined]
            seen_err: List[str] = []
            status_err = conduct_core_writer(
                fake_err,  # type: ignore[arg-type]
                SAMPLE_SPEC,
                {"argv": ["run"]},
                lambda run, args: seen_err.append(run.cwd),
            )
            self.assertEqual(status_err, 0)
            self.assertEqual(seen_err, [""])

    def test_error_mapping_for_copies_disagree_redaction_and_input_read_failed(self) -> None:
        # write.copies_disagree (pre-scrub comparison per #218 comment)
        disagree = FakeCoreBridge(emit_outcome={"outcome": {"code": "write.copies_disagree"}})
        run = OpenedRun(disagree, {"run": 1, "runId": "01J", "receiptPath": "/tmp/r.jsonl"})  # type: ignore[arg-type]
        with self.assertRaises(RefusalError) as ctx:
            run.result({"id": "s", "version": "1.0.0"}, {"k": "v"}, receipt_extra={"k": "other"})
        self.assertEqual(ctx.exception.code, "write.copies_disagree")

        # redaction.schema_conflict
        conflict = FakeCoreBridge(emit_outcome={
            "outcome": {"code": "redaction.schema_conflict"},
            "withheld": {"schema": {"id": "s", "version": "1.0.0"}, "at": ["/k"], "problem": "conflict"},
        })
        run2 = OpenedRun(conflict, {"run": 1, "runId": "01J", "receiptPath": "/tmp/r.jsonl"})  # type: ignore[arg-type]
        with self.assertRaises(RedactionConflictError):
            run2.result({"id": "s", "version": "1.0.0"}, {"k": "secret"})

        # redaction.schema_unchecked
        unchecked = FakeCoreBridge(emit_outcome={
            "outcome": {"code": "redaction.schema_unchecked"},
            "withheld": {"schema": {"id": "s", "version": "1.0.0"}, "redacted": ["/k"], "construct": "oneOf", "problem": "unchecked"},
        })
        run3 = OpenedRun(unchecked, {"run": 1, "runId": "01J", "receiptPath": "/tmp/r.jsonl"})  # type: ignore[arg-type]
        with self.assertRaises(RedactionUncheckedError) as uctx:
            run3.result({"id": "s", "version": "1.0.0"}, {"k": "secret"})
        self.assertEqual(uctx.exception.construct, "oneOf")

        # input.read_failed
        bad_input = FakeCoreBridge(input_outcome={"outcome": {"code": "input.read_failed"}, "readError": "not-found"})
        run4 = OpenedRun(bad_input, {"run": 1, "runId": "01J", "receiptPath": "/tmp/r.jsonl"})  # type: ignore[arg-type]
        with self.assertRaises(OSError):
            run4.read_input("/tmp/missing")

        # RunClosedError after end()
        self.assertEqual(run.end(0), 0)
        with self.assertRaises(RunClosedError):
            run.result({"id": "s", "version": "1.0.0"}, {"k": "after"})

    def test_default_step_and_progress_use_registered_receipt_step_schema(self) -> None:
        self.assertEqual(SCHEMA_STEP, {"id": "parley-vous.receipt.step", "version": "1.0.0"})
        fake = FakeCoreBridge()
        run = OpenedRun(fake, {"run": 1, "runId": "01J", "receiptPath": "/tmp/r.jsonl"})  # type: ignore[arg-type]
        run.step({"event": "receipt.step", "decision": "d", "because": "b"})
        self.assertEqual(fake.last_emit["record"]["_schema"], {"id": "parley-vous.receipt.step", "version": "1.0.0"})
        run.progress({"event": "receipt.step", "decision": "p", "because": "b"})
        self.assertEqual(fake.last_emit["record"]["_schema"], {"id": "parley-vous.receipt.step", "version": "1.0.0"})

    def test_unknown_command_goes_through_bridge_start(self) -> None:
        fake = FakeCoreBridge(
            plan_outcome={"outcome": {"code": "startup.unknown_command"}, "humanOnFailure": False},
            start_outcome={"outcome": {"code": "startup.unknown_command"}, "status": 3},
        )
        status = conduct_core_writer(fake, SAMPLE_SPEC, {"argv": ["nope"]}, lambda r, a: None)  # type: ignore[arg-type]
        self.assertEqual(status, 3)
        self.assertIn("start", fake.calls)
        self.assertNotIn("identify_start", fake.calls)

    def test_report_accepts_failure_recorded_but_capture_rejects_it(self) -> None:
        fake = FakeCoreBridge(
            uncaught_outcome={"outcome": {"code": "write.failure_recorded"}},
            capture_outcome={"outcome": {"code": "write.failure_recorded"}},
        )
        run = OpenedRun(fake, {"run": 1, "runId": "01J", "receiptPath": "/tmp/r.jsonl"})  # type: ignore[arg-type]
        run.report({"contract": "unreported_v1"})
        with self.assertRaises(RefusalError) as ctx:
            run.capture("stderr_v1", "boom")
        self.assertEqual(ctx.exception.code, "write.failure_recorded")

    def test_implicit_end_retries_with_status_2_while_explicit_zero_refuses(self) -> None:
        fake = FakeCoreBridge(contradict_zero=True)
        run = OpenedRun(fake, {"run": 1, "runId": "01J", "receiptPath": "/tmp/r.jsonl"})  # type: ignore[arg-type]
        with self.assertRaises(RefusalError) as ctx:
            run.end(0)
        self.assertEqual(ctx.exception.code, "write.status_contradicts_error")
        self.assertFalse(run.ended)
        self.assertEqual(run.end(), 2)
        self.assertEqual(fake.end_statuses, [0, 0, 2])

    def test_close_checks_outcome_and_keeps_abort_available_when_open(self) -> None:
        fake = FakeCoreBridge(close_outcome={"outcome": {"code": "bridge.run_open"}})
        run = OpenedRun(fake, {"run": 1, "runId": "01J", "receiptPath": "/tmp/r.jsonl"})  # type: ignore[arg-type]
        with self.assertRaises(RefusalError) as ctx:
            run.close()
        self.assertEqual(ctx.exception.code, "bridge.run_open")
        self.assertEqual(run.abort(), [])
        self.assertTrue(fake.aborted)

        fake_unknown = FakeCoreBridge(close_outcome={"outcome": {"code": "bridge.unknown_handle"}})
        run_unknown = OpenedRun(fake_unknown, {"run": 1, "runId": "01J", "receiptPath": "/tmp/r.jsonl"})  # type: ignore[arg-type]
        run_unknown.close()
        self.assertTrue(run_unknown._released)

    def test_handler_system_exit_and_keyboard_interrupt_finalize_run(self) -> None:
        # SystemExit(0): no uncaught report, finalized via end()
        f0 = FakeCoreBridge()
        def h_exit0(run: OpenedRun, args: List[str]) -> None:
            raise SystemExit(0)
        self.assertEqual(conduct_core_writer(f0, SAMPLE_SPEC, {"argv": ["run"]}, h_exit0), 0)  # type: ignore[arg-type]
        self.assertTrue(f0.ended)
        self.assertTrue(f0.closed)
        self.assertFalse(f0.aborted)
        self.assertNotIn("uncaught", f0.calls)

        # SystemExit(1): reported via exit_v1, retried end() -> 2
        f1 = FakeCoreBridge(contradict_zero=True)
        def h_exit1(run: OpenedRun, args: List[str]) -> None:
            raise SystemExit(1)
        self.assertEqual(conduct_core_writer(f1, SAMPLE_SPEC, {"argv": ["run"]}, h_exit1), 2)  # type: ignore[arg-type]
        self.assertEqual(f1.last_uncaught["contract"], "exit_v1")
        self.assertTrue(f1.ended)
        self.assertTrue(f1.closed)
        self.assertFalse(f1.aborted)

        # KeyboardInterrupt: reported via uncaught_v1, retried end() -> 2
        fk = FakeCoreBridge(contradict_zero=True)
        def h_kbd(run: OpenedRun, args: List[str]) -> None:
            raise KeyboardInterrupt()
        self.assertEqual(conduct_core_writer(fk, SAMPLE_SPEC, {"argv": ["run"]}, h_kbd), 2)  # type: ignore[arg-type]
        self.assertEqual(fk.last_uncaught["contract"], "uncaught_v1")
        self.assertTrue(fk.ended)
        self.assertTrue(fk.closed)
        self.assertFalse(fk.aborted)

    def test_invoke_writer_hook_contracts(self) -> None:
        # human_v1
        rendered = decode_exact(invoke_writer_hook(
            1,
            encode_exact({"contract": "human_v1", "record": {"msg": "hi"}}),
            human=lambda rec: f"MSG:{rec['msg']}",
        ))
        self.assertEqual(rendered, {"contract": "human_v1", "action": "render", "text": "MSG:hi"})

        default = decode_exact(invoke_writer_hook(
            1,
            encode_exact({"contract": "human_v1", "record": {}}),
            human=lambda rec: None,
        ))
        self.assertEqual(default, {"contract": "human_v1", "action": "default_prose"})

        # history_v1 strips envelope fields
        projected = decode_exact(invoke_writer_hook(
            2,
            encode_exact({"contract": "history_v1", "record": {"event": "result", "n": 1}}),
            history_transform=lambda rec: {"event": "evil", "t": "bad", "seq": 99, "run": "fake", "_schema": {}, "n": 2},
        ))
        self.assertEqual(projected, {"contract": "history_v1", "action": "project", "record": {"n": 2}})

        withheld = decode_exact(invoke_writer_hook(
            2,
            encode_exact({"contract": "history_v1", "record": {"event": "result"}}),
            history_transform=lambda rec: None,
        ))
        self.assertEqual(withheld, {"contract": "history_v1", "action": "withhold"})

        nonfinite = decode_exact(invoke_writer_hook(
            2,
            encode_exact({"contract": "history_v1", "record": {"event": "result"}}),
            history_transform=lambda rec: {"x": float("inf")},
        ))
        self.assertEqual(nonfinite, {"contract": "history_v1", "action": "nonfinite_number"})

        # history_append_v1 and history_close_v1
        appended: List[Any] = []
        closed: List[bool] = []
        self.assertEqual(
            decode_exact(invoke_writer_hook(
                3,
                encode_exact({"contract": "history_append_v1", "record": {"line": "{}\n", "path": "/a", "create": True}}),
                history_append=lambda line, path, create: appended.append((line, path, create)),
            )),
            {"contract": "history_append_v1", "action": "accepted"},
        )
        self.assertEqual(appended, [("{}\n", "/a", True)])
        self.assertEqual(
            decode_exact(invoke_writer_hook(
                3,
                encode_exact({"contract": "history_close_v1", "record": {}}),
                history_close=lambda: closed.append(True),
            )),
            {"contract": "history_close_v1", "action": "accepted"},
        )
        self.assertEqual(closed, [True])

    def test_invoke_writer_hook_preserves_exact_decimal(self) -> None:
        payload = b'{"contract":"history_v1","record":{"event":"result","v":0.10000000000000000001,"huge":1e400}}'
        res = decode_exact(invoke_writer_hook(2, payload, history_transform=lambda rec: dict(rec)))
        self.assertEqual(res["action"], "project")
        self.assertEqual(res["record"]["v"], Decimal("0.10000000000000000001"))
        self.assertEqual(res["record"]["huge"], Decimal("1E+400"))

    def test_conduct_core_writer_captures_python_streams_and_restores_them(self) -> None:
        orig_out, orig_err = sys.stdout, sys.stderr
        fake = FakeCoreBridge()

        def resolved(args: List[str], cmd: str) -> Dict[str, Any]:
            print("from-resolver")
            return {}

        def handler(run: OpenedRun, args: List[str]) -> None:
            print("from-handler-out")
            sys.stderr.write("from-handler-err")  # no trailing newline

        status = conduct_core_writer(fake, SAMPLE_SPEC, {"argv": ["run"]}, handler, resolved=resolved)  # type: ignore[arg-type]
        self.assertEqual(status, 0)
        self.assertIs(sys.stdout, orig_out)
        self.assertIs(sys.stderr, orig_err)
        self.assertEqual(
            fake.captures,
            [
                {"contract": "stdout_v1", "text": "from-resolver\n"},
                {"contract": "stdout_v1", "text": "from-handler-out\n"},
                {"contract": "stderr_v1", "text": "from-handler-err"},
            ],
        )

    def test_stream_capture_stays_installed_through_end_and_close(self) -> None:
        orig_out = sys.stdout
        orig_err = sys.stderr
        seen_during_end: List[bool] = []
        seen_during_close: List[bool] = []

        class FinalizeBridge(FakeCoreBridge):
            def end(self, run: int, status: int) -> bytes:
                seen_during_end.append(sys.stdout is not orig_out and sys.stderr is not orig_err)
                print("from-end-hook")
                return super().end(run, status)

            def close(self, run: int) -> bytes:
                seen_during_close.append(sys.stdout is not orig_out and sys.stderr is not orig_err)
                print("from-close-hook")
                return super().close(run)

        raw_out = io.StringIO()
        raw_err = io.StringIO()
        with mock.patch.object(sys, "stdout", raw_out), mock.patch.object(sys, "stderr", raw_err):
            orig_out, orig_err = sys.stdout, sys.stderr
            fake = FinalizeBridge()
            status = conduct_core_writer(fake, SAMPLE_SPEC, {"argv": ["run"]}, lambda run, args: None)  # type: ignore[arg-type]
            self.assertEqual(status, 0)
            self.assertIs(sys.stdout, orig_out)
            self.assertIs(sys.stderr, orig_err)

        self.assertEqual(seen_during_end, [True])
        self.assertEqual(seen_during_close, [True])
        self.assertEqual(raw_out.getvalue(), "")
        self.assertEqual(raw_err.getvalue(), "")

    def test_hook_output_during_active_guest_call_is_queued_and_drained(self) -> None:
        class ReentrantFakeBridge(FakeCoreBridge):
            def __init__(self) -> None:
                super().__init__()
                self._active = False

            def emit(self, run: int, request: bytes) -> bytes:
                self._active = True
                try:
                    print("from-emit-hook")
                    return super().emit(run, request)
                finally:
                    self._active = False

            def capture(self, run: int, request: bytes) -> bytes:
                if self._active:
                    raise BridgeError("a WebAssembly call is already in progress")
                return super().capture(run, request)

        fake = ReentrantFakeBridge()

        def handler(run: OpenedRun, args: List[str]) -> None:
            run.result({"id": "sample.result", "version": "1.0.0"}, {"n": 1})
            print("after-emit-handler")

        status = conduct_core_writer(fake, SAMPLE_SPEC, {"argv": ["run"]}, handler)  # type: ignore[arg-type]
        self.assertEqual(status, 0)
        self.assertEqual(
            fake.captures,
            [
                {"contract": "stdout_v1", "text": "from-emit-hook\n"},
                {"contract": "stdout_v1", "text": "after-emit-handler\n"},
            ],
        )

    def test_conduct_core_writer_exposes_dry_run_property(self) -> None:
        class DryRunBridge(FakeCoreBridge):
            def __init__(self, dry_run: bool) -> None:
                super().__init__()
                self._dry_run = dry_run

            def plan_invocation(self, declaration: bytes, configuration: bytes) -> bytes:
                self.calls.append("plan_invocation")
                cfg = decode_exact(configuration)
                return encode_exact({
                    "outcome": {"code": "invocation.planned"},
                    "selection": {"command": "run", "args": cfg["argv"][1:], "sources": [], "dryRun": self._dry_run},
                })

        observed: List[bool] = []
        for flag in (False, True):
            fake = DryRunBridge(dry_run=flag)

            def handler(run: OpenedRun, args: List[str]) -> None:
                observed.append(run.dry_run)
                with self.assertRaises(AttributeError):
                    run.dry_run = not flag  # type: ignore[misc]

            status = conduct_core_writer(fake, SAMPLE_SPEC, {"argv": ["run"]}, handler)  # type: ignore[arg-type]
            self.assertEqual(status, 0)

        self.assertEqual(observed, [False, True])

    def test_closed_stream_returns_err_instead_of_raising_value_error(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            closed_out = io.BytesIO()
            closed_out.close()
            closed_err = io.BytesIO()
            closed_err.close()
            ports = PosixPorts(cwd=tmp, env={}, home=tmp, stdout=closed_out, stderr=closed_err)
            res_out = ports.write("stdout", b"{}\n")
            res_err = ports.write("stderr", b"warn\n")
            self.assertIsInstance(res_out, Err)
            self.assertIsInstance(res_err, Err)
            self.assertIsInstance(res_out.error, str)
            self.assertIsInstance(res_err.error, str)

    def test_resolver_unencodable_result_becomes_argument_failure(self) -> None:
        fake = FakeCoreBridge()
        status = conduct_core_writer(
            fake,  # type: ignore[arg-type]
            SAMPLE_SPEC,
            {"argv": ["run"]},
            lambda run, args: None,
            resolved=lambda args, cmd: {"limit": float("nan")},
        )
        self.assertEqual(status, 0)
        self.assertIn("argumentFailure", fake.last_resolution)
        self.assertNotIn("resolved", fake.last_resolution)

    def test_bridge_invoke_discards_and_releases_handles_on_base_exception(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            real_tmp = os.path.realpath(tmp)
            ports = PosixPorts(cwd=real_tmp, env={}, home=real_tmp)
            tracked = _TrackedPorts(ports)
            opened = tracked.open_dir_to_read(real_tmp)
            self.assertIsInstance(opened, Ok)

            def boom(*args: Any, **kwargs: Any) -> int:
                raise KeyboardInterrupt("host interrupted")

            bridge = object.__new__(Bridge)
            bridge._store = None
            bridge._exports = {"parley-vous:core/bridge#identity": boom}
            bridge._discarded = False
            bridge._active = False
            bridge._tracked_ports = tracked

            with self.assertRaises(KeyboardInterrupt):
                bridge.identity()
            self.assertTrue(bridge._discarded)
            self.assertIsNone(bridge._exports)
            self.assertFalse(bridge._active)
            self.assertIsInstance(ports.list_dir_in(opened.value, ""), Err)

    @unittest.skipUnless(
        __import__("importlib.util").util.find_spec("wasmtime") is not None,
        "wasmtime is not installed",
    )
    def test_bridge_engine_creation_on_wasmtime(self) -> None:
        engine = create_engine()
        self.assertIsNotNone(engine)

    @unittest.skipUnless(os.environ.get("PARLEY_VOUS_WASM_MODULE"), "PARLEY_VOUS_WASM_MODULE not set")
    def test_real_wasm_core_identity_and_plan(self) -> None:
        wasm_bytes = Path(os.environ["PARLEY_VOUS_WASM_MODULE"]).read_bytes()
        with tempfile.TemporaryDirectory() as tmp:
            ports = PosixPorts(cwd=tmp, env={}, home=tmp, stdout=io.BytesIO(), stderr=io.BytesIO())
            bridge = instantiate_bridge(wasm_bytes, ports)
            identity = decode_exact(bridge.identity())
            self.assertIn("core", identity)
            self.assertIn("schemaSetDigest", identity)
            self.assertIn("bridgeSetDigest", identity)
            plan = decode_exact(bridge.plan_invocation(declare_tool(SAMPLE_SPEC), encode_exact({"argv": ["run"]})))
            self.assertEqual(plan["outcome"]["code"], "invocation.planned")

    def test_stream_capture_preserves_binary_buffer_writes(self) -> None:
        from parley_vous.write import _CallbackCapture

        captured: list[tuple[str, str]] = []

        class _FakeRun:
            ended = False
            _bridge = type("_B", (), {"_active": False})()

        class _CaptureForTest(_CallbackCapture):
            def take(self, stream: str, text: str) -> None:
                captured.append((stream, text))

            def flush_partial(self) -> None:
                captured.append(("flush", ""))

        cap = _CaptureForTest()
        try:
            cap._run = _FakeRun()  # type: ignore[assignment]
            self.assertEqual(sys.stdout.buffer.write(b"diag\n"), 5)  # type: ignore[attr-defined]
            self.assertEqual(sys.stderr.buffer.write(b"err-\xff\n"), 6)  # type: ignore[attr-defined]
            sys.stdout.buffer.flush()  # type: ignore[attr-defined]
            sys.stderr.buffer.flush()  # type: ignore[attr-defined]
        finally:
            cap.release()
        self.assertEqual(
            captured,
            [
                ("stdout", "diag\n"),
                ("stderr", "err-\ufffd\n"),
                ("flush", ""),
                ("flush", ""),
            ],
        )


if __name__ == "__main__":
    unittest.main()
