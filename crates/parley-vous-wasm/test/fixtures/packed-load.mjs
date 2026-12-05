// Observe the real WASM callback import while loading unrecorded receipts from an installed package.
import assert from "node:assert/strict";
import { mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { loadReceipts, readHistorySegment, readReceiptFile, validator } from "parley-vous/read";

const cwd = resolve("standalone-reader");
mkdirSync(cwd);
const file = resolve(cwd, "writer.jsonl");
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
  ["other", (validate) => readReceiptFile(file, { validate })],
  ["history", (validate) => readHistorySegment(file, { validate })],
  ["history", (validate) => loadReceipts({ cwd, env: {}, history: [file], validate })],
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
  () => readReceiptFile(file, { validate: stopped }),
  (err) => err === sentinel,
);
const missing = resolve(cwd, "missing.jsonl");
assert.throws(
  () => readReceiptFile(missing),
  (err) => err.code === "ENOENT" && err.path === missing,
);
assert.deepEqual(readdirSync(cwd), expected);

const run = "01M81NYC9E28S33150VJB8ZP7E";
const receipt = resolve(cwd, run + ".jsonl");
const end = {
  event: "end",
  run,
  t: 1795326412400,
  seq: 1,
  status: 0,
  redacted: false,
  receipt,
  _schema: { id: "parley-vous.end", version: "1.0.0" },
};
writeFileSync(receipt, "broken\n" + JSON.stringify(end) + "\n");
const [damaged] = readReceiptFile(receipt).bundles;
assert.equal(damaged.terminated, true);
assert.equal(damaged.status, 0);
assert.deepEqual(damaged.replay, { unavailable: true, reasons: ["line.quarantined"] });
writeFileSync(file, '{"run":"writer","seq":1,"t":2,"event":"thing","loose":1.0}\n');
const stoppedPlaces = {
  ...validator(),
  integerPlaces() {
    throw sentinel;
  },
};
assert.throws(
  () => readReceiptFile(file, { validate: stoppedPlaces }),
  (err) => err === sentinel,
);
