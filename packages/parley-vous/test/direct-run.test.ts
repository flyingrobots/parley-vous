import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";

const fixture = join(import.meta.dir, "fixtures/direct-writer.ts");

function runFixture(mode?: "observe-core" | "projection") {
  const cwd = mkdtempSync(join(tmpdir(), "direct-writer-"));
  const home = join(cwd, "home");
  const state = join(cwd, "state");
  mkdirSync(home);
  mkdirSync(state);
  try {
    return spawnSync(process.execPath, [fixture, cwd, ...(mode ? [mode] : [])], {
      cwd,
      encoding: "utf8",
      env: { ...process.env, HOME: home, XDG_STATE_HOME: state, PARLEY_VOUS_HISTORY: "off" },
    });
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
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

test("the shared-core direct constructor orders projection announcement, head, note, result, and end", () => {
  const result = runFixture("projection");
  expect(result.status, result.stderr).toBe(0);
});
