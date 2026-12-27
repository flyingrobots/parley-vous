"""Port types for the Parley-vous core WebAssembly interface (wit/parley-vous.wit).

These dataclasses represent the values that cross the 33 port imports between a Python host and
the Rust core module. The core holds every protocol rule; a host only provides operating-system
capabilities described by these types.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Any, List, Optional, Protocol, Union

# Integer codes match each case's position in wit/parley-vous.wit.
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
class ByteWindow:
    offset: int
    max_len: int


@dataclass(frozen=True)
class IfAbsent:
    tag: str  # "fail" or "create"
    access: Optional[str] = None  # create only


class Ports(Protocol):
    """The 33 port operations imported by ``wit/parley-vous.wit``."""

    def read(self, path: str) -> Union[Ok, Err]: ...
    def read_at(self, path: str, window: ByteWindow) -> Union[Ok, Err]: ...
    def metadata(self, path: str) -> Union[Ok, Err]: ...
    def list_dir(self, path: str) -> Union[Ok, Err]: ...
    def canonicalize(self, path: str) -> Union[Ok, Err]: ...
    def create_dir_all(self, path: str, access: str) -> Union[Ok, Err]: ...
    def create_new(self, path: str, data: bytes, access: str) -> Union[Ok, Err]: ...
    def append(self, path: str, data: bytes, if_absent: IfAbsent) -> Union[Ok, Err]: ...
    def hard_link(self, existing: str, created: str) -> Union[Ok, Err]: ...
    def remove_file(self, path: str) -> Union[Ok, Err]: ...
    def remove_dir_all(self, path: str) -> Union[Ok, Err]: ...
    def write(self, stream: str, data: bytes) -> Union[Ok, Err]: ...
    def wall(self) -> int: ...
    def monotonic(self) -> int: ...
    def var(self, name: str) -> Union[Ok, Err]: ...
    def current_dir(self) -> Union[Ok, Err]: ...
    def home_dir(self) -> Union[Ok, Err]: ...
    def fill(self, length: int) -> bytes: ...
    def creates_anchored(self) -> bool: ...
    def open_dir(self, path: str) -> Union[Ok, Err]: ...
    def close_dir(self, dir_: int) -> None: ...
    def create_new_in(self, dir_: int, relative: str, data: bytes, access: str) -> Union[Ok, Err]: ...
    def remove_in(self, dir_: int, relative: str) -> Union[Ok, Err]: ...
    def metadata_in(self, dir_: int, relative: str) -> Union[Ok, Err]: ...
    def open_dir_to_read(self, path: str) -> Union[Ok, Err]: ...
    def list_dir_in(self, dir_: int, relative: str) -> Union[Ok, Err]: ...
    def read_in(self, dir_: int, relative: str) -> Union[Ok, Err]: ...
    def append_in(self, dir_: int, relative: str, data: bytes) -> Union[Ok, Err]: ...
    def read_at_in(self, dir_: int, relative: str, window: ByteWindow) -> Union[Ok, Err]: ...
    def rename_in(self, dir_: int, from_: str, to: str) -> Union[Ok, Err]: ...
    def remove_dir_all_in(self, dir_: int, relative: str) -> Union[Ok, Err]: ...
    def supports_rename_in(self) -> bool: ...
    def supports_remove_dir_all_in(self) -> bool: ...
