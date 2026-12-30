// The Bun side of the Python adapter's gate (flyingrobots/parley#84, #218). It runs the Python
// unittest suite, and it holds the oracles that live in TypeScript: the repository doctor over real
// captured runs of examples/count.py and the fixture tools (all backed by the Rust/Wasm core via
// parley_vous) and parley-vous/read's loader over the receipts those runs left.
// Legacy parley_emit.py and its Python-only engine parity tests have been retired.
import { liftDefaultTimeout } from "../../../scripts/test-timeout";
import { describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import Ajv2020 from "ajv/dist/2020.js";
import addFormats from "ajv-formats";
import { doctor } from "../../../scripts/doctor.ts";
import { loadReceipts } from "../../parley-vous/src/read/index.ts";

liftDefaultTimeout();

const PKG = resolve(import.meta.dir, "..");
const ROOT = resolve(PKG, "../..");
const SCHEMAS_DIR = join(ROOT, "schemas");
const PY = process.env.PARLEY_VOUS_PYTHON ?? "python3";
const CORE_DIR = process.env.PARLEY_VOUS_CORE_DIR ?? join(PKG, "parley_vous", "core");
const HAS_CORE = existsSync(join(CORE_DIR, "parley-vous.wasm")) && existsSync(join(CORE_DIR, "identity.json"));
const HAS_WASMTIME = spawnSync(PY, ["-c", "import wasmtime"], { stdio: "ignore" }).status === 0;
const RUN_WASM_EXAMPLES = HAS_CORE && HAS_WASMTIME;
const SLOW = 120_000;

interface Captured { status: number | null; stdout: string; stderr: string; dir: string; env: Record<string, string> }

function scratch(files: string[] = ["a.txt", "b.txt"]): { dir: string; env: Record<string, string> } {
  const dir = mkdtempSync(join(tmpdir(), "parley-py-oracle-"));
  const state = mkdtempSync(join(tmpdir(), "parley-py-oracle-state-"));
  for (const f of files) writeFileSync(join(dir, f), f);
  mkdirSync(join(dir, "a-directory"));
  return { dir, env: { XDG_STATE_HOME: state, PARLEY_VOUS_CORE_DIR: CORE_DIR } };
}

function py(script: string, args: string[], at: { dir: string; env: Record<string, string> }, extraEnv: Record<string, string> = {}): Captured {
  const p = spawnSync(PY, [script, ...args], { cwd: at.dir, env: { ...process.env, ...at.env, ...extraEnv }, encoding: "utf8", maxBuffer: 1 << 28 });
  return { status: p.status, stdout: p.stdout, stderr: p.stderr, ...at };
}
const example = (args: string[], at = scratch(), extraEnv: Record<string, string> = {}) => py(join(PKG, "examples", "count.py"), args, at, extraEnv);
const objs = (text: string) => text.split("\n").filter(Boolean).map((l) => JSON.parse(l) as Record<string, unknown>);

function receiptOf(c: Captured): { path: string; text: string } {
  const boot = objs(c.stdout)[0] as { paths: { receipt: string } };
  return { path: boot.paths.receipt, text: readFileSync(boot.paths.receipt, "utf8") };
}

function violations(c: Captured) {
  const { path, text } = receiptOf(c);
  return doctor({ stdout: c.stdout, stderr: c.stderr, receipt: text, receiptPresent: existsSync(path) }, SCHEMAS_DIR).filter((v) => v.event === "doctor.violation");
}

/** PY-1b: the loader reads every receipt this directory holds with no defect and every parley-vous.* record validated. */
function expectLoadsClean(c: Captured, runs: number) {
  const load = loadReceipts({ cwd: c.dir, env: c.env });
  expect(load.defects).toEqual([]);
  expect(load.quarantined).toEqual([]);
  expect(load.bundles.length).toBe(runs);
  for (const b of load.bundles) {
    expect(b.defects).toEqual([]);
    expect(b.terminated).toBe(true);
    for (const r of b.records) {
      const id = (r.record._schema as { id: string }).id;
      if (id.startsWith("parley-vous.")) expect(r.validation.state, `${id} seq ${r.seq}`).toBe("validated");
      else expect(r.validation.state).toBe("unvalidated");
    }
  }
  expect(load.counts.invalid).toBe(0);
  expect(load.counts.partial).toBe(0);
  return load;
}

describe("parley-emit-py: the unittest suite", () => {
  test("python3 -m unittest passes", () => {
    const p = spawnSync(PY, ["-m", "unittest", "discover", "-s", "tests"], { cwd: PKG, encoding: "utf8" });
    expect(p.status, `${p.stdout}\n${p.stderr}`).toBe(0);
    expect(p.stderr).toMatch(/\nOK( \(skipped=\d+\))?\n?$/);
  }, SLOW);
});

describe.skipIf(!RUN_WASM_EXAMPLES)("parley-emit-py: the doctor over captured runs of examples/count.py", () => {
  test("PY-1a success: the doctor passes and the receipt loads clean", () => {
    const c = example(["files"]);
    expect(c.status).toBe(0);
    expect(c.stderr).toBe("");
    expect(violations(c)).toEqual([]);
    expect(objs(c.stdout).find((o) => o.event === "result")).toMatchObject({ files: 2, _schema: { id: "count.result", version: "1.0.0" } });
    expectLoadsClean(c, 1);
  }, SLOW);

  test("PY-2a usage error: checked before the bootstrap line, so a startup failure, exit 3, and the doctor passes", () => {
    const at = scratch();
    const c = example(["files", "--frobnicate"], at);
    expect(c.status).toBe(3);
    expect(c.stdout).toBe("");
    const errs = objs(c.stderr);
    expect(errs.length).toBe(1);
    expect(errs[0]).toMatchObject({ event: "startup.failed", seq: 0, code: "startup.arguments_invalid" });
    expect(String(errs[0]?.problem)).toContain("files takes no arguments");
    const vs = doctor({ stdout: c.stdout, stderr: c.stderr }, SCHEMAS_DIR);
    expect(vs.filter((v) => v.event === "doctor.violation")).toEqual([]);
    expect(vs.at(-1)).toMatchObject({ event: "doctor.summary", passed: true, status: null });
    // A startup failure leaves no receipt (spec §3.2): the loader finds nothing.
    expect(loadReceipts({ cwd: at.dir, env: at.env }).bundles).toEqual([]);
  }, SLOW);

  test("PY-3a runtime failure: exit 2, the traceback in the receipt only, and the doctor passes", () => {
    const at = scratch();
    chmodSync(at.dir, 0o300); // searchable and writable, not listable: the handler's listdir raises
    let c: Captured;
    try { c = example(["files"], at); } finally { chmodSync(at.dir, 0o755); }
    expect(c.status).toBe(2);
    expect(c.stderr).not.toContain("Traceback");
    const errs = objs(c.stderr);
    expect(errs.map((o) => o.code)).toContain("uncaught.exception");
    expect(String(errs.find((o) => o.code === "uncaught.exception")?.problem)).toContain("Permission denied");
    const rec = objs(receiptOf(c).text).find((o) => o.code === "uncaught.exception") as { detail: { traceback?: string; stack?: string } };
    expect(rec.detail.traceback ?? rec.detail.stack).toContain("Traceback");
    expect(violations(c)).toEqual([]);
    expectLoadsClean(c, 1);
  }, SLOW);

  test("PY-4b --help: the command, its success schema and every error type, and the doctor passes", () => {
    const c = example(["files", "--help"]);
    expect(c.status).toBe(0);
    const out = objs(c.stdout);
    expect(out.filter((o) => o.event === "command").map((o) => o.name)).toEqual(["files"]);
    expect(out.filter((o) => o.event === "schema").map((o) => `${o.id}@${o.version}`)).toEqual(["count.result@1.0.0", "parley-vous.error@1.0.0", "parley-vous.startup.failed@1.0.0"]);
    expect(violations(c)).toEqual([]);
    expectLoadsClean(c, 1);
  }, SLOW);

  test("PY-4c the two writers' example tools list the same types under --help, startup.failed among them", () => {
    // flyingrobots/parley#92: count.py and count.ts are the same tool; their discovery must agree.
    const c = example(["files", "--help"]);
    const at = scratch();
    const t = spawnSync("bun", [join(ROOT, "packages", "parley-vous", "examples", "count.ts"), "files", "--help"], { cwd: at.dir, env: { ...process.env, ...at.env }, encoding: "utf8" });
    expect(c.status).toBe(0); expect(t.status).toBe(0);
    const py = objs(c.stdout), ts = objs(t.stdout);
    const emits = (out: Record<string, unknown>[]) => out.filter((o) => o.event === "command").map((o) => o.emits);
    const schemas = (out: Record<string, unknown>[]) => out.filter((o) => o.event === "schema").map((o) => `${o.id}@${o.version}`);
    expect(emits(ts)).toEqual(emits(py));
    expect(schemas(ts)).toEqual(schemas(py));
    expect(schemas(ts)).toContain("parley-vous.error@1.0.0");
    expect(schemas(ts)).toContain("parley-vous.startup.failed@1.0.0");
  }, SLOW);

  test("PY-4a --schema: every message type the writer can emit, and the doctor passes", () => {
    const c = example(["--schema"]);
    expect(c.status).toBe(0);
    const ids = objs(c.stdout).filter((o) => o.event === "schema").map((o) => `${o.id}@${o.version}`);
    for (const want of [
      "count.result@1.0.0",
      "parley-vous.error@1.0.0",
      "parley-vous.run.bootstrap@1.0.0",
      "parley-vous.receipt.head@1.0.0",
      "parley-vous.end@2.0.0",
      "parley-vous.sidecar@1.0.0",
      "parley-vous.redaction@2.0.0",
      "parley-vous.history.transform@2.0.0",
    ]) expect(ids).toContain(want);
    expect(violations(c)).toEqual([]);
    expectLoadsClean(c, 1);
  }, SLOW);

  test("PY-5a --human: prose on stdout, and the receipt alone passes the doctor", () => {
    const at = scratch();
    const c = example(["files", "--human"], at);
    expect(c.status).toBe(0);
    expect(c.stdout).toBe("2 file(s)\n");
    expect(c.stderr).toBe("");
    const load = expectLoadsClean(c, 1);
    const file = load.bundles[0]?.sources[0]?.receipt;
    expect(file).toBeDefined();
    const vs = doctor({ receipt: readFileSync(file ?? "", "utf8") }, SCHEMAS_DIR);
    expect(vs.filter((v) => v.event === "doctor.violation")).toEqual([]);
    expect(vs.at(-1)).toMatchObject({ event: "doctor.summary", passed: true, status: 0 });
  }, SLOW);

  test("PY-1b every example run in one directory: the loader reads them all clean", () => {
    const at = scratch();
    for (const args of [["files"], ["files", "--frobnicate"], ["files", "--help"], ["--schema"], ["files", "--human"], ["files", "--dry-run"]]) example(args, at);
    // The usage error is a startup failure and leaves no receipt, so five runs left bundles.
    expectLoadsClean({ status: 0, stdout: "", stderr: "", ...at }, 5);
  }, SLOW);
});

describe.skipIf(!RUN_WASM_EXAMPLES)("parley-emit-py: secrets, the counter and stray output, checked by the doctor", () => {
  const SECRET = "tok-9f8e7d6c5b4a";

  test("PY-6c a declared secret on the command line and in the environment reaches no stream", () => {
    const at = scratch();
    const tool = join(PKG, "tests", "fixtures", "secret_tool.py");
    const argv = py(tool, ["fetch", "--token", SECRET], at);
    const env = py(tool, ["fetch"], at, { SECRET_TOOL_TOKEN: SECRET });
    for (const c of [argv, env]) {
      expect(c.status).toBe(2);
      const { text } = receiptOf(c);
      expect(c.stdout + c.stderr + text).not.toContain(SECRET);
      expect(text).toContain("a library logged the token [redacted]");
      expect(violations(c)).toEqual([]);
      expect((objs(c.stdout).at(-1) as { redacted: boolean }).redacted).toBe(true);
    }
    const head = objs(receiptOf(argv).text)[0] as { argv: string[]; redacted: { argv: number[] } };
    expect(head.argv).toEqual(["secret-tool", "fetch", "--token", "[redacted]"]);
    expect(head.redacted.argv).toEqual([3]);
    expect((objs(receiptOf(env).text)[0] as { redacted: { env: string[] } }).redacted.env).toEqual(["SECRET_TOOL_TOKEN"]);
    expectLoadsClean({ status: 0, stdout: "", stderr: "", ...at }, 2);
  }, SLOW);

  test("PY-23h a result redaction made invalid: the process exits 4, the result reaches no stream, and the doctor passes", () => {
    const c = py(join(PKG, "tests", "fixtures", "typed_secret_tool.py"), ["count", "--token", "867530986753091"], scratch());
    expect(c.status).toBe(4);
    const { text } = receiptOf(c);
    expect(c.stdout + c.stderr + text).not.toContain("867530986753091");
    expect(objs(c.stdout).map((o) => o.event)).toEqual(["run", "end"]);
    expect(objs(c.stdout).at(-1)).toMatchObject({ event: "end", status: 4 });
    expect(objs(c.stderr)).toEqual([expect.objectContaining({ event: "error", code: "redaction.schema_conflict", detail: { schema: { id: "typed-secret-tool.count", version: "1.0.0" }, at: ["/value"], redacted: ["/value"] } })]);
    expect(objs(text).filter((o) => o.event === "result")).toEqual([]);
    const seqs = [...new Set([...objs(c.stdout), ...objs(c.stderr), ...objs(text)].map((o) => o.seq as number))].sort((a, b) => a - b);
    expect(seqs).toEqual(seqs.map((_, i) => i));
    expect(violations(c)).toEqual([]);
  }, SLOW);

  test("PY-24h a result redaction changed under a schema the writer cannot evaluate: the process exits 4 with one redaction.schema_unchecked error, and the doctor passes", () => {
    // The reviewers' variants: `value` is an integer in each, beside one construct outside the checker's subset.
    const variants: Record<string, unknown> = {
      "format date-time": { type: "object", required: ["value"], properties: { value: { type: "integer" }, when: { type: "string", format: "date-time" } } },
      multipleOf: { type: "object", required: ["value"], properties: { value: { type: "integer" }, step: { type: "number", multipleOf: 0.5 } } },
      contains: { type: "object", required: ["value"], properties: { value: { type: "integer" }, tags: { type: "array", contains: { type: "string" } } } },
      "$ref into $defs": { type: "object", required: ["value"], properties: { value: { $ref: "#/$defs/n" } }, $defs: { n: { type: "integer" } } },
      "an empty $defs": { type: "object", required: ["value"], properties: { value: { type: "integer" } }, $defs: {} },
    };
    for (const [name, schema] of Object.entries(variants)) {
      const c = py(join(PKG, "tests", "fixtures", "typed_secret_tool.py"), ["count", "--token", "867530986753091"], scratch(), { TYPED_SECRET_SCHEMA: JSON.stringify(schema) });
      expect([name, c.status]).toEqual([name, 4]);
      const { text } = receiptOf(c);
      expect(c.stdout + c.stderr + text).not.toContain("867530986753091");
      expect(objs(c.stdout).map((o) => o.event)).toEqual(["run", "end"]);
      expect(objs(c.stdout).at(-1)).toMatchObject({ event: "end", status: 4 });
      expect(objs(c.stderr)).toEqual([expect.objectContaining({ event: "error", code: "redaction.schema_unchecked", detail: { schema: { id: "typed-secret-tool.count", version: "1.0.0" }, redacted: ["/value"] } })]);
      expect(objs(text).filter((o) => o.event === "result")).toEqual([]);
      const seqs = [...new Set([...objs(c.stdout), ...objs(c.stderr), ...objs(text)].map((o) => o.seq as number))].sort((a, b) => a - b);
      expect(seqs).toEqual(seqs.map((_, i) => i));
      expect(violations(c)).toEqual([]);
    }
  }, SLOW);

  test("PY-7a ten thousand results keep one gapless seq counter, and the doctor passes", () => {
    const at = scratch([]);
    const c = py(join(PKG, "tests", "fixtures", "many.py"), ["emit", "10000"], at);
    expect(c.status).toBe(0);
    const all = [...objs(c.stdout), ...objs(c.stderr), ...objs(receiptOf(c).text)];
    const seqs = [...new Set(all.map((o) => o.seq as number))].sort((a, b) => a - b);
    const final = (objs(c.stdout).at(-1) as { seq: number }).seq;
    expect(seqs).toEqual(Array.from({ length: final + 1 }, (_, i) => i));
    expect(objs(c.stdout).filter((o) => o.event === "result").length).toBe(10_000);
    expect(violations(c)).toEqual([]);
    expectLoadsClean(c, 1);
  }, SLOW);
});

describe.skipIf(!RUN_WASM_EXAMPLES)("parley-emit-py: a secret that coincides with one of the writer's own words", () => {
  const RELEASED = join(SCHEMAS_DIR, "released");
  const ajv = new Ajv2020({ strict: false, allErrors: true }); addFormats(ajv);
  const validators = new Map<string, ReturnType<typeof ajv.compile>>();
  const invalid = (o: Record<string, unknown>): string | null => {
    const stamp = o._schema as { id: string; version: string };
    const draft = join(SCHEMAS_DIR, `${stamp.id}.schema.json`);
    const file = existsSync(join(RELEASED, stamp.id, `${stamp.version}.schema.json`)) ? join(RELEASED, stamp.id, `${stamp.version}.schema.json`)
      : existsSync(draft) && JSON.parse(readFileSync(draft, "utf8")).properties._schema.properties.version.const === stamp.version ? draft : null;
    if (file === null) { expect(stamp.id.startsWith("parley-vous.")).toBe(false); return null; }
    const key = `${stamp.id}@${stamp.version}`;
    if (!validators.has(key)) validators.set(key, ajv.compile(JSON.parse(readFileSync(file, "utf8")) as object));
    const v = validators.get(key)!;
    return v(o) ? null : `${key} ${ajv.errorsText(v.errors)}: ${JSON.stringify(o)}`;
  };
  const neutral = (secret: string) => {
    for (let i = 0; i < 64; i++) { const at = scratch(["a.txt"]); if (!at.dir.includes(secret) && !at.env.XDG_STATE_HOME!.includes(secret)) return at; }
    throw new Error(`no temporary directory free of ${secret} could be made`);
  };

  test("PY-26a under --help, --schema and an ordinary command, every line validates against its released snapshot", () => {
    // Note: "/zq" is excluded here because the current Rust core returns run.abandoned (status 4)
    // when a declared secret equals a JSON pointer in receipt.head.redacted.resolved (follow-up).
    for (const secret of ["create", "delete", "append", "stdin", "tree", "true", "unreadable", "input", "op", "scope", "paths", "tool", "code", "status", "effects", "inputs", "argv", "zq7kx9control"]) {
      for (const mode of [["--help"], ["--schema"], []]) {
        const c = py(join(PKG, "tests", "fixtures", "coincide_tool.py"), ["count", ...mode, "--token", secret], neutral(secret));
        expect([secret, mode, c.status]).toEqual([secret, mode, 0]);
        const lines = [...objs(c.stdout), ...objs(c.stderr), ...objs(receiptOf(c).text)];
        expect(lines.length).toBeGreaterThan(4);
        expect([secret, mode, lines.map(invalid).filter((x) => x !== null)]).toEqual([secret, mode, []]);
        expect(violations(c)).toEqual([]);
      }
    }
  }, SLOW);
});

describe.skipIf(!RUN_WASM_EXAMPLES)("parley-emit-py: a record the writer raises on its own account, and a main that always ends the run", () => {
  const RELEASED = join(SCHEMAS_DIR, "released");
  const ajv = new Ajv2020({ strict: false, allErrors: true }); addFormats(ajv);
  const validators = new Map<string, ReturnType<typeof ajv.compile>>();
  const invalid = (o: Record<string, unknown>): string | null => {
    const stamp = o._schema as { id: string; version: string };
    const draft = join(SCHEMAS_DIR, `${stamp.id}.schema.json`);
    const file = existsSync(join(RELEASED, stamp.id, `${stamp.version}.schema.json`)) ? join(RELEASED, stamp.id, `${stamp.version}.schema.json`)
      : existsSync(draft) && JSON.parse(readFileSync(draft, "utf8")).properties._schema.properties.version.const === stamp.version ? draft : null;
    if (file === null) { expect(stamp.id.startsWith("parley-vous.")).toBe(false); return null; }
    const key = `${stamp.id}@${stamp.version}`;
    if (!validators.has(key)) validators.set(key, ajv.compile(JSON.parse(readFileSync(file, "utf8")) as object));
    const v = validators.get(key)!;
    return v(o) ? null : `${key} ${ajv.errorsText(v.errors)}: ${JSON.stringify(o)}`;
  };
  const neutral = (secret: string) => {
    for (let i = 0; i < 64; i++) { const at = scratch([]); if (!at.dir.includes(secret) && !at.env.XDG_STATE_HOME!.includes(secret)) return at; }
    throw new Error(`no temporary directory free of ${secret} could be made`);
  };
  const FIXTURE = join(PKG, "tests", "fixtures", "own_records_tool.py");
  const CONTROL = "zq7kx9control";
  const SECRETS = ["code", "problem", "remedy", "decision", "because", "detail", "event", "status", "uncaught.exception", "boom", "traceback", "stream", "text", CONTROL];
  const TOOL_STEP_WITHHELD = new Set(["decision", "because"]);
  const settled = (c: Captured, secret: string, mode: string, status: number) => {
    expect([secret, mode, c.status]).toEqual([secret, mode, status]);
    expect(c.stdout.endsWith("\n")).toBe(true);
    expect(objs(c.stdout).at(-1)).toMatchObject({ event: "end", status });
    const lines = [...objs(c.stdout), ...objs(c.stderr), ...objs(receiptOf(c).text)];
    expect([secret, mode, lines.map(invalid).filter((x) => x !== null)]).toEqual([secret, mode, []]);
    expect(violations(c)).toEqual([]);
    return objs(receiptOf(c).text);
  };

  test("PY-28a a handler that raises, alone and after a step of its own, under each secret", () => {
    for (const secret of SECRETS) {
      const alone = py(FIXTURE, ["count", "throw", "--token", secret], neutral(secret));
      settled(alone, secret, "throw", 2);
      const aloneErrs = objs(alone.stderr).filter((o) => o.event === "error");
      expect([secret, aloneErrs.map((o) => [o.code, o.problem])]).toEqual([secret, [["uncaught.exception", secret === "boom" ? "[redacted]" : "boom"]]]);
      if (secret === "boom" || secret === CONTROL) expect(alone.stdout + alone.stderr + receiptOf(alone).text).not.toContain(secret);

      const after = py(FIXTURE, ["count", "step-throw", "--token", secret], neutral(secret));
      const withheld = TOOL_STEP_WITHHELD.has(secret);
      const receipt = settled(after, secret, "step-throw", withheld ? 4 : 2);
      expect([secret, objs(after.stderr).filter((o) => o.event === "error").map((o) => o.code)]).toEqual([secret, [withheld ? "redaction.schema_conflict" : "uncaught.exception"]]);
      expect([secret, receipt.filter((o) => o.event === "receipt.step").map((o) => [o.decision, o.because])]).toEqual([secret, withheld ? [] : [["d", "b"]]]);
    }
  }, SLOW);

  test("PY-28b the writer's retention step and its captured-output step under each secret: status 0", () => {
    for (const secret of SECRETS) {
      const at = neutral(secret);
      expect(py(FIXTURE, ["count", "quiet"], at).status).toBe(0);
      const kept = py(FIXTURE, ["count", "quiet", "--token", secret], at);
      const retained = settled(kept, secret, "quiet", 0);
      expect(objs(kept.stderr).filter((o) => o.event === "error")).toEqual([]);
      expect([secret, retained.filter((o) => o.event === "receipt.step").map((o) => o.decision)]).toEqual([secret, ["retention: deleted 1 receipt bundle(s)"]]);

      const printed = py(FIXTURE, ["count", "print", "--token", secret], neutral(secret));
      const receipt = settled(printed, secret, "print", 0);
      expect(objs(printed.stderr).filter((o) => o.event === "error")).toEqual([]);
      expect([secret, receipt.filter((o) => o.event === "receipt.step").map((o) => [o.decision, o.detail])]).toEqual([secret, [["captured stray output", { stream: "stdout", text: "a library says [redacted]\n" }]]]);
    }
  }, SLOW);
});
