// Probe: live reader outcomes at and past the depth limit, default and custom validator.
// Each case is logged as it finishes so a slow case is identifiable.
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readReceiptFile } from "./tree/packages/parley-vous/src/read/index.ts";
import { validator } from "./tree/packages/parley-vous/src/read/validate.ts";
import { MAX_DEPTH } from "./tree/packages/parley-vous/src/read/strict.ts";
import { parseExact } from "./tree/packages/parley-vous/src/write/exact.ts";

const RUN = "01M81NYC9E28S33150VJB00001";
const dir = mkdtempSync(join(tmpdir(), "holmes-reader-"));
const shipped = validator();

function nestedFractions(levels: number): string {
  let text = "0.5";
  for (let n = 0; n < levels; n++) text = `{"a":0.5,"k":${text}}`;
  return text;
}

function line(x: string): string {
  return `{"event":"end","t":1,"seq":4,"run":"${RUN}","status":0,"receipt":"/p","redacted":false,"x":${x},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`;
}

function report(row: Record<string, unknown>) {
  console.error(JSON.stringify(row));
  return row;
}

function read(name: string, text: string, validate?: ReturnType<typeof validator>) {
  const file = join(dir, `${name}.jsonl`);
  writeFileSync(file, text + "\n");
  const started = performance.now();
  const rss0 = process.memoryUsage().rss;
  const r = readReceiptFile(file, validate ? { validate } : {});
  const ms = Math.round((performance.now() - started) * 10) / 10;
  const rss1 = process.memoryUsage().rss;
  const defects = [...r.quarantined, ...r.bundles.flatMap((b) => b.defects)];
  return report({
    name,
    validate: Boolean(validate),
    ms,
    rssDelta: rss1 - rss0,
    records: r.bundles.flatMap((b) => b.records).length,
    codes: defects.map((d) => d.code),
    problems: defects.map((d) => d.problem),
  });
}

const results: Record<string, unknown>[] = [];
const atArrays = line("[".repeat(MAX_DEPTH - 1) + "]".repeat(MAX_DEPTH - 1));
results.push(read("valid-at", atArrays));
results.push(read("valid-at-validate", atArrays, shipped));

const pastArrays = line("[".repeat(MAX_DEPTH) + "]".repeat(MAX_DEPTH));
results.push(read("past-arrays", pastArrays));
results.push(read("past-arrays-validate", pastArrays, shipped));

const deepRepeatInner = nestedFractions(MAX_DEPTH + 8).replace('{"a":0.5,"k":0.5}', '{"a":0.5,"a":1,"k":0.5}');
results.push(read("deep-repeat", line(deepRepeatInner)));
results.push(read("deep-repeat-validate", line(deepRepeatInner), shipped));

const deepStatusFrac = `{"event":"end","t":1,"seq":4,"run":"${RUN}","status":1.0,"receipt":"/p","redacted":false,"x":${"[".repeat(MAX_DEPTH)}${"]".repeat(MAX_DEPTH)},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`;
results.push(read("deep-status-frac", deepStatusFrac));
results.push(read("deep-status-frac-validate", deepStatusFrac, shipped));

const deep2000 = line(nestedFractions(2000));
const parseDeep = parseExact(deep2000);
results.push(report({ name: "parseExact-deep-2000", ok: parseDeep.ok, tokens: parseDeep.ok ? [] : parseDeep.tokens }));
results.push(read("deep-frac-2000", deep2000));
results.push(read("deep-frac-2000-validate", deep2000, shipped));

const deep4000 = line(nestedFractions(4000));
results.push(read("deep-frac-4000", deep4000));
results.push(read("deep-frac-4000-validate", deep4000, shipped));

const toolIntegerAtValue = {
  id: "tool.deep",
  version: "1.0.0",
  schema: { type: "object", properties: { value: { type: "integer" } } },
};
let inner = "0.5";
for (let n = 0; n < MAX_DEPTH + 8; n++) inner = `{"k":${inner}}`;
const customDeepInteger = `{"event":"x","t":1,"seq":4,"run":"${RUN}","value":${inner},"_schema":{"id":"tool.deep","version":"1.0.0"}}`;
results.push(read("custom-schema-deep-value-frac", customDeepInteger, validator([toolIntegerAtValue])));

console.log(JSON.stringify({ results }, null, 2));
