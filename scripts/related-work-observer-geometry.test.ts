// The related-work note on Observer Geometry claims no more than RFC 0001 does
// (flyingrobots/parley-vous#560, T3b; gate row F10). The note holds Table 0 exactly as the RFC
// states it, so a row cannot read "Adopts" where the RFC says "Narrows"; it holds C12's table of
// reserved distinctions exactly, so the Kairos deferral cannot drift from the rule; and the
// corrections of flyingrobots/parley-vous#513 that a phrase can pin stay in place: the lens
// example's `count_only`, the conditioned same-answer rule, the hedged exact-match robustness,
// Proposition 5.6's attribution and the cheap direction. Prose is pinned by phrase, so these
// checks guard against regression to known wrong wording; they do not prove the prose right,
// which is the reviewer's reading against the source. Tables are found by their header row and
// compared cell by cell, with no regular expression.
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

// The note's prose with each paragraph and table row on its own line, for phrase checks.
function note(): string {
  return readFileSync(NOTE, "utf8");
}

// The one line of the note that holds `phrase`, so a check reads the sentence it is about.
function lineWith(phrase: string): string {
  const found = lines(note()).filter((l) => l.includes(phrase));
  if (found.length !== 1) throw new Error(`expected one line of the note with "${phrase}", found ${found.length}`);
  return found[0] ?? "";
}

test("the illustrative lens says count_only and states the premises of contracts Table 3a-iii (#513 check 4)", () => {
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
  expect(blocks).toHaveLength(2);
  // Table 3a-iii, row 1. An exact count for a known cut cannot establish the inventory.
  expect(blocks[1]).toEqual({ loss: { excluded: 184, bound: "unknown" } });
  expect(lineWith("The second example")).toContain("inventory was not established");
  const lens = blocks[0] as { surface?: unknown; loss?: { excluded?: unknown; bound?: unknown } };
  // `count_only` follows from contracts Table 3a-iii only on its premises: the inventory was
  // established (else row 1 gives `unknown`), and every loss entry's count is exact (else row 2
  // gives `unknown`); here the 184 records the cut left out are the only entry. An exact count
  // can sit beside `unknown` when a premise fails, so the example must state them. Either way no
  // distortion bound is established (#513 check 4). The shipped draft spelling `count-only` is
  // the one T4a reconciles.
  expect(Number.isInteger(lens.loss?.excluded)).toBe(true);
  expect(lens.loss?.excluded).toBe(184);
  expect(lens.loss?.bound).toBe("count_only");
  const sketch = lineWith("A sketch of the lens this implies");
  for (const premise of ["inventory was established", "only loss entry", "exact", "Table 3a-iii", "no distortion bound"]) {
    expect(sketch).toContain(premise);
  }
  expect(note()).not.toContain("which an exact count contradicts");
  // The general rule in the proposal carries the same premises.
  const rule = lineWith("> - A result carries its own lens:");
  for (const premise of ["inventory", "exact", "Table 3a-iii", "`unknown`"]) expect(rule).toContain(premise);
  // Surface selection survives beside the view (#513, check 2): two queries for the same view
  // over different surfaces are different queries.
  expect(typeof lens.surface).toBe("string");
});

test("the same-answer rule is conditioned and limited to the view's result (#513 check 3)", () => {
  const text = note();
  expect(text).not.toContain("same view under the same budget get the same answer");
  expect(text).not.toContain("against the same observed records, get the same answer");
  const rule = lineWith("Two askers requesting the same view");
  for (const condition of ["surface", "authorized scope", "disclosure policy", "budget", "effort bound", "window", "observed records", "fold"]) {
    expect(rule).toContain(condition);
  }
  expect(rule).toContain("substantive result");
});

test("an exact-match predicate may fail to be robust; the note does not say no bound settles it (#513 check 1)", () => {
  const text = note();
  expect(text).not.toContain("no bound settles it");
  expect(text).not.toContain("no distortion bound settles it");
  expect(text).toContain("may fail to be robust");
  const f2 = lineWith("§9.F2 \"**Over-filtering.**");
  expect(f2).toContain("not `δ`-robust");
  expect(f2).toContain("exceeds `δ`");
});

test("Proposition 5.6 is cited for budget monotonicity, not for incomparability across budgets", () => {
  const text = note();
  expect(text).not.toContain("`Proposition 5.6` means two results computed under different budgets are not comparable");
  expect(lineWith("§9.4 \"A result carries")).not.toContain("not comparable");
});

test("Kairos is deferred, not excluded, and the cheap direction is records to digest (#513 check 5)", () => {
  const text = note();
  expect(text).not.toContain("no Kairos or Aion layer");
  expect(text).toContain("deferral, not an exclusion");
  const row = lineWith("drill-down");
  expect(row).not.toContain("digest-to-record the only direction that is cheap");
  expect(row).toContain("records to digest, the cheap direction");
  expect(row).toContain("stored in the digest");
  // The quantity is named: the forgetful projection's constant is its description length, not
  // its running time, and a cut defeats exact reconstruction when histories share a digest.
  expect(row).toContain("description length");
  expect(row).toContain("share a digest");
});

test("the table scanner reads cells and stops at the table's end", () => {
  const sample = "| A | B |\n| --- | --- |\n| x | `y` |\n| z | w |\n\ntext\n| A | B |\n| --- | --- |\n| q | r |\n";
  expect(tables(sample, ["A", "B"])).toEqual([[["x", "`y`"], ["z", "w"]], [["q", "r"]]]);
  expect(tables(sample, ["A", "C"])).toEqual([]);
});
