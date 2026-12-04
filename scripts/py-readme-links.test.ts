// Every relative link in the Python writer's README resolves to a file that exists
// (flyingrobots/parley-vous#323). Inline links are found by their `](` opening and reference
// definitions (`[label]: destination`) line by line, with no regular expression.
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
  for (const line of markdown.split("\n")) {
    const text = line.trimStart();
    if (!text.startsWith("[")) continue;
    const close = text.indexOf("]:");
    if (close < 1 || text.slice(1, close).includes("]")) continue;
    const rest = text.slice(close + 2).trimStart();
    const destination = rest.startsWith("<") ? rest.slice(1, rest.indexOf(">")) : (rest.split(" ")[0] ?? "");
    if (destination !== "") found.push(destination);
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

test("the scanner finds inline links and reference definitions", () => {
  const sample = "See [a](../a.md) and [b][w].\n\n[w]: ../parley-emit/README.md\n  [x]: <../x y.md> \"title\"\n";
  expect(targets(sample)).toEqual(["../a.md", "../parley-emit/README.md", "../x y.md"]);
});
