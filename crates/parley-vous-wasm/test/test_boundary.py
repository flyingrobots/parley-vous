"""The core module's WebAssembly boundary (flyingrobots/parley-vous#249), seen from wasmtime-py.

The module imports and exports exactly what docs/ARCHITECTURE.md Tables 1d and 1e list, with
those core signatures, and every port operation round-trips through the probe, the core's port
trait and a stub host, including each error kind and an empty, a large and a non-ASCII value. A
round trip proves transport and ownership, not codes or field order; test_conformance.py and
test_layout.py check those.

Build the module with ``cargo build -p parley-vous-wasm --target wasm32-unknown-unknown --profile
wasm``, then run, with wasmtime installed (without PARLEY_VOUS_WASM_MODULE the module's tests
skip, or fail when PARLEY_VOUS_REQUIRE_WASM=1, as CI sets it)::

    PARLEY_VOUS_WASM_MODULE=target/wasm32-unknown-unknown/wasm/parley_vous_wasm.wasm \\
        python3 -m unittest discover -s crates/parley-vous-wasm/test -p 'test_*.py'
"""

from __future__ import annotations

import re
import unittest
from pathlib import Path
from typing import Any, Callable, Dict, List, Tuple

from wasmtime import MemoryType, Module, Trap, WasmtimeError

from required import module_path
from stub_host import (
    ByteWindow,
    Entry,
    EnvError,
    Err,
    FileMetadata,
    FsError,
    IfAbsent,
    Link,
    Ok,
    Probe,
    StreamError,
    engine,
)

MODULE_PATH = module_path()

ARCHITECTURE = Path(__file__).resolve().parents[3] / "docs" / "ARCHITECTURE.md"
ENGINE = engine()
MODULE = Module.from_file(ENGINE, MODULE_PATH)

NON_ASCII = "/tmp/réçu — 日本語 🎉"
LARGE = 16 << 20
U64_MAX = (1 << 64) - 1
I64_MIN = -(1 << 63)
I64_MAX = (1 << 63) - 1
PORT_NAMES = (
    "read", "read_at", "metadata", "list_dir", "canonicalize", "create_dir_all", "create_new",
    "append", "hard_link", "remove_file", "remove_dir_all", "write", "wall", "monotonic", "var",
    "current_dir", "home_dir", "fill", "creates_anchored", "open_dir", "close_dir", "create_new_in",
    "remove_in", "metadata_in", "open_dir_to_read", "list_dir_in", "read_in", "append_in",
    "read_at_in", "rename_in", "remove_dir_all_in", "supports_rename_in", "supports_remove_dir_all_in",
)
# Handles at the edges of a u32: the least, the first a signed read gets wrong, the greatest.
HANDLES = (1, 0x8000_0000, 0xFFFF_FFFF)
RELATIVE = "réçu/日本語 🎉"


