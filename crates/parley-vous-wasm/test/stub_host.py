"""A wasmtime host for the core module built from wit/parley-vous.wit, for tests.

It provides the 33 port imports from a ``Ports`` object, calls the probe and conformance
exports, and lifts and lowers the canonical ABI by hand, as an adapter does
(flyingrobots/parley-vous#249). Its layouts and codes are Table 1f's and Table 1g's in
docs/ARCHITECTURE.md. Three checks hold them: test_layout.py compares each lowering and lifting
with byte images transcribed from those tables; the conformance exports compare what crosses with
values fixed in the core by name; and the probe round trips check transport and ownership. A
round trip alone cannot catch a wrong code or two swapped fields, because the same wrong table
lowers and lifts.
"""

from __future__ import annotations

import struct
from dataclasses import dataclass
from typing import Any, Callable, List, Optional, Tuple, Union

from wasmtime import Config, Engine, FuncType, Instance, Linker, Memory, Module, Store, ValType

PREFIX = "parley-vous:core/"

# Integer codes: a case's position in its WIT enum or variant.
FS_ERROR_TAGS = ("not-found", "already-exists", "short-write", "not-unicode", "invalid-path", "other")
ENV_ERROR_KINDS = ("not-unicode", "unavailable")
STREAM_NAMES = ("stdout", "stderr")
ACCESSES = ("default", "owner-only")
ENTRY_KINDS = ("file", "directory", "other")
ENTRY_METADATA_TAGS = ("entry", "link")


@dataclass(frozen=True)
class Ok:
    value: Any


@dataclass(frozen=True)
class Err:
    error: Any


@dataclass(frozen=True)
class FsError:
    tag: str
    message: str
    written: Optional[int] = None  # short-write only


@dataclass(frozen=True)
class EnvError:
    kind: str
    message: str


@dataclass(frozen=True)
class StreamError:
    stream: str
    message: str


@dataclass(frozen=True)
class FileMetadata:
    kind: str
    len: int
    modified: int


@dataclass(frozen=True)
class Entry:
    """``entry-metadata``'s ``entry``: what ``metadata-in`` found, when it is not a link."""

    metadata: FileMetadata


@dataclass(frozen=True)
class Link:
    """``entry-metadata``'s ``link``: a symbolic link itself, made at ``modified``."""

    modified: int


EntryMetadata = Union[Entry, Link]


@dataclass(frozen=True)
class Placed:
    """What the probe's ``place-receipt`` returns."""

    path: str
    anchored: bool


@dataclass(frozen=True)
class ByteWindow:
    offset: int
    max_len: int


@dataclass(frozen=True)
class IfAbsent:
    tag: str  # "fail" or "create"
    access: Optional[str] = None  # create only


def engine() -> Engine:
    """An engine that runs on Apple's Python 3.9 too: Mach ports kill it on the first call."""
    config = Config()
    config.macos_use_mach_ports = False
    return Engine(config)


def _u32(value: int) -> int:
    return value & 0xFFFF_FFFF


def _i32(value: int) -> int:
    value &= 0xFFFF_FFFF
    return value - (1 << 32) if value >= 1 << 31 else value


def _i64(value: int) -> int:
    value &= (1 << 64) - 1
    return value - (1 << 64) if value >= 1 << 63 else value


class GuestMemory:
    """The module's memory and allocator, reached through three functions.

    ``read(at, length)`` and ``write(at, data)`` access the memory; ``realloc(align, size)`` is
    ``cabi_realloc(0, 0, align, size)``, which returns a non-null pointer even for size 0.
    """

    def __init__(self, read: Callable[[int, int], bytes], write: Callable[[int, bytes], None],
                 realloc: Callable[[int, int], int]) -> None:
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


# result<T, fs-error>: 32 bytes, align 8. Discriminant at 0; the ok payload at 8; the error's
# kind code at 8, short-write's u64 at 16 and the message's pointer and length at 24 and 28.
def _lower_fs(mem: GuestMemory, ret: int, result: Any, lower_ok: Callable[[int, Any], None]) -> None:
    if isinstance(result, Ok):
        mem.write(ret, b"\x00")
        lower_ok(ret + 8, result.value)
        return
    err: FsError = result.error
    message = mem.put_string(err.message)
    mem.write(ret, b"\x01" + b"\x00" * 7)
    mem.write(ret + 8, struct.pack("<B7xQII", FS_ERROR_TAGS.index(err.tag), err.written or 0, *message))


