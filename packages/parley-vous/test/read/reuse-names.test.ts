// The reader's eligibility ruling is an identification and a reading of a receipt's records, and
// is named so: reuse, never replay (RFC 0001 C6, ruling B6; flyingrobots/parley-vous#568). This
// holds the package's public surface to it: no source file the package exports from (the root,
// the writer, the reader and every subdirectory, the generated types) keeps a retired name of the
// ruling, whether as a type, a re-export, a field, a method or a serialized key. Prose that uses
// the word accurately ("reuse eligibility does not establish replayability") is not a name.
import { expect, test } from "bun:test";
import { readFileSync, readdirSync } from "node:fs";
import { join, relative } from "node:path";
import type { Bundle, BundleRuling, ReuseEligibility } from "../../src/index.ts";

const src = join(import.meta.dir, "..", "..", "src");

function sources(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? sources(join(dir, e.name)) : e.name.endsWith(".ts") ? [join(dir, e.name)] : [],
  );
}

// The retired names: the types, the method and the count by name; `replay` itself only where it is
// a name (a field read, a field or key declared, a module path or declaration, a serialized key, a
// file path), never where it is a word of prose.
const RETIRED = [
  /\b(?:Replay|ReplayReason|OpenedReplay|replay_of|replay_unavailable)\b/,
  /\.replay\b/,
  /\breplay\s*:/,
  /\bmod\s+replay\b/,
  /"replay"/,
  /\/replay\b/,
];

/** Whether a line keeps a retired name of the ruling. */
function retiredName(line: string): boolean {
  return RETIRED.some((name) => name.test(line));
}

test("the guard catches each retired name and passes prose that uses the word", () => {
  const caught = [
    "export interface Replay {",
    "import { type Replay } from \"./load.ts\";",
    "export type { Replay };",
    "pub enum ReplayReason {",
    "use super::replay::{Lookup, Ruling};",
    "mod replay;",
    "readonly replay: Replay;",
    "  replay: { unavailable: true, reasons: [] },",
    "o.bundle?.replay.unavailable",
    "pub fn replay_of(&self, run: &str) -> Option<Replay> {",
    "replay_unavailable: opened.length,",
    "{\"replay\":{\"unavailable\":true}}",
    "pub struct OpenedReplay {",
    "see crates/parley-vous-core/src/read/replay.rs",
  ];
  const passed = [
    "// Reuse eligibility does not establish replayability.",
    "/// A reader MUST NOT replay from a receipt that carries `redacted` (spec §5.3).",
    "// the run cannot be replayed, and it still opens",
    "readonly reuse: ReuseEligibility;",
  ];
  expect({ caught: caught.filter((l) => !retiredName(l)), passed: passed.filter(retiredName) }).toEqual({ caught: [], passed: [] });
});

test("no source file of the package's public surface keeps a retired name of the ruling", () => {
  const offenders = sources(src).flatMap((file) =>
    readFileSync(file, "utf8").split("\n").flatMap((line, i) => (retiredName(line) ? [`${relative(src, file)}:${i + 1}: ${line.trim()}`] : [])),
  );
  expect(offenders).toEqual([]);
});

test("the ruling is reached by its reuse names, from the package root", () => {
  // Type positions: a name the rename missed fails `bun run typecheck`.
  const ruling: ReuseEligibility = { unavailable: false, reasons: [] };
  const ofBundle = (b: Bundle): ReuseEligibility => b.reuse;
  const ofOpened = (b: BundleRuling): ReuseEligibility => b.reuse;
  expect(ofBundle({ reuse: ruling } as Bundle)).toBe(ruling);
  expect(ofOpened({ reuse: ruling } as BundleRuling)).toBe(ruling);
});
