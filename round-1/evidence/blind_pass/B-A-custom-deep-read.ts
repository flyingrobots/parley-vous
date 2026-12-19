// Probe: custom-validator reads of deeper nests must not crash, and integer fractions stay quarantined.
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readReceiptFile } from "$TMPDIR/…";
import { validator } from "$TMPDIR/…";

const RUN = "01M81NYC9E28S33150VJB00001";
const dir = mkdtempSync(join(tmpdir(), "parley-blind-custom-deep-"));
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

function nestedValue(levels: number): string {
  let text = "0";
  for (let n = 0; n < levels; n++) text = `{"n":1.5,"k":${text}}`;
  return text;
}

function read(levels: number) {
  const text = `{"event":"result","t":1,"seq":2,"run":"${RUN}","value":${nestedValue(levels)},"_schema":{"id":"parley-vous.test.deep","version":"1.0.0"}}`;
  const file = join(dir, `custom-${levels}.jsonl`);
  writeFileSync(file, text + "\n");
  const started = Date.now();
  try {
    const r = readReceiptFile(file, { validate: nestedSchema });
    const defects = [...r.quarantined, ...r.bundles.flatMap((b) => b.defects)];
    return {
      levels,
      threw: false,
      records: r.bundles.flatMap((b) => b.records).length,
      codes: defects.map((d) => d.code),
      ms: Date.now() - started,
    };
  } catch (error) {
    return { levels, threw: true, error: String(error), ms: Date.now() - started };
  }
}

console.log(JSON.stringify([read(2000), read(5000)], null, 2));
