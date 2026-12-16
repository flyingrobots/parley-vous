// A test run leaves $TMPDIR as it found it (flyingrobots/parley-vous#245): what a test, or a
// process it starts, makes there is removed when the run ends, pass or fail.
import { expect, test } from "bun:test";
import { existsSync, mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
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
    const err = run.stderr.toString();
    expect(run.exitCode, err).not.toBe(0);
    // The fixture reached its deliberate failure, after both directories were made.
    expect(err).toContain("the deliberate failure");
    const reported = /LEAKED (\[.*\])/.exec(run.stdout.toString());
    expect(reported, run.stdout.toString()).not.toBeNull();
    const leaked: string[] = JSON.parse(reported![1]!);
    expect(leaked).toHaveLength(2);
    expect(dirname(leaked[1]!)).toBe(dirname(leaked[0]!));
    for (const path of leaked) {
      // Made under the TMPDIR this run was given, through the run's own directory, and gone.
      expect(resolve(path).startsWith(resolve(fresh) + "/"), path).toBe(true);
      expect(existsSync(path), path).toBe(false);
    }
    expect(readdirSync(fresh)).toEqual([]);
  } finally {
    rmSync(fresh, { recursive: true, force: true });
  }
});
