// Independent schema/contract probe for Baker Street blind pass.
// Oracle is the committed JSON Schema plus the contract rules named by issue 572
// and docs/rfc/0001-contracts.md. This file does not import the provenance suite.
import Ajv2020 from "ajv/dist/2020.js";
import addFormats from "ajv-formats";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const ROOT = "$TMPDIR/…";
const HEAD = resolve(ROOT, "schemas/parley-vous.receipt.head.schema.json");
const INPUTS = resolve(ROOT, "schemas/parley-vous.receipt.inputs.schema.json");
const BOOTSTRAP = resolve(ROOT, "schemas/parley-vous.run.bootstrap.schema.json");

function sha256File(path: string): string {
  return createHash("sha256").update(readFileSync(path)).digest("hex");
}

function isSha256(text: string): boolean {
  return text.length === 64 && /^[0-9a-f]{64}$/.test(text);
}

function ajv(): Ajv2020 {
  const instance = new Ajv2020({ strict: true, allErrors: true });
  addFormats(instance);
  instance.addFormat("parley-vous-sha256", isSha256);
  for (const name of [
    "parley-vous-code",
    "parley-vous-startup-code",
    "parley-vous-semver",
    "parley-vous-absolute-path",
    "parley-vous-relative-path",
  ]) {
    instance.addFormat(name, true);
  }
  return instance;
}

function load(path: string): Record<string, unknown> {
  return JSON.parse(readFileSync(path, "utf8")) as Record<string, unknown>;
}

function contractApart(record: Record<string, unknown>): boolean {
  const inputs = record.inputs;
  if (!Array.isArray(inputs)) return true;
  for (const item of inputs) {
    if (typeof item !== "object" || item === null || Array.isArray(item)) continue;
    const descriptor = item as Record<string, unknown>;
    if (Object.hasOwn(descriptor, "from") && Object.hasOwn(descriptor, "origin")) return false;
  }
  return true;
}

function contractDerivation(record: Record<string, unknown>): boolean {
  if (!Object.hasOwn(record, "inv_derivation")) return true;
  return Object.hasOwn(record, "inv");
}

const engine = ajv();
const schemas = {
  "parley-vous.receipt.head": load(HEAD),
  "parley-vous.receipt.inputs": load(INPUTS),
  "parley-vous.run.bootstrap": load(BOOTSTRAP),
};
const validators = Object.fromEntries(
  Object.entries(schemas).map(([id, schema]) => [id, engine.compile(schema)]),
);

type Case = {
  name: string;
  id: keyof typeof schemas;
  record: Record<string, unknown>;
  expectSchema: boolean;
  expectContract?: boolean;
};

const goldenHead = {
  event: "receipt.head",
  t: 1766091600000,
  seq: 1,
  run: "01MA7A0000000000000000000C",
  tool: "consume",
  v: "0.1.0",
  argv: ["consume"],
  resolved: {},
  inputs: [{ path: "build/tokens.json", from: { run: "01MA7A0000000000000000000A", slot: "tokens" } }],
  _schema: { id: "parley-vous.receipt.head", version: "1.0.0" },
};

