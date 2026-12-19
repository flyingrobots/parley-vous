// Control: default reader, no custom validator, on an 8,000-level nest.
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readReceiptFile } from "$TMPDIR/…";

const RUN = "01M81NYC9E28S33150VJB00001";
const dir = mkdtempSync(join(tmpdir(), "parley-blind-default-8000-"));
let text = "0";
for (let n = 0; n < 8000; n++) text = `{"n":1.5,"k":${text}}`;
const line = `{"event":"result","t":1,"seq":2,"run":"${RUN}","value":${text},"_schema":{"id":"parley-vous.test.deep","version":"1.0.0"}}`;
const file = join(dir, "default-8000.jsonl");
writeFileSync(file, line + "\n");
const started = Date.now();
try {
  const r = readReceiptFile(file);
  const defects = [...r.quarantined, ...r.bundles.flatMap((b) => b.defects)];
  console.log(JSON.stringify({
    levels: 8000,
    threw: false,
    records: r.bundles.flatMap((b) => b.records).length,
    codes: defects.map((d) => d.code),
    ms: Date.now() - started,
    rssAfter: process.memoryUsage().rss,
  }));
} catch (error) {
  console.log(JSON.stringify({
    levels: 8000,
    threw: true,
    error: String(error),
    ms: Date.now() - started,
    rssAfter: process.memoryUsage().rss,
  }));
}
