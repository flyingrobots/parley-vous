"""Synchronous byte transport for the Parley-vous core bridge (ADR 0001).

Guards against re-entrant guest calls and discards the instance after any trap or host exception
out of a call so a poisoned linear memory is never reused.
"""

from __future__ import annotations

from typing import Any, Callable, List, Optional, Set

from .abi import PREFIX, GuestMemory, _i32, _require_wasmtime, _u32, _unsigned, create_engine, define_imports
from .ports import Ok, Ports


class BridgeError(RuntimeError):
    """Raised when the WebAssembly bridge instance cannot be entered or was discarded."""


class _TrackedPorts:
    """Tracks directory handles opened by a single Bridge instance for safe cleanup on discard."""

    def __init__(self, ports: Ports) -> None:
        self._ports = ports
        self._held: Set[int] = set()

    def open_dir(self, path: str) -> Any:
        res = self._ports.open_dir(path)
        if isinstance(res, Ok) and isinstance(res.value, int) and not isinstance(res.value, bool):
            self._held.add(res.value)
        return res

    def open_dir_to_read(self, path: str) -> Any:
        res = self._ports.open_dir_to_read(path)
        if isinstance(res, Ok) and isinstance(res.value, int) and not isinstance(res.value, bool):
            self._held.add(res.value)
        return res

    def close_dir(self, dir_: int) -> None:
        self._held.discard(dir_)
        self._ports.close_dir(dir_)

    def release_all(self) -> None:
        for handle in list(self._held):
            self._held.discard(handle)
            try:
                self._ports.close_dir(handle)
            except OSError:
                pass

    def __getattr__(self, name: str) -> Any:
        return getattr(self._ports, name)


