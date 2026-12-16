import { expect, test } from "bun:test";
import { closeSync, mkdtempSync, openSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Run } from "../src/write/index.ts";

test("constructing Run must load the shared core before writing to the supplied receipt", () => {
  const cwd = mkdtempSync(join(tmpdir(), "direct-writer-"));
  const id = "01M81P0Q7R3T5W8Y9Z2B4D6F8H";
  const receiptPath = join(cwd, id + ".jsonl");
  const receiptFd = openSync(receiptPath, "wx");
  const instance = WebAssembly.Instance;
  let constructed = false;
  try {
    WebAssembly.Instance = class RefusedInstance extends instance {
      constructor(module: WebAssembly.Module, imports?: WebAssembly.Imports) {
        super(module, imports);
        constructed = true;
        throw new Error("direct run entered the core");
      }
    };
    expect(() => new Run({
      id, cwd, receiptPath, receiptFd, receiptDir: cwd, tool: "direct", v: "1",
      dryRun: false, stdout: { write: () => {} }, stderr: { write: () => {} },
      secretValues: new Set(), now: () => 1, command: "go", resolved: {},
      inputs: [], headRedacted: false,
    })).toThrow("direct run entered the core");
    expect(constructed).toBe(true);
    expect(readFileSync(receiptPath, "utf8")).toBe("");
  } finally {
    WebAssembly.Instance = instance;
    closeSync(receiptFd);
  }
});
