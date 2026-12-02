// The integer spelling vectors (conformance/integers, spec §1.5) are one file that every consumer
// runs. This checks the file's form, that its cases agree with the spec's rule, and that each
// consumer names it, so a consumer cannot be dropped without a test failing.
import { describe, expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";

const FILE = "conformance/integers/cases.jsonl";
const FIELDS: Record<string, [bigint, bigint]> = { "end.t": [0n, 9007199254740991n], "end.status": [0n, 255n] };
const cases = readFileSync(FILE, "utf8").trimEnd().split("\n").map((l) => JSON.parse(l) as { name: string; field: string; text: string; valid: boolean; value?: string });
// The spec's spelling: digits, no leading zero, no fraction, no exponent, no `-0`.
const SPELLING = /^(0|-?[1-9][0-9]*)$/;

describe("integer vectors (spec 1.5)", () => {
  test("the file holds unique, well-formed cases and the named ones", () => {
    expect(new Set(cases.map((c) => c.name)).size).toBe(cases.length);
    for (const c of cases) {
      expect(Object.keys(FIELDS)).toContain(c.field);
      expect(typeof c.text).toBe("string");
      expect(c.valid ? Object.keys(c).sort() : Object.keys(c).sort()).toEqual(c.valid ? ["field", "name", "text", "valid", "value"] : ["field", "name", "text", "valid"]);
    }
    const text = (t: string) => cases.filter((c) => c.field === "end.t" && c.text === t);
    for (const t of ["0", "1", "9007199254740991", "9007199254740992", "-1", "-0", "-0e0", "1.0", "1e2", "1E2", "0.0", "1.5", "01", "+1"]) expect(text(t)).toHaveLength(1);
    expect(cases.some((c) => c.text.length > 4096)).toBe(true);
  });

  test("each case's verdict is the spec's rule: spelling, then the field's range", () => {
    for (const c of cases) {
      const [min, max] = FIELDS[c.field]!;
      const ok = SPELLING.test(c.text) && BigInt(c.text) >= min && BigInt(c.text) <= max;
      expect({ name: c.name, valid: c.valid }).toEqual({ name: c.name, valid: ok });
      if (c.valid) expect(c.value).toBe(BigInt(c.text).toString());
    }
  });

  test("every consumer names the file", () => {
    for (const f of ["crates/parley-vous-core/tests/integer_vectors.rs", "packages/parley-vous/test/read/integer-vectors.test.ts"]) {
      expect({ f, exists: existsSync(f) }).toEqual({ f, exists: true });
      expect(readFileSync(f, "utf8")).toContain("conformance/integers/cases.jsonl");
    }
    expect(readFileSync("conformance/integers/README.md", "utf8")).toContain("| Python | none |");
    expect(readFileSync("spec/parley-vous-v0.3.md", "utf8")).toContain("conformance/integers/cases.jsonl");
  });
});
