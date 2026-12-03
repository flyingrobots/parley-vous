// Preloaded by bunfig.toml before every test file.
//
// A test that starts a process (the generator, a doctor, the writer) has to finish in the time a
// loaded machine gives it. The default of 5 seconds is a wall-clock bound on the machine, not on
// the code, and it failed under load (several agents and CI runners share one host). A hang
// still fails, after a minute.
import { setDefaultTimeout } from "bun:test";

setDefaultTimeout(60_000);
