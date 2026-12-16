"""The ports a stub host gives the module to run the bridge's transcript (flyingrobots/parley-vous#311).

The same host ``crates/parley-vous-core/tests/bridge_world`` gives the core natively, so the core
takes the same paths and writes the same bytes through both:

- The filesystem is held in memory and path-based: ``creates_anchored`` is false and every
  directory-handle operation is refused with ``other``, as the trait's defaults do; it answers
  false to ``supports_rename_in`` and ``supports_remove_dir_all_in``, so it has no retention. It
  starts with ``/`` and ``/work``; every file and directory is modified at 0.
- The clock reads ``WALL`` and monotonic 0, always.
- Randomness is xorshift32 (shifts 13, 17, 5) from the state 0x2545F491, one step per byte, each
  byte the state's low eight bits after its step.
- The environment has the working directory ``/work``, ``XDG_STATE_HOME`` ``/state``, no home, and
  ``PV_UNREADABLE`` set to bytes that are not text (``not-unicode``).
"""

from __future__ import annotations

from typing import Any, Dict, List, Optional, Tuple

from stub_host import EnvError, Err, FileMetadata, FsError, IfAbsent, Ok

WALL = 1_796_181_228_333
MASK = 0xFFFF_FFFF

DONE = Ok(None)
NO_HANDLE = Err(FsError("other", "this host cannot hold a directory open"))


def _fail(tag: str, message: str) -> Any:
    return Err(FsError(tag, message))


def _parent(path: str) -> str:
    at = path.rfind("/")
    return "/" if at <= 0 else path[:at]


