// The installed package must ask the core to rank the window and invoke the reader validator.
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync, readdirSync } from "node:fs";
import { resolve } from "node:path";
import { planQuery, queryReceipts, validator } from "parley-vous/read";

const cwd = resolve("ranked-reader");
mkdirSync(cwd);
const input = { asker: { tool: "consumer" }, view: "everything", window: { from: 0, to: 100 } };
const before = readdirSync(cwd);
assert.deepEqual(
  planQuery({}).refusals.map((r) => r.code),
  ["query.asker_unnamed", "query.view_missing", "query.window_missing"],
);
assert.deepEqual(planQuery(input).query.budget, { records: 20 });
assert.deepEqual(readdirSync(cwd), before);
const history = resolve(cwd, "history.jsonl");
writeFileSync(
  history,
  '{"z":0,"run":"user","seq":0,"t":1,"event":"thing","n":9007199254740993123}\n' +
    '{"run":"user","seq":1,"t":2,"event":"thing","n":0.10000000000000000001}\n',
);
const shipped = validator();
let callbacks = 0,
  saw = 0;
const Instance = WebAssembly.Instance;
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
const authority = {
  selection: { kind: "named", id: "local-user", version: "1.0.0" },
  host: { kind: "established", sources: [cwd], allowBuiltinDiscovery: true },
  sources: { explicitSources: [cwd], builtinDiscovery: true },
};
const stderr = [];
const output = await queryReceipts(input, {
  cwd,
  history: [history],
  authority,
  validate: {
    ...shipped,
    integerPlaces: (record, places) => shipped.integerPlaces(record, places),
    validate(record) {
      if (record.run === "user") {
        saw++;
        assert.equal(record.n, 9007199254740993123n);
      }
      return shipped.validate(record);
    },
  },
  stderr: {
    write(line) {
      stderr.push(JSON.parse(line));
    },
  },
});
assert.equal(output.status, 0);
assert.equal(saw, 1);
assert.equal(output.counts.unrepresentable, 1);
assert.ok(stderr.some((line) => line.code === "read.number_unrepresentable"));
assert.equal(output.records[0].record.n, 9007199254740993123n);
assert.equal(output.records[0], output.ranking.records[0]);
assert.equal(output.records[0], output.ranking.ranked[0].record);
assert.equal(output.records[0], output.load.bundles.find((b) => b.run === "user").records[0]);
assert.equal(output.budgetDefaulted, true);
const receipt = readFileSync(output.receipt, "utf8").trimEnd().split("\n").map(JSON.parse);
assert.equal(receipt.filter((r) => r.event === "query").length, 1);
assert.equal(receipt.at(-1).status, 0);
assert.ok(callbacks > 0, "the ranked read invokes the registered validator through the installed core");
