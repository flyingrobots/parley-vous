"""Canonical ABI lowering/lifting and wasmtime linker bindings for ``wit/parley-vous.wit``.

Every WIT enum or variant code crossing the boundary is bounds-checked via ``_case`` so negative
or out-of-range signed ``i32`` values passed by wasmtime-py never index Python tuples silently
(flyingrobots/parley-vous#473).
"""

from __future__ import annotations

import struct
from typing import Any, Callable, List, Optional, Tuple

from .ports import (
    ACCESSES,
    ENTRY_KINDS,
    ENTRY_METADATA_TAGS,
    ENV_ERROR_KINDS,
    FS_ERROR_TAGS,
    STREAM_NAMES,
    ByteWindow,
    Entry,
    EntryMetadata,
    EnvError,
    Err,
    FileMetadata,
    FsError,
    IfAbsent,
    Link,
    Ok,
    Ports,
)

PREFIX = "parley-vous:core/"


class MissingCapabilityError(RuntimeError):
    """Raised when a required host capability (such as the wasmtime runtime) is unavailable."""


def _require_wasmtime() -> Any:
    try:
        import wasmtime
    except ImportError as exc:
        raise MissingCapabilityError(
            "the wasmtime runtime is required to run the Parley-vous core; install 'wasmtime'"
        ) from exc
    return wasmtime


def create_engine() -> Any:
    """Create a wasmtime Engine safe on Apple's Python 3.9 (Mach ports disabled)."""
    wt = _require_wasmtime()
    config = wt.Config()
    config.macos_use_mach_ports = False
    return wt.Engine(config)


def _u32(value: int) -> int:
    return value & 0xFFFF_FFFF


def _i32(value: int) -> int:
    value &= 0xFFFF_FFFF
    return value - (1 << 32) if value >= 1 << 31 else value


def _i64(value: int) -> int:
    value &= (1 << 64) - 1
    return value - (1 << 64) if value >= 1 << 63 else value


def _unsigned(value: int, bits: int, what: str) -> int:
    """Refuse a value before lowering if it is not an exact unsigned integer of ``bits`` width."""
    if isinstance(value, bool) or not isinstance(value, int) or not 0 <= value < (1 << bits):
        raise ValueError(f"{value!r} is not a u{bits} {what}")
    return value


def _handle_bits(dir_: int) -> int:
    """A directory handle as lowered to the guest: an exact u32."""
    return _unsigned(dir_, 32, "directory handle")


def _case(cases: Tuple[str, ...], index: int, what: str) -> str:
    """A WIT enum or variant code, refused if it is not a valid index into ``cases``."""
    if isinstance(index, bool) or not isinstance(index, int) or not 0 <= index < len(cases):
        article = "an" if what[:1] in "aeiou" else "a"
        raise ValueError(f"{index!r} is not {article} {what} code")
    return cases[index]


def _if_absent(tag: int, payload: int) -> IfAbsent:
    if isinstance(tag, bool) or not isinstance(tag, int):
        raise ValueError(f"{tag!r} is not an if-absent code")
    if tag == 0:
        return IfAbsent("fail")
    if tag == 1:
        return IfAbsent("create", _case(ACCESSES, payload, "access"))
    raise ValueError(f"{tag} is not an if-absent code")


class GuestMemory:
    """Linear memory and ``cabi_realloc`` access for one core WebAssembly instance."""

    def __init__(
        self,
        read: Callable[[int, int], bytes],
        write: Callable[[int, bytes], None],
        realloc: Callable[[int, int], int],
    ) -> None:
        self._read = read
        self._write = write
        self._realloc = realloc

    def alloc(self, size: int, align: int) -> int:
        return _u32(self._realloc(align, size))

    def write(self, at: int, data: bytes) -> None:
        self._write(at, data)

    def read(self, at: int, length: int) -> bytes:
        return self._read(at, length)

    def u8(self, at: int) -> int:
        return self.read(at, 1)[0]

    def put_bytes(self, data: bytes) -> Tuple[int, int]:
        ptr = self.alloc(len(data), 1)
        if data:
            self.write(ptr, data)
        return ptr, len(data)

    def put_string(self, text: str) -> Tuple[int, int]:
        return self.put_bytes(text.encode("utf-8"))

    def put_string_list(self, items: List[str]) -> Tuple[int, int]:
        ptr = self.alloc(len(items) * 8, 4)
        for i, item in enumerate(items):
            self.set_pair(ptr + i * 8, self.put_string(item))
        return ptr, len(items)

    def set_pair(self, at: int, pair: Tuple[int, int]) -> None:
        self.write(at, struct.pack("<II", *pair))

    def bytes_at(self, at: int) -> bytes:
        ptr, length = struct.unpack("<II", self.read(at, 8))
        return self.read(ptr, length)

    def string_at(self, at: int) -> str:
        return self.bytes_at(at).decode("utf-8", errors="strict")


