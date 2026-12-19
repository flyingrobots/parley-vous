// Front-office origin probe: cheap custom validate of a deep fraction nest.
// Usage: bun custom-deep-origin.ts <packageRoot> <wraps>
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const packageRoot = process.argv[2];
const wraps = Number(process.argv[3]);
if (!packageRoot || !Number.isFinite(wraps) || wraps < 1) {
  console.error("usage: custom-deep-origin.ts <packageRoot> <wraps>");
  process.exit(2);
}

const { readReceiptFile } = await import(join(packageRoot, "packages/parley-vous/src/read/index.ts"));
type Validator = {
  has: (id: string, version: string) => boolean;
  validate: () => { state: "unvalidated"; schema: null; why: string };
  integerPlaces: (record: Record<string, unknown>, places: ReadonlyArray<ReadonlyArray<string | number>>) => ReadonlyArray<ReadonlyArray<string | number>>;
};

const RUN = "01M81NYC9E28S33150VJB00001";
const dir = mkdtempSync(join(tmpdir(), "parley-front-origin-"));
const cheap: Validator = {
  has: () => true,
  validate: () => ({ state: "unvalidated", schema: null, why: "no_schema_ref" }),
  integerPlaces: (_record, places) => places.filter((place) => place[place.length - 1] === "n"),
};

let text = "0";
for (let n = 0; n < wraps; n++) text = `{"n":1.5,"k":${text}}`;
const line = `{"event":"result","t":1,"seq":2,"run":"${RUN}","value":${text},"_schema":{"id":"parley-vous.test.deep","version":"1.0.0"}}`;
const file = join(dir, "custom.jsonl");
writeFileSync(file, line + "\n");
const started = Date.now();
const rssBefore = process.memoryUsage().rss;
try {
  const r = readReceiptFile(file, { validate: cheap });
  const defects = [...r.quarantined, ...r.bundles.flatMap((b: { defects: { code: string }[] }) => b.defects)];
  console.log(JSON.stringify({
    packageRoot,
    wraps,
    threw: false,
    records: r.bundles.flatMap((b: { records: unknown[] }) => b.records).length,
    codes: defects.map((d: { code: string }) => d.code),
    ms: Date.now() - started,
    rssBefore,
    rssAfter: process.memoryUsage().rss,
  }));
} catch (error) {
  console.log(JSON.stringify({
    packageRoot,
    wraps,
    threw: true,
    error: String(error),
    ms: Date.now() - started,
    rssBefore,
    rssAfter: process.memoryUsage().rss,
  }));
  process.exitCode = 1;
}
