import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readReceiptFile, validator } from "../repo/packages/parley-vous/src/read/index.ts";

const RUN = "01M81NYC9E28S33150VJB00001";
const dir = mkdtempSync(join(tmpdir(), "parley-moriarty-5000-"));
let text = "0.5";
for (let n = 0; n < 5000; n++) text = `{"a":0.5,"k":${text}}`;
const line = `{"event":"end","t":1,"seq":4,"run":"${RUN}","status":0,"receipt":"/p","redacted":false,"x":${text},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`;
const file = join(dir, "frac-5000.jsonl");
writeFileSync(file, line + "\n");

function once(validate: boolean) {
  const started = Date.now();
  const r = readReceiptFile(file, validate ? { validate: validator() } : {});
  const defects = [...r.quarantined, ...r.bundles.flatMap((b) => b.defects)];
  return { validate, ms: Date.now() - started, records: r.bundles.flatMap((b) => b.records).length, codes: defects.map((d) => d.code) };
}

console.log(JSON.stringify({ default: once(false), validated: once(true) }, null, 2));
