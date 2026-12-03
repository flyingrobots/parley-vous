import { expect, test } from "bun:test";

// The preload (`bunfig.toml`, `scripts/test-setup.ts`) lifts the default timeout past the 5
// seconds a loaded machine can take for a test that starts a process. This test is slower than
// that on purpose: without the preload it fails with a timeout.
test("the preload lifts the default test timeout above 5 seconds", async () => {
  const started = Date.now();
  await new Promise((resolve) => setTimeout(resolve, 5_500));
  expect(Date.now() - started).toBeGreaterThanOrEqual(5_000);
});
