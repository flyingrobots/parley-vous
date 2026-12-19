// Isolate whether custom-validator cost on a deep line is in the callback's integerPlaces walk.
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readReceiptFile } from "./tree/packages/parley-vous/src/read/index.ts";
import { validator, type Validator } from "./tree/packages/parley-vous/src/read/validate.ts";

const RUN = "01M81NYC9E28S33150VJB00001";
const dir = mkdtempSync(join(tmpdir(), "holmes-isolate-"));

function nestedFractions(levels: number): string {
  let text = "0.5";
  for (let n = 0; n < levels; n++) text = `{"a":0.5,"k":${text}}`;
  return text;
}

function line(levels: number): string {
  return `{"event":"end","t":1,"seq":4,"run":"${RUN}","status":0,"receipt":"/p","redacted":false,"x":${nestedFractions(levels)},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}\n`;
}

function countingValidator(): Validator {
  const inner = validator();
  return {
    has: inner.has.bind(inner),
    integerPlaces(_record, places) {
      console.error(JSON.stringify({ places: places.length, maxPath: places.reduce((m, p) => Math.max(m, p.length), 0) }));
      return [];
    },
    validate: inner.validate.bind(inner),
  };
}

function run(name: string, levels: number, validate?: Validator) {
  const file = join(dir, `${name}.jsonl`);
  writeFileSync(file, line(levels));
  const started = performance.now();
  const rss0 = process.memoryUsage().rss;
  const r = readReceiptFile(file, validate ? { validate } : {});
  const ms = Math.round((performance.now() - started) * 10) / 10;
  const defects = [...r.quarantined, ...r.bundles.flatMap((b) => b.defects)];
  const row = { name, levels, ms, rssDelta: process.memoryUsage().rss - rss0, codes: defects.map((d) => d.code) };
  console.error(JSON.stringify(row));
  return row;
}

const results = [
  run("count-2000", 2000, countingValidator()),
  run("shipped-2000", 2000, validator()),
];
console.log(JSON.stringify({ results }, null, 2));
