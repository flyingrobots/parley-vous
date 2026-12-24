// Contract validation suite for `parley-vous.receipt.outputs` (1.0.0 draft, #570 / T10a / OG-47).
//
// Validates:
// 1. The generated schema `schemas/parley-vous.receipt.outputs.schema.json` compiles under strict
//    Ajv 2020-12 with spec §4.7 format validators, matches the writer subset (`schemaSubsetGap`),
//    pins `_schema` (`id: "parley-vous.receipt.outputs"`, `version: "1.0.0"`), keeps `complete`
//    optional (never null, closed enum), and keeps `op` reserved-open (no enum).
// 2. Every hand-written OG-47 / Table 5a fixture in `conformance/og/OG-47/records.jsonl` satisfies
//    both its schema-level expectation (`schema_valid`) and its Table 5a semantic expectation
//    (`table5a_valid`), distinguishing combinations enforced by schema directives from combinations
//    checked by the Table 5a reader contract.

import { describe, expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { checkRecord, schemaSubsetGap } from "../packages/parley-vous/src/write/check.ts";
import { readSchemaText } from "./json-value.ts";

interface OutputFixture {
  readonly name: string;
  readonly group: "golden" | "schema_negative" | "table5a_negative";
  readonly schema_valid: boolean;
  readonly table5a_valid: boolean;
  readonly because: string;
  readonly record: Record<string, unknown>;
}

const SCHEMA_PATH = resolve("schemas/parley-vous.receipt.outputs.schema.json");
const FIXTURES_PATH = resolve("conformance/og/OG-47/records.jsonl");

function isSha256(text: string): boolean {
  return text.length === 64 && /^[0-9a-f]{64}$/.test(text);
}

function makeStrictAjv(): Ajv2020 {
  const ajv = new Ajv2020({ strict: true, allErrors: true });
  ajv.addFormat("parley-vous-sha256", isSha256);
  return ajv;
}

function loadFixtures(): OutputFixture[] {
  return readFileSync(FIXTURES_PATH, "utf8")
    .split("\n")
    .filter((line) => line.trim() !== "")
    .map((line) => JSON.parse(line) as OutputFixture);
}

/** Semantic check of Table 5a (docs/rfc/0001-contracts.md) beyond what SDL directives encode. */
function satisfiesTable5a(record: Record<string, unknown>): boolean {
  const outputs = record.outputs;
  if (!Array.isArray(outputs)) return false;
  const seenSlots = new Set<string>();
  for (const item of outputs) {
    if (typeof item !== "object" || item === null || Array.isArray(item)) return false;
    const entry = item as Record<string, unknown>;
    if (typeof entry.slot !== "string" || entry.slot.length === 0) return false;
    if (seenSlots.has(entry.slot)) return false;
    seenSlots.add(entry.slot);

    const op = entry.op;
    const hasSha = Object.hasOwn(entry, "sha256");
    const hasBytes = Object.hasOwn(entry, "bytes");
    const hasState = Object.hasOwn(entry, "state");
    const state = entry.state;

    if (hasSha && hasState) return false;
    if (op === "produce" || op === "modify") {
      if (hasSha) {
        if (hasState) return false;
      } else if (state === "withheld" || state === "unknown") {
        if (hasBytes) return false;
      } else {
        return false;
      }
    } else if (op === "delete") {
      if (hasSha || hasBytes) return false;
      if (hasState && state !== "unknown") return false;
    }
    // Any other op is reserved-open (Table 5a row 6): any non-conflicting fields are allowed.
  }
  return true;
}

describe("parley-vous.receipt.outputs 1.0.0 draft (OG-47 / Table 5a, #570)", () => {
  test("generated schema compiles strictly, pins _schema, keeps complete optional/no-null and op reserved-open", () => {
    const text = readFileSync(SCHEMA_PATH, "utf8");
    expect(readSchemaText(text).ok).toBe(true);
    const schema = JSON.parse(text) as Record<string, unknown>;

    const ajv = makeStrictAjv();
    expect(ajv.validateSchema(schema)).toBe(true);
    expect(() => ajv.compile(schema)).not.toThrow();
    expect(schemaSubsetGap(schema)).toBeNull();

    const required = schema.required as string[];
    expect(required).toContain("outputs");
    expect(required).not.toContain("complete");

    const props = schema.properties as Record<string, Record<string, unknown>>;
    expect(props.event?.const).toBe("receipt.outputs");
    expect(props.complete?.enum).toEqual(["claimed_complete", "known_partial", "unknown"]);
    expect(props.complete?.enum).not.toContain(null);

    const itemSchema = (props.outputs as { items?: { properties?: Record<string, Record<string, unknown>> } }).items;
    expect(itemSchema?.properties?.op?.type).toBe("string");
    expect(itemSchema?.properties?.op?.enum).toBeUndefined();
    expect(itemSchema?.properties?.state?.enum).toEqual(["unknown", "withheld"]);
    expect(itemSchema?.properties?.sha256?.format).toBe("parley-vous-sha256");
  });

  test("OG-47 fixtures match both schema validation and Table 5a semantic rules", () => {
    const schema = JSON.parse(readFileSync(SCHEMA_PATH, "utf8")) as Record<string, unknown>;
    const validate = makeStrictAjv().compile(schema);
    const fixtures = loadFixtures();

    expect(fixtures.filter((f) => f.group === "golden").length).toBeGreaterThanOrEqual(7);
    expect(fixtures.filter((f) => f.group === "schema_negative").length).toBeGreaterThanOrEqual(8);
    expect(fixtures.filter((f) => f.group === "table5a_negative").length).toBeGreaterThanOrEqual(8);

    for (const fx of fixtures) {
      const okAjv = Boolean(validate(fx.record));
      expect(okAjv, `${fx.name} (${fx.because}) Ajv=${okAjv}, errors=${JSON.stringify(validate.errors)}`).toBe(fx.schema_valid);

      if (fx.schema_valid) {
        const coreCheck = checkRecord(fx.record, schema);
        expect(coreCheck.ok, `${fx.name} failed checkRecord: ${JSON.stringify(coreCheck)}`).toBe(true);
      }

      const okTable = okAjv && satisfiesTable5a(fx.record);
      expect(okTable, `${fx.name} (${fx.because}) Table5a=${okTable}`).toBe(fx.table5a_valid);
    }
  });
});
