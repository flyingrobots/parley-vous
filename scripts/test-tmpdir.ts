// A test run's own temporary directory (flyingrobots/parley-vous#245).
//
// Loaded by `bunfig.toml` (`[test] preload`) before any test file. It makes one directory under
// the temporary directory the run was given and points TMPDIR (and TMP, TEMP) at it, so every
// temporary directory a test makes, and every one a process it starts makes (a child inherits
// TMPDIR when it is started with `process.env`), lands inside it. When the run ends, pass or fail,
// that one directory is removed: by an `afterAll` registered here, which Bun runs once after every
// file (it does not fire `exit` or `beforeExit` handlers under `bun test`; checked on Bun 1.4.5). The tests leaked hundreds of thousands of directories into the
// shared temporary directory before this, slowing other projects' tests on the same machine.
//
// A process started with `Bun.spawn` and no `env` gets the environment Bun started with, not this
// one; such a process must be given `env: { ...process.env, ... }` if it makes temporary files.
import { afterAll } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";

const PREFIX = "parley-test-run-";
const given = resolve(tmpdir());
const run = resolve(mkdtempSync(join(given, PREFIX)));

for (const name of ["TMPDIR", "TMP", "TEMP"]) process.env[name] = run;

afterAll(() => {
  // Only the directory this module made: never a path from the environment.
  if (dirname(run) === given && basename(run).startsWith(PREFIX)) {
    rmSync(run, { recursive: true, force: true, maxRetries: 3 });
  }
});
