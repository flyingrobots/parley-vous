// The boundary suites must not pass by skipping when CI has run them (flyingrobots/parley-vous#249).
// Without PARLEY_VOUS_WASM_MODULE (boundary.test.ts, conformance.test.ts, node-host.test.ts,
// bridge.test.ts, retention.test.ts) or
// PARLEY_VOUS_WIT_JSON (docs.test.ts) the suites skip, so that the root `bun test` passes where no
// module is built. The workflow's cargo job builds the module and sets PARLEY_VOUS_REQUIRE_WASM=1
// beside the two variables: then a missing or empty variable is a failing test, so a renamed
// variable or an unset expression cannot turn the job green with nothing run. CI=true is not the
// switch, because the workflow's checks job runs the root `bun test` with no module. Each case
// runs one suite in a child `bun test` with the variables removed.

import { liftDefaultTimeout } from "../../../scripts/test-timeout";
import { describe, expect, test } from "bun:test";

liftDefaultTimeout();

const suites = [
  { file: "boundary.test.ts", variable: "PARLEY_VOUS_WASM_MODULE" },
  { file: "conformance.test.ts", variable: "PARLEY_VOUS_WASM_MODULE" },
  { file: "node-host.test.ts", variable: "PARLEY_VOUS_WASM_MODULE" },
  { file: "opened-run.test.ts", variable: "PARLEY_VOUS_WASM_MODULE" },
  { file: "bridge.test.ts", variable: "PARLEY_VOUS_WASM_MODULE" },
  { file: "retention.test.ts", variable: "PARLEY_VOUS_WASM_MODULE" },
  { file: "docs.test.ts", variable: "PARLEY_VOUS_WIT_JSON" },
];

function runWithout(file: string, extra: Record<string, string>) {
  const env: Record<string, string> = {};
  for (const [name, value] of Object.entries(process.env)) {
    if (value !== undefined && !name.startsWith("PARLEY_VOUS_")) env[name] = value;
  }
  const child = Bun.spawnSync([process.execPath, "test", new URL(file, import.meta.url).pathname], { env: { ...env, ...extra } });
  return { code: child.exitCode, out: `${child.stdout.toString()}${child.stderr.toString()}` };
}

describe("a suite whose input is missing", () => {
  test.each(suites)("$file skips when nothing requires it", ({ file }) => {
    const { code, out } = runWithout(file, {});
    expect(out).toContain("skip");
    expect(code).toBe(0);
  });

  test.each(suites)("$file fails under PARLEY_VOUS_REQUIRE_WASM=1 when $variable is unset", ({ file, variable }) => {
    const { code, out } = runWithout(file, { PARLEY_VOUS_REQUIRE_WASM: "1" });
    expect(out).toContain(variable);
    expect(code).not.toBe(0);
  });

  test.each(suites)("$file fails under PARLEY_VOUS_REQUIRE_WASM=1 when $variable is empty", ({ file, variable }) => {
    const { code, out } = runWithout(file, { PARLEY_VOUS_REQUIRE_WASM: "1", [variable]: "" });
    expect(out).toContain(variable);
    expect(code).not.toBe(0);
  });
});