def _lift_fs(mem: GuestMemory, ret: int, lift_ok: Callable[[int], Any]) -> Any:
    if mem.u8(ret) == 0:
        return Ok(lift_ok(ret + 8))
    tag = _case(FS_ERROR_TAGS, mem.u8(ret + 8), "fs-error")
    (written,) = struct.unpack("<Q", mem.read(ret + 16, 8))
    return Err(FsError(tag, mem.string_at(ret + 24), written if tag == "short-write" else None))


# result<T, env-error>: align 4. Discriminant at 0; the ok payload at 4; the error's kind code
# at 4 and its message at 8.
def _lower_env(mem: GuestMemory, ret: int, result: Any, lower_ok: Callable[[int, Any], None]) -> None:
    if isinstance(result, Ok):
        mem.write(ret, b"\x00")
        lower_ok(ret + 4, result.value)
        return
    err: EnvError = result.error
    message = mem.put_string(err.message)
    mem.write(ret, struct.pack("<B3xB3xII", 1, ENV_ERROR_KINDS.index(err.kind), *message))


def _lift_env(mem: GuestMemory, ret: int, lift_ok: Callable[[int], Any]) -> Any:
    if mem.u8(ret) == 0:
        return Ok(lift_ok(ret + 4))
    return Err(EnvError(_case(ENV_ERROR_KINDS, mem.u8(ret + 4), "env-error"), mem.string_at(ret + 8)))


# option<string>: discriminant at 0, the string at 4.
def _lower_option_string(mem: GuestMemory, at: int, value: Optional[str]) -> None:
    if value is None:
        mem.write(at, b"\x00")
        return
    pair = mem.put_string(value)
    mem.write(at, b"\x01")
    mem.set_pair(at + 4, pair)


def _lift_option_string(mem: GuestMemory, at: int) -> Optional[str]:
    return None if mem.u8(at) == 0 else mem.string_at(at + 4)


def _lower_metadata(mem: GuestMemory, at: int, ok: FileMetadata) -> None:
    mem.write(at, struct.pack("<B7xQq", ENTRY_KINDS.index(ok.kind), ok.len, ok.modified))


# entry-metadata, inside a result<entry-metadata, fs-error>'s ok at 8: its case at 0, ``entry``'s
# file-metadata at 8 and ``link``'s s64 at 8.
def _lower_entry_metadata(mem: GuestMemory, at: int, ok: EntryMetadata) -> None:
    if isinstance(ok, Entry):
        mem.write(at, bytes([ENTRY_METADATA_TAGS.index("entry")]))
        _lower_metadata(mem, at + 8, ok.metadata)
    else:
        mem.write(at, bytes([ENTRY_METADATA_TAGS.index("link")]))
        mem.write(at + 8, struct.pack("<q", ok.modified))


def _lift_entry_metadata(mem: GuestMemory, at: int) -> EntryMetadata:
    if _case(ENTRY_METADATA_TAGS, mem.u8(at), "entry-metadata") == "entry":
        return Entry(_lift_metadata(mem, at + 8))
    (modified,) = struct.unpack("<q", mem.read(at + 8, 8))
    return Link(modified)


def _handle_bits(dir_: int) -> int:
    """A handle as the host lowers it: a u32, refused before it is lowered if it is not one."""
    if not isinstance(dir_, int) or isinstance(dir_, bool) or not 0 <= dir_ <= 0xFFFF_FFFF:
        raise ValueError(f"{dir_!r} is not a u32 directory handle")
    return dir_


# dir-handle, inside a result<dir-handle, fs-error>'s ok at 8: a u32.
def _lower_handle(mem: GuestMemory, at: int, dir_: int) -> None:
    mem.write(at, struct.pack("<I", _handle_bits(dir_)))


def _lift_handle(mem: GuestMemory, at: int) -> int:
    (dir_,) = struct.unpack("<I", mem.read(at, 4))
    return dir_


