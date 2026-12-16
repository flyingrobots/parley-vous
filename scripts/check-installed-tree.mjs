// Run the public writer outside the workspace. Reading a tree needs both Wasm and the add-on.
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = resolve(process.argv[2]);
const entry = process.versions.bun ? "src/write/index.ts" : "dist/write.js";
const { defineTool, main } = await import(pathToFileURL(join(root, entry)).href);
const tool = defineTool({
  name: "tree", version: "1", retention: { count: 10 },
  commands: { go: { intent: "Read a tree", effects: { reads: [], writes: [], network: false, idempotent: true }, emits: [] } },
});
const cwd = mkdtempSync(join(realpathSync(tmpdir()), "parley-tree-"));
async function invocation() {
  const lines = [];
  const status = await main(tool, ["tree", "go"], () => {}, {
    cwd, env: {}, history: null,
    inputs: () => [{ path: "src", role: "tree", exclude: ["ignored"] }],
    stdout: { write: line => lines.push(JSON.parse(line)) },
    stderr: { write: line => assert.fail(line) },
  });
  assert.equal(status, 0);
  const receipt = readFileSync(lines[0].paths.receipt, "utf8").trim().split("\n").map(line => JSON.parse(line));
  const inputs = receipt.find(line => line.event === "receipt.inputs");
  assert.match(inputs.inv, /^[a-f0-9]{64}$/);
  return inputs.inv;
}
try {
  mkdirSync(join(cwd, "src"));
  writeFileSync(join(cwd, "src/input"), "one");
  const first = await invocation();
  writeFileSync(join(cwd, "src/ignored"), "excluded");
  assert.equal(await invocation(), first);
  writeFileSync(join(cwd, "src/input"), "two");
  assert.notEqual(await invocation(), first);
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
