// A test that leaves a temporary directory behind and then fails, for scripts/test-tmpdir.test.ts
// (flyingrobots/parley-vous#245). It does nothing unless that test runs it.
import { expect, test } from "bun:test";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";

const ON = process.env.PARLEY_TMPDIR_FIXTURE === "1";

test.skipIf(!ON)("leaves a directory behind, in this process and in a child, then fails", () => {
  const mine = mkdtempSync(join(tmpdir(), "parley-leak-"));
  writeFileSync(join(mine, "f"), "x");
  const child = spawnSync("python3", ["-c", "import tempfile; print(tempfile.mkdtemp(prefix='parley-leak-py-'))"], { encoding: "utf8", env: { ...process.env } });
  expect(child.status, child.stderr).toBe(0);
  // Both directories exist: report them for the test that runs this one to check.
  console.log(`LEAKED ${JSON.stringify([mine, child.stdout.trim()])}`);
  expect("the deliberate failure").toBe("reached");
});
