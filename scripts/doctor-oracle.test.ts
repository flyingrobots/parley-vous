// The committed migration cases of the core's doctor are what scripts/doctor-oracle.ts writes, so
// each `oracle.json` is scripts/doctor.ts's verdict today and not a stale copy of one.
import { liftDefaultTimeout } from "./test-timeout";
import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { CASES_DIR, cases, files } from "./doctor-oracle.ts";

liftDefaultTimeout();

describe("the core doctor's migration oracle", () => {
  const all = cases();
  test("every case directory is a case, and every case has one", () => {
    const dirs = readdirSync(CASES_DIR, { withFileTypes: true }).filter((d) => d.isDirectory()).map((d) => d.name).sort();
    expect(dirs).toEqual(all.map((c) => c.name).sort());
  });
  for (const c of all) {
    test(`${c.name} is what the oracle writes`, () => {
      const dir = `${CASES_DIR}/${c.name}`;
      const want = files(c);
      const have = readdirSync(dir).filter((name) => name !== "divergence.json").sort();
      expect(have).toEqual([...want.keys()].sort());
      for (const [name, text] of want) expect(readFileSync(`${dir}/${name}`, "utf8")).toBe(text);
    });
  }
});
