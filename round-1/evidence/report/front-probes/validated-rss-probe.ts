// Independent RSS/time probe for default vs caller-validated reads of a deep fraction nest.
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readReceiptFile, validator } from "$TMPDIR/…";

const RUN = "01M81NYC9E28S33150VJB00001";
const dir = mkdtempSync(join(tmpdir(), "bs-validated-rss-"));

function nestedFractions(levels: number): string {
  let text = "0.5";
  for (let n = 0; n < levels; n++) text = `{"a":0.5,"k":${text}}`;
  return text;
}

function line(inner: string): string {
  return `{"event":"end","t":1,"seq":4,"run":"${RUN}","status":0,"receipt":"/p","redacted":false,"x":${inner},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`;
}

function rss(): number {
  return process.memoryUsage().rss;
}

const v = validator();
const rows = [];
for (const levels of [200, 500, 2000]) {
  for (const validate of [false, true]) {
    const file = join(dir, `frac-${levels}-${validate}.jsonl`);
    writeFileSync(file, line(nestedFractions(levels)) + "\n");
    if (typeof Bun !== "undefined" && typeof Bun.gc === "function") Bun.gc(true);
    const before = rss();
    const started = Date.now();
    const read = validate ? readReceiptFile(file, { validate: v }) : readReceiptFile(file);
    const ms = Date.now() - started;
    const after = rss();
    const defects = [...read.quarantined, ...read.bundles.flatMap((bundle) => bundle.defects)];
    rows.push({
      levels,
      validate,
      ms,
      rss_before: before,
      rss_after: after,
      rss_delta: after - before,
      records: read.bundles.flatMap((bundle) => bundle.records).length,
      codes: defects.map((defect) => defect.code),
    });
  }
}
console.log(JSON.stringify(rows, null, 2));
