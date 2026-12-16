import assert from "node:assert/strict";
import { closeSync, existsSync, openSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { Run } from "../../src/write/index.ts";

const cwd = process.argv[2]!;
const id = "01M81P0Q7R3T5W8Y9Z2B4D6F8H";
const receiptPath = join(cwd, id + ".jsonl");
const receiptFd = openSync(receiptPath, "wx");
const unrelatedPath = join(cwd, "renamed.jsonl");
// This child owns the instrumented runtime. The Bun test worker does not modify its globals.
if (process.argv[3] === "observe-core") {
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
try {
  const run = new Run({
    id, cwd, receiptPath: unrelatedPath, receiptFd, receiptDir: cwd, tool: "direct", v: "1",
    dryRun: false, stdout: { write: line => lines.push(line) },
    stderr: { write: line => diagnostics.push(line) },
    secretValues: new Set(), now: () => 1, command: "go", resolved: {},
    inputs: [], headRedacted: false,
  });
  assert.equal(readFileSync(receiptPath, "utf8"), "");
  assert.deepEqual(lines, []);
  run.bootstrap(undefined);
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
} catch (error) {
  try { closeSync(receiptFd); } catch { /* the run already closed the descriptor */ }
  if (process.argv[3] === "observe-core" && error instanceof Error && error.message === "direct run entered the core") {
    assert.equal(readFileSync(receiptPath, "utf8"), "");
    console.log(error.message);
  } else {
    throw error;
  }
}
