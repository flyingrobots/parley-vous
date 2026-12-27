// Reader-side legal-combinations checks for `parley-vous.lens` (issue #566, OG-46).
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { validator } from "../../src/read/validate.ts";
import { SCHEMAS } from "../../src/schemas.ts";

interface CorpusCase {
  id: string;
  expect: "valid" | "invalid" | "invalid_reader_check";
  because: string;
  line: Record<string, unknown>;
}

function loadCorpus(relPath: string): CorpusCase[] {
  const text = readFileSync(resolve(import.meta.dir, "../../../..", relPath), "utf8");
  return text
    .split(/\r?\n/)
    .filter((line) => line.trim().length > 0)
    .map((line) => JSON.parse(line) as CorpusCase);
}

// Test the non-default JS/Ajv validator path (passing a shallow copy of SCHEMAS bypasses the
// core WASM delegation so both reader implementations are exercised independently).
const jsValidator = validator([...SCHEMAS]);

for (const [name, relPath] of [
  ["OG-09", "conformance/og/OG-09/validation-lines.jsonl"],
  ["OG-46", "conformance/og/OG-46/validation-lines.jsonl"],
] as const) {
  describe(`${name} validation lines (TS/Ajv reader path)`, () => {
    for (const entry of loadCorpus(relPath)) {
      test(entry.id, () => {
        const result = jsValidator.validate(entry.line);
        if (entry.expect === "valid") {
          expect(result.state).toBe("validated");
        } else {
          expect(result.state).toBe("invalid");
        }
      });
    }
  });
}
