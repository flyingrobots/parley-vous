// Front-office control: default read of the same deep nest, no validator.
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const packageRoot = process.argv[2];
const wraps = Number(process.argv[3]);
if (!packageRoot || !Number.isFinite(wraps) || wraps < 1) {
  console.error("usage: default-deep-origin.ts <packageRoot> <wraps>");
  process.exit(2);
}

const { readReceiptFile } = await import(join(packageRoot, "packages/parley-vous/src/read/index.ts"));
const RUN = "01M81NYC9E28S33150VJB00001";
const dir = mkdtempSync(join(tmpdir(), "parley-front-default-"));
let text = "0";
for (let n = 0; n < wraps; n++) text = `{"n":1.5,"k":${text}}`;
const line = `{"event":"result","t":1,"seq":2,"run":"${RUN}","value":${text},"_schema":{"id":"parley-vous.test.deep","version":"1.0.0"}}`;
const file = join(dir, "default.jsonl");
writeFileSync(file, line + "\n");
const started = Date.now();
try {
  const r = readReceiptFile(file);
  const defects = [...r.quarantined, ...r.bundles.flatMap((b: { defects: { code: string }[] }) => b.defects)];
  console.log(JSON.stringify({
    packageRoot,
    wraps,
    threw: false,
    records: r.bundles.flatMap((b: { records: unknown[] }) => b.records).length,
    codes: defects.map((d: { code: string }) => d.code),
    ms: Date.now() - started,
    rssAfter: process.memoryUsage().rss,
  }));
} catch (error) {
  console.log(JSON.stringify({
    packageRoot,
    wraps,
    threw: true,
    error: String(error),
    ms: Date.now() - started,
    rssAfter: process.memoryUsage().rss,
  }));
  process.exitCode = 1;
}