def _lower_fs(mem: GuestMemory, ret: int, result: Any, lower_ok: Callable[[int, Any], None]) -> None:
    if isinstance(result, Ok):
        mem.write(ret, b"\x00")
        lower_ok(ret + 8, result.value)
        return
    err: FsError = result.error
    message = mem.put_string(err.message)
    mem.write(ret, b"\x01" + b"\x00" * 7)
    mem.write(ret + 8, struct.pack("<B7xQII", FS_ERROR_TAGS.index(err.tag), err.written or 0, *message))


def _lower_env(mem: GuestMemory, ret: int, result: Any, lower_ok: Callable[[int, Any], None]) -> None:
    if isinstance(result, Ok):
        mem.write(ret, b"\x00")
        lower_ok(ret + 4, result.value)
        return
    err: EnvError = result.error
    message = mem.put_string(err.message)
    mem.write(ret, struct.pack("<B3xB3xII", 1, ENV_ERROR_KINDS.index(err.kind), *message))


def _lower_option_string(mem: GuestMemory, at: int, value: Optional[str]) -> None:
    if value is None:
        mem.write(at, b"\x00")
        return
    pair = mem.put_string(value)
    mem.write(at, b"\x01")
    mem.set_pair(at + 4, pair)


def _lower_metadata(mem: GuestMemory, at: int, ok: FileMetadata) -> None:
    mem.write(at, struct.pack("<B7xQq", ENTRY_KINDS.index(ok.kind), ok.len, ok.modified))


def _lower_entry_metadata(mem: GuestMemory, at: int, ok: EntryMetadata) -> None:
    if isinstance(ok, Entry):
        mem.write(at, bytes([ENTRY_METADATA_TAGS.index("entry")]))
        _lower_metadata(mem, at + 8, ok.metadata)
    else:
        assert isinstance(ok, Link)
        mem.write(at, bytes([ENTRY_METADATA_TAGS.index("link")]))
        mem.write(at + 8, struct.pack("<q", ok.modified))


def _lower_handle(mem: GuestMemory, at: int, dir_: int) -> None:
    mem.write(at, struct.pack("<I", _handle_bits(dir_)))


def _lower_string_error_result(mem: GuestMemory, ret: int, result: Any) -> None:
    if isinstance(result, Ok):
        mem.write(ret, b"\x00")
        return
    message = mem.put_string(result.error)
    mem.write(ret, b"\x01\x00\x00\x00")
    mem.set_pair(ret + 4, message)


