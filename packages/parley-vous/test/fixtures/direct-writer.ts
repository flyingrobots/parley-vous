import assert from "node:assert/strict";
import { closeSync, existsSync, openSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { Run } from "../../src/write/index.ts";
import { historyProjection } from "../helpers/history.ts";

const cwd = process.argv[2]!;
const mode = process.argv[3];
const id = "01M81P0Q7R3T5W8Y9Z2B4D6F8H";
const receiptPath = join(cwd, id + ".jsonl");
const receiptFd = openSync(receiptPath, "wx");
const unrelatedPath = join(cwd, "renamed.jsonl");
// This child owns the instrumented runtime. The Bun test worker does not modify its globals.
if (mode === "observe-core") {
  const original = WebAssembly.Instance;
  WebAssembly.Instance = class extends original {
    constructor(module: WebAssembly.Module, imports?: WebAssembly.Imports) {
      super(module, imports);
      throw new Error("direct run entered the core");
    }
  };
}
const lines: string[] = [];
const diagnostics: string[] = [];
const historyLines: string[] = [];
let historyClosed = false;
try {
  const projection = mode === "projection"
    ? historyProjection({
      name: "drop-tag",
      transform(line) {
        if (line.event === "result") {
          const { tag: _drop, ...rest } = line;
          return rest;
        }
        return line;
      },
    }, new Map([["t.count@1.0.0", { type: "object" }]]))
    : undefined;
  const history = mode === "projection"
    ? {
      dir: join(cwd, "history"),
      path: join(cwd, "history", "2026-12-18.jsonl"),
      append(line: string) { historyLines.push(line); },
      close() { historyClosed = true; },
    }
    : undefined;
  const run = new Run({
    id, cwd, receiptPath: unrelatedPath, receiptFd, receiptDir: cwd, tool: "direct", v: "1",
    dryRun: false, stdout: { write: line => lines.push(line) },
    stderr: { write: line => diagnostics.push(line) },
    secretValues: new Set(), now: () => 1, command: "go", resolved: {},
    inputs: [], headRedacted: false,
    ...(mode === "projection" ? { schemas: new Map([["t.count@1.0.0", { type: "object" }]]) } : {}),
    ...(history ? { history } : {}),
    ...(projection ? { projection } : {}),
  });
  assert.equal(readFileSync(receiptPath, "utf8"), "");
  assert.deepEqual(lines, []);
  run.bootstrap(undefined);
  if (mode === "projection") {
    run.declareProjection();
    run.head({
      event: "receipt.head",
      tool: "direct",
      v: "1",
      argv: ["direct", "go"],
      resolved: {},
      inputs: [],
      effects: {
        reads: [],
        writes: [],
        network: false,
        idempotent: true,
        bookkeeping: [
          { op: "create", scope: `${cwd}/` },
          { op: "append", scope: `${cwd}/` },
          { op: "create", scope: `${history!.dir}/` },
          { op: "append", scope: `${history!.dir}/` },
        ],
      },
    });
    run.noteProjection();
    run.result({ event: "result", value: 42, tag: "private" }, { id: "t.count", version: "1.0.0" });
    assert.equal(run.end(0), 0);
    assert.deepEqual(diagnostics, []);
    assert.equal(historyClosed, true);
    const receiptEvents = readFileSync(receiptPath, "utf8").trimEnd().split("\n").map(line => JSON.parse(line));
    const streamEvents = historyLines.map(line => JSON.parse(line));
    assert.deepEqual(receiptEvents.map(line => line.event), ["receipt.head", "receipt.step", "result", "end"]);
    assert.equal(receiptEvents[0].seq, 2);
    assert.equal(receiptEvents[1].seq, 3);
    assert.equal(receiptEvents[2].tag, "private");
    assert.deepEqual(streamEvents.map(line => line.event), ["history.transform", "receipt.head", "receipt.step", "result", "end"]);
    assert.equal(streamEvents[0].seq, 1);
    assert.equal(streamEvents[0].name, "drop-tag");
    assert.equal("tag" in streamEvents[3], false);
    assert.throws(() => closeSync(receiptFd), { code: "EBADF" });
  } else {
    run.result({ event: "result", value: 9007199254740993n }, { id: "t.count", version: "1.0.0" });
    assert.equal(run.end(0), 0);
    assert.equal(run.end(0), 0);
    assert.deepEqual(diagnostics, []);
    assert.equal(existsSync(unrelatedPath), false);
    const receipt = readFileSync(receiptPath, "utf8");
    assert.match(receipt, /"value":9007199254740993/);
    assert.deepEqual(lines.map(line => JSON.parse(line).event), ["run", "result", "end"]);
    assert.deepEqual(receipt.trimEnd().split("\n").map(line => JSON.parse(line).event), ["result", "end"]);
    assert.throws(() => closeSync(receiptFd), { code: "EBADF" });
  }
} catch (error) {
  try { closeSync(receiptFd); } catch { /* the run already closed the descriptor */ }
  if (mode === "observe-core" && error instanceof Error && error.message === "direct run entered the core") {
    assert.equal(readFileSync(receiptPath, "utf8"), "");
    console.log(error.message);
  } else {
    throw error;
  }
}
