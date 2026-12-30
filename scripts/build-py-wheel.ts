#!/usr/bin/env bun
// Build and verify the `parley_vous` release wheel from packages/parley-vous-py.
//
// In a clean staging copy (never modifying the working tree), this script:
//   1. Stages `parley_vous/core/parley-vous.wasm` and `parley_vous/core/identity.json`
//      verified against the repository's release identity (`scripts/pack-core.ts`).
//   2. Runs `uv build --wheel` against the staged `pyproject.toml`.
//   3. Adds PEP 561 sibling stubs (`parley_vous_messages.pyi`, `parley_vous_bridge.pyi`)
//      copied byte-for-byte from the generated modules so top-level `py-modules` are
//      discovered as typed imports by type checkers, and updates `*.dist-info/RECORD`.
//   4. Verifies the wheel archive integrity, RECORD hashes, core files, and PEP 561 markers.
//
// Usage:
//   bun scripts/build-py-wheel.ts --out <dir> [--wasm <module.wasm>] [--repo <dir>] [--allow-missing-core] [--sdist]
//   bun scripts/build-py-wheel.ts --verify <wheel.whl> [--require-core] [--allow-missing-stubs]

import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { stagePythonCore } from "./pack-core.ts";

export const PY_PACKAGE_DIR = "packages/parley-vous-py";
export const GENERATED_PY_MODULES = ["parley_vous_messages", "parley_vous_bridge"] as const;
export const REQUIRED_CORE_MEMBERS = ["parley_vous/core/parley-vous.wasm", "parley_vous/core/identity.json"] as const;
export const REQUIRED_TYPING_MEMBERS = [
  "parley_vous/py.typed",
  "parley_vous_messages.py",
  "parley_vous_messages.pyi",
  "parley_vous_bridge.py",
  "parley_vous_bridge.pyi",
] as const;

const STAMP = { id: "parley-vous.tooling.py_wheel", version: "1.0.0" } as const;

const SKIP_NAMES = new Set([".venv", "__pycache__", "dist", "uv.lock", ".pytest_cache", ".mypy_cache"]);

function shouldCopy(src: string): boolean {
  const parts = src.split("/");
  const name = parts[parts.length - 1] ?? "";
  if (SKIP_NAMES.has(name)) return false;
  if (name.endsWith(".egg-info") || name.endsWith(".pyc")) return false;
  return true;
}

const INJECT_STUBS_PY = `
import base64
import csv
import hashlib
import io
import os
import sys
import tempfile
import time
import zipfile

wheel_path = sys.argv[1]
epoch = max(int(sys.argv[2]), 315532800)
date_time = time.gmtime(epoch)[:6]
if date_time < (1980, 1, 1, 0, 0, 0):
    date_time = (1980, 1, 1, 0, 0, 0)
stub_pairs = list(zip(sys.argv[3::2], sys.argv[4::2]))

def record_digest(data: bytes) -> str:
    digest = hashlib.sha256(data).digest()
    return "sha256=" + base64.urlsafe_b64encode(digest).rstrip(b"=").decode("ascii")

with zipfile.ZipFile(wheel_path, "r") as zin:
    names = zin.namelist()
    record_names = [n for n in names if n.endswith(".dist-info/RECORD")]
    if len(record_names) != 1:
        raise SystemExit(f"expected exactly 1 RECORD file, found {len(record_names)}")
    record_name = record_names[0]
    existing_record = zin.read(record_name).decode("utf-8")

    added_rows = []
    injected = {}
    for target, src_path in stub_pairs:
        data = open(src_path, "rb").read()
        injected[target] = data
        added_rows.append((target, record_digest(data), str(len(data))))

    buf = io.StringIO()
    writer = csv.writer(buf, lineterminator="\\n")
    for row in csv.reader(io.StringIO(existing_record)):
        if row and row[0] in injected:
            continue
        writer.writerow(row)
    for row in added_rows:
        writer.writerow(row)
    new_record = buf.getvalue().encode("utf-8")

    fd, tmp_path = tempfile.mkstemp(suffix=".whl", dir=os.path.dirname(os.path.abspath(wheel_path)))
    os.close(fd)
    try:
        with zipfile.ZipFile(tmp_path, "w", compression=zipfile.ZIP_DEFLATED) as zout:
            for item in sorted(zin.infolist(), key=lambda entry: entry.filename):
                if item.filename in injected:
                    continue
                zi = zipfile.ZipInfo(item.filename, date_time=date_time)
                zi.compress_type = item.compress_type
                zi.create_system = 3
                if item.filename.endswith("/"):
                    zi.external_attr = 0o040755 << 16
                elif (item.external_attr >> 16) & 0o111:
                    zi.external_attr = 0o100755 << 16
                else:
                    zi.external_attr = 0o100644 << 16
                if item.filename == record_name:
                    zout.writestr(zi, new_record)
                else:
                    zout.writestr(zi, zin.read(item.filename))
            for target in sorted(injected):
                zi = zipfile.ZipInfo(target, date_time=date_time)
                zi.compress_type = zipfile.ZIP_DEFLATED
                zi.create_system = 3
                zi.external_attr = 0o100644 << 16
                zout.writestr(zi, injected[target])
        os.replace(tmp_path, wheel_path)
    except BaseException:
        if os.path.exists(tmp_path):
            os.unlink(tmp_path)
        raise
`;

