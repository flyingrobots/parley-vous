import Ajv2020 from "ajv/dist/2020.js";
import addFormats from "ajv-formats";
import { readFileSync } from "node:fs";

const schema = JSON.parse(
  readFileSync(
    new URL("../../subject/schemas/parley-vous.receipt.outputs.schema.json", import.meta.url),
    "utf8",
  ),
);
const ajv = new Ajv2020({ allErrors: true, strict: false });
addFormats(ajv);
ajv.addFormat("parley-vous-sha256", /^[0-9a-f]{64}$/);
const validate = ajv.compile(schema);
const lines = readFileSync(new URL("dumped-outputs.jsonl", import.meta.url), "utf8")
  .trim()
  .split("\n");
let failed = 0;
for (const line of lines) {
  const value = JSON.parse(line);
  const ok = Boolean(validate(value));
  console.log(
    JSON.stringify({
      ok,
      errors: validate.errors,
      complete: value.complete ?? null,
      completePresent: "complete" in value,
    }),
  );
  if (!ok) failed++;
}
const withNull = { ...JSON.parse(lines[0]), complete: null };
const nullOk = Boolean(validate(withNull));
console.log(
  JSON.stringify({
    probe: "complete_null_rejected",
    ok: !nullOk,
    errors: validate.errors,
  }),
);
if (nullOk) failed++;
process.exit(failed ? 1 : 0);
