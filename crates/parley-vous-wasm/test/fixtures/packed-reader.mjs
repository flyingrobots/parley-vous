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
    query: { asker: input.asker, view: input.view, window: input.window, budget: { records: 2 }, budgetDefaulted: false },
    records: [id, id],
  });
  assert.deepEqual(planOpen({ ...input, records: [{ run: "one", seq: 1n }] }).refusals.map(r => r.code), ["open.records_invalid"]);
  assert.deepEqual(readdirSync("."), before);
  const cwd = resolve("reader-work");
  mkdirSync(cwd);
  const history = resolve(cwd, "history.jsonl");
  writeFileSync(history, '{"event":"thing","run":"run-one","seq":0,"item":9007199254740993123}\n');
  const lines = [];
  const answer = await openRecords(input, {
    cwd, history: [history], tool: { name: "consumer", version: "1.0.0" }, session: "owned-session",
    stdout: { write(line) { lines.push(JSON.parse(line)); } },
  });
  assert.equal(answer.status, 0);
  assert.equal(answer.opened[0].record.record.item, 9007199254740993123n);
  assert.equal(answer.opened[1].record, answer.opened[0].record);
  assert.equal(answer.opened[0].record.file, history);
  assert.equal(existsSync(answer.receipt), true);
  assert.deepEqual(answer.lines, lines);
  const receipt = readFileSync(answer.receipt, "utf8").trimEnd().split("\n").map(JSON.parse);
  assert.equal(receipt.filter(r => r.event === "query").length, 1);
  assert.deepEqual(receipt.find(r => r.event === "query").records, [id, id]);
  assert.equal(receipt.find(r => r.event === "query").session, "owned-session");
  assert.equal(receipt.at(-1).status, 0);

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
  const custom = await openRecords(input, { cwd, history: [history], validate });
  assert.equal(custom.status, 0);
  assert.equal(customCalls, 1);
  assert.equal(custom.opened[0].record.record.item, 9007199254740993123n);
}
