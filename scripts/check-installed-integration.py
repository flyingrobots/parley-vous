"""Installed-artifact cross-language integration check (flyingrobots/parley-vous#313).

Installs and exercises the three conforming packages consumers actually install:
  - Rust:       `crates/parley-vous` (`native_tool` example, linked directly to `parley-vous-core`)
  - TypeScript: packed `parley-vous-*.tgz` installed into a clean npm consumer prefix
  - Python:     built `parley_vous_py-*.whl` (`scripts/build-py-wheel.ts`) run via
                `uv run --no-project --with wasmtime --with <wheel>`

Each package runs `start`, `emit` (including an integer beyond 2^53 - 1 and warning diagnostic),
`end`, writes a receipt, passes `scripts/doctor.ts`, and reads the receipt back through the Rust
core. A cross-language check verifies identical protocol record shapes, exact big-integer
serialization, exit status, and reader discovery across all three packages.

Environment variables (all optional):
  - `PARLEY_VOUS_WASM_MODULE`: path to `parley_vous_wasm.wasm` (defaults to
    `target/wasm32-unknown-unknown/wasm/parley_vous_wasm.wasm` if present).
  - `PARLEY_VOUS_REQUIRE_WASM=1`: fail instead of skipping when the Wasm module is absent.
  - `PARLEY_VOUS_NPM_TGZ`: pre-built `parley-vous-*.tgz` to install instead of packing.
  - `PARLEY_VOUS_PY_WHEEL`: pre-built `parley_vous_py-*.whl` to install instead of building.
  - `PARLEY_VOUS_RUST_BIN`: pre-built `native_tool` binary to run instead of `cargo install`.
  - `PARLEY_VOUS_CARGO`: path to cargo binary (defaults to `cargo`).
  - `PARLEY_VOUS_RUSTC`: path to rustc binary (passed through as `RUSTC` if set).
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path
from typing import Any, Dict, List, Optional

ROOT = Path(__file__).resolve().parents[1]
BIG_INT_TEXT = "9007199254740993"
BIG_INT = 9007199254740993


def _default_wasm_path() -> Optional[Path]:
    env_value = os.environ.get("PARLEY_VOUS_WASM_MODULE", "").strip()
    if env_value:
        return Path(env_value)
    fallback = ROOT / "target/wasm32-unknown-unknown/wasm/parley_vous_wasm.wasm"
    if fallback.is_file():
        return fallback
    return None


def _run_doctor(stdout_bytes: bytes, stderr_bytes: bytes, receipt_path: Path, scratch: Path, tag: str) -> None:
    out_file = scratch / f"{tag}.stdout"
    err_file = scratch / f"{tag}.stderr"
    out_file.write_bytes(stdout_bytes)
    err_file.write_bytes(stderr_bytes)
    doctor = subprocess.run(
        ["bun", "run", "scripts/doctor.ts", "--stdout", str(out_file), "--stderr", str(err_file), "--receipt", str(receipt_path)],
        cwd=ROOT,
        capture_output=True,
    )
    if doctor.returncode != 0:
        raise AssertionError(
            f"doctor failed for {tag} (rc={doctor.returncode}):\n"
            f"stdout: {doctor.stdout.decode('utf-8', 'replace')}\n"
            f"stderr: {doctor.stderr.decode('utf-8', 'replace')}"
        )
    last = json.loads(doctor.stdout.splitlines()[-1])
    if not last.get("passed"):
        raise AssertionError(f"doctor did not pass for {tag}: {last!r}")


def _parse_receipt_lines(receipt_path: Path) -> List[Dict[str, Any]]:
    raw = receipt_path.read_text(encoding="utf-8").strip()
    return [json.loads(line) for line in raw.splitlines() if line.strip()]


def _extract_result_event(stdout_bytes: bytes) -> Dict[str, Any]:
    for line in stdout_bytes.decode("utf-8").splitlines():
        if not line.strip():
            continue
        parsed = json.loads(line)
        if parsed.get("event") == "result":
            return parsed
    raise AssertionError(f"no result event found in stdout: {stdout_bytes!r}")


TS_DRIVER = r"""
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { defineTool, main } from "parley-vous/write";
import { loadReceipts, queryReceipts } from "parley-vous/read";

const workDir = process.argv[2];
const outDir = process.argv[3];
mkdirSync(workDir, { recursive: true });
mkdirSync(outDir, { recursive: true });

const tool = defineTool({
  name: "sample",
  version: "1.0.0",
  retention: { count: 10 },
  commands: {
    count: {
      intent: "count one value",
      effects: { reads: [], writes: [], network: false, idempotent: true },
      secrets: [],
      emits: [{ id: "sample.result", version: "1.0.0", schema: { type: "object" } }],
    },
  },
});

