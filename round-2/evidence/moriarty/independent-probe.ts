// Independent probe of schema admission, contract rules, and shipped readers.
// Oracle is the contracts text and the fixture records, not the T7a suite's helpers.
import Ajv2020 from "ajv/dist/2020.js";
import addFormats from "ajv-formats";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { checkRecord, schemaSubsetGap, PARLEY_VOUS_FORMATS } from "./packages/parley-vous/src/write/check.ts";
import { validator } from "./packages/parley-vous/src/read/validate.ts";
import { SCHEMAS } from "./packages/parley-vous/src/schemas.ts";

const ROOT = process.cwd();

function isSha256(text: string): boolean {
  return text.length === 64 && /^[0-9a-f]{64}$/.test(text);
}

function makeStrictAjv(): Ajv2020 {
  const ajv = new Ajv2020({ strict: true, allErrors: true });
  addFormats(ajv);
  for (const name of PARLEY_VOUS_FORMATS) ajv.addFormat(name, name === "parley-vous-sha256" ? isSha256 : true);
  return ajv;
}

function loadJson(path: string): Record<string, unknown> {
  return JSON.parse(readFileSync(path, "utf8")) as Record<string, unknown>;
}

function loadFixtures(): Array<Record<string, unknown>> {
  const fixtures: Array<Record<string, unknown>> = [];
  for (const id of ["OG-01", "OG-02", "OG-17"]) {
    for (const line of readFileSync(resolve(ROOT, `conformance/og/${id}/records.jsonl`), "utf8").split("\n")) {
      if (line.trim() === "") continue;
      fixtures.push(JSON.parse(line) as Record<string, unknown>);
    }
  }
  return fixtures;
}

function descriptorsHaveFromAndOrigin(record: Record<string, unknown>): boolean {
  const inputs = record.inputs;
  if (!Array.isArray(inputs)) return false;
  return inputs.some((item) => {
    if (typeof item !== "object" || item === null || Array.isArray(item)) return false;
    const d = item as Record<string, unknown>;
    return Object.hasOwn(d, "from") && Object.hasOwn(d, "origin");
  });
}

function derivationWithoutInv(record: Record<string, unknown>): boolean {
  return Object.hasOwn(record, "inv_derivation") && !Object.hasOwn(record, "inv");
}

function invWithoutDerivation(record: Record<string, unknown>): boolean {
  return Object.hasOwn(record, "inv") && !Object.hasOwn(record, "inv_derivation");
}

const ajv = makeStrictAjv();
const reader = validator();
const schemas = {
  "parley-vous.receipt.head": loadJson(resolve(ROOT, "schemas/parley-vous.receipt.head.schema.json")),
  "parley-vous.receipt.inputs": loadJson(resolve(ROOT, "schemas/parley-vous.receipt.inputs.schema.json")),
  "parley-vous.run.bootstrap": loadJson(resolve(ROOT, "schemas/parley-vous.run.bootstrap.schema.json")),
  "parley-vous.receipt.outputs": loadJson(resolve(ROOT, "schemas/parley-vous.receipt.outputs.schema.json")),
};

const compiled = new Map<string, ReturnType<Ajv2020["compile"]>>();
for (const [id, schema] of Object.entries(schemas)) {
  if (!ajv.validateSchema(schema)) throw new Error(`schema ${id} is not a valid JSON Schema`);
  compiled.set(id, ajv.compile(schema));
}

const descriptorFacts: Record<string, unknown> = {};
for (const id of ["parley-vous.receipt.head", "parley-vous.receipt.inputs"] as const) {
  const schema = schemas[id];
  const props = schema.properties as Record<string, Record<string, unknown>>;
  const items = (props.inputs.items ?? {}) as Record<string, unknown>;
  const dprops = items.properties as Record<string, Record<string, unknown>>;
  descriptorFacts[id] = {
    from: dprops.from ?? null,
    origin: dprops.origin ?? null,
    complete_named: Object.hasOwn(dprops, "complete"),
    origin_const: dprops.origin?.const ?? null,
    origin_enum: dprops.origin?.enum ?? null,
    origin_type: dprops.origin?.type ?? null,
    origin_minLength: dprops.origin?.minLength ?? null,
    exclusive_not_required: ((items.not as { required?: string[] } | undefined)?.required ?? []).slice().sort(),
    additionalProperties: items.additionalProperties ?? "ABSENT",
    schemaSubsetGap: schemaSubsetGap(schema),
  };
}

const shippedDigestMatch: Record<string, boolean> = {};
for (const entry of SCHEMAS) {
  const file = resolve(ROOT, `schemas/${entry.id}.schema.json`);
  shippedDigestMatch[entry.id] = JSON.stringify(entry.schema) === JSON.stringify(loadJson(file));
}

