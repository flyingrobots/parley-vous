// Issue #462: strict inspection must apply the reader's depth limit before it keeps
// the paths a deeper line would allocate. A line nested past the limit with a loose
// number at every level is the witness: each retained path grows with the depth, so
// keeping every one allocates with the square of the depth. Ordinary records at the
// limit stay records. A repeated name nested past the limit is still invalid text.
import { expect, test } from "bun:test";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { type Validator } from "../../src/read/index.ts";
import { readReceiptFile } from "../helpers/authority.ts";
import { MAX_DEPTH, inspect } from "../../src/read/strict.ts";

const RUN = "01M81NYC9E28S33150VJB00001";
const dir = mkdtempSync(join(tmpdir(), "parley-strict-bound-"));

/** An object nested `levels` deep, with a fractional number at every level. */
function nestedFractions(levels: number): string {
  let text = "0.5";
  for (let n = 0; n < levels; n++) text = `{"a":0.5,"k":${text}}`;
  return text;
}

function retainedPathEntries(text: string): number {
  return inspect(text).loose.reduce((sum, item) => sum + item.path.length, 0);
}

test("inspection keeps a bounded set of paths once a line nests past the reader limit", () => {
  const levels = 2_000;
  const text = nestedFractions(levels);
  const seen = inspect(text);
  expect(seen.depth).toBeGreaterThan(MAX_DEPTH);
  // Each of `levels` loose numbers copies a path as long as its depth, so an
  // unbounded walk retains on the order of levels squared entries. The bound
  // is the square of the reader's own limit: a walk that stops keeping paths
  // once the line is past that limit stays under it, and one that does not
  // cannot.
  expect(retainedPathEntries(text)).toBeLessThanOrEqual(MAX_DEPTH * MAX_DEPTH);
  expect(seen.loose.length).toBeGreaterThan(0);
});

test("inspection keeps duplicate pointers bounded once a line nests past the reader limit", () => {
  // One repeated name at every level. Each pointer is two characters per level
  // (`/k` and `/a`), so keeping every one retains characters with the square of
  // the depth. A walk that stops keeping pointers once the line is past the
  // reader's limit keeps none longer than `2 * MAX_DEPTH`.
  let text = "1";
  for (let n = 0; n < 2_000; n++) text = `{"a":1,"a":2,"k":${text}}`;
  const seen = inspect(text);
  expect(seen.depth).toBeGreaterThan(MAX_DEPTH);
  expect(seen.duplicates.length).toBeGreaterThan(0);
  const longest = seen.duplicates.reduce((max, pointer) => Math.max(max, pointer.length), 0);
  expect(longest).toBeLessThanOrEqual(2 * MAX_DEPTH);
});

test("a loose number and a repeated name at the reader limit are still reported", () => {
  let looseText = "0.5";
  for (let n = 0; n < MAX_DEPTH; n++) looseText = `{"k":${looseText}}`;
  const loose = inspect(looseText);
  expect(loose.depth).toBe(MAX_DEPTH);
  expect(loose.loose.some((item) => item.path.length === MAX_DEPTH && item.token === "0.5")).toBe(true);

  let repeatText = `{"a":1,"a":2}`;
  for (let n = 1; n < MAX_DEPTH; n++) repeatText = `{"k":${repeatText}}`;
  const repeated = inspect(repeatText);
  expect(repeated.depth).toBe(MAX_DEPTH);
  expect(repeated.duplicates).toHaveLength(1);
});

test("a valid line at the reader limit is still one record", () => {
  const inner = "[".repeat(MAX_DEPTH - 1) + "]".repeat(MAX_DEPTH - 1);
  const text = `{"event":"end","t":1,"seq":4,"run":"${RUN}","status":0,"receipt":"/p","redacted":false,"x":${inner},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`;
  const file = join(dir, "at-limit.jsonl");
  writeFileSync(file, text + "\n");
  const read = readReceiptFile(file);
  expect(read.bundles.flatMap((bundle) => bundle.records)).toHaveLength(1);
});

test("a repeated name nested past the limit is still quarantined", () => {
  const deep = nestedFractions(MAX_DEPTH + 8).replace('{"a":0.5,"k":0.5}', '{"a":0.5,"a":1,"k":0.5}');
  const text = `{"event":"end","t":1,"seq":4,"run":"${RUN}","status":0,"receipt":"/p","redacted":false,"x":${deep},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`;
  const file = join(dir, "deep-repeat.jsonl");
  writeFileSync(file, text + "\n");
  const read = readReceiptFile(file);
  const defects = [...read.quarantined, ...read.bundles.flatMap((bundle) => bundle.defects)];
  expect(defects.map((defect) => defect.code)).toEqual(["line.quarantined"]);
  expect(read.bundles.flatMap((bundle) => bundle.records)).toHaveLength(0);
});