let stdoutText = "";
let stderrText = "";
const env = {
  ...process.env,
  HOME: workDir,
  XDG_STATE_HOME: join(workDir, "state"),
  PARLEY_VOUS_HISTORY: "off",
};

const status = await main(
  tool,
  ["sample", "count"],
  async (run) => {
    run.result({ event: "result", value: 9007199254740993n, note: null }, { id: "sample.result", version: "1.0.0" });
    run.warning({ event: "warning", code: "sample.notice", problem: "example diagnostic" });
  },
  {
    cwd: workDir,
    env,
    history: null,
    stdout: { write: (line) => { stdoutText += line; } },
    stderr: { write: (line) => { stderrText += line; } },
  },
);

assert.equal(status, 0, `expected exit 0, got ${status}; stderr=${stderrText}`);
writeFileSync(join(outDir, "stdout.jsonl"), stdoutText, "utf8");
writeFileSync(join(outDir, "stderr.jsonl"), stderrText, "utf8");

const stdoutLines = stdoutText.trim().split("\n").map((line) => JSON.parse(line));
const receiptPath = stdoutLines[0].paths.receipt;
const runId = stdoutLines[0].run;

// Read back through parley-vous/read
const loaded = loadReceipts({ cwd: workDir, env });
assert.equal(loaded.bundles.some((b) => b.run === runId), true, `run ${runId} missing from loadReceipts`);
const answer = await queryReceipts(
  {
    asker: { tool: "sample" },
    view: "what-ran",
    window: { from: 0, to: 9007199254740991 },
  },
  { cwd: workDir, env },
);
const fmt = (v) => JSON.stringify(v, (_, x) => (typeof x === "bigint" ? x.toString() : x));
if (answer.refused !== false) assert.fail(`query refused: ${fmt(answer)}`);
if (answer.declined !== false) assert.fail(`query declined: ${fmt(answer)}`);
const digestRuns = answer.digest.runs.map((r) => r.run);
assert.equal(digestRuns.includes(runId), true, `run ${runId} missing from queryReceipts digest: ${JSON.stringify(digestRuns)}`);

assert.ok(stdoutText.includes("9007199254740993"), "big int must be serialized without float rounding");
const receiptText = readFileSync(receiptPath, "utf8");
assert.ok(receiptText.includes('"event":"end"'), "receipt must contain end event");

writeFileSync(
  join(outDir, "summary.json"),
  JSON.stringify({ status, runId, receiptPath, lensRuns: digestRuns }),
  "utf8",
);
"""


PY_DRIVER = r"""
import json
import os
import sys
from pathlib import Path

import parley_vous
from parley_vous import Ok, PosixPorts, conduct_core_writer, load_reader_bridge, load_writer_bridge, read

# Confirm we imported the installed wheel, not the repository source tree.
repo_root = Path(sys.argv[1]).resolve()
pkg_file = Path(parley_vous.__file__).resolve()
assert repo_root not in pkg_file.parents, f"imported from repo tree instead of wheel: {pkg_file}"

work_dir = Path(sys.argv[2]).resolve()
out_dir = Path(sys.argv[3]).resolve()
work_dir.mkdir(parents=True, exist_ok=True)
out_dir.mkdir(parents=True, exist_ok=True)

os.environ["HOME"] = str(work_dir)
os.environ["XDG_STATE_HOME"] = str(work_dir / "state")
os.environ["PARLEY_VOUS_HISTORY"] = "off"
os.chdir(work_dir)

stdout_buf = bytearray()
stderr_buf = bytearray()

class CapturePorts(PosixPorts):
    def write(self, stream: str, data: bytes):
        if stream == "stdout":
            stdout_buf.extend(data)
        elif stream == "stderr":
            stderr_buf.extend(data)
        return Ok(None)

spec = {
    "name": "sample",
    "version": "1.0.0",
    "retention": {"count": 10},
    "commands": {
        "count": {
            "intent": "count one value",
            "effects": {"reads": [], "writes": [], "network": False, "idempotent": True},
            "secrets": [],
            "emits": [{"id": "sample.result", "version": "1.0.0", "schema": {"type": "object"}}],
        }
    },
}

ports = CapturePorts()
writer_bridge = load_writer_bridge(ports)
holder = {}