const fixtureResults = [];
for (const fx of loadFixtures()) {
  const id = String(fx.id);
  const record = fx.record as Record<string, unknown>;
  const validate = compiled.get(id);
  if (!validate) throw new Error(`no compiled schema for ${id}`);
  const schemaOk = Boolean(validate(record));
  const core = checkRecord(record, schemas[id as keyof typeof schemas]);
  const readerState = reader.validate(record);
  fixtureResults.push({
    name: fx.name,
    group: fx.group,
    schema_valid_expected: fx.schema_valid,
    contract_valid_expected: fx.contract_valid,
    ajv: schemaOk,
    ajv_errors: schemaOk ? [] : validate.errors,
    checkRecord_ok: core.ok,
    reader: readerState.state,
    from_beside_origin: descriptorsHaveFromAndOrigin(record),
    derivation_without_inv: derivationWithoutInv(record),
    inv_without_derivation: invWithoutDerivation(record),
  });
}

const extraHead = {
  event: "receipt.head",
  t: 1766091600099,
  seq: 1,
  run: "01MA7A0000000000000000000C",
  tool: "consume",
  v: "0.1.0",
  inv: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  argv: ["consume"],
  resolved: {},
  inputs: [],
  _schema: { id: "parley-vous.receipt.head", version: "1.0.0" },
};
const extra = [
  { name: "head-inv-without-inv-derivation", record: extraHead },
  {
    name: "head-from-beside-unknown-origin",
    record: {
      ...extraHead,
      inputs: [{ path: "build/tokens.json", from: { run: "01MA7A0000000000000000000A", slot: "tokens" }, origin: "vendor-mirror" }],
    },
  },
  {
    name: "inputs-inv-derivation-without-inv",
    record: {
      event: "receipt.inputs",
      t: 1766091600098,
      seq: 3,
      run: "01MA7A0000000000000000000C",
      inputs: [],
      inv_derivation: "core/1",
      _schema: { id: "parley-vous.receipt.inputs", version: "1.0.0" },
    },
  },
  {
    name: "bootstrap-inv-derivation-without-inv",
    record: {
      event: "run",
      t: 1766091600097,
      seq: 0,
      tool: "consume",
      v: "0.1.0",
      inv_derivation: "core/1",
      run: "01MA7A0000000000000000000C",
      paths: { receipt: "$TMPDIR/…" },
      _schema: { id: "parley-vous.run.bootstrap", version: "1.0.0" },
    },
  },
  {
    name: "head-second-descriptor-from-beside-origin",
    record: {
      ...extraHead,
      inputs: [
        { path: "a.bin", from: { run: "01MA7A0000000000000000000A", slot: "tokens" } },
        { path: "b.bin", from: { run: "01MA7A0000000000000000000B", slot: "tokens" }, origin: "external" },
      ],
    },
  },
];

const extraResults = extra.map((item) => {
  const id = String((item.record._schema as { id: string }).id);
  const validate = compiled.get(id)!;
  const schemaOk = Boolean(validate(item.record));
  const core = checkRecord(item.record, schemas[id as keyof typeof schemas]);
  const readerState = reader.validate(item.record);
  return {
    name: item.name,
    ajv: schemaOk,
    checkRecord_ok: core.ok,
    reader: readerState.state,
    from_beside_origin: descriptorsHaveFromAndOrigin(item.record),
    derivation_without_inv: derivationWithoutInv(item.record),
    inv_without_derivation: invWithoutDerivation(item.record),
  };
});

const originMutant = structuredClone(schemas["parley-vous.receipt.head"]);
const originItems = ((originMutant.properties as Record<string, Record<string, unknown>>).inputs.items as Record<string, unknown>);
((originItems.properties as Record<string, Record<string, unknown>>).origin as Record<string, unknown>).const = "external";
const originAjv = makeStrictAjv();
const originFn = originAjv.compile(originMutant);
const unknownOrigin = {
  event: "receipt.head",
  t: 1766091700002,
  seq: 1,
  run: "01MA7B0000000000000000000E",
  tool: "consume",
  v: "0.1.0",
  argv: ["consume"],
  resolved: {},
  inputs: [{ path: "cache/blob", origin: "vendor-mirror" }],
  _schema: { id: "parley-vous.receipt.head", version: "1.0.0" },
};

const completeNamedMutant = structuredClone(schemas["parley-vous.receipt.head"]);
const completeItems = ((completeNamedMutant.properties as Record<string, Record<string, unknown>>).inputs.items as Record<string, unknown>);
(completeItems.properties as Record<string, unknown>).complete = { enum: ["claimed_complete", "known_partial", "unknown"] };

console.log(JSON.stringify({
  descriptorFacts,
  shippedDigestMatch,
  fixtureResults,
  extraResults,
  origin_const_mutant_rejects_vendor_mirror: originFn(unknownOrigin) === false,
  complete_named_on_descriptor_in_committed_schema: descriptorFacts["parley-vous.receipt.head"] && (descriptorFacts["parley-vous.receipt.head"] as { complete_named: boolean }).complete_named,
  complete_named_mutant_would_name_complete: Object.hasOwn((completeItems.properties as Record<string, unknown>), "complete"),
}, null, 2));
