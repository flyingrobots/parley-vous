// The default timeout of the test files that start a process.
//
// A test that starts a process (the generator, a doctor, the writer, the Python writer) has to
// finish in the time a loaded machine gives it. Bun's default of 5 seconds is a wall-clock bound on
// the machine, not on the code, and it failed under load. A hang still fails, after a minute.
//
// A test file calls `liftDefaultTimeout()` itself, once, after its imports. Neither a
// `bunfig.toml` preload nor a bare `import` of this module does it: a module is evaluated once per
// run and the default is reset for each file, so only the first file would be lifted (and the
// `[test] timeout` key of `bunfig.toml` is not read; checked on Bun 1.4.5).
import { setDefaultTimeout } from "bun:test";

export const PROCESS_TEST_TIMEOUT = 60_000;

export function liftDefaultTimeout(): void {
  setDefaultTimeout(PROCESS_TEST_TIMEOUT);
}
