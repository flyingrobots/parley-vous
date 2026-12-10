// The related-work note on Observer Geometry claims no more than RFC 0001 does
// (flyingrobots/parley-vous#560, T3b; gate row F10). The note holds Table 0 exactly as the RFC
// states it, so a row cannot read "Adopts" where the RFC says "Narrows"; it holds C12's table of
// reserved distinctions exactly, so the Kairos deferral cannot drift from the rule; and its
// illustrative lens does not claim a loss bound from a count (flyingrobots/parley-vous#513,
// check 4). Tables are found by their header row and compared cell by cell, with no regular
// expression.
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..");
const NOTE = join(ROOT, "docs", "topics", "related-work", "observer-geometry.md");
const RFC = join(ROOT, "docs", "rfc", "0001-observer-geometry-compatibility-and-evidence-semantics.md");

const TABLE_0 = ["Rule", "Research definition", "Relation", "What is and is not taken"];
const C12 = ["Record", "Meaning"];

function lines(markdown: string): string[] {
  return markdown.replaceAll("\r\n", "\n").replaceAll("\r", "\n").split("\n");
}

function cells(row: string): string[] {
  const inner = row.trim();
  return inner.slice(1, inner.endsWith("|") ? -1 : undefined).split("|").map((c) => c.trim());
}

// Every table in the document whose header row is exactly `header`, as rows of cells, the
// header and the delimiter row excluded.
function tables(markdown: string, header: string[]): string[][][] {
  const found: string[][][] = [];
  const all = lines(markdown);
  for (let i = 0; i < all.length; i++) {
    const text = all[i] ?? "";
    if (!text.trimStart().startsWith("|")) continue;
    if (JSON.stringify(cells(text)) !== JSON.stringify(header)) continue;
    const rows: string[][] = [];
    let j = i + 2;
    while (j < all.length && (all[j] ?? "").trimStart().startsWith("|")) rows.push(cells(all[j++] ?? ""));
    found.push(rows);
    i = j;
  }
  return found;
}

function only(markdown: string, header: string[], where: string): string[][] {
  const found = tables(markdown, header);
  if (found.length !== 1) throw new Error(`${where}: expected one table headed ${header.join(" | ")}, found ${found.length}`);
  return found[0] ?? [];
}

test("the note holds RFC 0001's Table 0 row for row and cell for cell", () => {
  const rfc = only(readFileSync(RFC, "utf8"), TABLE_0, "RFC 0001");
  expect(rfc.length).toBeGreaterThan(0);
  expect(only(readFileSync(NOTE, "utf8"), TABLE_0, "related-work note")).toEqual(rfc);
});

test("the note's Kairos deferral holds C12's reserved distinctions exactly", () => {
  const rfc = only(readFileSync(RFC, "utf8"), C12, "RFC 0001");
  expect(rfc.map((r) => r[0])).toEqual(["Decision", "Declared rationale", "Considered alternative", "Admissible alternative", "Counterfactual"]);
  expect(only(readFileSync(NOTE, "utf8"), C12, "related-work note")).toEqual(rfc);
});

test("the illustrative lens marks the loss bound unknown where only a count is known", () => {
  const all = lines(readFileSync(NOTE, "utf8"));
  const blocks: unknown[] = [];
  for (let i = 0; i < all.length; i++) {
    if ((all[i] ?? "").trim() !== "```json illustrative") continue;
    const body: string[] = [];
    let j = i + 1;
    while (j < all.length && (all[j] ?? "").trim() !== "```") body.push(all[j++] ?? "");
    blocks.push(JSON.parse(body.join("\n")));
    i = j;
  }
  expect(blocks.length).toBe(1);
  const lens = blocks[0] as { surface?: unknown; loss?: { excluded?: unknown; bound?: unknown } };
  expect(lens.loss?.excluded).toBe(184);
  expect(lens.loss?.bound).toBe("unknown");
  // Surface selection survives beside the view (#513, check 2): two queries for the same view
  // over different surfaces are different queries.
  expect(typeof lens.surface).toBe("string");
});

test("the table scanner reads cells and stops at the table's end", () => {
  const sample = "| A | B |\n| --- | --- |\n| x | `y` |\n| z | w |\n\ntext\n| A | B |\n| --- | --- |\n| q | r |\n";
  expect(tables(sample, ["A", "B"])).toEqual([[["x", "`y`"], ["z", "w"]], [["q", "r"]]]);
  expect(tables(sample, ["A", "C"])).toEqual([]);
});
