// The line vectors, conformance/lines/cases.jsonl (spec 1.5), through the reader itself.
//
// Each case is a whole line. It is written to a receipt file and read with `readReceiptFile`, the
// reader's own path, so the verdict is the reader's: a line is valid when it comes back as one
// record with no defect (a pair this reader ships no schema for comes back `partial`, with its
// `record.unknown_pair` defect and no other), and invalid when it is quarantined or its record
// is `invalid`. The reader has no gap to pin: every case gets the verdict the file gives it.
// With PARLEY_VECTORS_REPORT set, each case run is appended to that file for
// scripts/line-vectors.test.ts, which checks that every consumer ran every case.
import { describe, expect, test } from "bun:test";
import { appendFileSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { exactJson } from "../../src/read/index.ts";
import { readReceiptFile } from "../helpers/authority.ts";

interface Case { name: string; rule: string; line: string; valid: boolean; field?: string; value?: string; pair?: string }
const FILE = resolve(import.meta.dir, "../../../../conformance/lines/cases.jsonl"); // conformance/lines/cases.jsonl
const cases = readFileSync(FILE, "utf8").trimEnd().split("\n").map((l) => JSON.parse(l) as Case);
const dir = mkdtempSync(join(tmpdir(), "parley-line-vectors-"));

function read(c: Case) {
  const file = join(dir, `${c.name}.jsonl`);
  writeFileSync(file, c.line + "\n");
  const { bundles, quarantined } = readReceiptFile(file);
  return { bundles, quarantined };
}

describe("line vectors through the reader (spec 1.5)", () => {
  test("the file holds every rule", () => {
    expect([...new Set(cases.map((c) => c.rule))].sort()).toEqual(["1", "2", "3", "limits"]);
  });

  for (const c of cases) {
    test(`${c.rule}: ${c.name}`, () => {
      const { bundles, quarantined } = read(c);
      const records = bundles.flatMap((b) => b.records);
      const defects = bundles.flatMap((b) => b.defects).filter((d) => d.code !== "line.quarantined");
      const accepted = quarantined.length === 0 && records.length === 1
        && records[0]!.validation.state !== "invalid"
        && defects.every((d) => c.pair === "unknown" && d.code === "record.unknown_pair");
      if (process.env.PARLEY_VECTORS_REPORT) appendFileSync(process.env.PARLEY_VECTORS_REPORT, `typescript\t${c.name}\t${accepted}\tfalse\n`);
      expect({ name: c.name, valid: accepted }).toEqual({ name: c.name, valid: c.valid });
      if (c.valid && c.value !== undefined) expect(exactJson((records[0]!.record as Record<string, unknown>)[c.field!])).toBe(c.value);
    });
  }
});
