"""Installed-artifact cross-language integration check (flyingrobots/parley-vous#313).

Installs and exercises the three conforming packages consumers actually install:
  - Rust:       `crates/parley-vous` (`native_tool` example, linked directly to `parley-vous-core`)
  - TypeScript: packed `parley-vous-*.tgz` installed into a clean npm consumer prefix
  - Python:     built `parley_vous-*.whl` (`scripts/build-py-wheel.ts`) run via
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
  - `PARLEY_VOUS_PY_WHEEL`: pre-built `parley_vous-*.whl` to install instead of building.
  - `PARLEY_VOUS_RUST_BIN`: pre-built `native_tool` binary to run instead of `cargo install`.
  - `PARLEY_VOUS_CARGO`: path to cargo binary (defaults to `cargo`).
  - `PARLEY_VOUS_RUSTC`: path to rustc binary (passed through as `RUSTC` if set).
"""

from __future__ import annotations

import json
import os
import pwd
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from typing import Any, Dict, List, Optional

ROOT = Path(__file__).resolve().parents[1]
BIG_INT_TEXT = "9007199254740993"
BIG_INT = 9007199254740993
FIXED_WALL_MS = 1_700_000_000_000
FIXED_MONOTONIC_NS = 1_000_000_000
FIXED_ENTROPY_BYTE = 0x42
SECRET_VALUE = "pv-boundary-secret-8675309"


def _make_isolated_env(
    work_dir: Path,
    *,
    state_home: Optional[Path] = None,
    history: str = "off",
    extra: Optional[Dict[str, str]] = None,
) -> Dict[str, str]:
    env = {
        **os.environ,
        "HOME": str(work_dir),
        "XDG_STATE_HOME": str(state_home if state_home is not None else work_dir / "state"),
        "PARLEY_VOUS_HISTORY": history,
    }
    if extra:
        env.update(extra)
    return env


