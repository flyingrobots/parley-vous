// Front-office probe: default readReceiptFile, no caller validator.
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readReceiptFile } from "$TMPDIR/…";

const RUN = "01M81NYC9E28S33150VJB00001";
const dir = mkdtempSync(join(tmpdir(), "bs-default-read-"));

function nestedFractions(levels: number): string {
  let text = "0.5";
  for (let n = 0; n < levels; n++) text = `{"a":0.5,"k":${text}}`;
  return text;
}

function line(inner: string): string {
  return `{"event":"end","t":1,"seq":4,"run":"${RUN}","status":0,"receipt":"/p","redacted":false,"x":${inner},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`;
}

const rows = [];
for (const levels of [126, 127, 2000]) {
  const file = join(dir, `frac-${levels}.jsonl`);
  writeFileSync(file, line(nestedFractions(levels)) + "\n");
  const started = Date.now();
  const read = readReceiptFile(file);
  const ms = Date.now() - started;
  const defects = [...read.quarantined, ...read.bundles.flatMap((bundle) => bundle.defects)];
  rows.push({
    levels,
    ms,
    records: read.bundles.flatMap((bundle) => bundle.records).length,
    codes: defects.map((defect) => defect.code),
    problems: defects.map((defect) => defect.problem),
  });
}
console.log(JSON.stringify(rows, null, 2));