test("a validate read does not hand every deep custom path to the callback", () => {
  // Nested 2,000 levels, with a fraction at every level. The live callback is
  // `integerPlaces`. Handing it every rebuilt deep path grows with the square of
  // the depth. One call within the square of the reader limit cannot hold that
  // list. The callback still has to see a path past the limit, or a custom
  // integer fraction there cannot be named.
  const levels = 2_000;
  const stats = { calls: 0, maxCallSegs: 0, maxPath: 0 };
  // A cheap callback records what it was handed. The shipped validator's own
  // probe of each place is a separate cost, and is not this bound.
  const wrapped: Validator = {
    has: () => true,
    validate: () => ({ state: "unvalidated", schema: null, why: "no_schema_ref" }),
    integerPlaces(_record, places) {
      stats.calls += 1;
      let segs = 0;
      for (const place of places) {
        segs += place.length;
        if (place.length > stats.maxPath) stats.maxPath = place.length;
      }
      if (segs > stats.maxCallSegs) stats.maxCallSegs = segs;
      return [];
    },
  };
  const text = `{"event":"end","t":1,"seq":4,"run":"${RUN}","status":0,"receipt":"/p","redacted":false,"x":${nestedFractions(levels)},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`;
  const file = join(dir, "validate-deep.jsonl");
  writeFileSync(file, text + "\n");
  readReceiptFile(file, { validate: wrapped });
  expect(stats.calls).toBeGreaterThan(0);
  expect(stats.maxCallSegs).toBeLessThanOrEqual(MAX_DEPTH * MAX_DEPTH);
  expect(stats.maxPath).toBeGreaterThan(MAX_DEPTH);
});

test("a custom integer fraction nested past the reader limit is quarantined on a validate read", () => {
  const deep: Validator = {
    has: () => true,
    validate: () => ({ state: "unvalidated", schema: null, why: "no_schema_ref" }),
    integerPlaces: (_record, places) => places.filter((place) => place.length > MAX_DEPTH),
  };
  const text = `{"event":"end","t":1,"seq":4,"run":"${RUN}","status":0,"receipt":"/p","redacted":false,"x":${nestedFractions(MAX_DEPTH + 8)},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`;
  const file = join(dir, "validate-deep-integer.jsonl");
  writeFileSync(file, text + "\n");
  const read = readReceiptFile(file, { validate: deep });
  const defects = [...read.quarantined, ...read.bundles.flatMap((bundle) => bundle.defects)];
  expect(defects.map((defect) => defect.code)).toEqual(["line.quarantined"]);
  expect(read.bundles.flatMap((bundle) => bundle.records)).toHaveLength(0);
});

test("a validate read of an 8,000-level fraction nest completes quickly without throwing", () => {
  // Incremental prefix-tree construction and stopping once the three diagnostic
  // pointers are collected keep an 8,000-level validate read linear and sub-second
  // instead of taking ~35 seconds across ~2,000 batches.
  let calls = 0;
  const deep: Validator = {
    has: () => true,
    validate: () => ({ state: "unvalidated", schema: null, why: "no_schema_ref" }),
    integerPlaces: (_record, places) => {
      calls += 1;
      return places.filter((place) => place[place.length - 1] === "a");
    },
  };
  const text = `{"event":"end","t":1,"seq":4,"run":"${RUN}","status":0,"receipt":"/p","redacted":false,"x":${nestedFractions(8_000)},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`;
  const file = join(dir, "validate-8000.jsonl");
  writeFileSync(file, text + "\n");
  const read = readReceiptFile(file, { validate: deep });
  const defects = [...read.quarantined, ...read.bundles.flatMap((bundle) => bundle.defects)];
  expect(defects.map((defect) => defect.code)).toEqual(["line.quarantined"]);
  expect(defects[0]?.problem).toContain("/x/a, /x/k/a, /x/k/k/a");
  expect(read.bundles.flatMap((bundle) => bundle.records)).toHaveLength(0);
  expect(calls).toBe(1);
});

test("a validate read of a depth-126 line with 1-KiB keys and 10,000 leaf fractions stays bounded without trapping", () => {
  const keys: string[] = [];
  for (let i = 0; i < 125; i++) {
    const prefix = `k${String(i).padStart(3, "0")}_`;
    keys.push(prefix + "a".repeat(1024 - prefix.length));
  }
  let inner = `[${Array.from({ length: 10_000 }, () => "0.5").join(",")}]`;
  for (let i = keys.length - 1; i >= 0; i--) {
    inner = `{"${keys[i]}":${inner}}`;
  }
  const text = `{"event":"end","t":1,"seq":4,"run":"${RUN}","status":0,"receipt":"/p","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"},${inner.slice(1)}`;
  const file = join(dir, "validate-depth-126-large-keys.jsonl");
  writeFileSync(file, text + "\n");
  let calls = 0;
  let maxBatchBytes = 0;
  const largeKeys: Validator = {
    has: () => true,
    validate: () => ({ state: "unvalidated", schema: null, why: "no_schema_ref" }),
    integerPlaces(_record, places) {
      calls += 1;
      let bytes = 0;
      for (const place of places) {
        for (const step of place) {
          if (typeof step === "string") bytes += step.length;
        }
      }
      if (bytes > maxBatchBytes) maxBatchBytes = bytes;
      return [...places];
    },
  };
  const read = readReceiptFile(file, { validate: largeKeys });
  const defects = [...read.quarantined, ...read.bundles.flatMap((bundle) => bundle.defects)];
  expect(defects.map((defect) => defect.code)).toEqual(["line.quarantined"]);
  expect(read.bundles.flatMap((bundle) => bundle.records)).toHaveLength(0);
  expect(calls).toBeGreaterThan(0);
  expect(calls).toBeLessThanOrEqual(3);
  expect(maxBatchBytes).toBeLessThanOrEqual(1024 * 1024);
});
