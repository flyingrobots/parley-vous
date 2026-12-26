"""POSIX port implementation for the Parley-vous Python adapter.

Refuses any non-normalised path (not absolute, empty/``.``/``..`` component, trailing slash, or
NUL) with ``invalid-path`` before acting, never creates through a final symbolic link, and never
follows a trailing slash on ``remove_dir_all``. Directory-handle operations enforce
``O_NOFOLLOW | O_DIRECTORY | O_CLOEXEC`` and ownership/permission trust checks.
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
from typing import Any, BinaryIO, Callable, Dict, List, Optional

from .ports import Entry, EnvError, Err, FileMetadata, FsError, IfAbsent, Link, Ok

CLOEXEC = getattr(os, "O_CLOEXEC", 0)
DIRECTORY = os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | CLOEXEC
MODES = {"default": (0o666, 0o777), "owner-only": (0o600, 0o700)}
LAST_HANDLE = 0xFFFF_FFFF

NoReplaceRename = Callable[[int, str, int, str], None]

_NO_REPLACE = {"linux": ("renameat2", 1), "darwin": ("renameatx_np", 4)}


def _find_no_replace_rename() -> Optional[NoReplaceRename]:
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

CONTAINED_REMOVAL = (
    {os.open, os.stat, os.unlink, os.rmdir} <= os.supports_dir_fd
    and os.listdir in os.supports_fd
    and os.stat in os.supports_follow_symlinks
)


class _Refused(Exception):
    def __init__(self, error: FsError) -> None:
        super().__init__(error.message)
        self.error = error


def _other(message: str) -> _Refused:
    return _Refused(FsError("other", message))


def _from_os(error: OSError) -> FsError:
    if error.errno == errno.ENOENT:
        return FsError("not-found", str(error))
    if error.errno == errno.EEXIST:
        return FsError("already-exists", str(error))
    return FsError("other", str(error))


def _names(relative: str) -> Optional[List[str]]:
    names = relative.split("/")
    if any(name in ("", ".", "..") or "\0" in name for name in names):
        return None
    return names


def _normalised(path: str) -> bool:
    if path == "/":
        return True
    return path.startswith("/") and "\0" not in path and _names(path[1:]) is not None


def _metadata(st: os.stat_result) -> FileMetadata:
    if stat.S_ISREG(st.st_mode):
        kind = "file"
    elif stat.S_ISDIR(st.st_mode):
        kind = "directory"
    else:
        kind = "other"
    return FileMetadata(kind, st.st_size, st.st_mtime_ns)


def _unicode(names: List[str]) -> bool:
    try:
        for name in names:
            name.encode("utf-8")
    except UnicodeEncodeError:
        return False
    return True


def _open_regular_path(path: str) -> int:
    fd = os.open(path, os.O_RDONLY | os.O_NONBLOCK | CLOEXEC)
    try:
        if not stat.S_ISREG(os.fstat(fd).st_mode):
            raise _other(f"{path} is not a regular file")
        fcntl.fcntl(fd, fcntl.F_SETFL, fcntl.fcntl(fd, fcntl.F_GETFL) & ~os.O_NONBLOCK)
    except BaseException:
        os.close(fd)
        raise
    return fd


def _open_regular(name: str, flags: int, parent: int, relative: str) -> int:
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


def _read_window(fd: int, offset: int, max_len: int) -> bytes:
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


def _clean(parent: int, staging: str, held: int) -> None:
    for remove in (
        lambda: os.unlink("file", dir_fd=held),
        lambda: os.close(held),
        lambda: os.rmdir(staging, dir_fd=parent),
    ):
        try:
            remove()
        except OSError:
            pass


def _publish(parent: int, name: str, data: bytes, mode: int, rule: _SecurePath) -> Any:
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
    _clean(parent, staging, held)
    return Ok(None)


@dataclass
class _Held:
    fd: int
    writable: bool


class _SecurePath:
    def __init__(self) -> None:
        self.user = os.geteuid()

    def owned(self, fd: int) -> bool:
        st = os.fstat(fd)
        return st.st_uid == self.user and st.st_mode & 0o022 == 0

    def ancestor(self, fd: int, below_sticky: bool) -> Optional[bool]:
        st = os.fstat(fd)
        if below_sticky and st.st_uid != self.user:
            return None
        if st.st_uid not in (self.user, 0):
            return None
        if st.st_mode & 0o022 == 0:
            return False
        return True if st.st_uid == 0 and st.st_mode & stat.S_ISVTX else None


class PosixPorts:
    """Real POSIX implementation of the 33 core port operations."""

    def __init__(
        self,
        cwd: Optional[str] = None,
        env: Optional[Dict[str, str]] = None,
        home: Optional[str] = None,
        stdout: Optional[BinaryIO] = None,
        stderr: Optional[BinaryIO] = None,
        rename: Optional[NoReplaceRename] = NO_REPLACE_RENAME,
        contained_removal: bool = CONTAINED_REMOVAL,
        invoke_callback: Optional[Callable[[int, bytes], bytes]] = None,
    ) -> None:
        self._cwd = cwd
        self._env = dict(env) if env is not None else None
        self._home = home
        self._home_explicit = home is not None
        self._stdout = stdout if stdout is not None else getattr(sys.stdout, "buffer", None)
        self._stderr = stderr if stderr is not None else getattr(sys.stderr, "buffer", None)
        self._rename = rename
        self._contained_removal = contained_removal
        self.invoke_callback = invoke_callback
        self._held: Dict[int, _Held] = {}
        self._next = 1
        self._rule = _SecurePath()

    # ---- environment, clock, randomness, streams ----

    def var(self, name: str) -> Any:
        source = self._env if self._env is not None else os.environ
        value = source.get(name)
        if value is not None:
            try:
                value.encode("utf-8", errors="strict")
            except UnicodeEncodeError as error:
                return Err(EnvError("not-unicode", str(error)))
        return Ok(value)

    def current_dir(self) -> Any:
        try:
            cwd = self._cwd if self._cwd is not None else os.getcwd()
            cwd.encode("utf-8", errors="strict")
            return Ok(cwd)
        except UnicodeEncodeError as error:
            return Err(EnvError("not-unicode", str(error)))
        except OSError as error:
            return Err(EnvError("unavailable", str(error)))

    def home_dir(self) -> Any:
        if self._home_explicit:
            return Ok(self._home)
        env = self._env if self._env is not None else os.environ
        home = env.get("HOME")
        if home is None or home == "":
            return Ok(None)
        try:
            home.encode("utf-8", errors="strict")
        except UnicodeEncodeError as error:
            return Err(EnvError("not-unicode", str(error)))
        return Ok(home)

    def wall(self) -> int:
        return time.time_ns() // 1_000_000

    def monotonic(self) -> int:
        return time.monotonic_ns()

    def fill(self, length: int) -> bytes:
        return os.urandom(length)

    def write(self, stream: str, data: bytes) -> Any:
        target: Optional[BinaryIO]
        if stream == "stdout":
            target = self._stdout if self._stdout is not None else getattr(sys.stdout, "buffer", None)
        elif stream == "stderr":
            target = self._stderr if self._stderr is not None else getattr(sys.stderr, "buffer", None)
        else:
            return Err(f"unknown stream {stream!r}")
        if target is None:
            return Err(f"{stream} has no binary stream")
        try:
            view = memoryview(data)
            while view:
                written = target.write(view)
                if written is None:
                    return Err(f"{stream} write did not report byte count")
                if written <= 0:
                    return Err(f"{stream} write made no progress")
                view = view[written:]
            target.flush()
            return Ok(None)
        except (OSError, ValueError) as error:
            return Err(str(error))

    # ---- path operations ----

    def _by_path(self, path: str, act: Callable[[], Any]) -> Any:
        if not _normalised(path):
            return Err(FsError("invalid-path", path))
        try:
            return act()
        except _Refused as refused:
            return Err(refused.error)
        except OSError as error:
            return Err(_from_os(error))

    def read(self, path: str) -> Any:
        def act() -> Any:
            fd = _open_regular_path(path)
            with os.fdopen(fd, "rb") as file:
                return Ok(file.read())
        return self._by_path(path, act)

    def read_at(self, path: str, window: Any) -> Any:
        def act() -> Any:
            fd = _open_regular_path(path)
            try:
                return Ok(_read_window(fd, window.offset, window.max_len))
            finally:
                os.close(fd)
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
            resolved = os.path.realpath(path)
            try:
                resolved.encode("utf-8", errors="strict")
            except UnicodeEncodeError as error:
                return Err(FsError("not-unicode", str(error)))
            return Ok(resolved)
        return self._by_path(path, act)

    def create_dir_all(self, path: str, access: str) -> Any:
        def act() -> Any:
            at = ""
            for name in path.split("/")[1:]:
                at = f"{at}/{name}"
                try:
                    os.lstat(at)
                except FileNotFoundError:
                    try:
                        os.mkdir(at, MODES[access][1])
                        continue
                    except FileExistsError:
                        pass
                if not stat.S_ISDIR(os.stat(at).st_mode):
                    raise _other(f"{at} is not a directory")
            return Ok(None)

        def mapped() -> Any:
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
                try:
                    return write(
                        os.open(
                            path,
                            plain | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW,
                            MODES[if_absent.access or "default"][0],
                        )
                    )
                except FileExistsError:
                    pass
                try:
                    return write(os.open(path, plain))
                except FileNotFoundError:
                    try:
                        mode = os.lstat(path).st_mode
                    except FileNotFoundError:
                        continue
                    if stat.S_ISLNK(mode):
                        return Err(FsError("already-exists", f"{path} is a dangling link"))
            raise _other(f"{path} changed twice while it was appended to")
        return self._by_path(path, act)

    def hard_link(self, existing: str, created: str) -> Any:
        if not _normalised(created):
            return Err(FsError("invalid-path", created))
        return self._by_path(existing, lambda: Ok(os.link(existing, created, follow_symlinks=False)))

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

    # ---- directory-handle operations ----

    def creates_anchored(self) -> bool:
        return True

    def _issue(self, fd: int, writable: bool) -> Any:
        if self._next > LAST_HANDLE:
            os.close(fd)
            return Err(FsError("other", "every handle has been issued"))
        handle = self._next
        self._next += 1
        self._held[handle] = _Held(fd, writable)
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
        return self._by_path(
            path,
            lambda: self._issue(os.open(path, os.O_RDONLY | os.O_DIRECTORY | CLOEXEC), writable=False),
        )

    def close_dir(self, dir_: int) -> None:
        held = self._held.pop(dir_, None)
        if held is not None:
            os.close(held.fd)

    def _beneath(self, dir_: int, relative: str, act: Callable[[_Held, List[str]], Any], write: bool,
                 allow_empty: bool = False) -> Any:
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
        except _Refused as refused:
            return Err(refused.error)
        except OSError as error:
            return Err(_from_os(error))

    def _descend(self, held: _Held, names: List[str], make: Optional[int] = None) -> int:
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

        def act(held: _Held, names: List[str]) -> Any:
            parent = self._descend(held, names[:-1], make=dir_mode)
            try:
                return _publish(parent, names[-1], data, file_mode, self._rule)
            finally:
                os.close(parent)
        return self._beneath(dir_, relative, act, write=True)

    def append_in(self, dir_: int, relative: str, data: bytes) -> Any:
        def act(held: _Held, names: List[str]) -> Any:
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
        def act(held: _Held, names: List[str]) -> Any:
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
        def act(held: _Held, names: List[str]) -> Any:
            parent = self._descend(held, names[:-1])
            try:
                st = os.stat(names[-1], dir_fd=parent, follow_symlinks=False)
            finally:
                os.close(parent)
            return Ok(Link(st.st_mtime_ns) if stat.S_ISLNK(st.st_mode) else Entry(_metadata(st)))
        return self._beneath(dir_, relative, act, write=False)

    def list_dir_in(self, dir_: int, relative: str) -> Any:
        def act(held: _Held, names: List[str]) -> Any:
            fd = self._descend(held, names)
            try:
                found = os.listdir(fd)
            finally:
                os.close(fd)
            return Ok(found) if _unicode(found) else Err(FsError("not-unicode", relative))
        return self._beneath(dir_, relative, act, write=False, allow_empty=True)

    def read_in(self, dir_: int, relative: str) -> Any:
        def act(held: _Held, names: List[str]) -> Any:
            parent = self._descend(held, names[:-1])
            try:
                fd = _open_regular(names[-1], os.O_RDONLY, parent, relative)
            finally:
                os.close(parent)
            with os.fdopen(fd, "rb") as file:
                return Ok(file.read())
        return self._beneath(dir_, relative, act, write=False)

    def read_at_in(self, dir_: int, relative: str, window: Any) -> Any:
        def act(held: _Held, names: List[str]) -> Any:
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

    def supports_rename_in(self) -> bool:
        return self._rename is not None

    def supports_remove_dir_all_in(self) -> bool:
        return self._contained_removal

    def rename_in(self, dir_: int, from_: str, to: str) -> Any:
        rename = self._rename
        to_names = _names(to)
        if to_names is None:
            return Err(FsError("invalid-path", to))

        def act(held: _Held, names: List[str]) -> Any:
            if rename is None:
                raise _other("this host cannot rename beneath an open directory without replacing")
            if to_names[:len(names)] == names:
                raise _other(f"{to} is at or beneath {from_}")
            from_parent = self._descend(held, names[:-1])
            try:
                try:
                    to_parent = self._descend(held, to_names[:-1])
                except FileNotFoundError as error:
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
        def act(held: _Held, names: List[str]) -> Any:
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
                raise _other(f"{relative} is nested too deeply to remove (some entries may be gone)") from error
            finally:
                os.close(parent)
            return Ok(None)
        return self._beneath(dir_, relative, act, write=True)

    def _empty(self, fd: int, at: str) -> None:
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
