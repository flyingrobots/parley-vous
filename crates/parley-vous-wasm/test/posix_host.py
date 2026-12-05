"""The port implementation a stub host gives the module to act on a real POSIX filesystem, holding
directories open (flyingrobots/parley-vous#309).

``PosixPorts`` answers ``creates-anchored`` with true and implements every directory-handle
operation with Python's ``dir_fd`` family (``openat``, ``mkdirat``, ``fstatat``, ``unlinkat``,
``linkat``), under the obligations ``crates/parley-vous-core/src/port/filesystem.rs`` states:
containment on every component beneath a handle with no link followed, the secure-path rule on
``open_dir``'s directory and everything above it, this user's own directories with no group or
other write beneath it, a create that publishes whole or not at all, and no write through a handle
``open_dir_to_read`` issued. Its path operations act by path, as the trait's do. The environment,
clock, randomness and streams are what the test gives it, so a run's placement reads no real
variable.

Retention's operations (flyingrobots/parley-vous#358) keep the same obligations. ``rename_in`` is
one call of the platform's no-replace rename relative to the two parents' descriptors, reached
through ``ctypes``: ``renameat2`` with ``RENAME_NOREPLACE`` on Linux, ``renameatx_np`` with
``RENAME_EXCL`` on macOS. Where neither is found the host answers ``supports-rename-in`` with
false and refuses ``rename-in``; it never falls back to ``renameat``, which replaces.
``remove_dir_all_in`` walks the directory through descriptors, each subdirectory opened with
``O_NOFOLLOW | O_DIRECTORY`` and held to the trust rule, each entry removed with ``unlinkat``, so
a link is removed and what it points to is never touched. Both capability queries are answered
from what the platform offers, never by trying an operation.

Handles are numbered from 1 and never reused. One divergence from the trait is deliberate and
stricter: ``open_dir`` follows no symbolic link in its path, where the trait would check a link in
the directory that holds it. The core passes the canonical path, so a link there means the path
changed since, and refusing it fails the location, which the core falls back from.
"""

from __future__ import annotations

import ctypes
import errno
import fcntl
import os
import secrets
import shutil
import stat
import sys
import time
from dataclasses import dataclass
from typing import Any, Callable, Dict, List, Optional

from stub_host import Entry, Err, FileMetadata, FsError, IfAbsent, Link, Ok

CLOEXEC = getattr(os, "O_CLOEXEC", 0)
DIRECTORY = os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | CLOEXEC
MODES = {"default": (0o666, 0o777), "owner-only": (0o600, 0o700)}
LAST_HANDLE = 0xFFFF_FFFF

# A rename beneath two directory descriptors that fails, and moves nothing, when anything is at the
# new name: (from_parent, from_name, to_parent, to_name).
NoReplaceRename = Callable[[int, str, int, str], None]

# The flag each platform's call takes: Linux's RENAME_NOREPLACE, macOS's RENAME_EXCL.
_NO_REPLACE = {"linux": ("renameat2", 1), "darwin": ("renameatx_np", 4)}


def _find_no_replace_rename() -> Optional[NoReplaceRename]:
    """This platform's atomic no-replace rename relative to directory descriptors, or None when
    the C library has none (another platform, or a Linux C library older than ``renameat2``)."""
    platform = "linux" if sys.platform.startswith("linux") else sys.platform
    found = _NO_REPLACE.get(platform)
    if found is None:
        return None
    name, flag = found
    try:
        call = getattr(ctypes.CDLL(None, use_errno=True), name)
    except (AttributeError, OSError):
        return None
    call.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_int, ctypes.c_char_p, ctypes.c_uint]
    call.restype = ctypes.c_int

    def rename(from_parent: int, from_name: str, to_parent: int, to_name: str) -> None:
        if call(from_parent, os.fsencode(from_name), to_parent, os.fsencode(to_name), flag) != 0:
            code = ctypes.get_errno()
            raise OSError(code, f"{name}: {os.strerror(code)}")

    return rename


NO_REPLACE_RENAME = _find_no_replace_rename()

# What ``remove_dir_all_in`` walks with: every call relative to a descriptor, none following a link.
CONTAINED_REMOVAL = (
    {os.open, os.stat, os.unlink, os.rmdir} <= os.supports_dir_fd
    and os.listdir in os.supports_fd
    and os.stat in os.supports_follow_symlinks
)