def handler(run, args):
    assert args == [], f"expected no extra command args, got {args!r}"
    holder["runId"] = run.id
    holder["receiptPath"] = run.receipt_path
    run.result({"id": "sample.result", "version": "1.0.0"}, {"event": "result", "value": 9007199254740993, "note": None})
    run.warning({"event": "warning", "code": "sample.notice", "problem": "example diagnostic"})

status = conduct_core_writer(
    writer_bridge,
    spec,
    {"argv": ["count"]},
    handler,
    cwd=str(work_dir),
)
assert status == 0, f"expected exit 0, got {status}; stderr={stderr_buf!r}"

stdout_bytes = bytes(stdout_buf)
stderr_bytes = bytes(stderr_buf)
(out_dir / "stdout.jsonl").write_bytes(stdout_bytes)
(out_dir / "stderr.jsonl").write_bytes(stderr_bytes)

assert b"9007199254740993" in stdout_bytes, f"big int lost precision: {stdout_bytes!r}"
run_id = holder["runId"]
receipt_path = Path(holder["receiptPath"])
assert receipt_path.is_file(), f"missing receipt file: {receipt_path}"

# Read back through Python reader over the Rust Wasm core
read_stdout = bytearray()
class ReadCapturePorts(PosixPorts):
    def write(self, stream: str, data: bytes):
        if stream == "stdout":
            read_stdout.extend(data)
        return Ok(None)

reader_bridge = load_reader_bridge(ReadCapturePorts())
answer = read(
    reader_bridge,
    {
        "asker": {"tool": "sample"},
        "view": "what-ran",
        "window": {"from": 0, "to": 9007199254740991},
    },
)
outcome = answer.get("outcome", {})
assert outcome.get("code") == "read.recorded", f"unexpected read outcome: {answer!r}"
assert answer.get("status") == 0, f"unexpected read status: {answer!r}"
lens = answer.get("answer")
assert isinstance(lens, dict) and lens.get("event") == "lens", f"read answer missing lens record: {answer!r}"
runs = [r.get("run") for r in lens.get("runs", [])]
assert run_id in runs, f"run {run_id} missing from Python reader lens runs: {runs}"

