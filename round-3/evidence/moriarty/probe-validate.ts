import { readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import { validator } from "$TMPDIR/…";
import { checkRecord } from "$TMPDIR/…";

const schema = JSON.parse(readFileSync("$TMPDIR/…", "utf8"));
const fixtures = readFileSync("$TMPDIR/…", "utf8")
  .split("\n")
  .filter((line) => line.trim() !== "")
  .map((line) => JSON.parse(line));

function isSha256(text: string): boolean {
  return text.length === 64 && /^[0-9a-f]{64}$/.test(text);
}
const ajv = new Ajv2020({ strict: true, allErrors: true });
ajv.addFormat("parley-vous-sha256", isSha256);
const validateAjv = ajv.compile(schema);
const v = validator();

const names = [
  "og47-produce-withheld-and-unknown-distinct",
  "neg-table5a-sha256-beside-state",
  "neg-table5a-delete-with-digest",
  "neg-table5a-produce-neither-digest-nor-state",
  "neg-schema-complete-null",
  "og47-unknown-op-validates-as-reserved-open",
];

for (const name of names) {
  const fx = fixtures.find((row) => row.name === name);
  if (!fx) {
    console.log(JSON.stringify({ name, missing: true }));
    continue;
  }
  const ajvOk = Boolean(validateAjv(fx.record));
  const reader = v.validate(fx.record);
  const writer = checkRecord(fx.record, schema);
  console.log(JSON.stringify({
    name,
    fixture_schema_valid: fx.schema_valid,
    fixture_table5a_valid: fx.table5a_valid,
    ajv: ajvOk,
    reader_state: reader.state,
    writer_ok: writer.ok,
  }));
}

const item = schema.properties.outputs.items;
console.log(JSON.stringify({
  item_keywords: Object.keys(item).sort(),
  has_not: Object.hasOwn(item, "not"),
  has_allOf: Object.hasOwn(item, "allOf"),
  has_if: Object.hasOwn(item, "if"),
}));