class Refused(Exception):
    """An operation's refusal, carried out of a walk as the error it returns."""

    def __init__(self, error: FsError) -> None:
        super().__init__(error.message)
        self.error = error


def _other(message: str) -> Refused:
    return Refused(FsError("other", message))


def _from_os(error: OSError) -> FsError:
    """The port's error for an operating-system error: the kinds the trait names, else ``other``."""
    if error.errno == errno.ENOENT:
        return FsError("not-found", str(error))
    if error.errno == errno.EEXIST:
        return FsError("already-exists", str(error))
    return FsError("other", str(error))


def _normalised(path: str) -> bool:
    if path == "/":
        return True
    return path.startswith("/") and "\0" not in path and _names(path[1:]) is not None


def _names(relative: str) -> Optional[List[str]]:
    """``relative``'s names, or None when it is not one or more names, none empty, ``.``, ``..``
    or holding a NUL."""
    names = relative.split("/")
    if any(name in ("", ".", "..") or "\0" in name for name in names):
        return None
    return names


def _metadata(st: os.stat_result) -> FileMetadata:
    if stat.S_ISREG(st.st_mode):
        kind = "file"
    elif stat.S_ISDIR(st.st_mode):
        kind = "directory"
    else:
        kind = "other"
    return FileMetadata(kind, st.st_size, st.st_mtime_ns)


def _unicode(names: List[str]) -> bool:
    """Whether every name the host found is UTF-8: ``os.listdir`` decodes others with
    ``surrogateescape``, which cannot be encoded strictly."""
    try:
        for name in names:
            name.encode("utf-8")
    except UnicodeEncodeError:
        return False
    return True


def _open_regular(name: str, flags: int, parent: int, relative: str) -> int:
    """Opens ``name`` beneath ``parent`` with no link followed and without blocking, then refuses
    anything but a regular file before it is read or written: a FIFO swapped in where a file was
    looked at would otherwise block the open, or the read, until another process opened its other
    end. The descriptor is returned blocking again."""
    try:
        fd = os.open(name, flags | os.O_NOFOLLOW | os.O_NONBLOCK | CLOEXEC, dir_fd=parent)
    except OSError as error:
        if error.errno == errno.ENOENT:
            raise
        raise _other(f"{relative} is a link or cannot be opened: {error}") from error
    try:
        if not stat.S_ISREG(os.fstat(fd).st_mode):
            raise _other(f"{relative} is not a regular file")
        fcntl.fcntl(fd, fcntl.F_SETFL, fcntl.fcntl(fd, fcntl.F_GETFL) & ~os.O_NONBLOCK)
    except BaseException:
        os.close(fd)
        raise
    return fd


def _write_all(fd: int, data: bytes) -> None:
    view = memoryview(data)
    while view:
        view = view[os.write(fd, view):]


@dataclass
class Held:
    """A directory the host holds open, and whether it was opened to write beneath."""

    fd: int
    writable: bool


class SecurePath:
    """The trust rule of ``Filesystem::creates_anchored``, for this process's user."""

    def __init__(self) -> None:
        self.user = os.geteuid()

    def owned(self, fd: int) -> bool:
        """This user's, with no group or other write: what every directory beneath a handle, and
        the held directory itself, must be."""
        st = os.fstat(fd)
        return st.st_uid == self.user and st.st_mode & 0o022 == 0

    def ancestor(self, fd: int, below_sticky: bool) -> Optional[bool]:
        """Whether a directory above the held one passes, and whether the one below it must be
        this user's: None when it fails, else that flag."""
        st = os.fstat(fd)
        if below_sticky and st.st_uid != self.user:
            return None
        if st.st_uid not in (self.user, 0):
            return None
        if st.st_mode & 0o022 == 0:
            return False
        # A root-owned sticky directory (/tmp) is accepted although others can write it.
        return True if st.st_uid == 0 and st.st_mode & stat.S_ISVTX else None


