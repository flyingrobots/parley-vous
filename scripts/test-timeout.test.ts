import { liftDefaultTimeout } from "./test-timeout";
import { expect, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

liftDefaultTimeout();

// `liftDefaultTimeout()` (scripts/test-timeout.ts) lifts the default timeout past the 5 seconds a
// loaded machine can take for a test that starts a process. Bun resets the default for each
// file, so what has to hold is that EVERY file that calls it is lifted, not only the first of a
// run: this test writes two files that each call it and sleep past 5 seconds, runs them in ONE
// `bun test`, and requires both to pass. A file that left the call out fails at 5 seconds there
// (checked by removing it from the second file: 1 pass, 1 fail, exit 1).
const MODULE = resolve(import.meta.dir, "test-timeout.ts");

function file(name: string, call: boolean): string {
  return [
    `import { liftDefaultTimeout } from ${JSON.stringify(MODULE)};`,
    `import { test } from "bun:test";`,
    call ? "liftDefaultTimeout();" : "",
    `test(${JSON.stringify(name)}, async () => { await new Promise((r) => setTimeout(r, 5_300)); });`,
    "",
  ].join("\n");
}

function run(second: boolean): { code: number | null; out: string } {
  const dir = mkdtempSync(join(tmpdir(), "parley-vous-timeout-"));
  try {
    writeFileSync(join(dir, "a.test.ts"), file("first", true));
    writeFileSync(join(dir, "b.test.ts"), file("second", second));
    const p = Bun.spawnSync({ cmd: ["bun", "test", "a.test.ts", "b.test.ts"], cwd: dir, stdout: "pipe", stderr: "pipe" });
    return { code: p.exitCode, out: p.stdout.toString() + p.stderr.toString() };
  } finally {
    // The scratch this test made, and only it.
    rmSync(dir, { recursive: true, force: true });
  }
}

test("two files in one run that each call liftDefaultTimeout() both pass past 5 seconds", () => {
  const r = run(true);
  expect(r.out).toContain("2 pass");
  expect(r.out).toContain("0 fail");
  expect(r.code).toBe(0);
});