# result<placed, string>: discriminant at 0; ok's path at 4 and anchored at 12; err's string at 4.
def _lift_placed_result(mem: GuestMemory, ret: int) -> Any:
    if mem.u8(ret) == 0:
        return Ok(Placed(mem.string_at(ret + 4), mem.u8(ret + 12) != 0))
    return Err(mem.string_at(ret + 4))


# result<string, string>: discriminant at 0; ok's string and err's at 4.
def _lift_string_result(mem: GuestMemory, ret: int) -> Any:
    text = mem.string_at(ret + 4)
    return Ok(text) if mem.u8(ret) == 0 else Err(text)


# result<_, string>: discriminant at 0, the message at 4.
def _lower_string_error_result(mem: GuestMemory, ret: int, result: Any) -> None:
    if isinstance(result, Ok):
        mem.write(ret, b"\x00")
        return
    message = mem.put_string(result.error)
    mem.write(ret, b"\x01\x00\x00\x00")
    mem.set_pair(ret + 4, message)


# result<_, stream-error>: discriminant at 0, the stream's code at 4, the message at 8.
def _lift_stream_result(mem: GuestMemory, ret: int) -> Any:
    if mem.u8(ret) == 0:
        return Ok(None)
    return Err(StreamError(_case(STREAM_NAMES, mem.u8(ret + 4), "stream"), mem.string_at(ret + 8)))


def _lift_metadata(mem: GuestMemory, at: int) -> FileMetadata:
    kind, length, modified = struct.unpack("<B7xQq", mem.read(at, 24))
    return FileMetadata(_case(ENTRY_KINDS, kind, "entry-kind"), length, modified)


def _lift_string_list(mem: GuestMemory, at: int) -> List[str]:
    ptr, count = struct.unpack("<II", mem.read(at, 8))
    return [mem.string_at(ptr + i * 8) for i in range(count)]


def _case(cases: Tuple[str, ...], index: int, what: str) -> str:
    """A WIT enum or variant code, refused if it is not a valid index into ``cases``."""
    if isinstance(index, bool) or not isinstance(index, int) or not 0 <= index < len(cases):
        article = "an" if what[:1] in "aeiou" else "a"
        raise ValueError(f"{index!r} is not {article} {what} code")
    return cases[index]


def _if_absent(tag: int, payload: int) -> IfAbsent:
    if tag == 0:
        return IfAbsent("fail")
    if tag == 1:
        return IfAbsent("create", _case(ACCESSES, payload, "access"))
    raise ValueError(f"{tag} is not an if-absent code")


def _define_imports(linker: Linker, mem: GuestMemory, ports: Any) -> None:
    i32, i64 = ValType.i32(), ValType.i64()

    def define(interface: str, name: str, params: list, results: list, fn: Callable[..., Any]) -> None:
        linker.define_func(PREFIX + interface, name, FuncType(params, results), fn)

    def text(ptr: int, length: int) -> str:
        return mem.read(_u32(ptr), _u32(length)).decode("utf-8", errors="strict")

    def raw(ptr: int, length: int) -> bytes:
        return mem.read(_u32(ptr), _u32(length))

    def fs_done(ret: int, result: Any) -> None:
        _lower_fs(mem, _u32(ret), result, lambda at, ok: None)

    def fs_bytes(ret: int, result: Any) -> None:
        _lower_fs(mem, _u32(ret), result, lambda at, ok: mem.set_pair(at, mem.put_bytes(ok)))

    def metadata(p: int, n: int, ret: int) -> None:
        _lower_fs(mem, _u32(ret), ports.metadata(text(p, n)), lambda at, ok: _lower_metadata(mem, at, ok))

    def write(stream: int, bp: int, bn: int, ret: int) -> None:
        _lower_string_error_result(mem, _u32(ret), ports.write(_case(STREAM_NAMES, stream, "stream"), raw(bp, bn)))

    fs = "filesystem"
    define(fs, "read", [i32, i32, i32], [], lambda p, n, ret: fs_bytes(ret, ports.read(text(p, n))))
    define(fs, "read-at", [i32, i32, i64, i32, i32], [], lambda p, n, offset, max_len, ret: fs_bytes(
        ret, ports.read_at(text(p, n), ByteWindow(offset & ((1 << 64) - 1), _u32(max_len)))))
    define(fs, "metadata", [i32, i32, i32], [], metadata)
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
    define("streams", "write", [i32] * 4, [], write)
    define("clock", "wall", [], [i64], lambda: _i64(ports.wall()))
    define("clock", "monotonic", [], [i64], lambda: _i64(ports.monotonic()))
    define("environment", "var", [i32] * 3, [], lambda p, n, ret: _lower_env(
        mem, _u32(ret), ports.var(text(p, n)), lambda at, ok: _lower_option_string(mem, at, ok)))
    define("environment", "current-dir", [i32], [], lambda ret: _lower_env(
        mem, _u32(ret), ports.current_dir(), lambda at, ok: mem.set_pair(at, mem.put_string(ok))))
    define("environment", "home-dir", [i32], [], lambda ret: _lower_env(
        mem, _u32(ret), ports.home_dir(), lambda at, ok: _lower_option_string(mem, at, ok)))
    def invoke(slot: int, ptr: int, length: int, ret: int) -> None:
        hook = getattr(ports, "invoke_callback", None)
        reply = hook(_u32(slot), raw(ptr, length)) if hook is not None else b""
        mem.set_pair(_u32(ret), mem.put_bytes(reply))

    define("callbacks", "invoke", [i32, i32, i32, i32], [], invoke)
    define("randomness", "fill", [i32, i32], [], lambda length, ret: mem.set_pair(
        _u32(ret), mem.put_bytes(ports.fill(_u32(length)))))
    _define_directory_imports(define, mem, ports, text, raw)


