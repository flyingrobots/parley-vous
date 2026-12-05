// A test run leaves $TMPDIR as it found it (flyingrobots/parley-vous#245): what a test, or a
// process it starts, makes there is removed when the run ends, pass or fail.
import { expect, test } from "bun:test";
import { mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { liftDefaultTimeout } from "./test-timeout.ts";

liftDefaultTimeout();

const ROOT = resolve(import.meta.dir, "..");

test("a failing run that leaks a temporary directory, in-process and in a child, leaves TMPDIR empty", () => {
  const fresh = mkdtempSync(join(tmpdir(), "parley-tmpdir-check-"));
  try {
    const run = Bun.spawnSync({
      cmd: [process.execPath, "test", "./scripts/fixtures/tmpdir/leak.test.ts"],
      cwd: ROOT,
      env: { ...process.env, TMPDIR: fresh, PARLEY_TMPDIR_FIXTURE: "1" },
      stdout: "pipe",
      stderr: "pipe",
    });
    expect(run.exitCode, run.stderr.toString()).not.toBe(0);
    expect(run.stderr.toString()).toContain("1 fail");
    expect(readdirSync(fresh)).toEqual([]);
  } finally {
    rmSync(fresh, { recursive: true, force: true });
  }
});
