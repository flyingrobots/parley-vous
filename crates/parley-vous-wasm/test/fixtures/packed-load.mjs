// Observe the real WASM callback import while loading unrecorded receipts from an installed package.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { foldRuns, loadReceipts, readHistorySegment, readReceiptFile, runOutcomes, validator } from "parley-vous/read";

const cwd = resolve("standalone-reader");
mkdirSync(cwd);
const authority = {
  selection: { kind: "named", id: "local-user", version: "1.0.0" },
  host: { kind: "established", sources: [cwd], allowBuiltinDiscovery: true },
  sources: { explicitSources: [cwd], builtinDiscovery: true },
};
const file = resolve(cwd, "writer.jsonl");
const historyAuthority = {
  selection: { kind: "named", id: "local-user", version: "1.0.0" },
  host: { kind: "established", sources: [file], allowBuiltinDiscovery: true },
  sources: { explicitSources: [file], builtinDiscovery: true },
};
writeFileSync(file, '{"z":0,"run":"writer","seq":1,"t":2,"event":"thing","n":9007199254740993123}\n');
const expected = readdirSync(cwd);
const Instance = WebAssembly.Instance;
let callbacks = 0;
WebAssembly.Instance = class extends Instance {
  constructor(module, imports) {
    const registry = imports["parley-vous:core/callbacks"];
    const invoke = registry.invoke;
    registry.invoke = (...args) => {
      callbacks++;
      return invoke(...args);
    };
    super(module, imports);
  }
};
for (const [where, read] of [
  ["other", (validate) => readReceiptFile(file, { authority, validate })],
  ["history", (validate) => readHistorySegment(file, { authority, validate })],
  ["history", (validate) => loadReceipts({ cwd, env: {}, history: [file], authority: historyAuthority, validate })],
]) {
  const before = callbacks;
  const result = read(validator());
  const [bundle] = result.bundles;
  assert.equal(bundle.sources[0].where, where);
  assert.equal(bundle.records[0].record.n, 9007199254740993123n);
  assert.equal(Object.keys(bundle.records[0].record)[0], "z");
  assert.deepEqual(readdirSync(cwd), expected);
  assert.ok(callbacks > before, where + " did not invoke the WASM validator");
}
const sentinel = new Error("validator stopped this standalone load");
const stopped = {
  ...validator(),
  validate() {
    throw sentinel;
  },
};
assert.throws(
  () => readReceiptFile(file, { authority, validate: stopped }),
  (err) => err === sentinel,
);
const missing = resolve(cwd, "missing.jsonl");
assert.throws(
  () => readReceiptFile(missing, { authority }),
  (err) => err.code === "ENOENT" && err.path === missing,
);
assert.deepEqual(readdirSync(cwd), expected);

const run = "01M81NYC9E28S33150VJB8ZP7E";
const receipt = resolve(cwd, run + ".jsonl");
const end = {
  event: "end",
  run,
  producer: { tool: "test", v: "0.1.0", hostname: "local" },
  t: 1795326412400,
  seq: 1,
  status: 0,
  redacted: false,
  receipt,
  _schema: { id: "parley-vous.end", version: "1.0.0" },
};
writeFileSync(receipt, "broken\n" + JSON.stringify(end) + "\n");
const [damaged] = readReceiptFile(receipt, { authority }).bundles;
assert.equal(damaged.terminated, true);
assert.equal(damaged.status, 0);
assert.deepEqual(damaged.reuse, { unavailable: true, reasons: ["line.quarantined"] });
writeFileSync(file, '{"run":"writer","seq":1,"t":2,"event":"thing","loose":1.0}\n');
const stoppedPlaces = {
  ...validator(),
  integerPlaces() {
    throw sentinel;
  },
};
assert.throws(
  () => readReceiptFile(file, { authority, validate: stoppedPlaces }),
  (err) => err === sentinel,
);

// Sidecar provenance: restoredBy is stripped from LoadedRecord, and foldRuns folds restored runs.
const sidecarDir = resolve(cwd, "sidecar-provenance");
mkdirSync(sidecarDir);
const invocation = "a".repeat(64);
const makeSidecarRun = (id, t) => {
  const rec = resolve(sidecarDir, id + ".jsonl");
  const bundleDir = resolve(sidecarDir, id);
  mkdirSync(bundleDir);
  const restored = JSON.stringify({
    event: "result", t, seq: 2, run: id, payload: "x".repeat(64),
    _schema: { id: "t.out", version: "1.0.0" },
  });
  const sha = createHash("sha256").update(restored).digest("hex");
  const sidecarPath = resolve(bundleDir, "2.json");
  writeFileSync(sidecarPath, restored);
  const head = {
    event: "receipt.head", t, seq: 1, run: id, tool: "t", v: "1.0.0",
    argv: ["t", "go"], resolved: { command: "go" }, inputs: [], inv: invocation, inv_derivation: "core/1",
    _schema: { id: "parley-vous.receipt.head", version: "1.0.0" },
  };
  const ref = {
    event: "sidecar", t, seq: 3, run: id, source: 2,
    path: id + "/2.json", bytes: Buffer.byteLength(restored), sha256: sha,
    _schema: { id: "parley-vous.sidecar", version: "1.0.0" },
  };
  const done = {
    event: "end", t, seq: 4, run: id, status: 0, redacted: false, receipt: rec,
    _schema: { id: "parley-vous.end", version: "1.0.0" },
  };
  writeFileSync(rec, [head, ref, done].map((o) => JSON.stringify(o)).join("\n") + "\n");
  return rec;
};
const runA = "01M81NYC9E28S33150VJB8ZP8A";
const runB = "01M81NYC9E28S33150VJB8ZP8B";
const [bA] = readReceiptFile(makeSidecarRun(runA, 1001), { authority }).bundles;
const [bB] = readReceiptFile(makeSidecarRun(runB, 1002), { authority }).bundles;
const restoredA = bA.records.find((r) => r.event === "result");
assert.equal(restoredA.fromSidecar, true);
assert.equal(restoredA.record.payload, "x".repeat(64));
assert.equal(Object.hasOwn(restoredA, "restoredBy"), false);
const both = [...bA.records, ...bB.records];
const folded = foldRuns(both, runOutcomes(both), "everything");
assert.equal(folded.folds.size, 1);
assert.equal(folded.folded, bA.records.length);