const VERIFY_WHEEL_PY = `
import base64
import csv
import hashlib
import io
import json
import sys
import zipfile

wheel_path = sys.argv[1]
required = json.loads(sys.argv[2])
check_stubs = json.loads(sys.argv[3])

FORBIDDEN_DIR_SEGMENTS = {"tests", "test", "examples", ".venv", "__pycache__"}
FORBIDDEN_BASENAMES = {"package.json", "MANIFEST.in", "pyproject.toml", "uv.lock", "Dockerfile", "Cargo.toml"}
FORBIDDEN_SUFFIXES = (".pyc", ".pyo", ".egg-info")

def record_digest(data: bytes) -> str:
    digest = hashlib.sha256(data).digest()
    return "sha256=" + base64.urlsafe_b64encode(digest).rstrip(b"=").decode("ascii")

def is_forbidden(member: str) -> str:
    norm = member.replace("\\\\", "/")
    parts = [p for p in norm.split("/") if p]
    for p in parts:
        if p in FORBIDDEN_DIR_SEGMENTS:
            return f"forbidden directory '{p}'"
        if p.endswith(".egg-info"):
            return f"forbidden egg-info '{p}'"
    base = parts[-1] if parts else norm
    if base in FORBIDDEN_BASENAMES:
        return f"forbidden build-only file '{base}'"
    if norm.endswith(FORBIDDEN_SUFFIXES):
        return f"forbidden artifact suffix"
    return ""

with zipfile.ZipFile(wheel_path, "r") as zf:
    bad = zf.testzip()
    if bad is not None:
        raise SystemExit(f"corrupt zip member: {bad}")
    names = zf.namelist()
    forbidden = [f"{n} ({reason})" for n in sorted(names) for reason in [is_forbidden(n)] if reason]
    if forbidden:
        raise SystemExit(f"wheel contains forbidden member(s): {', '.join(forbidden)}")
    name_set = set(names)
    missing = [m for m in required if m not in name_set]
    if missing:
        raise SystemExit(f"wheel missing required member(s): {', '.join(missing)}")

    record_names = [n for n in names if n.endswith(".dist-info/RECORD")]
    if len(record_names) != 1:
        raise SystemExit(f"expected exactly 1 .dist-info/RECORD, found {len(record_names)}")
    record_name = record_names[0]
    metadata_names = [n for n in names if n.endswith(".dist-info/METADATA")]
    if len(metadata_names) != 1:
        raise SystemExit(f"expected exactly 1 .dist-info/METADATA, found {len(metadata_names)}")

    for row in csv.reader(io.StringIO(zf.read(record_name).decode("utf-8"))):
        if not row or row[0] == record_name:
            continue
        member, digest, size = (row + ["", ""])[:3]
        if member not in name_set:
            raise SystemExit(f"RECORD lists missing member: {member}")
        data = zf.read(member)
        if digest and digest != record_digest(data):
            raise SystemExit(f"RECORD digest mismatch for {member}")
        if size and size != str(len(data)):
            raise SystemExit(f"RECORD size mismatch for {member}")

    if check_stubs:
        for mod in ("parley_vous_messages", "parley_vous_bridge"):
            py_bytes = zf.read(f"{mod}.py")
            pyi_bytes = zf.read(f"{mod}.pyi")
            if py_bytes != pyi_bytes:
                raise SystemExit(f"PEP 561 stub {mod}.pyi differs from {mod}.py")

    meta = zf.read(metadata_names[0]).decode("utf-8")
    name = version = None
    for line in meta.splitlines():
        if not line:
            break
        if line.startswith("Name: "):
            name = line[6:].strip()
        elif line.startswith("Version: "):
            version = line[9:].strip()
    print(json.dumps({"name": name, "version": version, "members": sorted(names)}))
`;