class PosixPorts:
    """The ports over a real POSIX filesystem, holding directories open."""

    def __init__(self, cwd: str, env: Optional[Dict[str, str]] = None, home: Optional[str] = None,
                 rename: Optional[NoReplaceRename] = NO_REPLACE_RENAME,
                 contained_removal: bool = CONTAINED_REMOVAL) -> None:
        self._cwd = cwd
        # What the platform offers for retention; a test passes None or False to see a host that
        # lacks one.
        self._rename = rename
        self._contained_removal = contained_removal
        self._env = dict(env or {})
        self._home = home
        self._held: Dict[int, Held] = {}
        self._next = 1
        self._rule = SecurePath()
        self.issued: List[int] = []
        # Two hooks let a test interleave another process with `append`'s create: the first is
        # called with the path before each exclusive create, the second between that create
        # finding a name and the open of that name.
        self.before_create: Callable[[str], None] = lambda path: None
        self.before_reopen: Callable[[str], None] = lambda path: None

    # ---- environment, clock, randomness and streams: what the test gave ----

    def var(self, name: str) -> Any:
        return Ok(self._env.get(name))

    def current_dir(self) -> Any:
        return Ok(self._cwd)

    def home_dir(self) -> Any:
        return Ok(self._home)

    def wall(self) -> int:
        return time.time_ns() // 1_000_000

    def monotonic(self) -> int:
        return time.monotonic_ns()

    def fill(self, length: int) -> bytes:
        return os.urandom(length)

    def write(self, stream: str, data: bytes) -> Any:
        return Ok(None)

    # ---- the path operations ----

    def _by_path(self, path: str, act: Any) -> Any:
        if not _normalised(path):
            return Err(FsError("invalid-path", path))
        try:
            return act()
        except Refused as refused:
            return Err(refused.error)
        except OSError as error:
            return Err(_from_os(error))

    def read(self, path: str) -> Any:
        def act() -> Any:
            with open(path, "rb") as file:
                return Ok(file.read())
        return self._by_path(path, act)

    def read_at(self, path: str, window: Any) -> Any:
        def act() -> Any:
            with open(path, "rb") as file:
                file.seek(window.offset)
                return Ok(file.read(window.max_len))
        return self._by_path(path, act)

    def metadata(self, path: str) -> Any:
        return self._by_path(path, lambda: Ok(_metadata(os.stat(path))))

    def list_dir(self, path: str) -> Any:
        def act() -> Any:
            names = os.listdir(path)
            return Ok(names) if _unicode(names) else Err(FsError("not-unicode", path))
        return self._by_path(path, act)

    def canonicalize(self, path: str) -> Any:
        def act() -> Any:
            os.stat(path)
            return Ok(os.path.realpath(path))
        return self._by_path(path, act)

    def create_dir_all(self, path: str, access: str) -> Any:
        def act() -> Any:
            at = ""
            for name in path.split("/")[1:]:
                at = f"{at}/{name}"
                try:
                    os.lstat(at)
                except FileNotFoundError:
                    os.mkdir(at, MODES[access][1])
                    continue
                if not stat.S_ISDIR(os.stat(at).st_mode):
                    raise _other(f"{at} is not a directory")
            return Ok(None)

        def mapped() -> Any:
            # Anything in the way, a dangling link included, is `other`: `already-exists` would
            # read as "already a directory".
            try:
                return act()
            except OSError as error:
                raise _other(str(error)) from error
        return self._by_path(path, mapped)

    def create_new(self, path: str, data: bytes, access: str) -> Any:
        def act() -> Any:
            flags = os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW | CLOEXEC
            fd = os.open(path, flags, MODES[access][0])
            try:
                _write_all(fd, data)
            finally:
                os.close(fd)
            return Ok(None)
        return self._by_path(path, act)

    def append(self, path: str, data: bytes, if_absent: IfAbsent) -> Any:
        def write(fd: int) -> Any:
            try:
                written = os.write(fd, data)
            finally:
                os.close(fd)
            return Ok(None) if written == len(data) else Err(FsError("short-write", path, written))

        def act() -> Any:
            plain = os.O_WRONLY | os.O_APPEND | CLOEXEC
            if if_absent.tag == "fail":
                return write(os.open(path, plain))
            for _ in range(2):
                self.before_create(path)
                try:
                    return write(os.open(path, plain | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW,
                                         MODES[if_absent.access or "default"][0]))
                except FileExistsError:
                    pass
                self.before_reopen(path)
                try:
                    return write(os.open(path, plain))
                except FileNotFoundError:
                    try:
                        mode = os.lstat(path).st_mode
                    except FileNotFoundError:
                        continue  # removed between the two opens: start again, once
                    if stat.S_ISLNK(mode):
                        return Err(FsError("already-exists", f"{path} is a dangling link"))
            raise _other(f"{path} changed twice while it was appended to")
        return self._by_path(path, act)

    def hard_link(self, existing: str, new: str) -> Any:
        if not _normalised(new):
            return Err(FsError("invalid-path", new))
        return self._by_path(existing, lambda: Ok(os.link(existing, new, follow_symlinks=False)))

    def remove_file(self, path: str) -> Any:
        def act() -> Any:
            if stat.S_ISDIR(os.lstat(path).st_mode):
                raise _other(f"{path} is a directory")
            os.unlink(path)
            return Ok(None)
        return self._by_path(path, act)

    def remove_dir_all(self, path: str) -> Any:
        def act() -> Any:
            if path == "/":
                raise _other("the root is never removed")
            mode = os.lstat(path).st_mode
            if stat.S_ISLNK(mode):
                os.unlink(path)
            elif stat.S_ISDIR(mode):
                shutil.rmtree(path)
            else:
                raise _other(f"{path} is not a directory")
            return Ok(None)
        return self._by_path(path, act)

    # ---- the directory-handle operations ----

    def creates_anchored(self) -> bool:
        return True

    def _issue(self, fd: int, writable: bool) -> Any:
        if self._next > LAST_HANDLE:
            os.close(fd)
            return Err(FsError("other", "every handle has been issued"))
        handle = self._next
        self._next += 1
        self._held[handle] = Held(fd, writable)
        self.issued.append(handle)
        return Ok(handle)

    def open_dir(self, path: str) -> Any:
        def act() -> Any:
            fd = os.open("/", DIRECTORY)
            try:
                below_sticky: Optional[bool] = False
                for name in [n for n in path.split("/") if n]:
                    below_sticky = self._rule.ancestor(fd, bool(below_sticky))
                    if below_sticky is None:
                        raise _other(f"a directory above {path} fails the secure-path rule")
                    following = os.open(name, DIRECTORY, dir_fd=fd)
                    os.close(fd)
                    fd = following
                if not self._rule.owned(fd):
                    raise _other(f"{path} is not this user's alone")
            except BaseException:
                os.close(fd)
                raise
            return self._issue(fd, writable=True)
        return self._by_path(path, act)

    def open_dir_to_read(self, path: str) -> Any:
        # Links in the declared path are followed; no secure-path rule applies to a read.
        return self._by_path(path, lambda: self._issue(os.open(path, os.O_RDONLY | os.O_DIRECTORY | CLOEXEC),
                                                          writable=False))

    def close_dir(self, dir_: int) -> None:
        held = self._held.pop(dir_, None)
        if held is not None:
            os.close(held.fd)

    def open_handles(self) -> int:
        return len(self._held)

    def _beneath(self, dir_: int, relative: str, act: Any, write: bool, allow_empty: bool = False) -> Any:
        names = [] if allow_empty and relative == "" else _names(relative)
        if names is None:
            return Err(FsError("invalid-path", relative))
        held = self._held.get(dir_)
        if held is None:
            return Err(FsError("other", f"{dir_} is not an open directory handle"))
        if write and not held.writable:
            return Err(FsError("other", "the handle was opened to read"))
        try:
            return act(held, names)
        except Refused as refused:
            return Err(refused.error)
        except OSError as error:
            return Err(_from_os(error))

    def _descend(self, held: Held, names: List[str], make: Optional[int] = None) -> int:
        """A descriptor of the directory ``names`` leads to beneath ``held``, each component opened
        with no link followed and, for a handle opened to write, held to the trust rule. With
        ``make``, a missing directory is created with that mode. The caller closes it."""
        fd = os.dup(held.fd)
        try:
            if held.writable and not self._rule.owned(fd):
                raise _other("the held directory is no longer this user's alone")
            for name in names:
                try:
                    following = os.open(name, DIRECTORY, dir_fd=fd)
                except FileNotFoundError:
                    if make is None:
                        raise
                    os.mkdir(name, make, dir_fd=fd)
                    following = os.open(name, DIRECTORY, dir_fd=fd)
                except OSError as error:
                    raise _other(f"{name} is a link or not a directory: {error}") from error
                os.close(fd)
                fd = following
                if held.writable and not self._rule.owned(fd):
                    raise _other(f"{name} is not this user's alone")
        except BaseException:
            os.close(fd)
            raise
        return fd

    def create_new_in(self, dir_: int, relative: str, data: bytes, access: str) -> Any:
        file_mode, dir_mode = MODES[access]

        def act(held: Held, names: List[str]) -> Any:
            parent = self._descend(held, names[:-1], make=dir_mode)
            try:
                return _publish(parent, names[-1], data, file_mode, self._rule)
            finally:
                os.close(parent)
        return self._beneath(dir_, relative, act, write=True)

    def append_in(self, dir_: int, relative: str, data: bytes) -> Any:
        def act(held: Held, names: List[str]) -> Any:
            parent = self._descend(held, names[:-1])
            try:
                fd = _open_regular(names[-1], os.O_WRONLY | os.O_APPEND, parent, relative)
            finally:
                os.close(parent)
            try:
                written = os.write(fd, data)
            finally:
                os.close(fd)
            return Ok(None) if written == len(data) else Err(FsError("short-write", relative, written))
        return self._beneath(dir_, relative, act, write=True)

    def remove_in(self, dir_: int, relative: str) -> Any:
        def act(held: Held, names: List[str]) -> Any:
            parent = self._descend(held, names[:-1])
            try:
                if stat.S_ISDIR(os.stat(names[-1], dir_fd=parent, follow_symlinks=False).st_mode):
                    raise _other(f"{relative} is a directory")
                os.unlink(names[-1], dir_fd=parent)
            finally:
                os.close(parent)
            return Ok(None)
        return self._beneath(dir_, relative, act, write=True)

    def metadata_in(self, dir_: int, relative: str) -> Any:
        def act(held: Held, names: List[str]) -> Any:
            parent = self._descend(held, names[:-1])
            try:
                st = os.stat(names[-1], dir_fd=parent, follow_symlinks=False)
            finally:
                os.close(parent)
            return Ok(Link(st.st_mtime_ns) if stat.S_ISLNK(st.st_mode) else Entry(_metadata(st)))
        return self._beneath(dir_, relative, act, write=False)

    def list_dir_in(self, dir_: int, relative: str) -> Any:
        def act(held: Held, names: List[str]) -> Any:
            fd = self._descend(held, names)
            try:
                found = os.listdir(fd)
            finally:
                os.close(fd)
            return Ok(found) if _unicode(found) else Err(FsError("not-unicode", relative))
        return self._beneath(dir_, relative, act, write=False, allow_empty=True)

    def read_in(self, dir_: int, relative: str) -> Any:
        def act(held: Held, names: List[str]) -> Any:
            parent = self._descend(held, names[:-1])
            try:
                fd = _open_regular(names[-1], os.O_RDONLY, parent, relative)
            finally:
                os.close(parent)
            with os.fdopen(fd, "rb") as file:
                return Ok(file.read())
        return self._beneath(dir_, relative, act, write=False)

    def read_at_in(self, dir_: int, relative: str, window: Any) -> Any:
        def act(held: Held, names: List[str]) -> Any:
            parent = self._descend(held, names[:-1])
            try:
                fd = _open_regular(names[-1], os.O_RDONLY, parent, relative)
            finally:
                os.close(parent)
            try:
                return Ok(_read_window(fd, window.offset, window.max_len))
            finally:
                os.close(fd)
        return self._beneath(dir_, relative, act, write=False)

    # ---- retention's operations and its capability queries ----

    def supports_rename_in(self) -> bool:
        return self._rename is not None

    def supports_remove_dir_all_in(self) -> bool:
        return self._contained_removal

    def rename_in(self, dir_: int, from_: str, to: str) -> Any:
        rename = self._rename
        to_names = _names(to)
        if to_names is None:
            return Err(FsError("invalid-path", to))

        def act(held: Held, names: List[str]) -> Any:
            if rename is None:
                raise _other("this host cannot rename beneath an open directory without replacing")
            if to_names[:len(names)] == names:
                raise _other(f"{to} is at or beneath {from_}")
            from_parent = self._descend(held, names[:-1])
            try:
                try:
                    to_parent = self._descend(held, to_names[:-1])
                except FileNotFoundError as error:
                    # not-found means nothing at `from` (retention reads it as the receipt gone),
                    # so a missing directory at `to` is other, with nothing moved.
                    raise _other(f"the directory {to} would go in does not exist: {error}") from error
                try:
                    rename(from_parent, names[-1], to_parent, to_names[-1])
                finally:
                    os.close(to_parent)
            finally:
                os.close(from_parent)
            return Ok(None)
        return self._beneath(dir_, from_, act, write=True)

    def remove_dir_all_in(self, dir_: int, relative: str) -> Any:
        def act(held: Held, names: List[str]) -> Any:
            if not self._contained_removal:
                raise _other("this host cannot remove a directory beneath an open directory")
            parent = self._descend(held, names[:-1])
            try:
                mode = os.stat(names[-1], dir_fd=parent, follow_symlinks=False).st_mode
                if stat.S_ISLNK(mode):
                    os.unlink(names[-1], dir_fd=parent)
                    return Ok(None)
                if not stat.S_ISDIR(mode):
                    raise _other(f"{relative} is not a directory")
                try:
                    fd = os.open(names[-1], DIRECTORY, dir_fd=parent)
                except OSError as error:
                    raise _other(f"{relative} is a link or not a directory: {error}") from error
                try:
                    self._empty(fd, relative)
                finally:
                    os.close(fd)
                os.rmdir(names[-1], dir_fd=parent)
            except OSError as error:
                if error.errno == errno.ENOENT:
                    raise
                raise _other(f"{relative} could not be wholly removed (some entries may be gone): {error}") from error
            except RecursionError as error:
                # A tree deeper than the walk can follow: an fs-error, never an exception past the
                # call. Every descriptor the walk opened was closed as it unwound.
                raise _other(f"{relative} is nested too deeply to remove (some entries may be gone)") from error
            finally:
                os.close(parent)
            return Ok(None)
        return self._beneath(dir_, relative, act, write=True)

    def _empty(self, fd: int, at: str) -> None:
        """Removes everything in the directory ``fd`` holds, through descriptors: a link or a file
        is unlinked, never followed, and a subdirectory is opened with no link followed, held to
        the trust rule, emptied and removed. An entry already gone is not an error."""
        if not self._rule.owned(fd):
            raise _other(f"{at} is not this user's alone")
        for name in os.listdir(fd):
            try:
                mode = os.stat(name, dir_fd=fd, follow_symlinks=False).st_mode
                if not stat.S_ISDIR(mode):
                    os.unlink(name, dir_fd=fd)
                    continue
                try:
                    child = os.open(name, DIRECTORY, dir_fd=fd)
                except OSError as error:
                    if error.errno == errno.ENOENT:
                        raise
                    raise _other(f"{at}/{name} is a link or not a directory: {error}") from error
                try:
                    self._empty(child, f"{at}/{name}")
                finally:
                    os.close(child)
                os.rmdir(name, dir_fd=fd)
            except FileNotFoundError:
                continue