def _assert_secret_absent(secret: str, label: str, **streams: bytes) -> None:
    needle = secret.encode("utf-8")
    for stream_name, data in streams.items():
        if needle in data:
            raise AssertionError(f"secret leaked into {label}.{stream_name}")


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
const authority = {
  selection: { kind: "named", id: "local-user", version: "1.0.0" },
  host: { kind: "established", allowBuiltinDiscovery: true },
  sources: { builtinDiscovery: true },
};
const loaded = loadReceipts({ cwd: workDir, env, authority });
assert.equal(loaded.bundles.some((b) => b.run === runId), true, `run ${runId} missing from loadReceipts`);
const answer = await queryReceipts(
  {
    asker: { tool: "sample" },
    view: "what-ran",
    window: { from: 0, to: 9007199254740991 },
  },
  { cwd: workDir, env, authority },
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
    authority={
        "selection": {"kind": "named", "id": "local-user", "version": "1.0.0"},
        "host": {
            "kind": "established",
            "sources": [],
            "allowEnvVars": [],
            "allowBuiltinDiscovery": True,
        },
        "sources": {"explicitSources": [], "builtinDiscovery": True},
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


TS_BOUNDARIES_DRIVER = r"""
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { defineTool, main, ParleyRedactionConflict } from "parley-vous/write";

const scratch = process.argv[2];
const outDir = process.argv[3];
const fixedWallMs = Number(process.argv[4]);
const secret = process.argv[5];
mkdirSync(scratch, { recursive: true });
mkdirSync(outDir, { recursive: true });

function makeEnv(workDir, stateHome = join(workDir, "state"), extra = {}) {
  return {
    ...process.env,
    HOME: workDir,
    XDG_STATE_HOME: stateHome,
    PARLEY_VOUS_HISTORY: "off",
    ...extra,
  };
}

const tool = defineTool({
  name: "boundary-sample",
  version: "1.0.0",
  retention: { count: 10 },
  commands: {
    clock: {
      intent: "emit with a controlled clock",
      effects: { reads: [], writes: [], network: false, idempotent: true },
      secrets: [],
      emits: [{ id: "boundary.clock", version: "1.0.0", schema: { type: "object" } }],
    },
    redact: {
      intent: "emit a declared secret to verify redaction",
      effects: { reads: [], writes: [], network: false, idempotent: true },
      secrets: ["--token", "SAMPLE_SECRET_TOKEN"],
      emits: [{ id: "boundary.redacted", version: "1.0.0", schema: { type: "object" } }],
    },
    withhold: {
      intent: "emit a valid secret string that fails schema validation after redaction",
      effects: { reads: [], writes: [], network: false, idempotent: true },
      secrets: ["--token", "SAMPLE_SECRET_TOKEN"],
      emits: [{
        id: "boundary.withhold",
        version: "1.0.0",
        schema: {
          type: "object",
          properties: { value: { type: "string", minLength: 20 } },
          required: ["value"],
        },
      }],
    },
  },
});

// 1. Controlled clock
{
  const work = join(scratch, "clock");
  mkdirSync(work, { recursive: true });
  let stdoutText = "";
  let stderrText = "";
  const status = await main(
    tool,
    ["boundary-sample", "clock"],
    async (run) => {
      run.result({ event: "result", ok: true }, { id: "boundary.clock", version: "1.0.0" });
    },
    {
      cwd: work,
      env: makeEnv(work),
      now: () => fixedWallMs,
      history: null,
      stdout: { write: (line) => { stdoutText += line; } },
      stderr: { write: (line) => { stderrText += line; } },
    },
  );
  assert.equal(status, 0, `clock run failed: status=${status} stderr=${stderrText}`);
  const first = JSON.parse(stdoutText.trim().split("\n")[0]);
  assert.equal(
    first.t,
    fixedWallMs,
    `expected controlled clock timestamp ${fixedWallMs}, got ${JSON.stringify(first.t)}`,
  );
}

// 2. Redaction
let redactReceipt = "";
{
  const work = join(scratch, "redact");
  mkdirSync(work, { recursive: true });
  let stdoutText = "";
  let stderrText = "";
  const status = await main(
    tool,
    ["boundary-sample", "redact"],
    async (run) => {
      run.step("used secret", secret);
      run.warning({ event: "warning", code: "sample.secret_warn", problem: `warn ${secret}` });
      run.result({ event: "result", token_was: secret, nested: { k: secret } }, { id: "boundary.redacted", version: "1.0.0" });
    },
    {
      cwd: work,
      env: makeEnv(work, join(work, "state"), { SAMPLE_SECRET_TOKEN: secret }),
      now: () => fixedWallMs,
      history: null,
      stdout: { write: (line) => { stdoutText += line; } },
      stderr: { write: (line) => { stderrText += line; } },
    },
  );
  assert.equal(status, 0, `redact run failed: status=${status} stderr=${stderrText}`);
  redactReceipt = JSON.parse(stdoutText.trim().split("\n")[0]).paths.receipt;
  const receiptText = readFileSync(redactReceipt, "utf8");
  assert.ok(!stdoutText.includes(secret), "secret leaked to TS stdout");
  assert.ok(!stderrText.includes(secret), "secret leaked to TS stderr");
  assert.ok(!receiptText.includes(secret), "secret leaked to TS receipt");
  assert.ok(receiptText.includes("redaction"), "expected redaction event in TS receipt");
  writeFileSync(join(outDir, "redact.stdout"), stdoutText, "utf8");
  writeFileSync(join(outDir, "redact.stderr"), stderrText, "utf8");
}

// 3. Withholding (redaction breaks declared schema -> withheld, status 4, no leak)
{
  const work = join(scratch, "withhold");
  mkdirSync(work, { recursive: true });
  let stdoutText = "";
  let stderrText = "";
  let caughtConflict = false;
  const status = await main(
    tool,
    ["boundary-sample", "withhold"],
    async (run) => {
      try {
        run.result({ event: "result", value: secret }, { id: "boundary.withhold", version: "1.0.0" });
      } catch (err) {
        if (err instanceof ParleyRedactionConflict) caughtConflict = true;
        throw err;
      }
    },
    {
      cwd: work,
      env: makeEnv(work, join(work, "state"), { SAMPLE_SECRET_TOKEN: secret }),
      now: () => fixedWallMs,
      history: null,
      stdout: { write: (line) => { stdoutText += line; } },
      stderr: { write: (line) => { stderrText += line; } },
    },
  );
  assert.equal(caughtConflict, true, "expected ParleyRedactionConflict when redaction invalidates schema");
  assert.equal(status, 4, `expected exit status 4 for withheld record, got ${status}`);
  const first = JSON.parse(stdoutText.trim().split("\n")[0]);
  const receiptText = readFileSync(first.paths.receipt, "utf8");
  assert.ok(!stdoutText.includes(secret), "secret leaked to TS stdout on withhold");
  assert.ok(!stderrText.includes(secret), "secret leaked to TS stderr on withhold");
  assert.ok(!receiptText.includes(secret), "secret leaked to TS receipt on withhold");
  assert.ok(stderrText.includes("redaction.schema_conflict"), `expected redaction.schema_conflict in stderr: ${stderrText}`);
}

// 4. Sink failure (throwing stdout sink)
{
  const work = join(scratch, "sink-fail");
  mkdirSync(work, { recursive: true });
  let stderrText = "";
  const status = await main(
    tool,
    ["boundary-sample", "clock"],
    async (run) => {
      run.result({ event: "result", ok: true }, { id: "boundary.clock", version: "1.0.0" });
    },
    {
      cwd: work,
      env: makeEnv(work),
      now: () => fixedWallMs,
      history: null,
      stdout: { write: () => { throw new Error("broken stdout pipe"); } },
      stderr: { write: (line) => { stderrText += line; } },
    },
  );
  assert.notEqual(status, 0, "expected nonzero exit status on broken TS stdout sink");
}

// 5. Directory-handle capability behavior: clean cwd creates .parley-vous/receipts;
//    regular file at .parley-vous fails nonzero.
let capReceipt = "";
{
  const work = join(scratch, "dir-cap");
  mkdirSync(work, { recursive: true });
  let stdoutText = "";
  let stderrText = "";
  const status = await main(
    tool,
    ["boundary-sample", "clock"],
    async (run) => {
      run.result({ event: "result", ok: true }, { id: "boundary.clock", version: "1.0.0" });
    },
    {
      cwd: work,
      env: makeEnv(work),
      now: () => fixedWallMs,
      history: null,
      stdout: { write: (line) => { stdoutText += line; } },
      stderr: { write: (line) => { stderrText += line; } },
    },
  );
  assert.equal(status, 0, `expected receipt dir creation to succeed, got ${status}: ${stderrText}`);
  capReceipt = JSON.parse(stdoutText.trim().split("\n")[0]).paths.receipt;
  assert.ok(capReceipt.startsWith(join(work, ".parley-vous", "receipts")), `unexpected receipt path: ${capReceipt}`);
  writeFileSync(join(outDir, "cap.stdout"), stdoutText, "utf8");
  writeFileSync(join(outDir, "cap.stderr"), stderrText, "utf8");
}
{
  const work = join(scratch, "dir-file");
  mkdirSync(work, { recursive: true });
  writeFileSync(join(work, ".parley-vous"), "blocker", "utf8");
  const stateBlocker = join(work, "state-blocker");
  writeFileSync(stateBlocker, "blocker", "utf8");
  let stdoutText = "";
  let stderrText = "";
  const status = await main(
    tool,
    ["boundary-sample", "clock"],
    async (run) => {
      run.result({ event: "result", ok: true }, { id: "boundary.clock", version: "1.0.0" });
    },
    {
      cwd: work,
      env: makeEnv(work, stateBlocker),
      now: () => fixedWallMs,
      history: null,
      stdout: { write: (line) => { stdoutText += line; } },
      stderr: { write: (line) => { stderrText += line; } },
    },
  );
  assert.notEqual(status, 0, "expected nonzero exit status when both .parley-vous and XDG_STATE_HOME are regular files");
}

// 6. Invalid input: unknown command & non-finite number
{
  const work = join(scratch, "bad-cmd");
  mkdirSync(work, { recursive: true });
  let stdoutText = "";
  let stderrText = "";
  const status = await main(
    tool,
    ["boundary-sample", "does-not-exist"],
    async () => {},
    {
      cwd: work,
      env: makeEnv(work),
      now: () => fixedWallMs,
      history: null,
      stdout: { write: (line) => { stdoutText += line; } },
      stderr: { write: (line) => { stderrText += line; } },
    },
  );
  assert.notEqual(status, 0, "expected nonzero exit status for unknown TS command");
}
{
  const work = join(scratch, "bad-number");
  mkdirSync(work, { recursive: true });
  let stdoutText = "";
  let stderrText = "";
  const status = await main(
    tool,
    ["boundary-sample", "clock"],
    async (run) => {
      run.result({ event: "result", bad: Number.NaN }, { id: "boundary.clock", version: "1.0.0" });
    },
    {
      cwd: work,
      env: makeEnv(work),
      now: () => fixedWallMs,
      history: null,
      stdout: { write: (line) => { stdoutText += line; } },
      stderr: { write: (line) => { stderrText += line; } },
    },
  );
  assert.notEqual(status, 0, "expected nonzero exit status when emitting NaN in TS");
  assert.ok(!stdoutText.includes("NaN"), "NaN must never be written to stdout");
}

writeFileSync(
  join(outDir, "boundaries.json"),
  JSON.stringify({ redactReceipt, capReceipt }),
  "utf8",
);
"""


PY_BOUNDARIES_DRIVER = r"""
import json
import os
import sys
from pathlib import Path

import parley_vous
from parley_vous import (
    Err,
    Ok,
    PosixPorts,
    RedactionConflictError,
    conduct_core_writer,
    load_writer_bridge,
)

repo_root = Path(sys.argv[1]).resolve()
pkg_file = Path(parley_vous.__file__).resolve()
assert repo_root not in pkg_file.parents, f"imported from repo tree instead of wheel: {pkg_file}"

scratch = Path(sys.argv[2]).resolve()
out_dir = Path(sys.argv[3]).resolve()
fixed_wall_ms = int(sys.argv[4])
fixed_monotonic_ns = int(sys.argv[5])
fixed_entropy_byte = int(sys.argv[6])
secret = sys.argv[7]
scratch.mkdir(parents=True, exist_ok=True)
out_dir.mkdir(parents=True, exist_ok=True)


class FixturePorts(PosixPorts):
    def __init__(self, *, stdout_buf, stderr_buf, fail_stdout=False, **kwargs):
        super().__init__(**kwargs)
        self._stdout_buf = stdout_buf
        self._stderr_buf = stderr_buf
        self._fail_stdout = fail_stdout
        self._mono = fixed_monotonic_ns

    def wall(self) -> int:
        return fixed_wall_ms

    def monotonic(self) -> int:
        val = self._mono
        self._mono += 1_000
        return val

    def fill(self, length: int) -> bytes:
        return bytes([fixed_entropy_byte]) * length

    def write(self, stream: str, data: bytes):
        if stream == "stdout":
            if self._fail_stdout:
                return Err("broken stdout pipe")
            self._stdout_buf.extend(data)
        elif stream == "stderr":
            self._stderr_buf.extend(data)
        return Ok(None)


def make_env(work_dir: Path, state_home=None, extra=None):
    env = {
        **os.environ,
        "HOME": str(work_dir),
        "XDG_STATE_HOME": str(state_home if state_home is not None else work_dir / "state"),
        "PARLEY_VOUS_HISTORY": "off",
    }
    if extra:
        env.update(extra)
    return env


spec = {
    "name": "boundary-sample",
    "version": "1.0.0",
    "retention": {"count": 10},
    "commands": {
        "clock": {
            "intent": "emit with controlled clock and randomness",
            "effects": {"reads": [], "writes": [], "network": False, "idempotent": True},
            "secrets": [],
            "emits": [{"id": "boundary.clock", "version": "1.0.0", "schema": {"type": "object"}}],
        },
        "redact": {
            "intent": "emit a declared secret to verify redaction",
            "effects": {"reads": [], "writes": [], "network": False, "idempotent": True},
            "secrets": ["--token", "SAMPLE_SECRET_TOKEN"],
            "emits": [{"id": "boundary.redacted", "version": "1.0.0", "schema": {"type": "object"}}],
        },
        "withhold": {
            "intent": "emit a valid secret string that fails schema validation after redaction",
            "effects": {"reads": [], "writes": [], "network": False, "idempotent": True},
            "secrets": ["--token", "SAMPLE_SECRET_TOKEN"],
            "emits": [{
                "id": "boundary.withhold",
                "version": "1.0.0",
                "schema": {
                    "type": "object",
                    "properties": {"value": {"type": "string", "minLength": 20}},
                    "required": ["value"],
                },
            }],
        },
    },
}

# 1. Controlled clock & deterministic randomness
run_ids = []
for idx in range(2):
    work = scratch / f"clock-{idx}"
    work.mkdir(parents=True, exist_ok=True)
    out, err = bytearray(), bytearray()
    env = make_env(work)
    ports = FixturePorts(stdout_buf=out, stderr_buf=err, cwd=str(work), env=env, home=str(work))
    bridge = load_writer_bridge(ports)
    holder = {}
    def clock_handler(run, args):
        holder["runId"] = run.id
        run.result({"id": "boundary.clock", "version": "1.0.0"}, {"event": "result", "ok": True})
    status = conduct_core_writer(bridge, spec, {"argv": ["clock"]}, clock_handler, cwd=str(work))
    assert status == 0, f"clock-{idx} failed: status={status} stderr={err!r}"
    first = json.loads(bytes(out).decode("utf-8").splitlines()[0])
    assert first.get("t") == fixed_wall_ms, f"expected controlled clock {fixed_wall_ms}, got {first!r}"
    run_ids.append(holder["runId"])
assert run_ids[0] == run_ids[1], f"expected deterministic run IDs from fixed clock+entropy, got {run_ids!r}"

# 2. Redaction
work = scratch / "redact"
work.mkdir(parents=True, exist_ok=True)
out, err = bytearray(), bytearray()
env = make_env(work, extra={"SAMPLE_SECRET_TOKEN": secret})
ports = FixturePorts(stdout_buf=out, stderr_buf=err, cwd=str(work), env=env, home=str(work))
bridge = load_writer_bridge(ports)
holder = {}
def redact_handler(run, args):
    holder["receiptPath"] = run.receipt_path
    run.step({"event": "receipt.step", "decision": "used secret", "because": secret})
    run.warning({"event": "warning", "code": "sample.secret_warn", "problem": f"warn {secret}"})
    run.result({"id": "boundary.redacted", "version": "1.0.0"}, {"event": "result", "token_was": secret, "nested": {"k": secret}})
status = conduct_core_writer(bridge, spec, {"argv": ["redact"]}, redact_handler, cwd=str(work))
assert status == 0, f"redact failed: status={status} stderr={err!r}"
redact_receipt = Path(holder["receiptPath"])
receipt_bytes = redact_receipt.read_bytes()
needle = secret.encode("utf-8")
assert needle not in out, "secret leaked to Python stdout"
assert needle not in err, "secret leaked to Python stderr"
assert needle not in receipt_bytes, "secret leaked to Python receipt"
assert b"redaction" in receipt_bytes, "expected redaction event in Python receipt"
(out_dir / "redact.stdout").write_bytes(bytes(out))
(out_dir / "redact.stderr").write_bytes(bytes(err))

# 3. Withholding
work = scratch / "withhold"
work.mkdir(parents=True, exist_ok=True)
out, err = bytearray(), bytearray()
env = make_env(work, extra={"SAMPLE_SECRET_TOKEN": secret})
ports = FixturePorts(stdout_buf=out, stderr_buf=err, cwd=str(work), env=env, home=str(work))
bridge = load_writer_bridge(ports)
holder = {"caught": False}
def withhold_handler(run, args):
    holder["receiptPath"] = run.receipt_path
    try:
        run.result({"id": "boundary.withhold", "version": "1.0.0"}, {"event": "result", "value": secret})
    except RedactionConflictError:
        holder["caught"] = True
        raise
status = conduct_core_writer(bridge, spec, {"argv": ["withhold"]}, withhold_handler, cwd=str(work))
assert holder["caught"], f"expected RedactionConflictError when redaction invalidates schema; status={status} out={out!r} err={err!r}"
assert status == 4, f"expected status 4 for withheld Python record, got {status}"
wh_receipt = Path(holder["receiptPath"]).read_bytes()
assert needle not in out, "secret leaked to Python stdout on withhold"
assert needle not in err, "secret leaked to Python stderr on withhold"
assert needle not in wh_receipt, "secret leaked to Python receipt on withhold"
assert b"redaction.schema_conflict" in err, f"expected redaction.schema_conflict in stderr: {err!r}"

# 4. Sink failure (StreamError on stdout)
work = scratch / "sink-fail"
work.mkdir(parents=True, exist_ok=True)
out, err = bytearray(), bytearray()
env = make_env(work)
ports = FixturePorts(stdout_buf=out, stderr_buf=err, fail_stdout=True, cwd=str(work), env=env, home=str(work))
bridge = load_writer_bridge(ports)
def simple_handler(run, args):
    run.result({"id": "boundary.clock", "version": "1.0.0"}, {"event": "result", "ok": True})
status = conduct_core_writer(bridge, spec, {"argv": ["clock"]}, simple_handler, cwd=str(work))
assert status != 0, f"expected nonzero exit status on broken Python stdout sink, got {status}"

# 5. Directory-handle capability behavior
work = scratch / "dir-cap"
work.mkdir(parents=True, exist_ok=True)
out, err = bytearray(), bytearray()
env = make_env(work)
ports = FixturePorts(stdout_buf=out, stderr_buf=err, cwd=str(work), env=env, home=str(work))
assert isinstance(ports.creates_anchored(), bool), "creates_anchored must return bool"
blocker = work / "blocker-file"
blocker.write_text("not a directory", encoding="utf-8")
open_err = ports.open_dir(str(blocker))
assert isinstance(open_err, Err), f"expected Err opening regular file as dir: {open_err!r}"
bad_dir = work / "real-dir"
bad_dir.mkdir()
opened = ports.open_dir(str(bad_dir))
if isinstance(opened, Ok):
    try:
        esc = ports.create_new_in(opened.value, "../escape", b"x", "owner-only")
        assert isinstance(esc, Err) and esc.error.tag == "invalid-path", f"expected invalid-path refusal: {esc!r}"
    finally:
        ports.close_dir(opened.value)
bridge = load_writer_bridge(ports)
holder = {}
def cap_handler(run, args):
    holder["receiptPath"] = run.receipt_path
    run.result({"id": "boundary.clock", "version": "1.0.0"}, {"event": "result", "ok": True})
status = conduct_core_writer(bridge, spec, {"argv": ["clock"]}, cap_handler, cwd=str(work))
assert status == 0, f"expected receipt dir creation to succeed, got {status}: {err!r}"
cap_receipt = Path(holder["receiptPath"])
assert (work / ".parley-vous" / "receipts") in cap_receipt.parents, f"unexpected receipt path: {cap_receipt}"
(out_dir / "cap.stdout").write_bytes(bytes(out))
(out_dir / "cap.stderr").write_bytes(bytes(err))

work = scratch / "dir-file"
work.mkdir(parents=True, exist_ok=True)
(work / ".parley-vous").write_text("blocker", encoding="utf-8")
state_blocker = work / "state-blocker"
state_blocker.write_text("blocker", encoding="utf-8")
out, err = bytearray(), bytearray()
env = make_env(work, state_home=state_blocker)
ports = FixturePorts(stdout_buf=out, stderr_buf=err, cwd=str(work), env=env, home=str(work))
bridge = load_writer_bridge(ports)
status = conduct_core_writer(bridge, spec, {"argv": ["clock"]}, simple_handler, cwd=str(work))
assert status != 0, "expected nonzero exit status when both .parley-vous and XDG_STATE_HOME are regular files"

# 6. Invalid input: unknown command, unsafe float, NaN, unpaired surrogate
work = scratch / "bad-cmd"
work.mkdir(parents=True, exist_ok=True)
out, err = bytearray(), bytearray()
env = make_env(work)
ports = FixturePorts(stdout_buf=out, stderr_buf=err, cwd=str(work), env=env, home=str(work))
bridge = load_writer_bridge(ports)
status = conduct_core_writer(bridge, spec, {"argv": ["does-not-exist"]}, simple_handler, cwd=str(work))
assert status != 0, f"expected nonzero exit status for unknown Python command, got {status}"

for bad_label, bad_val in (("unsafe_float", float(9007199254740992)), ("nan", float("nan"))):
    work = scratch / f"bad-{bad_label}"
    work.mkdir(parents=True, exist_ok=True)
    out, err = bytearray(), bytearray()
    env = make_env(work)
    ports = FixturePorts(stdout_buf=out, stderr_buf=err, cwd=str(work), env=env, home=str(work))
    bridge = load_writer_bridge(ports)
    num_holder = {"caught": False}
    def bad_num_handler(run, args):
        try:
            run.result({"id": "boundary.clock", "version": "1.0.0"}, {"event": "result", "bad": bad_val})
        except TypeError:
            num_holder["caught"] = True
            raise
    status = conduct_core_writer(bridge, spec, {"argv": ["clock"]}, bad_num_handler, cwd=str(work))
    assert num_holder["caught"], f"expected TypeError for {bad_label}"
    assert status != 0, f"expected nonzero exit status for {bad_label}, got {status}"

work = scratch / "bad-utf8"
work.mkdir(parents=True, exist_ok=True)
out, err = bytearray(), bytearray()
env = make_env(work)
ports = FixturePorts(stdout_buf=out, stderr_buf=err, cwd=str(work), env=env, home=str(work))
bridge = load_writer_bridge(ports)
try:
    conduct_core_writer(bridge, spec, {"argv": ["clock", "private-\ud800"]}, simple_handler, cwd=str(work))
    raise AssertionError("expected UnicodeEncodeError for unpaired surrogate in argv")
except UnicodeEncodeError:
    pass

(out_dir / "boundaries.json").write_text(
    json.dumps({"redactReceipt": str(redact_receipt), "capReceipt": str(cap_receipt), "runId": run_ids[0]}),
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
        wheels = sorted(wheel_dir.glob("parley_vous-*.whl"))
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

            before_receipts = sorted((rust_work / ".parley-vous/receipts").glob("*.jsonl"))
            rust_query = subprocess.run([rust_bin, "query"], cwd=rust_work, env=rust_env, capture_output=True)
            host_cfg = Path(pwd.getpwuid(os.geteuid()).pw_dir) / ".config/parley-vous/host.json"
            if rust_query.returncode == 0:
                self.assertTrue(
                    host_cfg.exists(),
                    f"native_tool query succeeded without {host_cfg}; authority boundary bypassed",
                )
                rust_lens = next(
                    json.loads(line)
                    for line in rust_query.stdout.splitlines()
                    if json.loads(line).get("event") == "lens"
                )
                self.assertIn(rust_run_id, [r["run"] for r in rust_lens["runs"]])
            elif rust_query.returncode == 3:
                self.assertEqual(rust_query.stdout, b"")
                stderr_text = rust_query.stderr.decode("utf-8").strip()
                self.assertIn("authority.", stderr_text, rust_query.stderr)
                if not host_cfg.exists():
                    self.assertIn("authority.policy_not_applicable", stderr_text, rust_query.stderr)
                after_receipts = sorted((rust_work / ".parley-vous/receipts").glob("*.jsonl"))
                self.assertEqual(before_receipts, after_receipts)
                sys.stderr.write(
                    f"[check-installed-integration] note: native_tool query refused with "
                    f"{stderr_text!r}; successful Rust read path was not exercised on this host.\n"
                )
            else:
                self.fail(
                    f"unexpected native_tool query exit {rust_query.returncode}: "
                    f"stdout={rust_query.stdout!r} stderr={rust_query.stderr!r}"
                )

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

            # 5. Boundary cases across installed artifacts (#313):
            #    controlled clock/randomness, redaction & withholding, sink failure,
            #    directory-handle capabilities, and invalid input refusal.
            with self.subTest(package="rust", case="sink-failure"):
                rust_file_work = scratch / "rust-sink-fail"
                rust_file_work.mkdir(parents=True, exist_ok=True)
                (rust_file_work / ".parley-vous").write_text("blocker", encoding="utf-8")
                rust_state_blocker = rust_file_work / "state-blocker"
                rust_state_blocker.write_text("blocker", encoding="utf-8")
                rust_bad_env = _make_isolated_env(rust_file_work, state_home=rust_state_blocker)
                rust_sink_fail = subprocess.run([rust_bin, "count"], cwd=rust_file_work, env=rust_bad_env, capture_output=True)
                self.assertNotEqual(rust_sink_fail.returncode, 0, "expected nonzero exit when both Rust receipt locations are files")

            with self.subTest(package="rust", case="dir-capability"):
                rust_cap_work = scratch / "rust-dir-cap"
                rust_cap_work.mkdir(parents=True, exist_ok=True)
                rust_cap_env = _make_isolated_env(rust_cap_work)
                rust_cap = subprocess.run([rust_bin, "count"], cwd=rust_cap_work, env=rust_cap_env, capture_output=True)
                self.assertEqual(rust_cap.returncode, 0, rust_cap.stderr)
                rust_cap_receipt = Path(json.loads(rust_cap.stdout.splitlines()[0])["paths"]["receipt"])
                self.assertIn(rust_cap_work / ".parley-vous" / "receipts", rust_cap_receipt.parents)
                _run_doctor(rust_cap.stdout, rust_cap.stderr, rust_cap_receipt, scratch, "rust-cap")

            with self.subTest(package="ts", case="boundaries"):
                ts_boundaries_driver = ts_consumer / "boundaries.mjs"
                ts_boundaries_driver.write_text(TS_BOUNDARIES_DRIVER, encoding="utf-8")
                ts_b_work = scratch / "ts-boundaries"
                ts_b_out = scratch / "ts-boundaries-out"
                ts_b_proc = subprocess.run(
                    ["bun", str(ts_boundaries_driver), str(ts_b_work), str(ts_b_out), str(FIXED_WALL_MS), SECRET_VALUE],
                    cwd=ts_consumer,
                    capture_output=True,
                    text=True,
                )
                self.assertEqual(
                    ts_b_proc.returncode,
                    0,
                    f"TS boundaries driver failed:\nstdout={ts_b_proc.stdout}\nstderr={ts_b_proc.stderr}",
                )
                ts_b_summary = json.loads((ts_b_out / "boundaries.json").read_text(encoding="utf-8"))
                _assert_secret_absent(
                    SECRET_VALUE,
                    "ts.redact",
                    stdout=(ts_b_out / "redact.stdout").read_bytes(),
                    stderr=(ts_b_out / "redact.stderr").read_bytes(),
                    receipt=Path(ts_b_summary["redactReceipt"]).read_bytes(),
                )
                _run_doctor(
                    (ts_b_out / "redact.stdout").read_bytes(),
                    (ts_b_out / "redact.stderr").read_bytes(),
                    Path(ts_b_summary["redactReceipt"]),
                    scratch,
                    "ts-redact",
                )
                _run_doctor(
                    (ts_b_out / "cap.stdout").read_bytes(),
                    (ts_b_out / "cap.stderr").read_bytes(),
                    Path(ts_b_summary["capReceipt"]),
                    scratch,
                    "ts-cap",
                )

            with self.subTest(package="py", case="boundaries"):
                py_boundaries_driver = scratch / "py_boundaries_driver.py"
                py_boundaries_driver.write_text(PY_BOUNDARIES_DRIVER, encoding="utf-8")
                py_b_work = scratch / "py-boundaries"
                py_b_out = scratch / "py-boundaries-out"
                py_b_proc = subprocess.run(
                    [
                        "uv",
                        "run",
                        "--no-project",
                        "--with",
                        "wasmtime",
                        "--with",
                        str(wheel),
                        "python",
                        str(py_boundaries_driver),
                        str(ROOT),
                        str(py_b_work),
                        str(py_b_out),
                        str(FIXED_WALL_MS),
                        str(FIXED_MONOTONIC_NS),
                        str(FIXED_ENTROPY_BYTE),
                        SECRET_VALUE,
                    ],
                    cwd=scratch,
                    capture_output=True,
                    text=True,
                )
                self.assertEqual(
                    py_b_proc.returncode,
                    0,
                    f"Python boundaries driver failed:\nstdout={py_b_proc.stdout}\nstderr={py_b_proc.stderr}",
                )
                py_b_summary = json.loads((py_b_out / "boundaries.json").read_text(encoding="utf-8"))
                _assert_secret_absent(
                    SECRET_VALUE,
                    "py.redact",
                    stdout=(py_b_out / "redact.stdout").read_bytes(),
                    stderr=(py_b_out / "redact.stderr").read_bytes(),
                    receipt=Path(py_b_summary["redactReceipt"]).read_bytes(),
                )
                _run_doctor(
                    (py_b_out / "redact.stdout").read_bytes(),
                    (py_b_out / "redact.stderr").read_bytes(),
                    Path(py_b_summary["redactReceipt"]),
                    scratch,
                    "py-redact",
                )
                _run_doctor(
                    (py_b_out / "cap.stdout").read_bytes(),
                    (py_b_out / "cap.stderr").read_bytes(),
                    Path(py_b_summary["capReceipt"]),
                    scratch,
                    "py-cap",
                )


if __name__ == "__main__":
    unittest.main()
