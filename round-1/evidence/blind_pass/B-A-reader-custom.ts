// Probe: live reader outcomes for ordinary, deep, invalid, and custom-validator lines.
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readReceiptFile } from "$TMPDIR/…";
import { validator } from "$TMPDIR/…";
import { MAX_DEPTH } from "$TMPDIR/…";
import { parseExact } from "$TMPDIR/…";

const RUN = "01M81NYC9E28S33150VJB00001";
const dir = mkdtempSync(join(tmpdir(), "parley-blind-reader-"));

function nestedValue(levels: number, leaf: string): string {
  let text = leaf;
  for (let n = 0; n < levels; n++) text = `{"n":1.5,"k":${text}}`;
  return text;
}

function receipt(x: string, schema = `{"id":"parley-vous.end","version":"1.0.0"}`): string {
  return `{"event":"end","t":1,"seq":4,"run":"${RUN}","status":0,"receipt":"/p","redacted":false,"x":${x},"_schema":${schema}}`;
}

function read(name: string, text: string, validate?: ReturnType<typeof validator>) {
  const file = join(dir, `${name}.jsonl`);
  writeFileSync(file, text + "\n");
  const r = readReceiptFile(file, validate ? { validate } : {});
  const defects = [...r.quarantined, ...r.bundles.flatMap((b) => b.defects)];
  return {
    name,
    records: r.bundles.flatMap((b) => b.records).length,
    codes: defects.map((d) => d.code),
    problems: defects.map((d) => d.problem),
  };
}

const nestedSchema = validator([
  {
    id: "parley-vous.test.deep",
    version: "1.0.0",
    schema: {
      type: "object",
      properties: {
        value: { $ref: "#/$defs/n" },
      },
      $defs: {
        n: {
          type: "object",
          properties: {
            n: { type: "integer" },
            k: { $ref: "#/$defs/n" },
          },
        },
      },
    },
  },
]);

function customLine(levels: number): string {
  return `{"event":"result","t":1,"seq":2,"run":"${RUN}","value":${nestedValue(levels, "0")},"_schema":{"id":"parley-vous.test.deep","version":"1.0.0"}}`;
}

const out: unknown[] = [];
out.push(read("valid-at-limit", receipt("[".repeat(MAX_DEPTH - 1) + "]".repeat(MAX_DEPTH - 1))));
out.push(read("plain-past", receipt("[".repeat(MAX_DEPTH) + "]".repeat(MAX_DEPTH))));
const deep = nestedValue(MAX_DEPTH + 8, "0").replace('{"n":1.5,"k":0}', '{"n":1.5,"n":1,"k":0}');
out.push(read("deep-repeat", receipt(deep)));
out.push(read("deep-fraction-no-schema", receipt(nestedValue(2000, "0"))));

for (const levels of [6, 127, 135, 200, 500]) {
  const line = customLine(levels);
  let parse: unknown;
  try {
    const parsed = parseExact(line);
    parse = { ok: parsed.ok, isObject: !!(parsed.ok ? parsed.value : parsed.partial) && typeof (parsed.ok ? parsed.value : parsed.partial) === "object" };
  } catch (error) {
    parse = { threw: String(error) };
  }
  let outcome: unknown;
  try {
    outcome = read(`custom-${levels}`, line, nestedSchema);
  } catch (error) {
    outcome = { threw: String(error) };
  }
  out.push({ levels, parse, outcome, placesWouldMatter: true });
}

console.log(JSON.stringify(out, null, 2));