def _define_directory_imports(define: Callable[..., None], mem: GuestMemory, ports: Any,
                              text: Callable[[int, int], str], raw: Callable[[int, int], bytes]) -> None:
    """The filesystem port's directory-handle imports (Table 1d, from ``creates-anchored`` on)."""
    i32 = ValType.i32()
    fs = "filesystem"

    def fs_done(ret: int, result: Any) -> None:
        _lower_fs(mem, _u32(ret), result, lambda at, ok: None)

    def fs_handle(ret: int, result: Any) -> None:
        _lower_fs(mem, _u32(ret), result, lambda at, ok: _lower_handle(mem, at, ok))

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
    define(fs, "read-in", [i32] * 4, [], lambda dir_, p, n, ret: _lower_fs(
        mem, _u32(ret), ports.read_in(_u32(dir_), text(p, n)), lambda at, ok: mem.set_pair(at, mem.put_bytes(ok))))
    define(fs, "append-in", [i32] * 6, [], lambda dir_, p, n, bp, bn, ret: fs_done(
        ret, ports.append_in(_u32(dir_), text(p, n), raw(bp, bn))))
    define(fs, "read-at-in", [i32, i32, i32, ValType.i64(), i32, i32], [],
           lambda dir_, p, n, offset, max_len, ret: _lower_fs(
               mem, _u32(ret), ports.read_at_in(_u32(dir_), text(p, n),
                                                ByteWindow(offset & ((1 << 64) - 1), _u32(max_len))),
               lambda at, ok: mem.set_pair(at, mem.put_bytes(ok))))
    define(fs, "rename-in", [i32] * 6, [], lambda dir_, fp, fn, tp, tn, ret: fs_done(
        ret, ports.rename_in(_u32(dir_), text(fp, fn), text(tp, tn))))
    define(fs, "remove-dir-all-in", [i32] * 4, [], lambda dir_, p, n, ret: fs_done(
        ret, ports.remove_dir_all_in(_u32(dir_), text(p, n))))
    define(fs, "supports-rename-in", [], [i32], lambda: 1 if ports.supports_rename_in() else 0)
    define(fs, "supports-remove-dir-all-in", [], [i32], lambda: 1 if ports.supports_remove_dir_all_in() else 0)


