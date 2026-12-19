import { readFileSync } from "node:fs";
import { SCHEMAS, SCHEMA_SOURCE } from "$TMPDIR/…";

const ids = [
  "parley-vous.receipt.head",
  "parley-vous.receipt.inputs",
  "parley-vous.run.bootstrap",
];
const out = [];
for (const id of ids) {
  const file = JSON.parse(readFileSync(`$TMPDIR/…`, "utf8"));
  const embedded = SCHEMAS.find((s) => s.id === id);
  out.push({
    id,
    pin_commit: SCHEMA_SOURCE.commit,
    pin_digest: SCHEMA_SOURCE.files[`${id}.schema.json`],
    embedded_found: Boolean(embedded),
    json_equal: JSON.stringify(file) === JSON.stringify(embedded?.schema),
  });
}
console.log(JSON.stringify(out, null, 2));
