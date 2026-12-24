// The core's table of integer fields and non-null members is derived from the schemas and held to
// them: the file on disk is what scripts/shape-table.ts prints, and the derivation finds what the
// schemas say of the messages whose shape the spec's own examples show.
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { TABLE_FILE, render, shapes } from "./shape-table.ts";

const ROOT = resolve(import.meta.dir, "..");

test("crates/parley-vous-core/src/write/shape_table.rs is what the schemas derive (bun run scripts/shape-table.ts --write)", () => {
  expect(readFileSync(join(ROOT, TABLE_FILE), "utf8")).toBe(render());
});

test("every message schema has a row, and the derivation finds the fields the spec names", () => {
  const all = shapes();
  expect(all.length).toBe(20);
  const end = all.find((s) => s.id === "parley-vous.end")!;
  expect(end.version).toBe("1.0.0");
  expect(end.integers).toEqual([
    { at: "/t", min: 0, max: 9007199254740991 },
    { at: "/seq", min: 1, max: 9007199254740991 },
    { at: "/status", min: 0, max: 255 },
    { at: "/producer/pid", min: 0, max: 9007199254740991 },
  ]);
  expect(end.neverNull).toContain("/receipt");
  expect(end.types).toContainEqual({ at: "/redacted", kind: "boolean" });
  expect(end.types).toContainEqual({ at: "/receipt", kind: "string" });
  expect(end.types.some((t) => t.at === "/status")).toBe(false); // an integer is in `integers`
  const error = all.find((s) => s.id === "parley-vous.error")!;
  expect(error.neverNull).toContain("/remedy");
  expect(error.neverNull).not.toContain("/measured"); // a free value
  const lens = all.find((s) => s.id === "parley-vous.lens")!;
  expect(lens.integers.map((f) => f.at)).toContain("/runs/*/folded/others");
  const redaction = all.find((s) => s.id === "parley-vous.redaction")!;
  expect(redaction.integers).toContainEqual({ at: "/in", min: 1, max: 9007199254740991 });
});
