// The reader's eligibility ruling is an identification and a reading of a receipt's records, and
// is named so: reuse, never replay (RFC 0001 C6, ruling B6; flyingrobots/parley-vous#568). This
// holds the public surface to it: every source file that declares or re-exports a reader name,
// the generated bridge types, and the documentation on them, says "replay" nowhere, so a renamed
// export, a type-only re-export or a doc comment on the surface cannot keep the old word.
import { expect, test } from "bun:test";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import type { Bundle, BundleRuling, ReuseEligibility } from "../../src/index.ts";

const src = join(import.meta.dir, "..", "..", "src");
const surface = [
  "index.ts",
  "bridge.generated.ts",
  ...readdirSync(join(src, "read")).filter((f) => f.endsWith(".ts")).map((f) => join("read", f)),
];

test("no file of the reader's public surface says replay for the eligibility ruling", () => {
  const offenders = surface.flatMap((file) =>
    readFileSync(join(src, file), "utf8").split("\n").flatMap((line, i) => (/replay/i.test(line) ? [`${file}:${i + 1}: ${line.trim()}`] : [])),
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
