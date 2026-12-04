// Every relative link in the Python writer's README resolves to a file that exists
// (flyingrobots/parley-vous#323). Links are found by their `](` opening, with no regular expression.
import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, normalize } from "node:path";

const README = join(import.meta.dir, "..", "packages", "parley-emit-py", "README.md");

function targets(markdown: string): string[] {
  const found: string[] = [];
  let at = markdown.indexOf("](");
  while (at !== -1) {
    const end = markdown.indexOf(")", at);
    if (end === -1) break;
    found.push(markdown.slice(at + 2, end));
    at = markdown.indexOf("](", end);
  }
  return found;
}

test("every relative link in packages/parley-emit-py/README.md resolves", () => {
  const missing: string[] = [];
  for (const target of targets(readFileSync(README, "utf8"))) {
    if (target.startsWith("#") || target.includes("://") || target.startsWith("mailto:")) continue;
    const path = target.split("#")[0] ?? "";
    if (!existsSync(normalize(join(dirname(README), path)))) missing.push(target);
  }
  expect(missing).toEqual([]);
});
