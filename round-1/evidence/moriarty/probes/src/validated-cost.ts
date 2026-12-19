// Measure default vs caller-validated reads of deep fraction nests, and a recursive custom integer schema.
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readReceiptFile, validator } from "../repo/packages/parley-vous/src/read/index.ts";

const RUN = "01M81NYC9E28S33150VJB00001";
const dir = mkdtempSync(join(tmpdir(), "parley-moriarty-cost-"));

function nestedFractions(levels: number): string {
  let text = "0.5";
  for (let n = 0; n < levels; n++) text = `{"a":0.5,"k":${text}}`;
  return text;
}

function nestN(levels: number): string {
  let text = '{"n":1.0}';
  for (let n = 0; n < levels; n++) text = `{"k":${text}}`;
  return text;
}

function once(name: string, text: string, validate: boolean) {
  const file = join(dir, `${name}.jsonl`);
  writeFileSync(file, text + "\n");
  const started = Date.now();
  const r = readReceiptFile(file, validate ? { validate: validator() } : {});
  const defects = [...r.quarantined, ...r.bundles.flatMap((b) => b.defects)];
  return {
    name,
    validate,
    ms: Date.now() - started,
    records: r.bundles.flatMap((b) => b.records).length,
    codes: defects.map((d) => d.code),
  };
}

const endLine = (x: string) =>
  `{"event":"end","t":1,"seq":4,"run":"${RUN}","status":0,"receipt":"/p","redacted":false,"x":${x},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`;

const out: unknown[] = [];
for (const levels of [127, 200, 500, 2000]) {
  const text = endLine(nestedFractions(levels));
  out.push(once(`frac-${levels}-default`, text, false));
  out.push(once(`frac-${levels}-validated`, text, true));
}

const deepSchema = validator([
  {
    id: "parley-vous.test.deep",
    version: "1.0.0",
    schema: {
      $defs: {
        node: {
          type: "object",
          properties: {
            k: { $ref: "#/$defs/node" },
            n: { type: "integer" },
          },
          additionalProperties: true,
        },
      },
      type: "object",
      properties: { value: { $ref: "#/$defs/node" } },
      additionalProperties: true,
    },
  },
]);

function customRead(name: string, levels: number) {
  const file = join(dir, `${name}.jsonl`);
  const text = `{"event":"result","t":1,"seq":2,"run":"${RUN}","value":${nestN(levels)},"_schema":{"id":"parley-vous.test.deep","version":"1.0.0"}}`;
  writeFileSync(file, text + "\n");
  const started = Date.now();
  try {
    const r = readReceiptFile(file, { validate: deepSchema });
    const defects = [...r.quarantined, ...r.bundles.flatMap((b) => b.defects)];
    return {
      name,
      ms: Date.now() - started,
      records: r.bundles.flatMap((b) => b.records).length,
      codes: defects.map((d) => d.code),
      problems: defects.map((d) => d.problem),
    };
  } catch (error) {
    return {
      name,
      ms: Date.now() - started,
      threw: error instanceof Error ? `${error.name}: ${error.message}` : String(error),
    };
  }
}

out.push(customRead("deep-n-at-limit", 126)); // line object + 126 wrappers + leaf object
out.push(customRead("deep-n-past", 140));
out.push(customRead("deep-n-2000", 2000));

console.log(JSON.stringify(out, null, 2));
