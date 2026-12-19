// Front-office probe: count paths handed to a caller validator on deep fraction nests.
// Runs against the sealed worktree package. Writes only under the case directory.

import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readReceiptFile, validator } from "$TMPDIR/…";

const RUN = "01M81NYC9E28S33150VJB00001";
const dir = mkdtempSync(join(tmpdir(), "bs-validated-places-"));

function nestedFractions(levels: number): string {
  let text = "0.5";
  for (let n = 0; n < levels; n++) text = `{"a":0.5,"k":${text}}`;
  return text;
}

function line(inner: string): string {
  return `{"event":"end","t":1,"seq":4,"run":"${RUN}","status":0,"receipt":"/p","redacted":false,"x":${inner},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`;
}

const base = validator();
const rows = [];
for (const levels of [127, 200, 500, 2000]) {
  const stats = { calls: 0, places: 0, segs: 0, maxPath: 0 };
  const wrapped = {
    ...base,
    integerPlaces(record: Record<string, unknown>, places: ReadonlyArray<ReadonlyArray<string | number>>) {
      stats.calls += 1;
      stats.places += places.length;
      for (const place of places) {
        stats.segs += place.length;
        if (place.length > stats.maxPath) stats.maxPath = place.length;
      }
      return base.integerPlaces(record, places);
    },
  };
  const file = join(dir, `frac-${levels}.jsonl`);
  writeFileSync(file, line(nestedFractions(levels)) + "\n");
  const started = Date.now();
  const read = readReceiptFile(file, { validate: wrapped });
  const ms = Date.now() - started;
  const defects = [...read.quarantined, ...read.bundles.flatMap((bundle) => bundle.defects)];
  rows.push({
    levels,
    ms,
    records: read.bundles.flatMap((bundle) => bundle.records).length,
    codes: defects.map((defect) => defect.code),
    stats,
  });
}

console.log(JSON.stringify(rows, null, 2));
