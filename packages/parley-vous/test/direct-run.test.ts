import { expect, test } from "bun:test";
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";

const fixture = join(import.meta.dir, "fixtures/direct-writer.ts");

function runFixture(mode?: "observe-core") {
  const cwd = mkdtempSync(join(tmpdir(), "direct-writer-"));
  return spawnSync(process.execPath, [fixture, cwd, ...(mode ? [mode] : [])], {
    cwd, encoding: "utf8", env: { ...process.env },
  });
}

test("constructing Run must load the shared core before writing to the supplied receipt", () => {
  const result = runFixture("observe-core");
  expect(result.status, result.stderr).toBe(0);
  expect(result.stdout).toContain("direct run entered the core");
});

test("the shared-core direct constructor writes to and closes the supplied descriptor", () => {
  const result = runFixture();
  expect(result.status, result.stderr).toBe(0);
});