class Bridge:
    """Lifted bridge exports from ``wit/parley-vous.wit``."""

    def __init__(self, module_bytes: bytes, ports: Ports, engine: Optional[Any] = None) -> None:
        wt = _require_wasmtime()
        self._engine = engine if engine is not None else create_engine()
        self._store = wt.Store(self._engine)
        self._exports: Optional[Any] = None
        self._discarded = False
        self._active = False
        self._tracked_ports = _TrackedPorts(ports)

        def memory() -> Any:
            live = self._live()
            value = live["memory"]
            if not isinstance(value, wt.Memory):
                raise BridgeError("the module exports no memory")
            return value

        self._mem = GuestMemory(
            lambda at, length: bytes(memory().read(self._store, at, at + length)),
            lambda at, data: memory().write(self._store, data, at),
            lambda align, size: self._live()["cabi_realloc"](self._store, 0, 0, align, size),
        )
        linker = wt.Linker(self._engine)
        define_imports(linker, self._mem, self._tracked_ports)  # type: ignore[arg-type]
        module = wt.Module(self._engine, bytes(module_bytes))
        instance = linker.instantiate(self._store, module)
        self._exports = instance.exports(self._store)

    def _live(self) -> Any:
        if self._discarded:
            raise BridgeError("the WebAssembly instance was discarded after a trap")
        if self._exports is None:
            raise BridgeError("the WebAssembly instance is not ready")
        return self._exports

    def _invoke(self, name: str, lower: Callable[[], List[int]]) -> bytes:
        exports = self._live()
        if self._active:
            raise BridgeError("a WebAssembly call is already in progress")
        self._active = True
        try:
            symbol = f"{PREFIX}bridge#{name}"
            args = lower()
            ret = _u32(exports[symbol](self._store, *[_i32(a) for a in args]))
            try:
                return self._mem.bytes_at(ret)
            finally:
                exports[f"cabi_post_{symbol}"](self._store, ret)
        except BaseException:
            self._discarded = True
            self._exports = None
            self._tracked_ports.release_all()
            raise
        finally:
            self._active = False

    def _run(self, handle: int) -> int:
        return _unsigned(handle, 32, "run handle")

    def identity(self) -> bytes:
        return self._invoke("identity", lambda: [])

    def direct_run(self, request: bytes) -> bytes:
        return self._invoke("direct-run", lambda: list(self._mem.put_bytes(request)))

    def writer_operation(self, run: int, request: bytes) -> bytes:
        rid = self._run(run)
        return self._invoke("writer-operation", lambda: [rid, *self._mem.put_bytes(request)])

    def rank_standalone(self, request: bytes) -> bytes:
        return self._invoke("rank-standalone", lambda: list(self._mem.put_bytes(request)))

    def digest_tree(self, request: bytes) -> bytes:
        return self._invoke("digest-tree", lambda: list(self._mem.put_bytes(request)))

    def retain_history(self, request: bytes) -> bytes:
        return self._invoke("retain-history", lambda: list(self._mem.put_bytes(request)))

    def plan_invocation(self, declaration: bytes, configuration: bytes) -> bytes:
        return self._invoke(
            "plan-invocation",
            lambda: [*self._mem.put_bytes(declaration), *self._mem.put_bytes(configuration)],
        )

    def identify_start(self, declaration: bytes, configuration: bytes) -> bytes:
        return self._invoke(
            "identify-start",
            lambda: [*self._mem.put_bytes(declaration), *self._mem.put_bytes(configuration)],
        )

    def reserve_start(self, run: int) -> bytes:
        rid = self._run(run)
        return self._invoke("reserve-start", lambda: [rid])

    def complete_start(self, run: int, resolution: bytes) -> bytes:
        rid = self._run(run)
        return self._invoke("complete-start", lambda: [rid, *self._mem.put_bytes(resolution)])

    def run_state(self, run: int) -> bytes:
        rid = self._run(run)
        return self._invoke("run-state", lambda: [rid])

    def start(self, declaration: bytes, configuration: bytes) -> bytes:
        return self._invoke(
            "start",
            lambda: [*self._mem.put_bytes(declaration), *self._mem.put_bytes(configuration)],
        )

    def capture(self, run: int, request: bytes) -> bytes:
        rid = self._run(run)
        return self._invoke("capture", lambda: [rid, *self._mem.put_bytes(request)])

    def uncaught(self, run: int, request: bytes) -> bytes:
        rid = self._run(run)
        return self._invoke("uncaught", lambda: [rid, *self._mem.put_bytes(request)])

    def input(self, run: int, request: bytes) -> bytes:
        rid = self._run(run)
        return self._invoke("input", lambda: [rid, *self._mem.put_bytes(request)])

    def emit(self, run: int, request: bytes) -> bytes:
        rid = self._run(run)
        return self._invoke("emit", lambda: [rid, *self._mem.put_bytes(request)])

    def end(self, run: int, status: int) -> bytes:
        rid = self._run(run)
        code = _unsigned(status, 8, "exit status")
        return self._invoke("end", lambda: [rid, code])

    def abort(self, run: int) -> bytes:
        rid = self._run(run)
        return self._invoke("abort", lambda: [rid])

    def close(self, run: int) -> bytes:
        rid = self._run(run)
        return self._invoke("close", lambda: [rid])

    def load_receipts(self, request: bytes) -> bytes:
        return self._invoke("load-receipts", lambda: list(self._mem.put_bytes(request)))

    def plan_query(self, request: bytes) -> bytes:
        return self._invoke("plan-query", lambda: list(self._mem.put_bytes(request)))

    def plan_open(self, request: bytes) -> bytes:
        return self._invoke("plan-open", lambda: list(self._mem.put_bytes(request)))

    def read(self, request: bytes) -> bytes:
        return self._invoke("read", lambda: list(self._mem.put_bytes(request)))


def instantiate_bridge(module_bytes: bytes, ports: Ports, engine: Optional[Any] = None) -> Bridge:
    """Create an independent core instance bound to ``ports``."""
    return Bridge(module_bytes, ports, engine=engine)
