// Probe live Wasm reader outcomes at and past the depth limit, with and without a caller validator.
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readReceiptFile, validator } from "../repo/packages/parley-vous/src/read/index.ts";
import { MAX_DEPTH } from "../repo/packages/parley-vous/src/read/strict.ts";

const RUN = "01M81NYC9E28S33150VJB00001";
const dir = mkdtempSync(join(tmpdir(), "parley-moriarty-reader-"));
const line = (x: string) =>
  `{"event":"end","t":1,"seq":4,"run":"${RUN}","status":0,"receipt":"/p","redacted":false,"x":${x},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`;

function nestedFractions(levels: number): string {
  let text = "0.5";
  for (let n = 0; n < levels; n++) text = `{"a":0.5,"k":${text}}`;
  return text;
}

function read(name: string, text: string, validate = false) {
  const file = join(dir, `${name}.jsonl`);
  writeFileSync(file, text + "\n");
  const r = readReceiptFile(file, validate ? { validate: validator() } : {});
  const defects = [...r.quarantined, ...r.bundles.flatMap((b) => b.defects)];
  return {
    name,
    records: r.bundles.flatMap((b) => b.records).length,
    codes: defects.map((d) => d.code),
    problems: defects.map((d) => d.problem),
  };
}

const out: unknown[] = [];
const atArrays = "[".repeat(MAX_DEPTH - 1) + "]".repeat(MAX_DEPTH - 1);
out.push(read("at-limit", line(atArrays)));
out.push(read("past-limit", line("[".repeat(MAX_DEPTH) + "]".repeat(MAX_DEPTH))));
out.push(read("deep-valid-2000", line("[".repeat(2000) + "]".repeat(2000))));

const deepRepeatInner = nestedFractions(MAX_DEPTH + 8).replace(
  '{"a":0.5,"k":0.5}',
  '{"a":0.5,"a":1,"k":0.5}',
);
out.push(read("deep-repeat", line(deepRepeatInner)));
out.push(read("deep-repeat-validated", line(deepRepeatInner), true));

const deepFrac = nestedFractions(MAX_DEPTH + 8);
out.push(read("deep-frac-default", line(deepFrac)));
out.push(read("deep-frac-validated", line(deepFrac), true));

// Custom integer field nested past the limit: a caller's schema says `n` is integer, written 1.0 at depth.
{
  const nest = (levels: number, leaf: string) => {
    let text = leaf;
    for (let n = 0; n < levels; n++) text = `{"k":${text}}`;
    return text;
  };
  const customLine = (levels: number) =>
    `{"event":"result","t":1,"seq":2,"run":"${RUN}","value":${nest(levels, '{"n":1.0}')},"_schema":{"id":"parley-vous.test.deep","version":"1.0.0"}}`;
  const check = validator([
    {
      id: "parley-vous.test.deep",
      version: "1.0.0",
      schema: {
        type: "object",
        additionalProperties: true,
        properties: {
          value: {
            // Recursively allow objects; the leaf integer is checked only if the walker offers the path.
          },
        },
      },
    },
  ]);
  // A schema that marks every `n` as integer is hard in JSON Schema without recursion.
  // Use a schema whose `value` is an object with property n integer, and nest only one object under value for the shallow case,
  // then a deep free nest of objects ending in {"n":1.0} with additionalProperties true so the path is still offered to integerPlaces.
  const deepSchema = validator([
    {
      id: "parley-vous.test.deep",
      version: "1.0.0",
      schema: {
        type: "object",
        properties: {
          value: true,
          n: { type: "integer" },
        },
        additionalProperties: true,
      },
    },
  ]);
  const fileShallow = join(dir, "custom-shallow.jsonl");
  writeFileSync(
    fileShallow,
    `{"event":"result","t":1,"seq":2,"run":"${RUN}","n":1.0,"_schema":{"id":"parley-vous.test.deep","version":"1.0.0"}}\n`,
  );
  const shallow = readReceiptFile(fileShallow, { validate: deepSchema });
  out.push({
    name: "custom-n-1.0-top",
    records: shallow.bundles.flatMap((b) => b.records).length,
    codes: [...shallow.quarantined, ...shallow.bundles.flatMap((b) => b.defects)].map((d) => d.code),
  });

  const fileDeep = join(dir, "custom-deep.jsonl");
  // Put {"n":1.0} nested 140 objects under value so the integer field is past 127.
  writeFileSync(fileDeep, customLine(140) + "\n");
  try {
    const deep = readReceiptFile(fileDeep, { validate: deepSchema });
    out.push({
      name: "custom-n-1.0-deep",
      records: deep.bundles.flatMap((b) => b.records).length,
      codes: [...deep.quarantined, ...deep.bundles.flatMap((b) => b.defects)].map((d) => d.code),
      problems: [...deep.quarantined, ...deep.bundles.flatMap((b) => b.defects)].map((d) => d.problem),
    });
  } catch (error) {
    out.push({
      name: "custom-n-1.0-deep",
      threw: error instanceof Error ? error.message : String(error),
    });
  }

  // Many deep free fractions with a validator: does the read finish, and what does it return?
  const many = join(dir, "custom-many-frac.jsonl");
  writeFileSync(many, line(nestedFractions(2000)) + "\n");
  const started = Date.now();
  try {
    const manyRead = readReceiptFile(many, { validate: validator() });
    out.push({
      name: "validated-2000-frac",
      ms: Date.now() - started,
      records: manyRead.bundles.flatMap((b) => b.records).length,
      codes: [...manyRead.quarantined, ...manyRead.bundles.flatMap((b) => b.defects)].map((d) => d.code),
    });
  } catch (error) {
    out.push({
      name: "validated-2000-frac",
      ms: Date.now() - started,
      threw: error instanceof Error ? `${error.name}: ${error.message}` : String(error),
    });
  }
}

console.log(JSON.stringify(out, null, 2));