export interface VerifyPyWheelOptions {
  requireCore?: boolean;
  requireStubs?: boolean;
}

export interface VerifyPyWheelResult {
  name: string;
  version: string;
  members: string[];
}

export function verifyPyWheel(wheelPath: string, options: VerifyPyWheelOptions = {}): VerifyPyWheelResult {
  const requireCore = options.requireCore ?? true;
  const requireStubs = options.requireStubs ?? true;
  const typingMembers = requireStubs
    ? REQUIRED_TYPING_MEMBERS
    : REQUIRED_TYPING_MEMBERS.filter((m) => !m.endsWith(".pyi"));
  const required = [...typingMembers, ...(requireCore ? REQUIRED_CORE_MEMBERS : [])];
  const r = spawnSync("python3", ["-I", "-c", VERIFY_WHEEL_PY, resolve(wheelPath), JSON.stringify(required), JSON.stringify(requireStubs)], {
    encoding: "utf8",
    maxBuffer: 16 * 1024 * 1024,
  });
  if (r.status !== 0) {
    throw new Error((r.stderr || r.stdout || r.error?.message || "wheel verification failed").trim());
  }
  return JSON.parse(r.stdout) as VerifyPyWheelResult;
}

export interface BuildPyWheelOptions {
  wasmPath?: string;
  allowMissingCore?: boolean;
}

export interface BuildPyArtifactsResult {
  wheel: string;
  sdist?: string;
}

function stagePyPackage(root: string, stageDir: string, options: BuildPyWheelOptions): void {
  const pkgDir = join(root, PY_PACKAGE_DIR);
  cpSync(pkgDir, stageDir, { recursive: true, filter: shouldCopy });

  for (const rel of ["parley_vous/py.typed", "parley_vous_messages.py", "parley_vous_bridge.py"]) {
    if (!existsSync(join(stageDir, rel))) {
      throw new Error(`missing required Python package file ${PY_PACKAGE_DIR}/${rel}`);
    }
  }

  const coreDir = join(stageDir, "parley_vous/core");
  const coreFilesPresent = existsSync(join(coreDir, "parley-vous.wasm")) && existsSync(join(coreDir, "identity.json"));
  if (!options.allowMissingCore) {
    if (options.wasmPath || process.env.PARLEY_VOUS_WASM_MODULE || !coreFilesPresent) {
      stagePythonCore(root, coreDir, options.wasmPath);
    }
  }
}

const MIN_ZIP_EPOCH = 315532800; // 1980-01-01T00:00:00Z
const DEFAULT_BUILD_EPOCH = 1704067200; // 2024-01-01T00:00:00Z

export function resolveSourceDateEpoch(repo: string): number {
  const fromEnv = process.env.SOURCE_DATE_EPOCH?.trim();
  if (fromEnv && /^\d+$/.test(fromEnv)) {
    const parsed = Number(fromEnv);
    if (Number.isSafeInteger(parsed)) return Math.max(parsed, MIN_ZIP_EPOCH);
  }
  const git = spawnSync("git", ["-C", repo, "show", "-s", "--format=%ct", "HEAD"], { encoding: "utf8" });
  const raw = git.status === 0 ? git.stdout.trim() : "";
  if (/^\d+$/.test(raw)) {
    const parsed = Number(raw);
    if (Number.isSafeInteger(parsed)) return Math.max(parsed, MIN_ZIP_EPOCH);
  }
  return DEFAULT_BUILD_EPOCH;
}

