import { liftDefaultTimeout } from "./test-timeout";
import { expect, test } from "bun:test";

liftDefaultTimeout();

// `liftDefaultTimeout()` (scripts/test-timeout.ts), called above, lifts the default timeout past the 5 seconds a
// loaded machine can take for a test that starts a process. This test is slower than that on
// purpose: without the call it fails with a timeout. The other test file of the run below has
// to hold too: the setting is per file.
test("the call lifts the default test timeout above 5 seconds", async () => {
  const started = Date.now();
  await new Promise((resolve) => setTimeout(resolve, 5_500));
  expect(Date.now() - started).toBeGreaterThanOrEqual(5_000);
});
