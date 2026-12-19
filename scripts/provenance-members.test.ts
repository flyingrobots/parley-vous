// Contract validation suite for provenance and invocation vocabulary
// (#572 / T7a / OG-01, OG-02, OG-17).
//
// Validates:
// 1. The generated schemas name OccurrenceRef members on InputDescriptor (`from`,
//    reserved-open `origin`, mutually exclusive), `inv_derivation` beside `inv` on
//    the bootstrap line, the head and receipt.inputs, `triggered_by` on the
//    bootstrap line and the head, `inputs_complete` on the head, and `complete`
//    on receipt.inputs. `origin` is not a const. `complete` is not a descriptor
//    property.
// 2. Every hand-written fixture under conformance/og/OG-01, OG-02 and OG-17
//    matches its schema_valid expectation and its contract_valid expectation.
//    contract_valid is the schema result and the contract rules the generated
//    schema does not encode: from and origin stay apart on one descriptor, and
//    inv_derivation does not appear without inv. The suite evaluates those rules.
//    No writer emits the members and no reader refuses them in this task.

import { describe, expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import addFormats from "ajv-formats";
import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { checkRecord, schemaSubsetGap, PARLEY_VOUS_FORMATS } from "../packages/parley-vous/src/write/check.ts";
import { readSchemaText } from "./json-value.ts";

interface ProvenanceFixture {
  readonly name: string;
  readonly group: "golden" | "schema_negative" | "contract_negative" | "known_failure";
  readonly id: string;
  readonly schema_valid: boolean;
  readonly contract_valid: boolean;
  readonly because: string;
  readonly record: Record<string, unknown>;
}

const CASES = ["OG-01", "OG-02", "OG-17"] as const;
const HEAD = resolve("schemas/parley-vous.receipt.head.schema.json");
const INPUTS = resolve("schemas/parley-vous.receipt.inputs.schema.json");
const BOOTSTRAP = resolve("schemas/parley-vous.run.bootstrap.schema.json");
const COMPLETE = ["claimed_complete", "known_partial", "unknown"];

function isSha256(text: string): boolean {
  return text.length === 64 && /^[0-9a-f]{64}$/.test(text);
}

function makeStrictAjv(): Ajv2020 {
  const ajv = new Ajv2020({ strict: true, allErrors: true });
  addFormats(ajv);
  for (const name of PARLEY_VOUS_FORMATS) ajv.addFormat(name, name === "parley-vous-sha256" ? isSha256 : true);
  return ajv;
}

function loadSchema(path: string): Record<string, unknown> {
  const text = readFileSync(path, "utf8");
  expect(readSchemaText(text).ok).toBe(true);
  return JSON.parse(text) as Record<string, unknown>;
}

function loadFixtures(): ProvenanceFixture[] {
  const fixtures: ProvenanceFixture[] = [];
  for (const id of CASES) {
    const path = resolve(`conformance/og/${id}/records.jsonl`);
    expect(existsSync(path), `${id} records.jsonl is missing`).toBe(true);
    for (const line of readFileSync(path, "utf8").split("\n")) {
      if (line.trim() === "") continue;
      fixtures.push(JSON.parse(line) as ProvenanceFixture);
    }
  }
  return fixtures;
}

/** Contracts: from and origin are mutually exclusive on one descriptor. */
function descriptorsKeepFromAndOriginApart(record: Record<string, unknown>): boolean {
  const inputs = record.inputs;
  if (!Array.isArray(inputs)) return true;
  for (const item of inputs) {
    if (typeof item !== "object" || item === null || Array.isArray(item)) continue;
    const descriptor = item as Record<string, unknown>;
    if (Object.hasOwn(descriptor, "from") && Object.hasOwn(descriptor, "origin")) return false;
  }
  return true;
}

/** Contracts Table 5: inv_derivation with no inv beside it is invalid on that line. */
function derivationKeepsInv(record: Record<string, unknown>): boolean {
  if (!Object.hasOwn(record, "inv_derivation")) return true;
  return Object.hasOwn(record, "inv");
}

/** Contract rules the generated schema does not encode for these fixtures. */
function satisfiesProvenanceContract(record: Record<string, unknown>): boolean {
  return descriptorsKeepFromAndOriginApart(record) && derivationKeepsInv(record);
}

function descriptorItems(schema: Record<string, unknown>): Record<string, unknown> {
  const props = schema.properties as Record<string, Record<string, unknown>>;
  const items = props.inputs?.items;
  expect(items, "inputs.items must be an object schema").toBeDefined();
  return items as Record<string, unknown>;
}

describe("provenance and invocation members (#572 / T7a)", () => {
  test("OG-01, OG-02 and OG-17 each hold a hand-written records.jsonl", () => {
    for (const id of CASES) {
      const path = resolve(`conformance/og/${id}/records.jsonl`);
      expect(existsSync(path), `${path} is missing`).toBe(true);
      expect(readFileSync(path, "utf8").trim().length).toBeGreaterThan(0);
    }
    const fixtures = loadFixtures();
    expect(fixtures.filter((f) => f.name.startsWith("og01-")).length).toBeGreaterThanOrEqual(3);
    expect(fixtures.filter((f) => f.name.startsWith("og02-")).length).toBeGreaterThanOrEqual(3);
    expect(fixtures.filter((f) => f.name.startsWith("og17-")).length).toBeGreaterThanOrEqual(2);
  });

  test("descriptor names optional from and reserved-open origin, mutually exclusive; complete is not a descriptor member", () => {
    const head = loadSchema(HEAD);
    const inputs = loadSchema(INPUTS);
    for (const schema of [head, inputs]) {
      const item = descriptorItems(schema);
      const props = item.properties as Record<string, Record<string, unknown>>;
      const required = (item.required as string[] | undefined) ?? [];
      expect(props.from, "InputDescriptor.from is missing from the generated schema").toBeDefined();
      expect(props.origin, "InputDescriptor.origin is missing from the generated schema").toBeDefined();
      expect(required).not.toContain("from");
      expect(required).not.toContain("origin");
      expect(props.origin?.type).toBe("string");
      expect(props.origin?.minLength).toBe(1);
      expect(props.origin?.const, "origin must not be generated as a const").toBeUndefined();
      expect(props.origin?.enum, "origin must not be generated as a closed enum").toBeUndefined();
      expect(props.from?.type).toBe("object");
      expect(props.complete, "complete must not be placed on an input descriptor").toBeUndefined();
      const fromProps = props.from?.properties as Record<string, Record<string, unknown>> | undefined;
      expect(fromProps?.run?.minLength).toBe(1);
      expect(fromProps?.slot?.minLength).toBe(1);
      expect((props.from?.required as string[] | undefined) ?? []).toEqual(["run", "slot"]);
      expect(fromProps?.seq?.minimum).toBe(1);
      const exclusive = item.not as { required?: string[] } | undefined;
      expect(exclusive?.required?.slice().sort()).toEqual(["error", "sha256"]);
    }
    expect(schemaSubsetGap(head)).toBeNull();
    expect(schemaSubsetGap(inputs)).toBeNull();
  });

  test("bootstrap, head and receipt.inputs carry inv_derivation; head carries inputs_complete; receipt.inputs carries complete", () => {
    const head = loadSchema(HEAD);
    const inputs = loadSchema(INPUTS);
    const bootstrap = loadSchema(BOOTSTRAP);
    for (const schema of [head, bootstrap, inputs]) {
      const props = schema.properties as Record<string, Record<string, unknown>>;
      const required = schema.required as string[];
      expect(props.inv_derivation, `${String(props.event && (props.event as { const?: string }).const)} inv_derivation is missing`).toBeDefined();
      expect(required).not.toContain("inv_derivation");
      expect(props.inv_derivation?.type).toBe("string");
      expect(props.inv_derivation?.minLength).toBe(1);
    }
    for (const schema of [head, bootstrap]) {
      const props = schema.properties as Record<string, Record<string, unknown>>;
      const required = schema.required as string[];
      expect(props.triggered_by, "triggered_by is missing").toBeDefined();
      expect(required).not.toContain("triggered_by");
      expect(props.triggered_by?.type).toBe("object");
      expect((props.triggered_by?.required as string[] | undefined) ?? []).toEqual(["run", "seq"]);
    }
    const headProps = head.properties as Record<string, Record<string, unknown>>;
    expect(head.required as string[]).not.toContain("inputs_complete");
    expect(headProps.inputs_complete?.enum).toEqual(COMPLETE);
    const inputsProps = inputs.properties as Record<string, Record<string, unknown>>;
    expect(inputs.required as string[]).not.toContain("complete");
    expect(inputsProps.complete?.enum).toEqual(COMPLETE);
    expect(headProps.complete, "complete belongs on receipt.inputs, not the head").toBeUndefined();
    expect(bootstrap.properties && (bootstrap.properties as Record<string, unknown>).inputs_complete, "inputs_complete belongs on the head only").toBeUndefined();
    expect(schemaSubsetGap(bootstrap)).toBeNull();
  });

  test("OG-01, OG-02 and OG-17 fixtures match schema and contract validation", () => {
    const schemas = new Map<string, Record<string, unknown>>();
    const validators = new Map<string, ReturnType<Ajv2020["compile"]>>();
    const ajv = makeStrictAjv();
    const fixtures = loadFixtures();
    expect(fixtures.filter((f) => f.group === "golden").length).toBeGreaterThanOrEqual(10);
    expect(fixtures.filter((f) => f.group === "schema_negative").length).toBeGreaterThanOrEqual(8);
    expect(fixtures.filter((f) => f.group === "contract_negative").length).toBeGreaterThanOrEqual(2);

    for (const fx of fixtures) {
      if (!schemas.has(fx.id)) {
        const schema = loadSchema(resolve(`schemas/${fx.id}.schema.json`));
        expect(ajv.validateSchema(schema)).toBe(true);
        schemas.set(fx.id, schema);
        validators.set(fx.id, ajv.compile(schema));
      }
      const validate = validators.get(fx.id)!;
      const okAjv = Boolean(validate(fx.record));
      expect(okAjv, `${fx.name} (${fx.because}) Ajv=${okAjv}, errors=${JSON.stringify(validate.errors)}`).toBe(fx.schema_valid);
      if (fx.schema_valid) {
        const coreCheck = checkRecord(fx.record, schemas.get(fx.id)!);
        expect(coreCheck.ok, `${fx.name} failed checkRecord: ${JSON.stringify(coreCheck)}`).toBe(true);
      }
      expect(typeof fx.contract_valid, `${fx.name} has no contract_valid expectation`).toBe("boolean");
      const okContract = okAjv && satisfiesProvenanceContract(fx.record);
      expect(okContract, `${fx.name} (${fx.because}) contract=${okContract}`).toBe(fx.contract_valid);
    }
  });
});