class Probe:
    """The probe exports, lifted: each returns what the core's port trait returned.

    A trap, or an exception out of a port, leaves the instance unusable: instantiate again.
    """

    def __init__(self, engine_: Engine, module: Module, ports: Any) -> None:
        self.store = Store(engine_)
        self.exports: Any = None

        def memory() -> Memory:
            value = self.exports["memory"]
            if not isinstance(value, Memory):
                raise TypeError("the module exports no memory")
            return value

        self.mem = GuestMemory(
            lambda at, length: bytes(memory().read(self.store, at, at + length)),
            lambda at, data: memory().write(self.store, data, at),
            lambda align, size: self.exports["cabi_realloc"](self.store, 0, 0, align, size),
        )
        linker = Linker(engine_)
        _define_imports(linker, self.mem, ports)
        instance: Instance = linker.instantiate(self.store, module)
        self.exports = instance.exports(self.store)

    def _via_return_area(self, name: str, args: list, lift: Callable[[int], Any], interface: str = "probe") -> Any:
        """Calls an export that returns through a return area, lifts its result, then lets the
        guest free what the result owns: post-return, exactly once, before any other call."""
        ret = _u32(self.exports[f"{PREFIX}{interface}#{name}"](self.store, *[_i32(a) for a in args]))
        value = lift(ret)
        self.exports[f"cabi_post_{PREFIX}{interface}#{name}"](self.store, ret)
        return value

    def _fs(self, name: str, args: list, lift_ok: Callable[[int], Any]) -> Any:
        return self._via_return_area(name, args, lambda ret: _lift_fs(self.mem, ret, lift_ok))

    def _done(self, name: str, args: list) -> Any:
        return self._fs(name, args, lambda at: None)

    def read(self, path: str) -> Any:
        return self._fs("read", [*self.mem.put_string(path)], self.mem.bytes_at)

    def read_at(self, path: str, window: ByteWindow) -> Any:
        p, n = self.mem.put_string(path)
        ret = _u32(self.exports[f"{PREFIX}probe#read-at"](self.store, _i32(p), _i32(n), _i64(window.offset), _i32(window.max_len)))
        value = _lift_fs(self.mem, ret, self.mem.bytes_at)
        self.exports[f"cabi_post_{PREFIX}probe#read-at"](self.store, ret)
        return value

    def metadata(self, path: str) -> Any:
        return self._fs("metadata", [*self.mem.put_string(path)], lambda at: _lift_metadata(self.mem, at))

    def list_dir(self, path: str) -> Any:
        return self._fs("list-dir", [*self.mem.put_string(path)], lambda at: _lift_string_list(self.mem, at))

    def canonicalize(self, path: str) -> Any:
        return self._fs("canonicalize", [*self.mem.put_string(path)], self.mem.string_at)

    def create_dir_all(self, path: str, access: str) -> Any:
        return self._done("create-dir-all", [*self.mem.put_string(path), ACCESSES.index(access)])

    def create_new(self, path: str, data: bytes, access: str) -> Any:
        return self._done("create-new", [*self.mem.put_string(path), *self.mem.put_bytes(data), ACCESSES.index(access)])

    def append(self, path: str, data: bytes, if_absent: IfAbsent) -> Any:
        flat = [0, 0] if if_absent.tag == "fail" else [1, ACCESSES.index(if_absent.access or "")]
        return self._done("append", [*self.mem.put_string(path), *self.mem.put_bytes(data), *flat])

    def hard_link(self, existing: str, new: str) -> Any:
        return self._done("hard-link", [*self.mem.put_string(existing), *self.mem.put_string(new)])

    def remove_file(self, path: str) -> Any:
        return self._done("remove-file", [*self.mem.put_string(path)])

    def remove_dir_all(self, path: str) -> Any:
        return self._done("remove-dir-all", [*self.mem.put_string(path)])

    def write(self, stream: str, data: bytes) -> Any:
        return self._via_return_area("write", [STREAM_NAMES.index(stream), *self.mem.put_bytes(data)],
                                     lambda ret: _lift_stream_result(self.mem, ret))

    def wall(self) -> int:
        return self.exports[f"{PREFIX}probe#wall"](self.store)

    def monotonic(self) -> int:
        return self.exports[f"{PREFIX}probe#monotonic"](self.store) & ((1 << 64) - 1)

    def var(self, name: str) -> Any:
        return self._via_return_area("var", [*self.mem.put_string(name)],
                                     lambda ret: _lift_env(self.mem, ret, lambda at: _lift_option_string(self.mem, at)))

    def current_dir(self) -> Any:
        return self._via_return_area("current-dir", [], lambda ret: _lift_env(self.mem, ret, self.mem.string_at))

    def home_dir(self) -> Any:
        return self._via_return_area("home-dir", [],
                                     lambda ret: _lift_env(self.mem, ret, lambda at: _lift_option_string(self.mem, at)))

    def fill(self, length: int) -> bytes:
        return self._via_return_area("fill", [length], self.mem.bytes_at)

    def creates_anchored(self) -> bool:
        return self.exports[f"{PREFIX}probe#creates-anchored"](self.store) != 0

    def open_dir(self, path: str) -> Any:
        return self._fs("open-dir", [*self.mem.put_string(path)], lambda at: _lift_handle(self.mem, at))

    def close_dir(self, dir_: int) -> None:
        self.exports[f"{PREFIX}probe#close-dir"](self.store, _i32(_handle_bits(dir_)))

    def create_new_in(self, dir_: int, relative: str, data: bytes, access: str) -> Any:
        return self._done("create-new-in", [_handle_bits(dir_), *self.mem.put_string(relative),
                                            *self.mem.put_bytes(data), ACCESSES.index(access)])

    def remove_in(self, dir_: int, relative: str) -> Any:
        return self._done("remove-in", [_handle_bits(dir_), *self.mem.put_string(relative)])

    def metadata_in(self, dir_: int, relative: str) -> Any:
        return self._fs("metadata-in", [_handle_bits(dir_), *self.mem.put_string(relative)],
                        lambda at: _lift_entry_metadata(self.mem, at))

    def open_dir_to_read(self, path: str) -> Any:
        return self._fs("open-dir-to-read", [*self.mem.put_string(path)], lambda at: _lift_handle(self.mem, at))

    def list_dir_in(self, dir_: int, relative: str) -> Any:
        return self._fs("list-dir-in", [_handle_bits(dir_), *self.mem.put_string(relative)],
                        lambda at: _lift_string_list(self.mem, at))

    def read_in(self, dir_: int, relative: str) -> Any:
        return self._fs("read-in", [_handle_bits(dir_), *self.mem.put_string(relative)], self.mem.bytes_at)

    def append_in(self, dir_: int, relative: str, data: bytes) -> Any:
        return self._done("append-in", [_handle_bits(dir_), *self.mem.put_string(relative), *self.mem.put_bytes(data)])

    def read_at_in(self, dir_: int, relative: str, window: ByteWindow) -> Any:
        p, n = self.mem.put_string(relative)
        name = f"{PREFIX}probe#read-at-in"
        ret = _u32(self.exports[name](self.store, _i32(_handle_bits(dir_)), _i32(p), _i32(n),
                                      _i64(window.offset), _i32(window.max_len)))
        value = _lift_fs(self.mem, ret, self.mem.bytes_at)
        self.exports[f"cabi_post_{name}"](self.store, ret)
        return value

    def rename_in(self, dir_: int, from_: str, to: str) -> Any:
        return self._done("rename-in", [_handle_bits(dir_), *self.mem.put_string(from_), *self.mem.put_string(to)])

    def remove_dir_all_in(self, dir_: int, relative: str) -> Any:
        return self._done("remove-dir-all-in", [_handle_bits(dir_), *self.mem.put_string(relative)])

    def supports_rename_in(self) -> bool:
        return self.exports[f"{PREFIX}probe#supports-rename-in"](self.store) != 0

    def supports_remove_dir_all_in(self) -> bool:
        return self.exports[f"{PREFIX}probe#supports-remove-dir-all-in"](self.store) != 0

    def digest_tree(self, root: str) -> Any:
        return self._fs("digest-tree", [*self.mem.put_string(root)], self.mem.string_at)

    def place_receipt(self, run: str) -> Any:
        return self._via_return_area("place-receipt", [*self.mem.put_string(run)],
                                     lambda ret: _lift_placed_result(self.mem, ret))

    def retain(self, tool: str, keep: int, dry_run: bool) -> Any:
        """One run of ``tool`` that retains the ``keep`` newest of its receipts: the core's
        outcome as its ``Debug`` prints it, or which step failed."""
        p, n = self.mem.put_string(tool)
        name = f"{PREFIX}probe#retain"
        ret = _u32(self.exports[name](self.store, _i32(p), _i32(n), _i64(_unsigned(keep, 64, "count")),
                                      1 if dry_run else 0))
        value = _lift_string_result(self.mem, ret)
        self.exports[f"cabi_post_{name}"](self.store, ret)
        return value

    # The conformance exports (docs/ARCHITECTURE.md Tables 1h to 1j).

    def send_known(self) -> None:
        self.exports[f"{PREFIX}conformance#send-known"](self.store)

    def expect_known(self) -> List[str]:
        return self._via_return_area("expect-known", [], lambda ret: _lift_string_list(self.mem, ret), "conformance")

    def known_fs_error(self, kind: str) -> Any:
        return self._via_return_area("known-fs-error", [*self.mem.put_string(kind)],
                                     lambda ret: _lift_fs(self.mem, ret, lambda at: None), "conformance")

    def known_metadata(self, kind: str) -> Any:
        return self._via_return_area("known-metadata", [*self.mem.put_string(kind)],
                                     lambda ret: _lift_fs(self.mem, ret, lambda at: _lift_metadata(self.mem, at)),
                                     "conformance")

    def known_entry_metadata(self, kind: str) -> Any:
        return self._via_return_area("known-entry-metadata", [*self.mem.put_string(kind)],
                                     lambda ret: _lift_fs(self.mem, ret, lambda at: _lift_entry_metadata(self.mem, at)),
                                     "conformance")

    def known_var(self, name: str) -> Any:
        return self._via_return_area("known-var", [*self.mem.put_string(name)],
                                     lambda ret: _lift_env(self.mem, ret, lambda at: _lift_option_string(self.mem, at)),
                                     "conformance")

    def known_stream_error(self, stream: str) -> Any:
        return self._via_return_area("known-stream-error", [*self.mem.put_string(stream)],
                                     lambda ret: _lift_stream_result(self.mem, ret), "conformance")

    # The bridge exports (flyingrobots/parley-vous#311): each takes its payloads and returns its
    # result as the bytes of one UTF-8 JSON object, a list<u8> through a return area. A host
    # compares a result or reads it with a reader that keeps every number exact, never a lossy one.

    def _bridge(self, name: str, args: list) -> bytes:
        return self._via_return_area(name, args, self.mem.bytes_at, "bridge")

    def bridge_identity(self) -> bytes:
        return self._bridge("identity", [])

    def bridge_start(self, declaration: bytes, configuration: bytes) -> bytes:
        return self._bridge("start", [*self.mem.put_bytes(declaration), *self.mem.put_bytes(configuration)])

    def bridge_capture(self, run: int, request: bytes) -> bytes:
        return self._bridge("capture", [_unsigned(run, 32, "run handle"), *self.mem.put_bytes(request)])

    def bridge_uncaught(self, run: int, request: bytes) -> bytes:
        return self._bridge("uncaught", [_unsigned(run, 32, "run handle"), *self.mem.put_bytes(request)])

    def bridge_input(self, run: int, request: bytes) -> bytes:
        return self._bridge("input", [_unsigned(run, 32, "run handle"), *self.mem.put_bytes(request)])

    def bridge_emit(self, run: int, request: bytes) -> bytes:
        return self._bridge("emit", [_unsigned(run, 32, "run handle"), *self.mem.put_bytes(request)])

    def bridge_end(self, run: int, status: int) -> bytes:
        return self._bridge("end", [_unsigned(run, 32, "run handle"), _unsigned(status, 8, "exit status")])

    def bridge_abort(self, run: int) -> bytes:
        return self._bridge("abort", [_unsigned(run, 32, "run handle")])

    def bridge_close(self, run: int) -> bytes:
        return self._bridge("close", [_unsigned(run, 32, "run handle")])

    def bridge_load_receipts(self, request: bytes) -> bytes:
        return self._bridge("load-receipts", [*self.mem.put_bytes(request)])

    def bridge_plan_query(self, request: bytes) -> bytes:
        return self._bridge("plan-query", [*self.mem.put_bytes(request)])

    def bridge_plan_open(self, request: bytes) -> bytes:
        return self._bridge("plan-open", [*self.mem.put_bytes(request)])

    def bridge_read(self, request: bytes) -> bytes:
        return self._bridge("read", [*self.mem.put_bytes(request)])


def _unsigned(value: int, bits: int, what: str) -> int:
    """A run handle or an exit status, refused before it is lowered if it does not fit its type."""
    if isinstance(value, bool) or not isinstance(value, int) or not 0 <= value < 1 << bits:
        raise ValueError(f"{value!r} is not a u{bits} {what}")
    return value
