// The integer spelling vectors, conformance/integers/cases.jsonl (spec 1.5), against the shipped
// schema for `parley-vous.end` 1.0.0 with the reader's validator (Ajv, and the exact decider for an
// integer beyond the safe range).
//
// The schema says what an integer field's range is. It cannot say the spelling: JSON Schema 2020-12
// calls `1.0`, `1e2` and `-0` integers. The reader does not enforce the spec's spelling rule yet, so
// this test applies the rule itself (SPELLING) and pins, by name, every case the reader's validator
// alone accepts although the spec forbids it. A change to that list is a change in what the reader
// enforces, and shows here.
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { validator } from "../../src/read/index.ts";
import { parseExact } from "parley-vous/write";

const FILE = resolve(import.meta.dir, "../../../../conformance/integers/cases.jsonl"); // conformance/integers/cases.jsonl
const cases = readFileSync(FILE, "utf8").trimEnd().split("\n").map((l) => JSON.parse(l) as { name: string; field: string; text: string; valid: boolean; value?: string });
const SPELLING = /^(0|-?[1-9][0-9]*)$/;

const line = (field: string, text: string) => {
  const [t, status] = field === "end.t" ? [text, "0"] : ["1", text];
  return `{"event":"end","t":${t},"seq":4,"run":"r","status":${status},"receipt":"/p","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`;
};

/** What the reader's validator concludes alone: true only when it validates the line against the schema. */
function schemaAccepts(text: string): boolean {
  let parsed;
  try { parsed = parseExact(text); } catch { return false; } // not JSON
  if (!parsed.ok) return false; // a number that cannot be held
  return validator().validate(parsed.value as Record<string, unknown>).state === "validated";
}

// Cases the reader's validator accepts although the spec forbids them: wrong spelling only.
const ACCEPTED_THOUGH_MISSPELT = ["exponent", "exponent-capital", "exponent-negative", "exponent-plus", "exponent-zero", "fraction-zero", "negative-zero", "negative-zero-exponent", "negative-zero-fraction", "status-exponent", "status-fraction", "status-negative-zero", "zero-fraction"];

describe("integer vectors against the shipped schema (spec 1.5)", () => {
  test("the validator and the spelling rule together give each case's verdict", () => {
    for (const c of cases) {
      const verdict = SPELLING.test(c.text) && schemaAccepts(line(c.field, c.text));
      expect({ name: c.name, valid: verdict }).toEqual({ name: c.name, valid: c.valid });
    }
  });

  test("the cases the validator alone accepts although the spec forbids them are exactly the pinned ones", () => {
    const names = cases.filter((c) => !c.valid && schemaAccepts(line(c.field, c.text))).map((c) => c.name).sort();
    expect(names).toEqual([...ACCEPTED_THOUGH_MISSPELT].sort());
    // Each is wrong in its spelling alone; none is out of range.
    for (const c of cases.filter((x) => ACCEPTED_THOUGH_MISSPELT.includes(x.name))) expect(SPELLING.test(c.text)).toBe(false);
  });

  test("every valid case is validated by the schema", () => {
    for (const c of cases.filter((x) => x.valid)) expect({ name: c.name, ok: schemaAccepts(line(c.field, c.text)) }).toEqual({ name: c.name, ok: true });
  });
});