(out_dir / "summary.json").write_text(
    json.dumps({"status": status, "runId": run_id, "receiptPath": str(receipt_path), "lensRuns": runs}),
    encoding="utf-8",
)
"""


class InstalledArtifactIntegration(unittest.TestCase):
    def _require_or_skip(self, condition: bool, reason: str, *, require_env: str = "PARLEY_VOUS_REQUIRE_WASM") -> None:
        if condition:
            return
        if os.environ.get(require_env) == "1":
            self.fail(reason)
        self.skipTest(reason)

    def _build_or_get_rust_bin(self, scratch: Path) -> Path:
        env_bin = os.environ.get("PARLEY_VOUS_RUST_BIN", "").strip()
        if env_bin:
            path = Path(env_bin).resolve()
            self.assertTrue(path.is_file(), f"PARLEY_VOUS_RUST_BIN does not exist: {path}")
            return path
        cargo = os.environ.get("PARLEY_VOUS_CARGO", "cargo")
        self._require_or_skip(shutil.which(cargo) is not None or Path(cargo).is_file(), f"cargo not found: {cargo}")
        install_root = scratch / "rust-install"
        env = dict(os.environ)
        if os.environ.get("PARLEY_VOUS_RUSTC"):
            env["RUSTC"] = os.environ["PARLEY_VOUS_RUSTC"]
        subprocess.run(
            [
                cargo,
                "install",
                "--locked",
                "--debug",
                "--example",
                "native_tool",
                "--path",
                str(ROOT / "crates/parley-vous"),
                "--root",
                str(install_root),
            ],
            cwd=ROOT,
            env=env,
            check=True,
        )
        return install_root / "bin/native_tool"

    def _build_or_get_npm_tgz(self, scratch: Path, wasm_path: Path) -> Path:
        env_tgz = os.environ.get("PARLEY_VOUS_NPM_TGZ", "").strip()
        if env_tgz:
            path = Path(env_tgz).resolve()
            self.assertTrue(path.is_file(), f"PARLEY_VOUS_NPM_TGZ does not exist: {path}")
            return path
        self._require_or_skip(shutil.which("bun") is not None, "bun not found")
        self._require_or_skip(shutil.which("npm") is not None, "npm not found")
        pack_dir = scratch / "npm-pack"
        pack_dir.mkdir(parents=True, exist_ok=True)
        env = {**os.environ, "PARLEY_VOUS_WASM_MODULE": str(wasm_path)}
        # Try the repository's pinned pack first; if the locally built Wasm module comes
        # from a different host toolchain than the committed identity.json pin, stage a
        # clean copy under scratch and generate its matching identity.json via pack-core.ts.
        pinned = subprocess.run(
            ["bun", "run", "--cwd", "packages/parley-vous", "build:package"],
            cwd=ROOT,
            env=env,
            capture_output=True,
            text=True,
        )
        if pinned.returncode == 0:
            subprocess.run(
                ["npm", "pack", "--ignore-scripts", "--workspace", "parley-vous", "--pack-destination", str(pack_dir)],
                cwd=ROOT,
                env=env,
                check=True,
            )
        else:
            stage_pkg = scratch / "npm-stage" / "parley-vous"
            shutil.copytree(
                ROOT / "packages/parley-vous",
                stage_pkg,
                ignore=shutil.ignore_patterns("node_modules", "dist"),
            )
            subprocess.run(
                ["bun", "scripts/pack-core.ts", str(wasm_path), str(stage_pkg / "core")],
                cwd=ROOT,
                env=env,
                check=True,
            )
            subprocess.run(
                ["bun", "run", "--cwd", "packages/parley-vous", "build:writer"],
                cwd=ROOT,
                env=env,
                check=True,
            )
            (stage_pkg / "dist").mkdir(parents=True, exist_ok=True)
            shutil.copy2(ROOT / "packages/parley-vous/dist/write.js", stage_pkg / "dist/write.js")
            subprocess.run(
                ["npm", "pack", "--ignore-scripts", str(stage_pkg), "--pack-destination", str(pack_dir)],
                cwd=ROOT,
                env=env,
                check=True,
            )
        tarballs = sorted(pack_dir.glob("parley-vous-*.tgz"))
        self.assertEqual(len(tarballs), 1, f"expected 1 tarball in {pack_dir}, found {tarballs}")
        return tarballs[0]

    def _build_or_get_py_wheel(self, scratch: Path, wasm_path: Path) -> Path:
        env_wheel = os.environ.get("PARLEY_VOUS_PY_WHEEL", "").strip()
        if env_wheel:
            path = Path(env_wheel).resolve()
            self.assertTrue(path.is_file(), f"PARLEY_VOUS_PY_WHEEL does not exist: {path}")
            return path
        self._require_or_skip(shutil.which("bun") is not None, "bun not found")
        self._require_or_skip(shutil.which("uv") is not None, "uv not found")
        wheel_dir = scratch / "py-dist"
        wheel_dir.mkdir(parents=True, exist_ok=True)
        subprocess.run(
            ["bun", "scripts/build-py-wheel.ts", "--out", str(wheel_dir), "--wasm", str(wasm_path)],
            cwd=ROOT,
            check=True,
        )
        wheels = sorted(wheel_dir.glob("parley_vous_py-*.whl"))
        self.assertEqual(len(wheels), 1, f"expected 1 wheel in {wheel_dir}, found {wheels}")
        return wheels[0]

    def test_installed_rust_ts_python_roundtrip(self) -> None:
        wasm_path = _default_wasm_path()
        self._require_or_skip(
            wasm_path is not None and wasm_path.is_file(),
            "PARLEY_VOUS_WASM_MODULE is not set and target/wasm32-unknown-unknown/wasm/parley_vous_wasm.wasm is not built",
        )
        assert wasm_path is not None

        with tempfile.TemporaryDirectory(prefix="pv-313-") as raw_scratch:
            scratch = Path(raw_scratch).resolve()

            # 1. Rust installed artifact
            rust_bin = self._build_or_get_rust_bin(scratch)
            rust_work = scratch / "rust-work"
            rust_work.mkdir(parents=True, exist_ok=True)
            rust_env = {
                **os.environ,
                "HOME": str(rust_work),
                "XDG_STATE_HOME": str(rust_work / "state"),
                "PARLEY_VOUS_HISTORY": "off",
            }
            rust_bad = subprocess.run([rust_bin, b"private-\xff"], cwd=rust_work, env=rust_env, capture_output=True)
            self.assertNotEqual(rust_bad.returncode, 0)
            self.assertEqual(rust_bad.stdout, b"")
            self.assertIn(b"bridge.not_unicode", rust_bad.stderr)
            self.assertNotIn(b"private-", rust_bad.stderr)

            rust_count = subprocess.run([rust_bin, "count"], cwd=rust_work, env=rust_env, capture_output=True)
            self.assertEqual(rust_count.returncode, 0, rust_count.stderr)
            rust_stdout_lines = [json.loads(line) for line in rust_count.stdout.splitlines()]
            rust_run_id = rust_stdout_lines[0]["run"]
            rust_receipt = Path(rust_stdout_lines[0]["paths"]["receipt"])
            self.assertIn(BIG_INT_TEXT.encode("ascii"), rust_count.stdout)
            _run_doctor(rust_count.stdout, rust_count.stderr, rust_receipt, scratch, "rust")

            rust_query = subprocess.run([rust_bin, "query"], cwd=rust_work, env=rust_env, capture_output=True)
            self.assertEqual(rust_query.returncode, 0, rust_query.stderr)
            rust_lens = next(json.loads(line) for line in rust_query.stdout.splitlines() if json.loads(line).get("event") == "lens")
            self.assertIn(rust_run_id, [r["run"] for r in rust_lens["runs"]])

            # 2. TypeScript packed artifact installed into clean consumer directory
            tgz = self._build_or_get_npm_tgz(scratch, wasm_path)
            ts_consumer = scratch / "ts-consumer"
            ts_consumer.mkdir(parents=True, exist_ok=True)
            subprocess.run(["npm", "install", "--ignore-scripts", "--prefix", str(ts_consumer), str(tgz)], cwd=scratch, check=True)
            ts_driver_path = ts_consumer / "driver.mjs"
            ts_driver_path.write_text(TS_DRIVER, encoding="utf-8")
            ts_work = scratch / "ts-work"
            ts_out = scratch / "ts-out"
            ts_proc = subprocess.run(["bun", str(ts_driver_path), str(ts_work), str(ts_out)], cwd=ts_consumer, capture_output=True, text=True)
            self.assertEqual(ts_proc.returncode, 0, f"TS driver failed:\nstdout={ts_proc.stdout}\nstderr={ts_proc.stderr}")
            ts_summary = json.loads((ts_out / "summary.json").read_text(encoding="utf-8"))
            ts_stdout = (ts_out / "stdout.jsonl").read_bytes()
            ts_stderr = (ts_out / "stderr.jsonl").read_bytes()
            ts_receipt = Path(ts_summary["receiptPath"])
            _run_doctor(ts_stdout, ts_stderr, ts_receipt, scratch, "ts")

            # 3. Python wheel installed into clean uv environment
            wheel = self._build_or_get_py_wheel(scratch, wasm_path)
            py_work = scratch / "py-work"
            py_out = scratch / "py-out"
            py_driver_path = scratch / "py_driver.py"
            py_driver_path.write_text(PY_DRIVER, encoding="utf-8")
            py_proc = subprocess.run(
                [
                    "uv",
                    "run",
                    "--no-project",
                    "--with",
                    "wasmtime",
                    "--with",
                    str(wheel),
                    "python",
                    str(py_driver_path),
                    str(ROOT),
                    str(py_work),
                    str(py_out),
                ],
                cwd=scratch,
                capture_output=True,
                text=True,
            )
            self.assertEqual(py_proc.returncode, 0, f"Python driver failed:\nstdout={py_proc.stdout}\nstderr={py_proc.stderr}")
            py_summary = json.loads((py_out / "summary.json").read_text(encoding="utf-8"))
            py_stdout = (py_out / "stdout.jsonl").read_bytes()
            py_stderr = (py_out / "stderr.jsonl").read_bytes()
            py_receipt = Path(py_summary["receiptPath"])
            _run_doctor(py_stdout, py_stderr, py_receipt, scratch, "py")

            # 4. Cross-language parity assertions
            rust_result = _extract_result_event(rust_count.stdout)
            ts_result = _extract_result_event(ts_stdout)
            py_result = _extract_result_event(py_stdout)

            for label, rec in (("rust", rust_result), ("ts", ts_result), ("py", py_result)):
                with self.subTest(package=label):
                    self.assertEqual(rec.get("_schema"), {"id": "sample.result", "version": "1.0.0"})
                    self.assertEqual(rec.get("value"), BIG_INT)

            # Omitted vs null: TS and Python both wrote note: null, and it must survive verbatim.
            self.assertIn("note", ts_result)
            self.assertIsNone(ts_result["note"])
            self.assertIn("note", py_result)
            self.assertIsNone(py_result["note"])
            self.assertNotIn("note", rust_result)

            # Every receipt ends cleanly with event == "end" and status == 0.
            for label, path in (("rust", rust_receipt), ("ts", ts_receipt), ("py", py_receipt)):
                lines = _parse_receipt_lines(path)
                self.assertEqual(lines[-1].get("event"), "end", f"{label} receipt missing final end line")
                self.assertEqual(lines[-1].get("status"), 0, f"{label} receipt end status != 0")


if __name__ == "__main__":
    unittest.main()
