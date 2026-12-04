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
  const lines = markdown.replaceAll("\r\n", "\n").replaceAll("\r", "\n").split("\n");
  for (let i = 0; i < lines.length; i++) {
    const text = (lines[i] ?? "").trimStart();
    if (!text.startsWith("[")) continue;
    const close = text.indexOf("]:");
    if (close < 1 || text.slice(1, close).includes("]")) continue;
    // The destination follows on the same line, or on the next one (CommonMark allows one line
    // break after the colon); it ends at the first space or tab, unless it is in angle brackets.
    let rest = text.slice(close + 2).trimStart();
    if (rest === "" && i + 1 < lines.length) rest = (lines[i + 1] ?? "").trimStart();
    let destination = "";
    if (rest.startsWith("<")) destination = rest.slice(1, rest.indexOf(">"));
    else for (const ch of rest) { if (ch === " " || ch === "\t") break; destination += ch; }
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
  const sample = "See [a](../a.md) and [b][w].\n\n[w]: ../parley-emit/README.md\n  [x]: <../x y.md> \"title\"\n[t]: ../t.md\t\"tab title\"\n[n]:\n  ../next-line.md \"title\"\n";
  expect(targets(sample)).toEqual(["../a.md", "../parley-emit/README.md", "../x y.md", "../t.md", "../next-line.md"]);
  expect(targets("[w]: ../crlf.md\r\n[n]:\r\n  ../next.md\r\n")).toEqual(["../crlf.md", "../next.md"]);
});
