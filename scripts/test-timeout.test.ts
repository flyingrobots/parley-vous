import "./test-timeout";
import { expect, test } from "bun:test";

// `scripts/test-timeout.ts`, imported above, lifts the default timeout past the 5 seconds a
// loaded machine can take for a test that starts a process. This test is slower than that on
// purpose: without the import it fails with a timeout. The other test file of the run below has
// to hold too: the setting is per file.
test("the import lifts the default test timeout above 5 seconds", async () => {
  const started = Date.now();
  await new Promise((resolve) => setTimeout(resolve, 5_500));
  expect(Date.now() - started).toBeGreaterThanOrEqual(5_000);
});
