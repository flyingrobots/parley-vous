// Bounded schema and Table 5a probes against the sealed worktree schemas.
// Oracle: docs/rfc/0001-contracts.md Table 5a and ReceiptOutputs rules.
import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";

const schema = JSON.parse(readFileSync("$TMPDIR/…", "utf8"));
const ajv = new Ajv2020({ strict: true, allErrors: true });
ajv.addFormat("parley-vous-sha256", (text: string) => text.length === 64 && /^[0-9a-f]{64}$/.test(text));
const validate = ajv.compile(schema);

const hex = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const envelope = {
  event: "receipt.outputs",
  t: 1,
  seq: 1,
  run: "r",
  _schema: { id: "parley-vous.receipt.outputs", version: "1.0.0" },
};

type Case = { name: string; expectSchema: boolean; record: Record<string, unknown>; note: string };
const cases: Case[] = [
  { name: "legal-produce-digest", expectSchema: true, note: "Table 5a row 1", record: { ...envelope, outputs: [{ slot: "a", path: "p", op: "produce", sha256: hex }] } },
  { name: "legal-withheld", expectSchema: true, note: "Table 5a row 2", record: { ...envelope, outputs: [{ slot: "a", path: "p", op: "produce", state: "withheld" }] } },
  { name: "legal-unknown", expectSchema: true, note: "Table 5a row 3", record: { ...envelope, outputs: [{ slot: "a", path: "p", op: "modify", state: "unknown" }] } },
  { name: "legal-delete", expectSchema: true, note: "Table 5a row 4", record: { ...envelope, outputs: [{ slot: "a", path: "p", op: "delete" }] } },
  { name: "complete-null", expectSchema: false, note: "complete never null", record: { ...envelope, outputs: [], complete: null } },
  { name: "complete-absent", expectSchema: true, note: "complete optional", record: { ...envelope, outputs: [] } },
  { name: "sha256-beside-state", expectSchema: true, note: "Table 5a exclusive; schema expected to admit if generator cannot state it", record: { ...envelope, outputs: [{ slot: "a", path: "p", op: "produce", sha256: hex, state: "withheld" }] } },
  { name: "delete-with-digest", expectSchema: true, note: "Table 5a delete excludes sha256; schema may admit", record: { ...envelope, outputs: [{ slot: "a", path: "p", op: "delete", sha256: hex }] } },
  { name: "duplicate-slot", expectSchema: true, note: "slot uniqueness is not a schema keyword", record: { ...envelope, outputs: [{ slot: "a", path: "p", op: "delete" }, { slot: "a", path: "q", op: "delete" }] } },
  { name: "empty-path", expectSchema: false, note: "path minLength 1", record: { ...envelope, outputs: [{ slot: "a", path: "", op: "delete" }] } },
  { name: "bytes-over-max", expectSchema: false, note: "bytes maximum 9007199254740991", record: { ...envelope, outputs: [{ slot: "a", path: "p", op: "produce", sha256: hex, bytes: 9007199254740992 }] } },
  { name: "op-closed-would-reject-chmod", expectSchema: true, note: "op reserved-open", record: { ...envelope, outputs: [{ slot: "a", path: "p", op: "chmod" }] } },
];

const rows = [];
for (const c of cases) {
  const ok = Boolean(validate(c.record));
  rows.push({ name: c.name, schema_valid: ok, expected_schema: c.expectSchema, match: ok === c.expectSchema, errors: validate.errors, note: c.note });
}
console.log(JSON.stringify({ schema_has_not: JSON.stringify(schema).includes('"not"'), schema_has_exclusive: JSON.stringify(schema).includes("sha256") && JSON.stringify(schema).includes('"not"'), rows }, null, 2));
if (rows.some((r) => !r.match)) process.exit(1);
