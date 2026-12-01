// What a suite does when its input is missing (flyingrobots/parley-vous#249; required.test.ts).
// An unset or empty variable skips the suite, unless PARLEY_VOUS_REQUIRE_WASM=1 (the workflow's
// cargo job sets it), in which case it is a failing test that names the variable.

import { test } from "bun:test";

/** The value of an environment variable, or undefined when it is unset or empty. */
export function envPath(name: string): string | undefined {
  const value = process.env[name];
  return value === undefined || value === "" ? undefined : value;
}

/** Registers the one test a suite runs in place of its tests when `variable` is missing. */
export function missingInput(variable: string, suite: string): void {
  if (process.env.PARLEY_VOUS_REQUIRE_WASM === "1") {
    test(`${suite}: ${variable} must be set when PARLEY_VOUS_REQUIRE_WASM=1`, () => {
      throw new Error(`${variable} is not set (or is empty), so ${suite} would run nothing; PARLEY_VOUS_REQUIRE_WASM=1 makes that a failure`);
    });
    return;
  }
  // bun test prints only a count of skipped tests, so the reason is printed where it is seen.
  console.log(`skip: ${suite} needs ${variable}`);
  test.skip(`${suite}: ${variable} is not set`, () => {});
}