def _read_window(fd: int, offset: int, max_len: int) -> bytes:
    """Up to ``max_len`` bytes of the file ``fd`` holds from ``offset``: what is there, never a
    buffer of ``max_len`` made before the file's length is known."""
    size = os.fstat(fd).st_size
    if offset >= size:
        return b""
    want = min(max_len, size - offset)
    chunks: List[bytes] = []
    while want > 0:
        chunk = os.pread(fd, want, offset)
        if not chunk:
            break
        chunks.append(chunk)
        offset += len(chunk)
        want -= len(chunk)
    return b"".join(chunks)


def _publish(parent: int, name: str, data: bytes, mode: int, rule: SecurePath) -> Any:
    """Writes ``data`` where nothing else can name it, a private staging directory beneath
    ``parent``, then links it to ``name`` in one step that fails if anything is there. The link is
    the commit point: an error before it leaves nothing at ``name`` and removes the staging
    directory; after it the call succeeds whatever the clean-up does.

    The staging directory is used on every platform, Linux included, where the trait also allows
    ``O_TMPFILE``: one path, with the same guarantees, is the one the tests run on both."""
    staging = f".staging-{secrets.token_hex(16)}"
    os.mkdir(staging, 0o700, dir_fd=parent)
    try:
        held = os.open(staging, DIRECTORY, dir_fd=parent)
    except OSError:
        os.rmdir(staging, dir_fd=parent)
        raise
    try:
        if not rule.owned(held):
            raise _other("the staging directory is not this user's alone")
        fd = os.open("file", os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW | CLOEXEC, mode, dir_fd=held)
        try:
            _write_all(fd, data)
        finally:
            os.close(fd)
        os.link("file", name, src_dir_fd=held, dst_dir_fd=parent, follow_symlinks=False)
    except BaseException:
        _clean(parent, staging, held)
        raise
    # Committed: the file is at `name`, whole. A clean-up that fails leaves a `.staging-*` name.
    _clean(parent, staging, held)
    return Ok(None)


def _clean(parent: int, staging: str, held: int) -> None:
    for remove in (lambda: os.unlink("file", dir_fd=held), lambda: os.close(held),
                   lambda: os.rmdir(staging, dir_fd=parent)):
        try:
            remove()
        except OSError:
            pass
