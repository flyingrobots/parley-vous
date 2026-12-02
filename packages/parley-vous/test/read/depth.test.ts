// How deep a line may nest is a limit of this reader, not a rule of the line (spec 1.5): the reader
// reads 127 levels, the spec asks every reader for 64, and a line beyond it is not invalid but
// unreadable here. It is held back whole as `line.beyond_reader_limit`, never as `line.quarantined`
// (the invalid or not-JSON lines) and never folded. A line nested without end once threw a stack
// overflow out of `readReceiptFile`; none does now, at any depth.
import { expect, test } from "bun:test";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { BEYOND_READER_LIMIT, readReceiptFile } from "../../src/read/index.ts";
import { MAX_DEPTH } from "../../src/read/strict.ts";

const RUN = "01M81NYC9E28S33150VJB00001";
const line = (x: string) => `{"event":"end","t":1,"seq":4,"run":"${RUN}","status":0,"receipt":"/p","redacted":false,"x":${x},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`;
const dir = mkdtempSync(join(tmpdir(), "parley-depth-"));

function read(text: string, name: string) {
  const file = join(dir, `${name}.jsonl`);
  writeFileSync(file, text + "\n");
  const r = readReceiptFile(file);
  const defects = [...r.quarantined, ...r.bundles.flatMap((b) => b.defects)];
  return { records: r.bundles.flatMap((b) => b.records).length, beyond: defects.filter((d) => d.code === BEYOND_READER_LIMIT), other: defects.filter((d) => d.code !== BEYOND_READER_LIMIT) };
}

test("this reader's limit is 127 levels, above the 64 every reader must read", () => {
  expect(MAX_DEPTH).toBe(127);
  expect(MAX_DEPTH).toBeGreaterThanOrEqual(64);
});

test("a line at the limit is read, and one past it is held back as beyond the reader's limit, not invalid", () => {
  const at = (n: number) => line("[".repeat(n) + "]".repeat(n));
  expect(read(at(MAX_DEPTH - 1), "at")).toMatchObject({ records: 1, beyond: [], other: [] });
  const past = read(at(MAX_DEPTH), "past");
  expect(past.records).toBe(0);
  expect(past.other).toEqual([]); // not line.quarantined, not record.invalid
  expect(past.beyond.map((d) => [d.code, d.section, d.run])).toEqual([[BEYOND_READER_LIMIT, "§1.5", RUN]]);
  expect(past.beyond[0]!.problem).toContain(`nests ${MAX_DEPTH + 1} levels`);
  expect(past.beyond[0]!.problem).toContain("not invalid");
});

test("objects count as arrays do, and no depth throws", () => {
  expect(read(line('{"k":'.repeat(MAX_DEPTH - 1) + "1" + "}".repeat(MAX_DEPTH - 1)), "objects-at")).toMatchObject({ records: 1 });
  expect(read(line('{"k":'.repeat(MAX_DEPTH) + "1" + "}".repeat(MAX_DEPTH)), "objects-past").records).toBe(0);
  for (const n of [5_000, 50_000, 500_000]) {
    const r = read(line("[".repeat(n) + "]".repeat(n)), `deep-${n}`);
    expect({ n, records: r.records, beyond: r.beyond.length, other: r.other.length }).toEqual({ n, records: 0, beyond: 1, other: 0 });
  }
});

// flyingrobots/parley-vous#202: a receipt named for one run that holds a second, and a line the
// reader cannot read that names no run, holds back every run in it, whatever the file is called.
test("a held-back line that names no run holds back every run of its file, a file named for a run included (#202)", () => {
  const RUN2 = "01M81NYC9E28S33150VJB00002";
  const own = (run: string, seq: number) => `{"event":"end","t":1,"seq":${seq},"run":"${run}","status":0,"receipt":"/p","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`;
  const nameless = `{"event":"x","t":1,"seq":9,"x":${"[".repeat(MAX_DEPTH)}${"]".repeat(MAX_DEPTH)}}`;
  for (const name of [RUN, "other"]) {
    const file = join(dir, `${name}.jsonl`);
    writeFileSync(file, [own(RUN, 1), own(RUN2, 1), nameless].join("\n") + "\n");
    const r = readReceiptFile(file);
    expect({ name, held: r.bundles.map((b) => [b.run, b.replay.reasons.includes(BEYOND_READER_LIMIT)]) }).toEqual({ name, held: [[RUN, true], [RUN2, true]] });
  }
});
