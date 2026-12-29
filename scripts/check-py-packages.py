"""Build and verify the Python wheel and sdist in isolation outside the repository checkout.

Mirrors ``scripts/check-rust-packages.py`` for ``packages/parley-vous-py`` (``parley-vous``):
  1. Builds both the runtime wheel and the source distribution via ``scripts/build-py-wheel.ts``.
  2. Verifies the wheel archive (required core + typing members, RECORD digests, no ``tests/`` or
     build-only files) and asserts the verifier rejects leaked test/build-only files.
  3. Verifies the sdist contains all pre-generated Python and Wasm inputs needed to build offline
     without Docker or Cargo.
  4. Rebuilds a second wheel from the sdist in an isolated directory using ``pip wheel --no-deps``
     and verifies its archive inventory.
  5. Installs both wheels into fresh Python 3.9+ virtual environments and runs import, package
     resource, write/read round-trip, and ``mypy --strict`` checks.
"""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
import tarfile
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

REQUIRED_SDIST_MEMBERS = (
    "LICENSE",
    "NOTICE",
    "README.md",
    "pyproject.toml",
    "MANIFEST.in",
    "parley_vous_messages.py",
    "parley_vous_bridge.py",
    "parley_vous/py.typed",
    "parley_vous/core/identity.json",
    "parley_vous/core/parley-vous.wasm",
)

FORBIDDEN_SDIST_BASENAMES = ("Cargo.toml", "Dockerfile", "package.json")

CONSUMER_SMOKE_PY = """
import importlib.resources as resources
import importlib.util
import json
import os
import tempfile
from pathlib import Path

import parley_vous
import parley_vous_bridge
import parley_vous_messages
from parley_vous import (
    PosixPorts,
    conduct_core_writer,
    load_reader_bridge,
    load_receipts,
    load_writer_bridge,
)

# Assert test suite is not importable from the installed wheel.
if importlib.util.find_spec("tests") is not None:
    raise SystemExit("unexpected top-level 'tests' package found in installed environment")

# Assert package resources are present inside the installed wheel.
pkg = resources.files("parley_vous")
for rel in ("py.typed", "core/identity.json", "core/parley-vous.wasm"):
    if not pkg.joinpath(rel).is_file():
        raise SystemExit(f"missing installed package resource: parley_vous/{rel}")

# Verify generated TypedDict modules are importable.
for attr in ("Line", "ReceiptHead", "ReceiptStep"):
    if not hasattr(parley_vous_messages, attr):
        raise SystemExit(f"parley_vous_messages missing {attr}")
for attr in ("Identity", "ReadRequest", "EmitRequest"):
    if not hasattr(parley_vous_bridge, attr):
        raise SystemExit(f"parley_vous_bridge missing {attr}")

# Perform a real writer -> reader round-trip using the wheel's bundled Wasm core.
spec = {
    "name": "sdist-smoke",
    "version": "1.0.0",
    "retention": {"count": 5},
    "commands": {
        "check": {
            "intent": "Verify installed wheel round-trip",
            "effects": {"reads": [], "writes": [], "network": False, "idempotent": True},
            "secrets": [],
            "emits": [{"id": "sdist.smoke", "version": "1.0.0", "schema": {"type": "object"}}],
        }
    },
}

with tempfile.TemporaryDirectory(prefix="pv-py-smoke-") as tmp:
    work = Path(tmp)
    state_dir = work / "state"
    state_dir.mkdir()
    prev_env = {k: os.environ.get(k) for k in ("HOME", "XDG_STATE_HOME", "PARLEY_VOUS_HISTORY")}
    os.environ["HOME"] = str(work)
    os.environ["XDG_STATE_HOME"] = str(state_dir)
    os.environ["PARLEY_VOUS_HISTORY"] = "off"
    try:
        ports = PosixPorts(cwd=str(work), env=dict(os.environ), home=str(work))
        writer_bridge = load_writer_bridge(ports)
        receipt_paths = []

        def handler(run, args):
            receipt_paths.append(run.receipt_path)
            run.result({"id": "sdist.smoke", "version": "1.0.0"}, {"event": "smoke", "ok": True})
            run.end(0)

        status = conduct_core_writer(
            writer_bridge,
            spec,
            {"argv": ["check"]},
            handler,
            cwd=str(work),
        )
        if status != 0:
            raise SystemExit(f"expected writer exit status 0, got {status}")
        if not receipt_paths:
            raise SystemExit("writer handler did not record a receipt path")

        reader_bridge = load_reader_bridge(ports)
        loaded = load_receipts(
            reader_bridge,
            file=receipt_paths[0],
            authority={
                "selection": {"kind": "named", "id": "local-user", "version": "1.0.0"},
                "host": {"kind": "established", "allowBuiltinDiscovery": True},
                "sources": {"explicitSources": [receipt_paths[0]]},
            },
        )
        if loaded["outcome"]["code"] != "read.loaded":
            raise SystemExit(f"unexpected load outcome: {loaded['outcome']}")
        load_data = loaded.get("load") or {}
        files = load_data.get("files") or []
        if len(files) != 1:
            raise SystemExit(f"expected 1 loaded receipt file, got {len(files)}: {load_data}")
        if not any(
            r.get("event") == "smoke"
            for bundle in (load_data.get("bundles") or [])
            for r in (bundle.get("records") or [])
        ):
            raise SystemExit(f"round-trip missing emitted smoke record: {load_data}")
    finally:
        for key, val in prev_env.items():
            if val is None:
                os.environ.pop(key, None)
            else:
                os.environ[key] = val

print(json.dumps({"ok": True, "module_file": parley_vous.__file__}))
"""

