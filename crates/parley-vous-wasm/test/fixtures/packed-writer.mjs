// Runs from the extracted npm artifact, with no workspace module imports.
import assert from "node:assert/strict";
import { dirname } from "node:path";
import { readFileSync, writeFileSync, existsSync } from "node:fs";
import { defineTool, refuse } from "./package/dist/write.js";
import { conductCoreWriter, invokeWriterHook } from "./package/src/core/writer-session.ts";
const declaration = defineTool({
  name: "demo", version: "1", retention: { count: 10 },
  commands: { go: { intent: "run", effects: { reads: [], writes: [], network: false, idempotent: true }, emits: [] } },
});
const stdout = [], stderr = [], rendered = [];
const options = { cwd: process.cwd(), env: {}, stdout: { write: s => stdout.push(s) }, stderr: { write: s => stderr.push(s) } };
let structuredRun;
const status = await conductCoreWriter(declaration, { argv: ["go"], inputs: [{path:"-",role:"stdin"}] }, options, async run => {
  structuredRun = { id: run.id, path: run.receiptPath, dir: run.receiptDir };
  console.log("captured", { bad: Infinity });
  run.input("-", "late bytes");
  await Promise.resolve();
  throw new Error("handler broke");
});
assert.equal(status, 2);
const out = stdout.join("").trim().split("\n").map(s => JSON.parse(s));
assert.equal(out.filter(line => line.event === "run").length, 1);
assert.equal(out.filter(line => line.event === "end").length, 1);
assert.deepEqual(structuredRun, { id: out[0].run, path: out[0].paths.receipt, dir: dirname(out[0].paths.receipt) });
const receipt = readFileSync(out[0].paths.receipt, "utf8").trim().split("\n").map(s => JSON.parse(s));
assert(receipt.some(r => r.detail?.text === 'captured {"bad":null}'));
assert(receipt.some(r => r.detail?.stack?.includes("handler broke")));
assert(receipt.some(r => r.inputs?.some(i => i.sha256)));
assert.equal(stderr.join("").includes("uncaught.exception"), true);
assert.equal(stderr.join("").includes('"stack"'), false);
let humanReceipt, humanRun;
const human = await conductCoreWriter({
  ...declaration, human: line => {
    rendered.push(line.event);
    if (line.event === "warning") console.log("renderer diagnostic");
    if (line.event === "end") humanReceipt = line.receipt;
    return "rendered";
  },
}, { argv: ["go", "--human"] }, options, run => {
  humanRun = { id: run.id, path: run.receiptPath, dir: run.receiptDir };
  run.warning({ code: "tool.warning", problem: "visible" });
});
assert.equal(human, 0);
assert(rendered.includes("warning"));
const humanHead = JSON.parse(readFileSync(humanReceipt, "utf8").split("\n")[0]);
assert.deepEqual(humanRun, { id: humanHead.run, path: humanReceipt, dir: dirname(humanReceipt) });
assert(readFileSync(humanReceipt, "utf8").includes("renderer diagnostic"));
assert(stdout.join("").includes("rendered") || stderr.join("").includes("rendered"));
const history = process.cwd() + "/history";
const projected = [];
const statusWithHistory = await conductCoreWriter(declaration, { argv: ["go"] },
  { ...options, env: { PARLEY_VOUS_HISTORY: history } },
  run => { run.step("decision", "reason"); },
  { name: "fixture", transform(record) {
    projected.push(record.event);
    return record.event === "receipt.step" ? null : record;
  } });
assert.equal(statusWithHistory, 0);
assert.deepEqual(projected, []);
assert(stderr.some(line => line.includes('"code":"history.unavailable"')));
assert.equal(existsSync(history), false);

// A host that cannot hold a directory open does not receive a live history callback.
const request = Buffer.from('{"contract":"history_v1","record":{"n":12345678901234567890}}');
const hook = transform => Buffer.from(invokeWriterHook(2, request, {history:{transform}})).toString();
assert.equal(hook(r => r), '{"contract":"history_v1","action":"project","record":{"n":12345678901234567890}}');
assert.deepEqual(JSON.parse(hook(() => refuse("tool.private", "keep private"))).diagnostic,
  { code: "tool.private", problem: "keep private" });
assert.equal(JSON.parse(hook(() => null)).action, "withhold");
assert.equal(JSON.parse(hook(() => { throw new Error("callback"); })).action, "failed");

let entered = false;
assert.equal(await conductCoreWriter(declaration, { argv: ["--help"] }, options, () => { entered = true; }), 0);
assert.equal(entered, false);
const before = [stdout.length, stderr.length];
writeFileSync("./package/core/parley-vous.wasm", Buffer.from("changed"));
await assert.rejects(conductCoreWriter(declaration, { argv: ["go"] }, options, () => { entered = true; }),
  { code: "bridge.core_digest_mismatch" });
assert.equal(entered, false);
assert.deepEqual([stdout.length, stderr.length], before);
