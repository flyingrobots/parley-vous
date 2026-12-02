// The writer's fixtures (crates/parley-vous-core/tests/fixtures/writer) are real output of the
// writer, and a `schema` line in them embeds a message schema. Each embedded `parley-vous.*`
// schema must be the schema under schemas/ at this commit, as a JSON value; otherwise the
// fixtures describe a writer that no longer exists (spec 1.5 gave every integer a maximum, and a
// fixture without it broke the rule it was meant to show).
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";

const DIR = "crates/parley-vous-core/tests/fixtures/writer";

describe("the writer's fixtures embed the current schemas", () => {
  for (const file of ["schema.jsonl", "help.jsonl"]) {
    test(`${file}: every embedded parley-vous.* schema is its schemas/ file`, () => {
      const lines = readFileSync(`${DIR}/${file}`, "utf8").trimEnd().split("\n").map((l) => JSON.parse(l) as { event: string; id?: string; version?: string; schema?: unknown });
      const embedded = lines.filter((l) => l.event === "schema" && l.id?.startsWith("parley-vous."));
      expect(embedded.length).toBeGreaterThan(0);
      for (const l of embedded) expect({ id: l.id, schema: l.schema }).toEqual({ id: l.id, schema: JSON.parse(readFileSync(`schemas/${l.id}.schema.json`, "utf8")) });
    });
  }
});