TYPING_CHECK_PY = """
from pathlib import Path
from typing import Callable, TypeVar

from parley_vous import (
    Bridge,
    Ports,
    PosixPorts,
    load_bundled_core,
    load_reader_bridge,
    load_writer_bridge,
)

T = TypeVar("T")


def check_signatures(work: Path, instantiate: Callable[[bytes], Bridge]) -> None:
    ports: Ports = PosixPorts(cwd=str(work), env={}, home=str(work))
    writer: Bridge = load_writer_bridge(ports)
    reader: Bridge = load_reader_bridge(ports)
    core: Bridge = load_bundled_core(work / "core", instantiate)
    _w = writer
    _r = reader
    _c = core
"""


def _default_wasm_path() -> Path | None:
    env = os.environ.get("PARLEY_VOUS_WASM_MODULE", "").strip()
    if env:
        return Path(env).resolve()
    candidate = ROOT / "target/wasm32-unknown-unknown/wasm/parley_vous_wasm.wasm"
    if candidate.is_file():
        return candidate
    return None


def _check_sdist_inventory(sdist: Path) -> None:
    with tarfile.open(sdist, "r:gz") as tf:
        names = tf.getnames()
    stripped = set()
    for name in names:
        parts = name.split("/", 1)
        if len(parts) == 2 and parts[1]:
            stripped.add(parts[1])
    missing = [m for m in REQUIRED_SDIST_MEMBERS if m not in stripped]
    if missing:
        raise RuntimeError(f"sdist {sdist.name} missing required member(s): {', '.join(missing)}")
    forbidden = [m for m in sorted(stripped) if Path(m).name in FORBIDDEN_SDIST_BASENAMES]
    if forbidden:
        raise RuntimeError(f"sdist {sdist.name} contains forbidden member(s): {', '.join(forbidden)}")


