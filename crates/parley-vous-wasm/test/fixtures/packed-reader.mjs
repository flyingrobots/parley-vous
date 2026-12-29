// Copied inside the installed package so the same public subpath resolves as for a consumer.
import assert from "node:assert/strict";
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { openRecords, planOpen, validator } from "parley-vous/read";

const before = readdirSync(".");
const id = { run: "run-one", seq: 0 };
const input = { asker: { tool: "reader" }, view: "what-failed", window: { from: 0, to: 10 }, records: [id, id] };
if (process.argv.includes("--mismatch")) {
  assert.throws(() => planOpen(input), { code: "bridge.core_digest_mismatch" });
} else {
  assert.deepEqual(planOpen(input), {
    refused: false,
    query: { asker: input.asker, view: input.view, window: { axis: "writer_t", ...input.window }, budget: { records: 2 }, budgetDefaulted: false },
    records: [id, id],
  });
  assert.deepEqual(planOpen({ ...input, records: [{ run: "one", seq: 1n }] }).refusals.map(r => r.code), ["open.records_invalid"]);
  assert.deepEqual(readdirSync("."), before);
  const cwd = resolve("reader-work");
  mkdirSync(cwd);
  const history = resolve(cwd, "history.jsonl");
  writeFileSync(history, '{"event":"thing","run":"run-one","seq":0,"item":9007199254740993123}\n');
  const lines = [];
  const rawLines = [];
  const authority = {
    selection: { kind: "named", id: "local-user", version: "1.0.0" },
    host: { kind: "established", allowBuiltinDiscovery: true },
    sources: { builtinDiscovery: true },
  };
  const answer = await openRecords(input, {
    cwd, history: [history], authority, tool: { name: "consumer", version: "1.0.0" }, session: "owned-session",
    stdout: { write(line) { rawLines.push(line); lines.push(JSON.parse(line)); } },
  });
  assert.equal(answer.status, 0);
  assert.equal(answer.opened[0].record.record.item, 9007199254740993123n);
  assert.equal(answer.opened[1].record, answer.opened[0].record);
  assert.equal(answer.opened[0].record.file, history);
  assert.equal(existsSync(answer.receipt), true);
  // Both wire lines keep the exact integer; JSON.parse rounds it to a Number in `lines`.
  assert.equal(rawLines.filter(l => l.includes("9007199254740993123")).length, 2);
  assert.deepEqual(answer.lines.map(l => JSON.parse(JSON.stringify(l, (_k, v) => typeof v === "bigint" ? Number(v) : v))), lines);
  const receipt = readFileSync(answer.receipt, "utf8").trimEnd().split("\n").map(JSON.parse);
  assert.equal(receipt.filter(r => r.event === "query").length, 1);
  assert.deepEqual(receipt.find(r => r.event === "query").records, [id, id]);
  assert.equal(receipt.find(r => r.event === "query").session, "owned-session");
  assert.equal(receipt.at(-1).status, 0);

  // Count only callbacks actually entered through the installed module's WIT import.
  let dispatches = 0;
  const Instance = WebAssembly.Instance;
  WebAssembly.Instance = class extends Instance {
    constructor(module, imports) {
      const callbacks = imports["parley-vous:core/callbacks"];
      const invoke = callbacks.invoke;
      callbacks.invoke = (...args) => { dispatches++; return invoke(...args); };
      super(module, imports);
    }
  };
  const shipped = validator();
  let customCalls = 0;
  const validate = {
    has: (id, version) => shipped.has(id, version),
    integerPlaces: (record, paths) => shipped.integerPlaces(record, paths),
    validate(record) {
      if (record.run === id.run) customCalls++;
      return shipped.validate(record);
    },
  };
  const custom = await openRecords(input, { cwd, history: [history], authority, validate });
  assert.equal(custom.status, 0);
  assert.equal(customCalls, 1);
  assert.ok(dispatches >= customCalls, "the packaged core dispatched the validator");
  assert.equal(custom.opened[0].record.record.item, 9007199254740993123n);
  const validated = { id: "consumer.record", version: "1" };
  const customCwd = resolve("custom-validator");
  mkdirSync(customCwd);
  const customHistory = resolve(customCwd, "history.jsonl");
  const kept = '{"z":1,"run":"custom","item":9007199254740993123,"event":"thing","seq":0,"a":2}';
  const loose = '{"run":"custom","event":"thing","seq":1,"counts":{"0":[3e0]},"other":1.25}';
  writeFileSync(customHistory, [kept, kept, loose].join("\n") + "\n");
  const customInput = { ...input, records: [{run:"custom",seq:0},{run:"custom",seq:1}] };
  const observed = [];
  const hooks = {
    has() { throw Error("the loader must not probe the schema catalog"); },
    integerPlaces(record, places) {
      if (record.run !== "custom") return [];
      assert.deepEqual(places, [["counts", "0", 0], ["other"]]);
      observed.push("places");
      return [places[0]];
    },
    validate(record) {
      if (record.run !== "custom") return shipped.validate(record);
      observed.push("validate");
      assert.deepEqual(Object.keys(record), ["z","run","item","event","seq","a"]);
      assert.equal(record.item, 9007199254740993123n);
      console.warn("validator captured this output");
      return { state:"invalid", schema: validated, errors:["/a declined by fixture"] };
    },
  };
  const chosen = await openRecords(customInput, {cwd:customCwd, history:[customHistory], authority, validate:hooks});
  assert.deepEqual(observed, ["places","validate"]);
  assert.deepEqual(chosen.opened[0].record.validation, {state:"invalid",schema:validated,errors:["/a declined by fixture"]});
  assert.equal(chosen.opened[1].outcome, "seq_not_found");
  assert.ok(chosen.load.quarantined.some(d => d.code === "line.quarantined" && d.raw === loose));
  assert.ok(chosen.load.bundles.find(b => b.run === "custom").defects.some(d => d.code === "record.invalid"));
  const transcript = path => readFileSync(path,"utf8").trimEnd().split("\n").map(JSON.parse);
  assert.ok(transcript(chosen.receipt).some(r => r.event === "receipt.step" && r.detail?.text === "validator captured this output"));

  for (const phase of ["integerPlaces", "validate"]) {
    const failedCwd = resolve("throw-" + phase);
    mkdirSync(failedCwd);
    const stderr = [];
    const lines = [];
    const crash = { ...hooks, [phase](record, paths) {
      if (record.run !== "custom") return phase === "validate" ? shipped.validate(record) : [];
      console.error("validator about to fail");
      throw Error("custom validator refused " + phase);
    }};
    const failure = openRecords(customInput, {cwd:failedCwd, history:[customHistory], authority, validate:crash,
      stdout:{write(line){lines.push(JSON.parse(line));}},stderr:{write(line){stderr.push(JSON.parse(line));}}});
    if (phase === "integerPlaces") {
      const answer = await failure;
      assert.equal(answer.status, 0);
      assert.equal(answer.opened[0].outcome, "run_not_found");
      assert.ok(answer.load.defects.some(d => d.code === "history.unreadable" &&
        d.problem === "the history segment could not be read: custom validator refused integerPlaces"));
      assert.deepEqual(answer.load.files.find(f => f.file === customHistory), {
        file:customHistory, where:"history",run:null,lines:0,runs:[],quarantined:[]
      });
      assert.ok(transcript(answer.receipt).some(r => r.detail?.text === "validator about to fail"));
      assert.deepEqual(stderr, []);
      continue;
    }
    await assert.rejects(failure, {message:"the drill-down did not complete: status 2; see the receipt it recorded"});
    const ended = lines.find(r => r.event === "end");
    assert.equal(ended.status, 2);
    const recorded = transcript(ended.receipt);
    assert.equal(recorded.filter(r => r.event === "query").length, 1);
    assert.equal(recorded.at(-1).status, 2);
    const error = recorded.find(r => r.code === "uncaught.exception");
    assert.equal(error.problem, "uncaught Error: custom validator refused " + phase);
    assert.match(error.detail.stack, /custom validator refused/);
    assert.equal(stderr.find(r => r.code === "uncaught.exception").detail, undefined);
    assert.ok(recorded.some(r => r.detail?.text === "validator about to fail"));
  }
  WebAssembly.Instance = Instance;
}
