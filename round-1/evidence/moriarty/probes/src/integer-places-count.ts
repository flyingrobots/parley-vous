// Count the paths the live Wasm reader hands to a caller's integerPlaces, and time the call.
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readReceiptFile, validator, type Validator } from "../repo/packages/parley-vous/src/read/index.ts";

const RUN = "01M81NYC9E28S33150VJB00001";
const dir = mkdtempSync(join(tmpdir(), "parley-moriarty-places-"));

function nestedFractions(levels: number): string {
  let text = "0.5";
  for (let n = 0; n < levels; n++) text = `{"a":0.5,"k":${text}}`;
  return text;
}

function counting(inner: Validator) {
  const stats = { calls: 0, places: 0, segs: 0, maxPath: 0, selected: 0 };
  const wrapped: Validator = {
    has: (id, version) => inner.has(id, version),
    validate: (record) => inner.validate(record),
    integerPlaces(record, places) {
      stats.calls += 1;
      stats.places += places.length;
      for (const place of places) {
        stats.segs += place.length;
        if (place.length > stats.maxPath) stats.maxPath = place.length;
      }
      const selected = inner.integerPlaces(record, places);
      stats.selected += selected.length;
      return selected;
    },
  };
  return { wrapped, stats };
}

function run(levels: number) {
  const file = join(dir, `frac-${levels}.jsonl`);
  const x = nestedFractions(levels);
  const text = `{"event":"end","t":1,"seq":4,"run":"${RUN}","status":0,"receipt":"/p","redacted":false,"x":${x},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`;
  writeFileSync(file, text + "\n");
  const { wrapped, stats } = counting(validator());
  const started = Date.now();
  const r = readReceiptFile(file, { validate: wrapped });
  const defects = [...r.quarantined, ...r.bundles.flatMap((b) => b.defects)];
  return {
    levels,
    ms: Date.now() - started,
    records: r.bundles.flatMap((b) => b.records).length,
    codes: defects.map((d) => d.code),
    stats,
  };
}

console.log(JSON.stringify([127, 200, 500, 2000].map(run), null, 2));
