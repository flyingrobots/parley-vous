// Bounded probe: separate cheap custom integerPlaces from the shipped AJV validator.
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readReceiptFile } from "$TMPDIR/…";
import { validator, type Validator } from "$TMPDIR/…";

const RUN = "01M81NYC9E28S33150VJB00001";
const dir = mkdtempSync(join(tmpdir(), "parley-blind-custom-cost-"));

const nestedSchema = validator([
  {
    id: "parley-vous.test.deep",
    version: "1.0.0",
    schema: {
      type: "object",
      properties: { value: { $ref: "#/$defs/n" } },
      $defs: {
        n: {
          type: "object",
          properties: { n: { type: "integer" }, k: { $ref: "#/$defs/n" } },
        },
      },
    },
  },
]);

const cheap: Validator = {
  has: () => true,
  validate: () => ({ state: "unvalidated", schema: null, why: "no_schema_ref" }),
  integerPlaces: (_record, places) => places.filter((place) => place[place.length - 1] === "n"),
};

function nestedValue(levels: number): string {
  let text = "0";
  for (let n = 0; n < levels; n++) text = `{"n":1.5,"k":${text}}`;
  return text;
}

function read(label: string, levels: number, validate?: Validator) {
  const text = `{"event":"result","t":1,"seq":2,"run":"${RUN}","value":${nestedValue(levels)},"_schema":{"id":"parley-vous.test.deep","version":"1.0.0"}}`;
  const file = join(dir, `${label}-${levels}.jsonl`);
  writeFileSync(file, text + "\n");
  const started = Date.now();
  const before = process.memoryUsage().rss;
  try {
    const r = readReceiptFile(file, validate ? { validate } : {});
    const defects = [...r.quarantined, ...r.bundles.flatMap((b) => b.defects)];
    const row = {
      label,
      levels,
      threw: false,
      records: r.bundles.flatMap((b) => b.records).length,
      codes: defects.map((d) => d.code),
      ms: Date.now() - started,
      rssBefore: before,
      rssAfter: process.memoryUsage().rss,
    };
    console.log(JSON.stringify(row));
    return row;
  } catch (error) {
    const row = { label, levels, threw: true, error: String(error), ms: Date.now() - started, rssAfter: process.memoryUsage().rss };
    console.log(JSON.stringify(row));
    return row;
  }
}

read("default", 2000);
read("cheap", 200, cheap);
read("cheap", 500, cheap);
read("cheap", 2000, cheap);
read("ajv", 200, nestedSchema);
read("ajv", 500, nestedSchema);