const cases: Case[] = [
  {
    name: "golden-descriptor-with-from",
    id: "parley-vous.receipt.head",
    record: goldenHead,
    expectSchema: true,
    expectContract: true,
  },
  {
    name: "golden-head-invocation-members",
    id: "parley-vous.receipt.head",
    record: {
      ...goldenHead,
      inv: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
      inv_derivation: "core/1",
      triggered_by: { run: "01MA7A0000000000000000000F", seq: 2 },
      inputs_complete: "claimed_complete",
    },
    expectSchema: true,
    expectContract: true,
  },
  {
    name: "from-beside-origin",
    id: "parley-vous.receipt.head",
    record: {
      ...goldenHead,
      inputs: [{
        path: "build/tokens.json",
        from: { run: "01MA7A0000000000000000000A", slot: "tokens" },
        origin: "external",
      }],
    },
    expectSchema: true,
    expectContract: false,
  },
  {
    name: "unlisted-origin",
    id: "parley-vous.receipt.head",
    record: {
      ...goldenHead,
      inputs: [{ path: "cache/blob", origin: "vendor-mirror" }],
    },
    expectSchema: true,
    expectContract: true,
  },
  {
    name: "complete-on-descriptor",
    id: "parley-vous.receipt.head",
    record: {
      ...goldenHead,
      inputs: [{ path: "build/tokens.json", complete: "claimed_complete" }],
    },
    expectSchema: true,
    expectContract: true,
  },
  {
    name: "inv-derivation-without-inv",
    id: "parley-vous.receipt.head",
    record: { ...goldenHead, inv_derivation: "core/1", inputs: [] },
    expectSchema: true,
    expectContract: false,
  },
  {
    name: "inv-without-inv-derivation",
    id: "parley-vous.receipt.head",
    record: {
      ...goldenHead,
      inv: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
      inputs: [],
    },
    expectSchema: true,
    expectContract: true,
  },
  {
    name: "inv-derivation-not-name-slash-version",
    id: "parley-vous.receipt.head",
    record: {
      ...goldenHead,
      inv: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
      inv_derivation: "core",
      inputs: [],
    },
    expectSchema: true,
    expectContract: true,
  },
  {
    name: "inputs-complete-closed-reject",
    id: "parley-vous.receipt.head",
    record: { ...goldenHead, inputs: [], inputs_complete: "partial" },
    expectSchema: false,
    expectContract: false,
  },
  {
    name: "origin-const-would-reject-unlisted",
    id: "parley-vous.receipt.head",
    record: {
      ...goldenHead,
      inputs: [{ path: "cache/blob", origin: "vendor-mirror" }],
    },
    expectSchema: true,
  },
  {
    name: "bootstrap-golden",
    id: "parley-vous.run.bootstrap",
    record: {
      event: "run",
      t: 1766091600004,
      seq: 0,
      tool: "consume",
      v: "0.1.0",
      inv: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
      inv_derivation: "core/1",
      triggered_by: { run: "01MA7A0000000000000000000F", seq: 2 },
      run: "01MA7A0000000000000000000C",
      paths: { receipt: "$TMPDIR/…" },
      _schema: { id: "parley-vous.run.bootstrap", version: "1.0.0" },
    },
    expectSchema: true,
    expectContract: true,
  },
  {
    name: "receipt-inputs-complete-and-from",
    id: "parley-vous.receipt.inputs",
    record: {
      event: "receipt.inputs",
      t: 1766091600005,
      seq: 3,
      run: "01MA7A0000000000000000000C",
      inputs: [{
        path: "build/tokens.json",
        sha256: "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08",
        from: { run: "01MA7A0000000000000000000A", slot: "tokens" },
      }],
      inv: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
      inv_derivation: "core/1",
      complete: "known_partial",
      _schema: { id: "parley-vous.receipt.inputs", version: "1.0.0" },
    },
    expectSchema: true,
    expectContract: true,
  },
  {
    name: "receipt-inputs-from-beside-origin",
    id: "parley-vous.receipt.inputs",
    record: {
      event: "receipt.inputs",
      t: 1766091700012,
      seq: 3,
      run: "01MA7B0000000000000000000C",
      inputs: [{
        path: "vendor/lib.bin",
        from: { run: "01MA7B0000000000000000000A", slot: "lib" },
        origin: "external",
      }],
      _schema: { id: "parley-vous.receipt.inputs", version: "1.0.0" },
    },
    expectSchema: true,
    expectContract: false,
  },
  {
    name: "og17-from-without-seq",
    id: "parley-vous.receipt.head",
    record: {
      ...goldenHead,
      run: "01MA7C0000000000000000000C",
      tool: "stream",
      argv: ["stream"],
      inputs: [{ path: "pipe/out.bin", from: { run: "01MA7C0000000000000000000A", slot: "stream-out" } }],
    },
    expectSchema: true,
    expectContract: true,
  },
];

