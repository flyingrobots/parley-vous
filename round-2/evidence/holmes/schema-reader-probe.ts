// Probe: schema admission of from+origin, origin reserved-open, complete-on-descriptor,
// inv_derivation without inv, and TypeScript reader validation of the same records.
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import Ajv2020 from "ajv/dist/2020.js";
import addFormats from "ajv-formats";
import { checkRecord, PARLEY_VOUS_FORMATS } from "$TMPDIR/…";
import { validator } from "$TMPDIR/…";

function isSha256(text: string): boolean {
  return text.length === 64 && /^[0-9a-f]{64}$/.test(text);
}

const ajv = new Ajv2020({ strict: true, allErrors: true });
addFormats(ajv);
for (const name of PARLEY_VOUS_FORMATS) ajv.addFormat(name, name === "parley-vous-sha256" ? isSha256 : true);

function load(id: string): Record<string, unknown> {
  return JSON.parse(readFileSync(resolve("$TMPDIR/…", `${id}.schema.json`), "utf8"));
}

const headSchema = load("parley-vous.receipt.head");
const inputsSchema = load("parley-vous.receipt.inputs");
const bootstrapSchema = load("parley-vous.run.bootstrap");
const headValidate = ajv.compile(headSchema);
const inputsValidate = ajv.compile(inputsSchema);
const bootstrapValidate = ajv.compile(bootstrapSchema);
const reader = validator();

const headBase = {
  event: "receipt.head",
  t: 1766091600010,
  seq: 1,
  run: "01MA7A0000000000000000000C",
  tool: "consume",
  v: "0.1.0",
  argv: ["consume"],
  resolved: {},
  _schema: { id: "parley-vous.receipt.head", version: "1.0.0" },
};

const cases: Array<{ name: string; schema: "head" | "inputs" | "bootstrap"; record: Record<string, unknown> }> = [
  {
    name: "from-beside-origin-head",
    schema: "head",
    record: { ...headBase, inputs: [{ path: "build/tokens.json", from: { run: "01MA7A0000000000000000000A", slot: "tokens" }, origin: "external" }] },
  },
  {
    name: "from-beside-origin-inputs",
    schema: "inputs",
    record: {
      event: "receipt.inputs",
      t: 1766091700012,
      seq: 3,
      run: "01MA7B0000000000000000000C",
      inputs: [{ path: "vendor/lib.bin", from: { run: "01MA7B0000000000000000000A", slot: "lib" }, origin: "external" }],
      _schema: { id: "parley-vous.receipt.inputs", version: "1.0.0" },
    },
  },
  {
    name: "origin-vendor-mirror",
    schema: "head",
    record: { ...headBase, inputs: [{ path: "cache/blob", origin: "vendor-mirror" }] },
  },
  {
    name: "complete-on-descriptor",
    schema: "head",
    record: { ...headBase, inputs: [{ path: "build/tokens.json", complete: "claimed_complete" }] },
  },
  {
    name: "inv-derivation-without-inv",
    schema: "head",
    record: { ...headBase, inv_derivation: "core/1", inputs: [] },
  },
  {
    name: "inv-without-inv-derivation",
    schema: "head",
    record: { ...headBase, inv: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", inputs: [] },
  },
  {
    name: "golden-from-only",
    schema: "head",
    record: { ...headBase, inputs: [{ path: "build/tokens.json", from: { run: "01MA7A0000000000000000000A", slot: "tokens" } }] },
  },
  {
    name: "bootstrap-inv-derivation-without-inv",
    schema: "bootstrap",
    record: {
      event: "run",
      t: 1766091600004,
      seq: 0,
      tool: "consume",
      v: "0.1.0",
      inv_derivation: "core/1",
      run: "01MA7A0000000000000000000C",
      paths: { receipt: "$TMPDIR/…" },
      _schema: { id: "parley-vous.run.bootstrap", version: "1.0.0" },
    },
  },
];

const schemaOf = { head: headSchema, inputs: inputsSchema, bootstrap: bootstrapSchema };
const validateOf = { head: headValidate, inputs: inputsValidate, bootstrap: bootstrapValidate };

const results = [];
for (const c of cases) {
  const okAjv = Boolean(validateOf[c.schema](c.record));
  const core = checkRecord(c.record, schemaOf[c.schema]);
  const readerState = reader.validate(c.record);
  results.push({
    name: c.name,
    ajv: okAjv,
    ajv_errors: okAjv ? [] : validateOf[c.schema].errors,
    checkRecord_ok: core.ok,
    reader_state: readerState.state,
  });
}

const item = ((headSchema.properties as Record<string, Record<string, unknown>>).inputs.items) as Record<string, unknown>;
const origin = (item.properties as Record<string, Record<string, unknown>>).origin;
const report = {
  origin_const: origin.const ?? null,
  origin_enum: origin.enum ?? null,
  origin_type: origin.type,
  origin_minLength: origin.minLength,
  descriptor_complete_property: (item.properties as Record<string, unknown>).complete ?? null,
  descriptor_not: item.not,
  descriptor_additionalProperties: item.additionalProperties ?? "absent",
  results,
};
console.log(JSON.stringify(report, null, 2));
