"""The conformance exports, seen from wasmtime-py (flyingrobots/parley-vous#249).

Known answers fixed in the core by Rust variant and field name, which a host whose codes or
field order are wrong cannot reproduce even when it agrees with itself. Every expected value is a
literal transcribed from docs/ARCHITECTURE.md Tables 1h, 1i and 1j, never computed by the stub
host. Skips without PARLEY_VOUS_WASM_MODULE (see test_boundary.py).
"""

from __future__ import annotations

import os
import unittest
from typing import Any, List

from wasmtime import Module

from stub_host import ByteWindow, EnvError, Err, FileMetadata, FsError, IfAbsent, Ok, Probe, StreamError, engine

MODULE_PATH = os.environ.get("PARLEY_VOUS_WASM_MODULE")
if not MODULE_PATH:
    raise unittest.SkipTest("PARLEY_VOUS_WASM_MODULE does not name the built module")

ENGINE = engine()
MODULE = Module.from_file(ENGINE, MODULE_PATH)


class KnownHost:
    """Records every call and answers the expect-known fixture of Table 1i."""

    def __init__(self) -> None:
        self.calls: List[tuple] = []

    def _record(self, *call: Any) -> None:
        self.calls.append(call)

    def read(self, path: str) -> Any:
        self._record("read", path)
        if path == "/known/bytes":
            return Ok(b"\x00\x01\x02\xff")
        tag = path.replace("/known/err/", "")
        return Err(FsError(tag, tag, 0x1122334455667788 if tag == "short-write" else None))

    def read_at(self, path: str, window: ByteWindow) -> Any:
        self._record("read_at", path, window)
        return Ok(b"")

    def metadata(self, path: str) -> Any:
        self._record("metadata", path)
        if path == "/known/file":
            return Ok(FileMetadata("file", 0x0102030405060708, -2))
        if path == "/known/directory":
            return Ok(FileMetadata("directory", 0x1112131415161718, -3))
        return Ok(FileMetadata("other", 7, 9))

    def list_dir(self, path: str) -> Any:
        self._record("list_dir", path)
        return Ok(["a", "", "é"])

    def canonicalize(self, path: str) -> Any:
        self._record("canonicalize", path)
        return Ok("/canonical/é")

    def create_dir_all(self, path: str, access: str) -> Any:
        self._record("create_dir_all", path, access)
        return Ok(None)

    def create_new(self, path: str, data: bytes, access: str) -> Any:
        self._record("create_new", path, data, access)
        return Ok(None)

    def append(self, path: str, data: bytes, if_absent: IfAbsent) -> Any:
        self._record("append", path, data, if_absent)
        return Ok(None)

    def hard_link(self, existing: str, new: str) -> Any:
        self._record("hard_link", existing, new)
        return Ok(None)

    def remove_file(self, path: str) -> Any:
        self._record("remove_file", path)
        return Ok(None)

    def remove_dir_all(self, path: str) -> Any:
        self._record("remove_dir_all", path)
        return Ok(None)

    def write(self, stream: str, data: bytes) -> Any:
        self._record("write", stream, data)
        return Err("refused") if stream == "stderr" else Ok(None)

    def wall(self) -> int:
        self._record("wall")
        return -9223372036854775807

    def monotonic(self) -> int:
        self._record("monotonic")
        return 18446744073709551614

    def var(self, name: str) -> Any:
        self._record("var", name)
        if name == "SET":
            return Ok("v — é")
        if name == "NOT-UNICODE":
            return Err(EnvError("not-unicode", "not-unicode"))
        if name == "UNAVAILABLE":
            return Err(EnvError("unavailable", "unavailable"))
        return Ok(None)

    def current_dir(self) -> Any:
        self._record("current_dir")
        return Ok("/cwd/é")

    def home_dir(self) -> Any:
        self._record("home_dir")
        return Ok(None)

    def fill(self, length: int) -> bytes:
        self._record("fill", length)
        return bytes((i + 1) & 255 for i in range(length))


def core() -> tuple:
    host = KnownHost()
    return Probe(ENGINE, MODULE, host), host.calls


class SendKnownTest(unittest.TestCase):
    def test_every_call_arrives_with_the_documented_arguments_in_order(self) -> None:
        probe, calls = core()
        probe.send_known()
        # Table 1h: each path names the value the call carries.
        self.assertEqual(calls, [
            ("create_dir_all", "/known/access/default", "default"),
            ("create_dir_all", "/known/access/owner-only", "owner-only"),
            ("create_new", "/known/access/default", b"default", "default"),
            ("create_new", "/known/access/owner-only", b"owner-only", "owner-only"),
            ("append", "/known/if-absent/fail", b"fail", IfAbsent("fail")),
            ("append", "/known/if-absent/create-default", b"create-default", IfAbsent("create", "default")),
            ("append", "/known/if-absent/create-owner-only", b"create-owner-only", IfAbsent("create", "owner-only")),
            ("write", "stdout", b"stdout"),
            ("write", "stderr", b"stderr"),
            ("read_at", "/known/window", ByteWindow(0x0102030405060708, 0x80000001)),
            ("fill", 33),
        ])


class ExpectKnownTest(unittest.TestCase):
    def test_the_core_reports_no_mismatch(self) -> None:
        probe, _ = core()
        self.assertEqual(probe.expect_known(), [])


class KnownExportsTest(unittest.TestCase):
    def test_known_fs_error(self) -> None:
        for tag in ("not-found", "already-exists", "short-write", "not-unicode", "invalid-path", "other"):
            with self.subTest(tag):
                probe, _ = core()
                written = 0x1122334455667788 if tag == "short-write" else None
                self.assertEqual(probe.known_fs_error(tag), Err(FsError(tag, f"known {tag}", written)))

    def test_known_metadata(self) -> None:
        for name, metadata in (("file", FileMetadata("file", 0x0A0B0C0D0E0F1011, -4)),
                               ("directory", FileMetadata("directory", 0x2122232425262728, -5)),
                               ("other", FileMetadata("other", 11, 13))):
            with self.subTest(name):
                probe, _ = core()
                self.assertEqual(probe.known_metadata(name), Ok(metadata))

    def test_known_var(self) -> None:
        for name, answer in (("unset", Ok(None)), ("set", Ok("known — é")),
                             ("not-unicode", Err(EnvError("not-unicode", "known not-unicode"))),
                             ("unavailable", Err(EnvError("unavailable", "known unavailable")))):
            with self.subTest(name):
                probe, _ = core()
                self.assertEqual(probe.known_var(name), answer)

    def test_known_stream_error(self) -> None:
        for stream in ("stdout", "stderr"):
            with self.subTest(stream):
                probe, _ = core()
                self.assertEqual(probe.known_stream_error(stream), Err(StreamError(stream, f"known {stream}")))


if __name__ == "__main__":
    unittest.main()
