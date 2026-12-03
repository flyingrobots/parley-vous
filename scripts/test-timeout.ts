// Imported for its effect by every test file that starts a process.
//
// A test that starts a process (the generator, a doctor, the writer, the Python writer) has to
// finish in the time a loaded machine gives it. Bun's default of 5 seconds is a wall-clock bound on
// the machine, not on the code, and it failed under load. A hang still fails, after a minute.
//
// This is a module each file imports, not a `bunfig.toml` preload: with several test files in one
// run, a preload's `setDefaultTimeout` reaches only the first file, and the `[test] timeout` key of
// `bunfig.toml` is not read (checked on Bun 1.4.5 with a test that sleeps 6.5 seconds).
import { setDefaultTimeout } from "bun:test";

setDefaultTimeout(60_000);