export function buildPyArtifacts(
  repo: string,
  outDir: string,
  options: BuildPyWheelOptions & { sdist?: boolean; sourceDateEpoch?: number } = {},
): BuildPyArtifactsResult {
  const root = resolve(repo);
  const out = resolve(outDir);
  mkdirSync(out, { recursive: true });
  const sourceDateEpoch = Math.max(
    options.sourceDateEpoch ?? resolveSourceDateEpoch(root),
    MIN_ZIP_EPOCH,
  );
  const buildEnv = { ...process.env, SOURCE_DATE_EPOCH: String(sourceDateEpoch) };

  const stageRoot = mkdtempSync(join(tmpdir(), "parley-py-wheel-"));
  const stageDir = join(stageRoot, "pkg");
  const buildOut = join(stageRoot, "out");
  mkdirSync(buildOut, { recursive: true });
  try {
    stagePyPackage(root, stageDir, options);

    const build = spawnSync("uv", ["build", "--wheel", "--no-progress", "--out-dir", buildOut, stageDir], {
      encoding: "utf8",
      env: buildEnv,
    });
    if (build.status !== 0) {
      throw new Error(`uv build --wheel failed: ${(build.stderr || build.stdout || build.error?.message || String(build.status)).trim()}`);
    }

    const wheels = readdirSync(buildOut).filter((f) => f.endsWith(".whl"));
    if (wheels.length !== 1) {
      throw new Error(`expected 1 wheel in ${buildOut}, found ${wheels.length}`);
    }
    const built = join(buildOut, wheels[0]!);

    const stubArgs: string[] = [];
    for (const mod of GENERATED_PY_MODULES) {
      stubArgs.push(`${mod}.pyi`, join(stageDir, `${mod}.py`));
    }
    const inject = spawnSync("python3", ["-I", "-c", INJECT_STUBS_PY, built, String(sourceDateEpoch), ...stubArgs], { encoding: "utf8" });
    if (inject.status !== 0) {
      throw new Error(`failed to inject PEP 561 stubs: ${(inject.stderr || inject.stdout || inject.error?.message || "").trim()}`);
    }

    verifyPyWheel(built, { requireCore: !options.allowMissingCore });

    const dest = join(out, wheels[0]!);
    if (existsSync(dest)) rmSync(dest);
    cpSync(built, dest);

    let sdistDest: string | undefined;
    if (options.sdist) {
      const sdistOut = join(stageRoot, "sdist");
      mkdirSync(sdistOut, { recursive: true });
      const sdistBuild = spawnSync("uv", ["build", "--sdist", "--no-progress", "--out-dir", sdistOut, stageDir], {
        encoding: "utf8",
        env: buildEnv,
      });
      if (sdistBuild.status !== 0) {
        throw new Error(`uv build --sdist failed: ${(sdistBuild.stderr || sdistBuild.stdout || sdistBuild.error?.message || String(sdistBuild.status)).trim()}`);
      }
      const sdists = readdirSync(sdistOut).filter((f) => f.endsWith(".tar.gz"));
      if (sdists.length !== 1) {
        throw new Error(`expected 1 sdist in ${sdistOut}, found ${sdists.length}`);
      }
      sdistDest = join(out, sdists[0]!);
      if (existsSync(sdistDest)) rmSync(sdistDest);
      cpSync(join(sdistOut, sdists[0]!), sdistDest);
    }

    return sdistDest ? { wheel: dest, sdist: sdistDest } : { wheel: dest };
  } finally {
    rmSync(stageRoot, { recursive: true, force: true });
  }
}

export function buildPyWheel(repo: string, outDir: string, options: BuildPyWheelOptions = {}): string {
  return buildPyArtifacts(repo, outDir, options).wheel;
}

if (import.meta.main) {
  const argv = process.argv.slice(2);
  try {
    if (argv[0] === "--verify") {
      const wheel = argv[1];
      if (!wheel) throw new Error("usage: bun scripts/build-py-wheel.ts --verify <wheel.whl> [--require-core] [--allow-missing-stubs]");
      const requireCore = argv.includes("--require-core") || !argv.includes("--allow-missing-core");
      const requireStubs = !argv.includes("--allow-missing-stubs");
      const result = verifyPyWheel(wheel, { requireCore, requireStubs });
      console.log(JSON.stringify({ event: "py_wheel.verified", wheel, name: result.name, version: result.version, memberCount: result.members.length, _schema: STAMP }));
    } else {
      let outDir = "dist";
      let repo = resolve(import.meta.dir, "..");
      let wasmPath: string | undefined;
      let allowMissingCore = false;
      let sdist = false;
      for (let i = 0; i < argv.length; i++) {
        const a = argv[i]!;
        if (a === "--out") outDir = argv[++i] ?? "";
        else if (a === "--repo") repo = argv[++i] ?? "";
        else if (a === "--wasm") wasmPath = argv[++i];
        else if (a === "--allow-missing-core") allowMissingCore = true;
        else if (a === "--sdist") sdist = true;
        else throw new Error(`unknown argument: ${a}`);
      }
      if (!outDir) throw new Error("--out requires a directory");
      const result = buildPyArtifacts(repo, outDir, { ...(wasmPath ? { wasmPath } : {}), allowMissingCore, sdist });
      console.log(JSON.stringify({ event: "py_wheel.built", ...result, _schema: STAMP }));
    }
  } catch (error) {
    console.error(JSON.stringify({
      event: "error",
      code: "py_wheel.failed",
      problem: error instanceof Error ? error.message : String(error),
      _schema: STAMP,
    }));
    process.exitCode = 1;
  }
}