class MemoryHost:
    """The memory host: its ports, and what it holds once a run of calls is over."""

    def __init__(self) -> None:
        # A directory is None; a file is its bytes, shared by every name hard-linked to it.
        self.nodes: Dict[str, Optional[bytearray]] = {"/": None, "/work": None}
        self.streams: Dict[str, bytearray] = {"stdout": bytearray(), "stderr": bytearray()}
        self.state = 0x2545F491

    def files(self) -> List[Tuple[str, str]]:
        """Every file, as (path, text) sorted by path."""
        return sorted((path, bytes(data).decode("utf-8")) for path, data in self.nodes.items() if data is not None)

    def _file(self, path: str) -> Any:
        if path not in self.nodes:
            return _fail("not-found", f"{path} does not exist")
        data = self.nodes[path]
        if data is None:
            return _fail("other", f"{path} is a directory")
        return Ok(bytes(data))

    def _refused(self, path: str) -> Optional[Any]:
        if path in self.nodes:
            return _fail("already-exists", f"{path} exists")
        parent = _parent(path)
        if parent not in self.nodes:
            return _fail("not-found", f"{parent} does not exist")
        if self.nodes[parent] is not None:
            return _fail("other", f"{parent} is not a directory")
        return None

    # The filesystem port.

    def read(self, path: str) -> Any:
        return self._file(path)

    def read_at(self, path: str, window: Any) -> Any:
        result = self._file(path)
        if isinstance(result, Err):
            return result
        return Ok(result.value[window.offset:window.offset + window.max_len])

    def metadata(self, path: str) -> Any:
        if path not in self.nodes:
            return _fail("not-found", f"{path} does not exist")
        data = self.nodes[path]
        if data is None:
            return Ok(FileMetadata("directory", 0, 0))
        return Ok(FileMetadata("file", len(data), 0))

    def list_dir(self, path: str) -> Any:
        if path not in self.nodes:
            return _fail("not-found", f"{path} does not exist")
        if self.nodes[path] is not None:
            return _fail("other", f"{path} is not a directory")
        prefix = "/" if path == "/" else path + "/"
        return Ok([p[len(prefix):] for p in self.nodes
                   if p != path and p.startswith(prefix) and "/" not in p[len(prefix):]])

    def canonicalize(self, path: str) -> Any:
        return Ok(path) if path in self.nodes else _fail("not-found", f"{path} does not exist")

    def create_dir_all(self, path: str, access: str) -> Any:
        at = ""
        for part in [p for p in path.split("/") if p]:
            at = f"{at}/{part}"
            if at not in self.nodes:
                self.nodes[at] = None
            elif self.nodes[at] is not None:
                return _fail("already-exists", f"{at} is a file")
        return DONE

    def create_new(self, path: str, data: bytes, access: str) -> Any:
        refused = self._refused(path)
        if refused is not None:
            return refused
        self.nodes[path] = bytearray(data)
        return DONE

    def append(self, path: str, data: bytes, if_absent: IfAbsent) -> Any:
        if path not in self.nodes:
            if if_absent.tag == "fail":
                return _fail("not-found", f"{path} does not exist")
            return self.create_new(path, data, if_absent.access or "default")
        node = self.nodes[path]
        if node is None:
            return _fail("other", f"{path} is a directory")
        node.extend(data)
        return DONE

    def hard_link(self, existing: str, new: str) -> Any:
        if existing not in self.nodes:
            return _fail("not-found", f"{existing} does not exist")
        node = self.nodes[existing]
        if node is None:
            return _fail("other", f"{existing} is a directory")
        refused = self._refused(new)
        if refused is not None:
            return refused
        self.nodes[new] = node
        return DONE

    def remove_file(self, path: str) -> Any:
        if path not in self.nodes:
            return _fail("not-found", f"{path} does not exist")
        if self.nodes[path] is None:
            return _fail("other", f"{path} is a directory")
        del self.nodes[path]
        return DONE

    def remove_dir_all(self, path: str) -> Any:
        if path not in self.nodes:
            return _fail("not-found", f"{path} does not exist")
        for p in [p for p in self.nodes if p == path or p.startswith(path + "/")]:
            del self.nodes[p]
        return DONE

    def creates_anchored(self) -> bool:
        return False

    def open_dir(self, path: str) -> Any:
        return NO_HANDLE

    def close_dir(self, dir_: int) -> None:
        return None

    def create_new_in(self, dir_: int, relative: str, data: bytes, access: str) -> Any:
        return NO_HANDLE

    def remove_in(self, dir_: int, relative: str) -> Any:
        return NO_HANDLE

    def metadata_in(self, dir_: int, relative: str) -> Any:
        return NO_HANDLE

    def open_dir_to_read(self, path: str) -> Any:
        return NO_HANDLE

    def list_dir_in(self, dir_: int, relative: str) -> Any:
        return NO_HANDLE

    def read_in(self, dir_: int, relative: str) -> Any:
        return NO_HANDLE

    def append_in(self, dir_: int, relative: str, data: bytes) -> Any:
        return NO_HANDLE

    def read_at_in(self, dir_: int, relative: str, window: Any) -> Any:
        return NO_HANDLE

    def rename_in(self, dir_: int, from_: str, to: str) -> Any:
        return NO_HANDLE

    def remove_dir_all_in(self, dir_: int, relative: str) -> Any:
        return NO_HANDLE

    def supports_rename_in(self) -> bool:
        return False

    def supports_remove_dir_all_in(self) -> bool:
        return False

    # The streams, clock, environment and randomness ports.

    def write(self, stream: str, data: bytes) -> Any:
        self.streams[stream].extend(data)
        return Ok(None)

    def wall(self) -> int:
        return WALL

    def monotonic(self) -> int:
        return 0

    def var(self, name: str) -> Any:
        if name == "PV_UNREADABLE":
            return Err(EnvError("not-unicode", "PV_UNREADABLE is not text"))
        return Ok("/state" if name == "XDG_STATE_HOME" else None)

    def current_dir(self) -> Any:
        return Ok("/work")

    def home_dir(self) -> Any:
        return Ok(None)

    def fill(self, length: int) -> bytes:
        out = bytearray(length)
        for i in range(length):
            s = self.state
            s = (s ^ (s << 13)) & MASK
            s = (s ^ (s >> 17)) & MASK
            s = (s ^ (s << 5)) & MASK
            self.state = s
            out[i] = s & 0xFF
        return bytes(out)