const headSchema = schemas["parley-vous.receipt.head"];
const descriptor = ((headSchema.properties as Record<string, unknown>).inputs as Record<string, unknown>)
  .items as Record<string, unknown>;
const descriptorProps = descriptor.properties as Record<string, Record<string, unknown>>;
const inputsSchema = schemas["parley-vous.receipt.inputs"];
const bootstrapSchema = schemas["parley-vous.run.bootstrap"];

const inspection = {
  originConst: descriptorProps.origin?.const ?? null,
  originEnum: descriptorProps.origin?.enum ?? null,
  originType: descriptorProps.origin?.type ?? null,
  completeOnDescriptor: descriptorProps.complete ?? null,
  descriptorNot: descriptor.not ?? null,
  headRequired: headSchema.required,
  inputsRequired: inputsSchema.required,
  bootstrapRequired: bootstrapSchema.required,
  headInputsComplete: (headSchema.properties as Record<string, unknown>).inputs_complete,
  inputsComplete: (inputsSchema.properties as Record<string, unknown>).complete,
  completeOnHead: (headSchema.properties as Record<string, unknown>).complete ?? null,
  inputsCompleteOnBootstrap: (bootstrapSchema.properties as Record<string, unknown>).inputs_complete ?? null,
  schemaDigests: {
    head: sha256File(HEAD),
    inputs: sha256File(INPUTS),
    bootstrap: sha256File(BOOTSTRAP),
  },
};

const results = cases.map((c) => {
  const validate = validators[c.id];
  const schemaValid = Boolean(validate(c.record));
  const contractValid = schemaValid && contractApart(c.record) && contractDerivation(c.record);
  return {
    name: c.name,
    schemaValid,
    contractValid,
    expectSchema: c.expectSchema,
    expectContract: c.expectContract ?? null,
    schemaMatch: schemaValid === c.expectSchema,
    contractMatch: c.expectContract === undefined ? null : contractValid === c.expectContract,
    errors: schemaValid ? [] : validate.errors,
  };
});

// Fixture replay, independent of the suite's loader.
const fixtureFiles = ["OG-01", "OG-02", "OG-17"].map((id) => resolve(ROOT, `conformance/og/${id}/records.jsonl`));
const fixtures = fixtureFiles.flatMap((path) =>
  readFileSync(path, "utf8")
    .split("\n")
    .filter((line) => line.trim() !== "")
    .map((line) => JSON.parse(line) as {
      name: string;
      id: string;
      schema_valid: boolean;
      contract_valid: boolean;
      record: Record<string, unknown>;
    }),
);

const fixtureResults = fixtures.map((fx) => {
  const validate = validators[fx.id as keyof typeof validators];
  if (!validate) {
    return { name: fx.name, skipped: true, reason: `no compiled schema for ${fx.id}` };
  }
  const schemaValid = Boolean(validate(fx.record));
  const contractValid = schemaValid && contractApart(fx.record) && contractDerivation(fx.record);
  return {
    name: fx.name,
    schemaValid,
    contractValid,
    expectSchema: fx.schema_valid,
    expectContract: fx.contract_valid,
    schemaMatch: schemaValid === fx.schema_valid,
    contractMatch: contractValid === fx.contract_valid,
  };
});

const summary = {
  inspection,
  independentCases: results,
  fixtureReplay: {
    count: fixtureResults.length,
    schemaMismatches: fixtureResults.filter((r) => "schemaMatch" in r && r.schemaMatch === false),
    contractMismatches: fixtureResults.filter((r) => "contractMatch" in r && r.contractMatch === false),
    skipped: fixtureResults.filter((r) => "skipped" in r && r.skipped),
    results: fixtureResults,
  },
  independentMismatches: results.filter((r) => r.schemaMatch === false || r.contractMatch === false),
};

console.log(JSON.stringify(summary, null, 2));
if (summary.independentMismatches.length || summary.fixtureReplay.schemaMismatches.length || summary.fixtureReplay.contractMismatches.length) {
  process.exit(1);
}
