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
import { PROCESS_TEST_TIMEOUT } from "./test-timeout.ts";
import { randomInt } from "node:crypto";
import { mkdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";

// The name holds no digit and no word a test declares as a secret: the writer refuses a receipt
// path that carries a declared secret value (`run`, `42` and the like), and every scratch
// directory of the run sits under this one. So it is a fixed prefix and ten letters from a small
// alphabet, made exclusively (`mkdir` fails on a name already there, and another is drawn).
const PREFIX = "pvx-";
const LETTERS = "jqvwx";
const given = resolve(tmpdir());
const run = ((): string => {
  for (let tries = 0; tries < 100; tries++) {
    let name = PREFIX;
    for (let i = 0; i < 10; i++) name += LETTERS[randomInt(LETTERS.length)];
    const path = join(given, name);
    try {
      mkdirSync(path, { mode: 0o700 });
      return resolve(path);
    } catch (e) {
      if ((e as NodeJS.ErrnoException).code !== "EEXIST") throw e;
    }
  }
  throw new Error(`no free ${PREFIX} directory under ${given}`);
})();

for (const name of ["TMPDIR", "TMP", "TEMP"]) process.env[name] = run;

// The last hook removes scratch from every test and child process in this run.
// Its budget is independent of the default timeout in the last test file.
afterAll(() => {
  // Only the directory this module made: never a path from the environment.
  if (dirname(run) === given && basename(run).startsWith(PREFIX)) {
    rmSync(run, { recursive: true, force: true, maxRetries: 3 });
  }
}, PROCESS_TEST_TIMEOUT);