def pattern(length: int) -> bytes:
    """``length`` bytes that are not all alike, fast enough for 16 MiB."""
    return (bytes((i * 31 + 7) & 255 for i in range(256)) * (length // 256 + 1))[:length]


class StubHost:
    """A host whose every operation fails the test unless the test gives it one; it records calls."""

    def __init__(self, **answers: Callable[..., Any]) -> None:
        self.calls: List[tuple] = []
        self._answers: Dict[str, Callable[..., Any]] = answers

    def __getattr__(self, name: str) -> Callable[..., Any]:
        if name not in PORT_NAMES:
            raise AttributeError(name)

        def operation(*args: Any) -> Any:
            self.calls.append((name, *args))
            if name not in self._answers:
                raise AssertionError(f"the stub host was not given {name}")
            return self._answers[name](*args)

        return operation


def probe_of(**answers: Callable[..., Any]) -> tuple:
    host = StubHost(**answers)
    return Probe(ENGINE, MODULE, host), host.calls


def table_rows(header: str) -> List[List[str]]:
    """Rows of the docs/ARCHITECTURE.md table whose header starts with ``header``."""
    lines = ARCHITECTURE.read_text(encoding="utf-8").split("\n")
    start = next(i for i, line in enumerate(lines) if line.startswith(header))
    rows = []
    for line in lines[start + 2:]:
        if not line.startswith("|"):
            break
        rows.append([cell.strip().replace("`", "") for cell in line.split("|")[1:-1]])
    return rows


FS_ERRORS = [
    FsError("not-found", "réçu not found"),
    FsError("already-exists", "exists"),
    FsError("short-write", "disk full — ü", U64_MAX),
    FsError("short-write", "", 0),
    FsError("not-unicode", "名前"),
    FsError("invalid-path", "/a/../b"),
    FsError("other", "permission denied"),
]

FS_OPERATIONS: Dict[str, Callable[[Probe], Any]] = {
    "read": lambda p: p.read("/a"),
    "read_at": lambda p: p.read_at("/a", ByteWindow(1, 2)),
    "metadata": lambda p: p.metadata("/a"),
    "list_dir": lambda p: p.list_dir("/a"),
    "canonicalize": lambda p: p.canonicalize("/a"),
    "create_dir_all": lambda p: p.create_dir_all("/a", "default"),
    "create_new": lambda p: p.create_new("/a", b"\x01", "default"),
    "append": lambda p: p.append("/a", b"\x01", IfAbsent("fail")),
    "hard_link": lambda p: p.hard_link("/a", "/b"),
    "remove_file": lambda p: p.remove_file("/a"),
    "remove_dir_all": lambda p: p.remove_dir_all("/a"),
    "open_dir": lambda p: p.open_dir("/a"),
    "create_new_in": lambda p: p.create_new_in(1, "a", b"\x01", "default"),
    "remove_in": lambda p: p.remove_in(1, "a"),
    "metadata_in": lambda p: p.metadata_in(1, "a"),
    "open_dir_to_read": lambda p: p.open_dir_to_read("/a"),
    "list_dir_in": lambda p: p.list_dir_in(1, "a"),
    "read_in": lambda p: p.read_in(1, "a"),
    "append_in": lambda p: p.append_in(1, "a", b"\x01"),
    "read_at_in": lambda p: p.read_at_in(1, "a", ByteWindow(1, 2)),
    "rename_in": lambda p: p.rename_in(1, "a", "b"),
    "remove_dir_all_in": lambda p: p.remove_dir_all_in(1, "a"),
}


def core_signature(text: str) -> Tuple[List[str], List[str]]:
    """A core signature as Tables 1d and 1e write it: ``(a, b: i64) -> ret``. A parameter or
    result is an i32 unless it is marked i64."""
    match = re.fullmatch(r"\((.*)\)(?:\s*->\s*(\w+))?", text)
    if match is None:
        raise ValueError(f"not a core signature: {text}")
    params = [p.strip() for p in match.group(1).split(",") if p.strip()]
    result = match.group(2)
    return ([("i64" if p.endswith(": i64") else "i32") for p in params],
            [] if result is None else ["i64" if result == "i64" else "i32"])


def func_signature(func_type: Any) -> Tuple[List[str], List[str]]:
    return [str(t) for t in func_type.params], [str(t) for t in func_type.results]


class ImportsTest(unittest.TestCase):
    def test_imports_exactly_the_34_documented_host_operations(self) -> None:
        documented = sorted(f"{row[0]}#{row[1]}" for row in table_rows("| Import module |"))
        actual = sorted(f"{i.module}#{i.name}" for i in MODULE.imports)
        self.assertEqual(len(documented), 34)
        self.assertEqual(actual, documented)

    def test_each_import_has_its_documented_core_signature(self) -> None:
        documented = {f"{row[0]}#{row[1]}": core_signature(row[2]) for row in table_rows("| Import module |")}
        for item in MODULE.imports:
            with self.subTest(f"{item.module}#{item.name}"):
                self.assertEqual(func_signature(item.type), documented[f"{item.module}#{item.name}"])


class ExportsTest(unittest.TestCase):
    def test_exports_exactly_the_documented_names(self) -> None:
        rows = table_rows("| Export |")
        documented = sorted([row[0] for row in rows] + [row[2] for row in rows if row[2] != "none"])
        self.assertEqual(sorted(e.name for e in MODULE.exports), documented)

    def test_each_export_has_its_documented_core_signature(self) -> None:
        exports = {e.name: e.type for e in MODULE.exports}
        for name, signature, post in table_rows("| Export |"):
            with self.subTest(name):
                if signature == "memory":
                    self.assertIsInstance(exports[name], MemoryType)
                    continue
                self.assertEqual(func_signature(exports[name]), core_signature(signature))
                if post != "none":
                    self.assertEqual(func_signature(exports[post]), (["i32"], []))


class FilesystemTest(unittest.TestCase):
    def test_read_returns_the_hosts_bytes(self) -> None:
        for label, data in (("empty", b""), ("binary", b"\x00\x01\xff\n\x00"), ("16 MiB", pattern(LARGE))):
            with self.subTest(label):
                probe, calls = probe_of(read=lambda path, d=data: Ok(d))
                self.assertEqual(probe.read(NON_ASCII), Ok(data))
                self.assertEqual(calls, [("read", NON_ASCII)])

    def test_read_at_passes_the_window_unchanged(self) -> None:
        for window in (ByteWindow(0, 0), ByteWindow(U64_MAX, 0xFFFF_FFFF), ByteWindow(4096, 512)):
            with self.subTest(window):
                probe, calls = probe_of(read_at=lambda path, w: Ok("ü".encode()))
                self.assertEqual(probe.read_at("/r", window), Ok("ü".encode()))
                self.assertEqual(calls, [("read_at", "/r", window)])

    def test_metadata_returns_each_entry_kind_and_extreme_values(self) -> None:
        for metadata in (FileMetadata("file", U64_MAX, I64_MIN), FileMetadata("directory", 0, I64_MAX),
                         FileMetadata("other", 7, -1)):
            with self.subTest(metadata):
                probe, calls = probe_of(metadata=lambda path, m=metadata: Ok(m))
                self.assertEqual(probe.metadata(NON_ASCII), Ok(metadata))
                self.assertEqual(calls, [("metadata", NON_ASCII)])

    def test_list_dir_returns_the_hosts_names(self) -> None:
        for label, names in (("none", []), ("non-ASCII and empty", ["", "réçu", "日本語", "🎉"]),
                             ("10,000", [f"entry-{i}" for i in range(10_000)])):
            with self.subTest(label):
                probe, calls = probe_of(list_dir=lambda path, n=names: Ok(n))
                self.assertEqual(probe.list_dir("/d"), Ok(names))
                self.assertEqual(calls, [("list_dir", "/d")])

    def test_canonicalize_returns_the_hosts_path(self) -> None:
        for path in ("/", NON_ASCII, "/" + "x" * LARGE):
            with self.subTest(len(path)):
                probe, calls = probe_of(canonicalize=lambda p, c=path: Ok(c))
                self.assertEqual(probe.canonicalize("/c"), Ok(path))
                self.assertEqual(calls, [("canonicalize", "/c")])

    def test_create_dir_all_passes_each_access(self) -> None:
        for access in ("default", "owner-only"):
            with self.subTest(access):
                probe, calls = probe_of(create_dir_all=lambda path, a: Ok(None))
                self.assertEqual(probe.create_dir_all(NON_ASCII, access), Ok(None))
                self.assertEqual(calls, [("create_dir_all", NON_ASCII, access)])

    def test_create_new_passes_the_bytes_and_access(self) -> None:
        for label, data, access in (("empty", b"", "default"), ("16 MiB", pattern(LARGE), "owner-only")):
            with self.subTest(label):
                probe, calls = probe_of(create_new=lambda path, d, a: Ok(None))
                self.assertEqual(probe.create_new(NON_ASCII, data, access), Ok(None))
                self.assertEqual(calls, [("create_new", NON_ASCII, data, access)])

    def test_append_passes_each_if_absent_and_the_bytes(self) -> None:
        line = '{"t":"ü"}\n'.encode()
        for if_absent, data in ((IfAbsent("fail"), line), (IfAbsent("create", "default"), line),
                                (IfAbsent("create", "owner-only"), line), (IfAbsent("fail"), b"")):
            with self.subTest(if_absent=if_absent, empty=not data):
                probe, calls = probe_of(append=lambda path, d, i: Ok(None))
                self.assertEqual(probe.append("/h", data, if_absent), Ok(None))
                self.assertEqual(calls, [("append", "/h", data, if_absent)])

    def test_hard_link_passes_existing_then_new(self) -> None:
        probe, calls = probe_of(hard_link=lambda existing, new: Ok(None))
        self.assertEqual(probe.hard_link(NON_ASCII, "/new"), Ok(None))
        self.assertEqual(calls, [("hard_link", NON_ASCII, "/new")])

    def test_removals_pass_the_path(self) -> None:
        for op in ("remove_file", "remove_dir_all"):
            with self.subTest(op):
                probe, calls = probe_of(**{op: lambda path: Ok(None)})
                self.assertEqual(getattr(probe, op)(NON_ASCII), Ok(None))
                self.assertEqual(calls, [(op, NON_ASCII)])

    def test_creates_anchored_returns_the_hosts_answer(self) -> None:
        for anchored in (True, False):
            with self.subTest(anchored):
                probe, calls = probe_of(creates_anchored=lambda a=anchored: a)
                self.assertEqual(probe.creates_anchored(), anchored)
                self.assertEqual(calls, [("creates_anchored",)])

    def test_open_dir_and_open_dir_to_read_return_the_hosts_handle(self) -> None:
        for op in ("open_dir", "open_dir_to_read"):
            for handle in HANDLES:
                with self.subTest(op=op, handle=handle):
                    probe, calls = probe_of(**{op: lambda path, h=handle: Ok(h)})
                    self.assertEqual(getattr(probe, op)(NON_ASCII), Ok(handle))
                    self.assertEqual(calls, [(op, NON_ASCII)])

    def test_a_host_that_issues_handle_0_traps_the_call(self) -> None:
        for op in ("open_dir", "open_dir_to_read"):
            with self.subTest(op):
                probe, _ = probe_of(**{op: lambda path: Ok(0)})
                with self.assertRaises((Trap, WasmtimeError)):
                    getattr(probe, op)("/d")

    def test_close_dir_passes_the_handle(self) -> None:
        for handle in HANDLES:
            with self.subTest(handle):
                probe, calls = probe_of(close_dir=lambda d: None)
                probe.close_dir(handle)
                self.assertEqual(calls, [("close_dir", handle)])

    def test_create_new_in_passes_the_handle_name_bytes_and_access(self) -> None:
        for label, data, access in (("empty", b"", "default"), ("16 MiB", pattern(LARGE), "owner-only")):
            with self.subTest(label):
                probe, calls = probe_of(create_new_in=lambda d, r, b, a: Ok(None))
                self.assertEqual(probe.create_new_in(0xFFFF_FFFF, RELATIVE, data, access), Ok(None))
                self.assertEqual(calls, [("create_new_in", 0xFFFF_FFFF, RELATIVE, data, access)])

    def test_append_in_passes_the_handle_name_and_bytes(self) -> None:
        for data in (b"", '{"t":"ü"}\n'.encode()):
            with self.subTest(empty=not data):
                probe, calls = probe_of(append_in=lambda d, r, b: Ok(None))
                self.assertEqual(probe.append_in(0x8000_0000, RELATIVE, data), Ok(None))
                self.assertEqual(calls, [("append_in", 0x8000_0000, RELATIVE, data)])

    def test_remove_in_passes_the_handle_and_name(self) -> None:
        for handle in HANDLES:
            with self.subTest(handle):
                probe, calls = probe_of(remove_in=lambda d, r: Ok(None))
                self.assertEqual(probe.remove_in(handle, RELATIVE), Ok(None))
                self.assertEqual(calls, [("remove_in", handle, RELATIVE)])

    def test_metadata_in_returns_an_entry_or_a_link(self) -> None:
        for entry in (Entry(FileMetadata("file", U64_MAX, I64_MIN)), Entry(FileMetadata("directory", 0, I64_MAX)),
                      Entry(FileMetadata("other", 7, -1)), Link(I64_MIN), Link(I64_MAX)):
            with self.subTest(entry):
                probe, calls = probe_of(metadata_in=lambda d, r, e=entry: Ok(e))
                self.assertEqual(probe.metadata_in(0x8000_0000, RELATIVE), Ok(entry))
                self.assertEqual(calls, [("metadata_in", 0x8000_0000, RELATIVE)])

    def test_list_dir_in_lists_the_held_directory_or_a_name_beneath_it(self) -> None:
        names = ["", "réçu", "日本語", "🎉"]
        for relative in ("", RELATIVE):
            with self.subTest(relative):
                probe, calls = probe_of(list_dir_in=lambda d, r: Ok(names))
                self.assertEqual(probe.list_dir_in(0xFFFF_FFFF, relative), Ok(names))
                self.assertEqual(calls, [("list_dir_in", 0xFFFF_FFFF, relative)])

    def test_read_in_returns_the_hosts_bytes(self) -> None:
        for label, data in (("empty", b""), ("16 MiB", pattern(LARGE))):
            with self.subTest(label):
                probe, calls = probe_of(read_in=lambda d, r, b=data: Ok(b))
                self.assertEqual(probe.read_in(1, RELATIVE), Ok(data))
                self.assertEqual(calls, [("read_in", 1, RELATIVE)])

    def test_read_at_in_passes_the_handle_name_and_window_unchanged(self) -> None:
        for window in (ByteWindow(0, 0), ByteWindow(U64_MAX, 0xFFFF_FFFF), ByteWindow(4096, 512)):
            with self.subTest(window):
                probe, calls = probe_of(read_at_in=lambda d, r, w: Ok("ü".encode()))
                self.assertEqual(probe.read_at_in(0x8000_0000, RELATIVE, window), Ok("ü".encode()))
                self.assertEqual(calls, [("read_at_in", 0x8000_0000, RELATIVE, window)])

    def test_read_at_in_returns_the_hosts_bytes(self) -> None:
        for label, data in (("empty", b""), ("16 MiB", pattern(LARGE))):
            with self.subTest(label):
                probe, _ = probe_of(read_at_in=lambda d, r, w, b=data: Ok(b))
                self.assertEqual(probe.read_at_in(1, RELATIVE, ByteWindow(0, 0xFFFF_FFFF)), Ok(data))

    def test_rename_in_passes_the_handle_then_from_then_to(self) -> None:
        for handle in HANDLES:
            with self.subTest(handle):
                probe, calls = probe_of(rename_in=lambda d, f, t: Ok(None))
                self.assertEqual(probe.rename_in(handle, RELATIVE, ".retention-é"), Ok(None))
                self.assertEqual(calls, [("rename_in", handle, RELATIVE, ".retention-é")])

    def test_remove_dir_all_in_passes_the_handle_and_name(self) -> None:
        for handle in HANDLES:
            with self.subTest(handle):
                probe, calls = probe_of(remove_dir_all_in=lambda d, r: Ok(None))
                self.assertEqual(probe.remove_dir_all_in(handle, RELATIVE), Ok(None))
                self.assertEqual(calls, [("remove_dir_all_in", handle, RELATIVE)])

    def test_the_capability_queries_return_the_hosts_answer(self) -> None:
        for op in ("supports_rename_in", "supports_remove_dir_all_in"):
            for answer in (True, False):
                with self.subTest(op=op, answer=answer):
                    probe, calls = probe_of(**{op: lambda a=answer: a})
                    self.assertEqual(getattr(probe, op)(), answer)
                    self.assertEqual(calls, [(op,)])

    def test_every_operation_returns_every_error_kind(self) -> None:
        for op, call in FS_OPERATIONS.items():
            for error in FS_ERRORS:
                with self.subTest(op=op, error=error.tag, written=error.written):
                    probe, _ = probe_of(**{op: lambda *args, e=error: Err(e)})
                    self.assertEqual(call(probe), Err(error))


class PlaceReceiptTest(unittest.TestCase):
    def test_a_run_that_is_not_a_run_id_is_refused_with_no_call_to_the_host(self) -> None:
        # A run id is a ULID: 26 characters of Crockford base32, the first at most 7. The stub
        # host fails any call it was not given, so a refusal that reached it would fail here.
        for run in ("../../etc/x", "01ARZ3NDEKTSV4RRFFQ69G5F/V", "", "01ARZ3NDEKTSV4RRFFQ69G5FA",
                    "01ARZ3NDEKTSV4RRFFQ69G5FAVX", "01arz3ndektsv4rrffq69g5fav", "01ARZ3NDEKTSV4RRFFQ69G5FAU",
                    "81ARZ3NDEKTSV4RRFFQ69G5FAV", "01ARZ3NDEKTSV4RRFFQ69G5FA\0"):
            with self.subTest(run):
                probe, calls = probe_of()
                placed = probe.place_receipt(run)
                self.assertIsInstance(placed, Err)
                self.assertIn("not a run id", placed.error)
                self.assertEqual(calls, [])


class RetainTest(unittest.TestCase):
    def test_a_keep_of_0_is_refused_with_no_call_to_the_host(self) -> None:
        probe, calls = probe_of()
        self.assertEqual(probe.retain("tool", 0, False), Err("keep is at least 1"))
        self.assertEqual(calls, [])


class StreamsTest(unittest.TestCase):
    def test_write_passes_the_stream_and_bytes(self) -> None:
        for stream, data in (("stdout", b""), ("stderr", '{"msg":"ü"}\n'.encode()), ("stdout", pattern(LARGE))):
            with self.subTest(stream=stream, size=len(data)):
                probe, calls = probe_of(write=lambda s, d: Ok(None))
                self.assertEqual(probe.write(stream, data), Ok(None))
                self.assertEqual(calls, [("write", stream, data)])

    def test_a_refused_write_is_a_stream_error_naming_the_stream(self) -> None:
        for stream in ("stdout", "stderr"):
            with self.subTest(stream):
                probe, _ = probe_of(write=lambda s, d: Err("broken pipe — ü"))
                self.assertEqual(probe.write(stream, b"x"), Err(StreamError(stream, "broken pipe — ü")))


class ClockTest(unittest.TestCase):
    def test_wall_returns_the_hosts_reading(self) -> None:
        for millis in (0, 1_764_547_200_000, -1, I64_MIN, I64_MAX):
            with self.subTest(millis):
                probe, _ = probe_of(wall=lambda m=millis: m)
                self.assertEqual(probe.wall(), millis)

    def test_monotonic_returns_the_hosts_reading(self) -> None:
        for nanos in (0, 123_456_789, U64_MAX):
            with self.subTest(nanos):
                probe, _ = probe_of(monotonic=lambda n=nanos: n)
                self.assertEqual(probe.monotonic(), nanos)

    def test_a_clock_that_raises_fails_the_call_with_its_error(self) -> None:
        def broken() -> int:
            raise RuntimeError("clock unavailable")

        probe, _ = probe_of(wall=broken)
        with self.assertRaisesRegex(Exception, "clock unavailable"):
            probe.wall()


class EnvironmentTest(unittest.TestCase):
    def test_var_returns_set_empty_and_unset(self) -> None:
        for value in ("value — ü", "", None):
            with self.subTest(value):
                probe, calls = probe_of(var=lambda name, v=value: Ok(v))
                self.assertEqual(probe.var("PARLEY_VOUS_ü"), Ok(value))
                self.assertEqual(calls, [("var", "PARLEY_VOUS_ü")])

    def test_current_dir_returns_the_hosts_directory(self) -> None:
        probe, _ = probe_of(current_dir=lambda: Ok(NON_ASCII))
        self.assertEqual(probe.current_dir(), Ok(NON_ASCII))

    def test_home_dir_returns_some_or_none(self) -> None:
        for home in ("/home/ü", None):
            with self.subTest(home):
                probe, _ = probe_of(home_dir=lambda h=home: Ok(h))
                self.assertEqual(probe.home_dir(), Ok(home))

    def test_every_operation_returns_every_error_kind(self) -> None:
        for error in (EnvError("not-unicode", "名前 is not UTF-8"), EnvError("unavailable", "")):
            with self.subTest(error.kind):
                fail = lambda *args, e=error: Err(e)  # noqa: E731
                probe, _ = probe_of(var=fail, current_dir=fail, home_dir=fail)
                self.assertEqual([probe.var("X"), probe.current_dir(), probe.home_dir()], [Err(error)] * 3)


class RandomnessTest(unittest.TestCase):
    def test_fill_returns_the_hosts_bytes(self) -> None:
        for length in (0, 32, 1 << 20):
            with self.subTest(length):
                data = pattern(length)
                probe, calls = probe_of(fill=lambda n, d=data: d)
                self.assertEqual(probe.fill(length), data)
                self.assertEqual(calls, [("fill", length)])

    def test_a_host_that_returns_the_wrong_length_traps(self) -> None:
        probe, _ = probe_of(fill=lambda n: b"\x00" * 3)
        with self.assertRaises((Trap, WasmtimeError)):
            probe.fill(4)


if __name__ == "__main__":
    unittest.main()