def define_imports(linker: Any, mem: GuestMemory, ports: Ports) -> None:
    """Register all 33 WIT port imports and callback invocation on ``linker``."""
    wt = _require_wasmtime()
    i32, i64 = wt.ValType.i32(), wt.ValType.i64()

    def define(interface: str, name: str, params: list, results: list, fn: Callable[..., Any]) -> None:
        linker.define_func(PREFIX + interface, name, wt.FuncType(params, results), fn)

    def text(ptr: int, length: int) -> str:
        return mem.read(_u32(ptr), _u32(length)).decode("utf-8", errors="strict")

    def raw(ptr: int, length: int) -> bytes:
        return mem.read(_u32(ptr), _u32(length))

    def fs_done(ret: int, result: Any) -> None:
        _lower_fs(mem, _u32(ret), result, lambda at, ok: None)

    def fs_bytes(ret: int, result: Any) -> None:
        _lower_fs(mem, _u32(ret), result, lambda at, ok: mem.set_pair(at, mem.put_bytes(ok)))

    def fs_handle(ret: int, result: Any) -> None:
        _lower_fs(mem, _u32(ret), result, lambda at, ok: _lower_handle(mem, at, ok))

    def invoke(slot: int, ptr: int, length: int, ret: int) -> None:
        hook = getattr(ports, "invoke_callback", None)
        reply = hook(_u32(slot), raw(ptr, length)) if hook is not None else b""
        mem.set_pair(_u32(ret), mem.put_bytes(reply))

    fs = "filesystem"
    define(fs, "read", [i32, i32, i32], [], lambda p, n, ret: fs_bytes(ret, ports.read(text(p, n))))
    define(fs, "read-at", [i32, i32, i64, i32, i32], [], lambda p, n, offset, max_len, ret: fs_bytes(
        ret, ports.read_at(text(p, n), ByteWindow(offset & ((1 << 64) - 1), _u32(max_len)))))
    define(fs, "metadata", [i32, i32, i32], [], lambda p, n, ret: _lower_fs(
        mem, _u32(ret), ports.metadata(text(p, n)), lambda at, ok: _lower_metadata(mem, at, ok)))
    define(fs, "list-dir", [i32, i32, i32], [], lambda p, n, ret: _lower_fs(
        mem, _u32(ret), ports.list_dir(text(p, n)), lambda at, ok: mem.set_pair(at, mem.put_string_list(ok))))
    define(fs, "canonicalize", [i32, i32, i32], [], lambda p, n, ret: _lower_fs(
        mem, _u32(ret), ports.canonicalize(text(p, n)), lambda at, ok: mem.set_pair(at, mem.put_string(ok))))
    define(fs, "create-dir-all", [i32, i32, i32, i32], [], lambda p, n, access, ret: fs_done(
        ret, ports.create_dir_all(text(p, n), _case(ACCESSES, access, "access"))))
    define(fs, "create-new", [i32] * 6, [], lambda p, n, bp, bn, access, ret: fs_done(
        ret, ports.create_new(text(p, n), raw(bp, bn), _case(ACCESSES, access, "access"))))
    define(fs, "append", [i32] * 7, [], lambda p, n, bp, bn, tag, payload, ret: fs_done(
        ret, ports.append(text(p, n), raw(bp, bn), _if_absent(tag, payload))))
    define(fs, "hard-link", [i32] * 5, [], lambda ep, en, np, nn, ret: fs_done(
        ret, ports.hard_link(text(ep, en), text(np, nn))))
    define(fs, "remove-file", [i32] * 3, [], lambda p, n, ret: fs_done(ret, ports.remove_file(text(p, n))))
    define(fs, "remove-dir-all", [i32] * 3, [], lambda p, n, ret: fs_done(ret, ports.remove_dir_all(text(p, n))))
    define("streams", "write", [i32] * 4, [], lambda stream, bp, bn, ret: _lower_string_error_result(
        mem, _u32(ret), ports.write(_case(STREAM_NAMES, stream, "stream"), raw(bp, bn))))
    define("clock", "wall", [], [i64], lambda: _i64(ports.wall()))
    define("clock", "monotonic", [], [i64], lambda: _i64(ports.monotonic()))
    define("environment", "var", [i32] * 3, [], lambda p, n, ret: _lower_env(
        mem, _u32(ret), ports.var(text(p, n)), lambda at, ok: _lower_option_string(mem, at, ok)))
    define("environment", "current-dir", [i32], [], lambda ret: _lower_env(
        mem, _u32(ret), ports.current_dir(), lambda at, ok: mem.set_pair(at, mem.put_string(ok))))
    define("environment", "home-dir", [i32], [], lambda ret: _lower_env(
        mem, _u32(ret), ports.home_dir(), lambda at, ok: _lower_option_string(mem, at, ok)))
    define("callbacks", "invoke", [i32, i32, i32, i32], [], invoke)
    define("randomness", "fill", [i32, i32], [], lambda length, ret: mem.set_pair(
        _u32(ret), mem.put_bytes(ports.fill(_u32(length)))))
    define(fs, "creates-anchored", [], [i32], lambda: 1 if ports.creates_anchored() else 0)
    define(fs, "open-dir", [i32] * 3, [], lambda p, n, ret: fs_handle(ret, ports.open_dir(text(p, n))))
    define(fs, "close-dir", [i32], [], lambda dir_: ports.close_dir(_u32(dir_)))
    define(fs, "create-new-in", [i32] * 7, [], lambda dir_, p, n, bp, bn, access, ret: fs_done(
        ret, ports.create_new_in(_u32(dir_), text(p, n), raw(bp, bn), _case(ACCESSES, access, "access"))))
    define(fs, "remove-in", [i32] * 4, [], lambda dir_, p, n, ret: fs_done(
        ret, ports.remove_in(_u32(dir_), text(p, n))))
    define(fs, "metadata-in", [i32] * 4, [], lambda dir_, p, n, ret: _lower_fs(
        mem, _u32(ret), ports.metadata_in(_u32(dir_), text(p, n)), lambda at, ok: _lower_entry_metadata(mem, at, ok)))
    define(fs, "open-dir-to-read", [i32] * 3, [], lambda p, n, ret: fs_handle(ret, ports.open_dir_to_read(text(p, n))))
    define(fs, "list-dir-in", [i32] * 4, [], lambda dir_, p, n, ret: _lower_fs(
        mem, _u32(ret), ports.list_dir_in(_u32(dir_), text(p, n)),
        lambda at, ok: mem.set_pair(at, mem.put_string_list(ok))))
    define(fs, "read-in", [i32] * 4, [], lambda dir_, p, n, ret: fs_bytes(ret, ports.read_in(_u32(dir_), text(p, n))))
    define(fs, "append-in", [i32] * 6, [], lambda dir_, p, n, bp, bn, ret: fs_done(
        ret, ports.append_in(_u32(dir_), text(p, n), raw(bp, bn))))
    define(fs, "read-at-in", [i32, i32, i32, i64, i32, i32], [], lambda dir_, p, n, offset, max_len, ret: fs_bytes(
        ret, ports.read_at_in(_u32(dir_), text(p, n), ByteWindow(offset & ((1 << 64) - 1), _u32(max_len)))))
    define(fs, "rename-in", [i32] * 6, [], lambda dir_, fp, fn, tp, tn, ret: fs_done(
        ret, ports.rename_in(_u32(dir_), text(fp, fn), text(tp, tn))))
    define(fs, "remove-dir-all-in", [i32] * 4, [], lambda dir_, p, n, ret: fs_done(
        ret, ports.remove_dir_all_in(_u32(dir_), text(p, n))))
    define(fs, "supports-rename-in", [], [i32], lambda: 1 if ports.supports_rename_in() else 0)
    define(fs, "supports-remove-dir-all-in", [], [i32], lambda: 1 if ports.supports_remove_dir_all_in() else 0)
