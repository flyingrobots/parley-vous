// How deep a line may nest (spec 1.5, 127 levels, the core's own limit). A line nested without end
// used to throw a stack overflow out of `readReceiptFile`; now it is quarantined, whole, at any
// depth. The same lines are in conformance/lines/cases.jsonl (rule 4), run by every consumer.
import { expect, test } from "bun:test";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { NUMBER_UNREPRESENTABLE, readReceiptFile } from "../../src/read/index.ts";
import { MAX_DEPTH } from "../../src/read/strict.ts";

const RUN = "01M81NYC9E28S33150VJB00001";
const line = (x: string) => `{"event":"end","t":1,"seq":4,"run":"${RUN}","status":0,"receipt":"/p","redacted":false,"x":${x},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`;
const dir = mkdtempSync(join(tmpdir(), "parley-depth-"));

function read(text: string, name: string) {
  const file = join(dir, `${name}.jsonl`);
  writeFileSync(file, text + "\n");
  const r = readReceiptFile(file);
  return { records: r.bundles.flatMap((b) => b.records).length, defects: [...r.quarantined, ...r.bundles.flatMap((b) => b.defects)].filter((d) => d.code === NUMBER_UNREPRESENTABLE), run: r.bundles.length };
}

test("the limit is 127 levels, counting the line's own object", () => {
  expect(MAX_DEPTH).toBe(127);
});

test("a line at the limit is read, and one past it is held back, as `line.number_unrepresentable`, with its depth", () => {
  const at = (n: number) => line("[".repeat(n) + "]".repeat(n));
  expect(read(at(MAX_DEPTH - 1), "at")).toMatchObject({ records: 1, defects: [] });
  const past = read(at(MAX_DEPTH), "past");
  expect(past.records).toBe(0);
  expect(past.defects.map((d) => [d.section, d.problem])).toEqual([["§1.5", `the line nests ${MAX_DEPTH + 1} levels, deeper than the ${MAX_DEPTH} this reader reads (spec 1.5); it is kept verbatim and is not returned as a record`]]);
});

test("objects count as arrays do, and a line nested far past any stack is held back, not thrown", () => {
  expect(read(line('{"k":'.repeat(MAX_DEPTH - 1) + "1" + "}".repeat(MAX_DEPTH - 1)), "objects-at")).toMatchObject({ records: 1 });
  expect(read(line('{"k":'.repeat(MAX_DEPTH) + "1" + "}".repeat(MAX_DEPTH)), "objects-past").records).toBe(0);
  for (const n of [5000, 50000, 500000]) {
    const r = read(line("[".repeat(n) + "]".repeat(n)), `deep-${n}`);
    expect({ n, records: r.records, quarantined: r.defects.length }).toEqual({ n, records: 0, quarantined: 1 });
  }
});