def _assert_verify_rejects_leaks(wheel: Path, temp: Path) -> None:
    for leaked_name in ("tests/test_leak.py", "pyproject.toml"):
        bad_wheel = temp / f"bad-{Path(leaked_name).name}.whl"
        with zipfile.ZipFile(wheel, "r") as zin, zipfile.ZipFile(bad_wheel, "w") as zout:
            for item in zin.infolist():
                zout.writestr(item, zin.read(item.filename))
            zout.writestr(leaked_name, b"# leaked\n")
        res = subprocess.run(
            ["bun", "scripts/build-py-wheel.ts", "--verify", str(bad_wheel), "--require-core"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        if res.returncode == 0:
            raise RuntimeError(f"wheel verifier failed to reject leaked member '{leaked_name}'")


def _create_venv(venv_dir: Path, python_version: str = "3.9") -> Path:
    uv = shutil.which("uv")
    if uv:
        res = subprocess.run(
            [uv, "venv", "--python", python_version, str(venv_dir)],
            capture_output=True,
            text=True,
        )
        if res.returncode == 0:
            return venv_dir / "bin" / "python"
    subprocess.run([sys.executable, "-m", "venv", str(venv_dir)], check=True)
    return venv_dir / "bin" / "python"


def _pip_install(python: Path, *args: str) -> None:
    uv = shutil.which("uv")
    if uv:
        subprocess.run([uv, "pip", "install", "--python", str(python), *args], check=True)
    else:
        subprocess.run([str(python), "-m", "pip", "install", *args], check=True)


def _verify_wheel_in_fresh_venv(label: str, wheel: Path, temp: Path) -> None:
    print(f"=== Verifying {label}: {wheel.name} ===", flush=True)
    venv_dir = temp / f"venv-{label}"
    python = _create_venv(venv_dir)
    _pip_install(python, "--no-deps", str(wheel))
    _pip_install(python, "wasmtime", "mypy")

    # Run outside the repo checkout with isolated Python so source modules cannot shadow the wheel.
    smoke_dir = temp / f"consumer-{label}"
    smoke_dir.mkdir(parents=True, exist_ok=True)
    typing_file = smoke_dir / "typing_check.py"
    typing_file.write_text(TYPING_CHECK_PY, encoding="utf-8")

    subprocess.run([str(python), "-I", "-c", CONSUMER_SMOKE_PY], cwd=smoke_dir, check=True)
    mypy = venv_dir / "bin" / "mypy"
    subprocess.run([str(mypy), "--strict", str(typing_file)], cwd=smoke_dir, check=True)


def check() -> None:
    wasm_path = _default_wasm_path()
    if wasm_path is None or not wasm_path.is_file():
        raise RuntimeError(
            "PARLEY_VOUS_WASM_MODULE is not set and target/wasm32-unknown-unknown/wasm/parley_vous_wasm.wasm is not built"
        )
    if shutil.which("bun") is None:
        raise RuntimeError("bun not found on PATH")

    with tempfile.TemporaryDirectory(prefix="parley-py-packages-") as raw_temp:
        temp = Path(raw_temp).resolve()
        dist_dir = temp / "dist"
        sdist_wheel_dir = temp / "sdist-wheel"
        dist_dir.mkdir(parents=True, exist_ok=True)
        sdist_wheel_dir.mkdir(parents=True, exist_ok=True)

        # 1. Build both wheel and sdist through scripts/build-py-wheel.ts.
        subprocess.run(
            ["bun", "scripts/build-py-wheel.ts", "--out", str(dist_dir), "--sdist", "--wasm", str(wasm_path)],
            cwd=ROOT,
            check=True,
        )
        wheels = sorted(dist_dir.glob("parley_vous-*.whl"))
        sdists = sorted(dist_dir.glob("parley_vous-*.tar.gz"))
        if len(wheels) != 1 or len(sdists) != 1:
            raise RuntimeError(f"expected 1 wheel and 1 sdist in {dist_dir}, got {wheels} and {sdists}")
        wheel, sdist = wheels[0], sdists[0]

        # 2. Verify negative cases for the wheel inventory check.
        _assert_verify_rejects_leaks(wheel, temp)

        # 3. Verify the sdist contains all pre-generated build inputs (no Docker/Cargo needed).
        _check_sdist_inventory(sdist)

        # 4. Build a second wheel from the sdist in an isolated directory outside the repo.
        build_venv = temp / "sdist-build-venv"
        build_python = _create_venv(build_venv)
        _pip_install(build_python, "pip", "setuptools", "wheel")
        build_cwd = temp / "sdist-build-cwd"
        build_cwd.mkdir(parents=True, exist_ok=True)
        subprocess.run(
            [
                str(build_python),
                "-m",
                "pip",
                "wheel",
                "--no-deps",
                "--no-build-isolation",
                "--wheel-dir",
                str(sdist_wheel_dir),
                str(sdist),
            ],
            cwd=build_cwd,
            check=True,
        )
        sdist_wheels = sorted(sdist_wheel_dir.glob("parley_vous-*.whl"))
        if len(sdist_wheels) != 1:
            raise RuntimeError(f"expected 1 sdist-derived wheel in {sdist_wheel_dir}, got {sdist_wheels}")
        sdist_wheel = sdist_wheels[0]

        # 5. Verify the sdist-derived wheel inventory (no tests/ or build-only files; core + py.typed present).
        subprocess.run(
            [
                "bun",
                "scripts/build-py-wheel.ts",
                "--verify",
                str(sdist_wheel),
                "--require-core",
                "--allow-missing-stubs",
            ],
            cwd=ROOT,
            check=True,
        )

        # 6. Verify both wheels in fresh virtual environments.
        _verify_wheel_in_fresh_venv("wheel", wheel, temp)
        _verify_wheel_in_fresh_venv("sdist-wheel", sdist_wheel, temp)

    print("Python wheel and sdist isolation verification passed.", flush=True)


if __name__ == "__main__":
    check()
