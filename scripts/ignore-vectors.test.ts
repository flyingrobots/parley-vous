// The ignore-file vectors (conformance/ignore/*.jsonl) are what the TypeScript writer decides, and
// the reviewed contents each go the way the writer's own tests (with real git as oracle) say.
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { CONTENTS, NEGATIONS, contentsFile, negationsFile } from "./ignore-vectors.ts";

const ROOT = resolve(import.meta.dir, "..");

test("the vector files are what scripts/ignore-vectors.ts derives (bun run scripts/ignore-vectors.ts --write)", () => {
  expect(readFileSync(join(ROOT, NEGATIONS), "utf8")).toBe(negationsFile());
  expect(readFileSync(join(ROOT, CONTENTS), "utf8")).toBe(contentsFile());
});

test("the vectors are not vacuous: both verdicts occur, and every reason", () => {
  const negations = negationsFile().trimEnd().split("\n").map((l) => JSON.parse(l) as { matches: boolean });
  expect(negations.length).toBeGreaterThan(150);
  expect(new Set(negations.map((n) => n.matches))).toEqual(new Set([true, false]));
  const contents = contentsFile().trimEnd().split("\n").map((l) => JSON.parse(l) as { verdict: string; reason?: string });
  expect(new Set(contents.map((c) => `${c.verdict}/${c.reason ?? ""}`))).toEqual(new Set(["use/", "relocate/negation", "relocate/no-star"]));
});
