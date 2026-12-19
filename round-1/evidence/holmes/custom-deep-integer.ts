// A caller schema that marks a nested path past the reader limit as integer, written as a fraction.
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readReceiptFile } from "./tree/packages/parley-vous/src/read/index.ts";
import { validator } from "./tree/packages/parley-vous/src/read/validate.ts";
import { MAX_DEPTH } from "./tree/packages/parley-vous/src/read/strict.ts";

const RUN = "01M81NYC9E28S33150VJB00001";
const dir = mkdtempSync(join(tmpdir(), "holmes-deep-int-"));
const extra = 8;
const nest = MAX_DEPTH + extra; // objects under value, plus the line object

function nestSchema(levels: number): Record<string, unknown> {
  let schema: Record<string, unknown> = { type: "integer" };
  for (let n = 0; n < levels; n++) schema = { type: "object", properties: { k: schema } };
  return schema;
}

let inner = "0.5";
for (let n = 0; n < nest; n++) inner = `{"k":${inner}}`;
const text = `{"event":"x","t":1,"seq":4,"run":"${RUN}","value":${inner},"_schema":{"id":"tool.deep","version":"1.0.0"}}\n`;
const file = join(dir, "deep-int.jsonl");
writeFileSync(file, text);
const schema = {
  id: "tool.deep",
  version: "1.0.0",
  schema: { type: "object", properties: { value: nestSchema(nest) } },
};
const started = performance.now();
const r = readReceiptFile(file, { validate: validator([schema]) });
const defects = [...r.quarantined, ...r.bundles.flatMap((b) => b.defects)];
console.log(JSON.stringify({
  nest,
  ms: Math.round((performance.now() - started) * 10) / 10,
  records: r.bundles.flatMap((b) => b.records).length,
  codes: defects.map((d) => d.code),
  problems: defects.map((d) => d.problem),
}, null, 2));
