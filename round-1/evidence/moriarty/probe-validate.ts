// Independent schema and Table 5a probe. Reads sealed worktree bytes; writes nothing there.
import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { validator } from "$TMPDIR/…";

const ROOT = "$TMPDIR/…";
const SCHEMA_PATH = resolve(ROOT, "schemas/parley-vous.receipt.outputs.schema.json");
const FIXTURES_PATH = resolve(ROOT, "conformance/og/OG-47/records.jsonl");

function isSha256(text: string): boolean {
  return text.length === 64 && /^[0-9a-f]{64}$/.test(text);
}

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
  }
  return true;
}

const schema = JSON.parse(readFileSync(SCHEMA_PATH, "utf8"));
const ajv = new Ajv2020({ strict: true, allErrors: true });
ajv.addFormat("parley-vous-sha256", isSha256);
const validate = ajv.compile(schema);
const ts = validator();
const fixtures = readFileSync(FIXTURES_PATH, "utf8")
  .split("\n")
  .filter((line) => line.trim() !== "")
  .map((line) => JSON.parse(line) as {
    name: string;
    group: string;
    schema_valid: boolean;
    table5a_valid: boolean;
    record: Record<string, unknown>;
  });

const extraProbes: Array<{ name: string; record: Record<string, unknown> }> = [
  {
    name: "probe-unknown-op-sha256-and-state",
    record: {
      event: "receipt.outputs",
      t: 1,
      seq: 1,
      run: "r",
      outputs: [{ slot: "s", path: "p", op: "chmod", sha256: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef", state: "withheld" }],
      _schema: { id: "parley-vous.receipt.outputs", version: "1.0.0" },
    },
  },
  {
    name: "probe-produce-bytes-without-sha256",
    record: {
      event: "receipt.outputs",
      t: 1,
      seq: 1,
      run: "r",
      outputs: [{ slot: "s", path: "p", op: "produce", bytes: 8 }],
      _schema: { id: "parley-vous.receipt.outputs", version: "1.0.0" },
    },
  },
  {
    name: "probe-complete-absent-valid",
    record: {
      event: "receipt.outputs",
      t: 1,
      seq: 1,
      run: "r",
      outputs: [{ slot: "s", path: "p", op: "produce", state: "unknown" }],
      _schema: { id: "parley-vous.receipt.outputs", version: "1.0.0" },
    },
  },
  {
    name: "probe-empty-outputs",
    record: {
      event: "receipt.outputs",
      t: 1,
      seq: 1,
      run: "r",
      outputs: [],
      _schema: { id: "parley-vous.receipt.outputs", version: "1.0.0" },
    },
  },
];

const rows = [];
for (const fx of fixtures) {
  const okAjv = Boolean(validate(fx.record));
  const tsState = ts.validate(fx.record).state;
  const okTable = okAjv && satisfiesTable5a(fx.record);
  rows.push({
    name: fx.name,
    group: fx.group,
    expected_schema: fx.schema_valid,
    ajv: okAjv,
    ts_reader: tsState,
    expected_table5a: fx.table5a_valid,
    table5a: okTable,
    schema_match: okAjv === fx.schema_valid,
    table_match: okTable === fx.table5a_valid,
  });
}

const extras = extraProbes.map((p) => ({
  name: p.name,
  ajv: Boolean(validate(p.record)),
  ts_reader: ts.validate(p.record).state,
  table5a: satisfiesTable5a(p.record),
}));

const schemaHasExclusive = JSON.stringify(schema).includes("sha256") && (
  JSON.stringify(schema).includes("not") || JSON.stringify(schema).includes("dependent")
);

console.log(JSON.stringify({
  schema_id: schema.$id,
  required: schema.required,
  complete_required: schema.required.includes("complete"),
  op_enum: schema.properties.outputs.items.properties.op.enum ?? null,
  exclusive_keywords_present: schemaHasExclusive,
  fixture_count: fixtures.length,
  mismatches: rows.filter((r) => !r.schema_match || !r.table_match),
  table5a_negatives_reader_validated: rows.filter((r) => r.group === "table5a_negative" && r.ts_reader === "validated"),
  rows,
  extras,
}, null, 2));
