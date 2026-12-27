// Checks the npm package README onboarding contract (flyingrobots/parley-vous#684):
// 1. All six §3 sections appear in order.
// 2. Zero relative `../` links remain; every link is a canonical https:// URL (or in-page `#anchor`)
//    matching the repository URL in packages/parley-vous/package.json.
// 3. The extracted First Result code block imports from `parley-vous/write` (with a negative-control
//    test verifying that a broken import fails the check).
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const README_PATH = join(import.meta.dir, "..", "packages", "parley-vous", "README.md");
const PKG_PATH = join(import.meta.dir, "..", "packages", "parley-vous", "package.json");

const REQUIRED_SECTIONS = [
  "## Purpose and when to choose something else",
  "## Prerequisites",
  "## Installation",
  "## First result",
  "## Everyday use and failure recovery",
  "## Where to go next",
] as const;

function repoBaseUrl(): string {
  const pkg = JSON.parse(readFileSync(PKG_PATH, "utf8")) as { repository?: { url?: string } };
  const raw = pkg.repository?.url ?? "";
  return raw.replace(/^git\+/, "").replace(/\.git$/, "");
}

function linkTargets(markdown: string): string[] {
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
    let rest = text.slice(close + 2).trimStart();
    if (rest === "" && i + 1 < lines.length) rest = (lines[i + 1] ?? "").trimStart();
    let destination = "";
    if (rest.startsWith("<")) destination = rest.slice(1, rest.indexOf(">"));
    else for (const ch of rest) { if (ch === " " || ch === "\t") break; destination += ch; }
    if (destination !== "") found.push(destination);
  }
  return found;
}

function extractFirstResultTs(markdown: string): string {
  const sectionStart = markdown.indexOf("## First result");
  if (sectionStart === -1) throw new Error("Missing '## First result' section");
  const fenceStart = markdown.indexOf("```ts\n", sectionStart);
  if (fenceStart === -1) throw new Error("Missing ```ts code block in '## First result'");
  const bodyStart = fenceStart + "```ts\n".length;
  const fenceEnd = markdown.indexOf("\n```", bodyStart);
  if (fenceEnd === -1) throw new Error("Unterminated ```ts code block in '## First result'");
  return markdown.slice(bodyStart, fenceEnd);
}

function checkFirstResultImport(code: string): string[] {
  const errors: string[] = [];
  if (!code.includes('from "parley-vous/write"')) {
    errors.push('First result snippet must import from "parley-vous/write"');
  }
  if (!code.includes("defineTool") || !code.includes("main(")) {
    errors.push("First result snippet must use defineTool and main()");
  }
  return errors;
}

function checkSectionOrder(markdown: string): string[] {
  const errors: string[] = [];
  let cursor = -1;
  for (const heading of REQUIRED_SECTIONS) {
    const idx = markdown.indexOf(heading);
    if (idx === -1) {
      errors.push(`Missing required section: ${heading}`);
      continue;
    }
    if (idx < cursor) errors.push(`Section out of order: ${heading}`);
    cursor = idx;
  }
  return errors;
}

function checkCanonicalLinks(markdown: string, baseUrl: string): string[] {
  const errors: string[] = [];
  for (const target of linkTargets(markdown)) {
    if (target.startsWith("#")) continue;
    if (target.startsWith("../") || target.startsWith("./") || !target.startsWith("https://")) {
      errors.push(`Non-canonical or relative link: ${target}`);
      continue;
    }
    if (!target.startsWith(`${baseUrl}/blob/`)) {
      errors.push(`Link does not match repository URL (${baseUrl}): ${target}`);
    }
  }
  return errors;
}

test("packages/parley-vous/README.md has all six §3 sections in order", () => {
  const markdown = readFileSync(README_PATH, "utf8");
  expect(checkSectionOrder(markdown)).toEqual([]);
});

test("packages/parley-vous/README.md has zero relative links and only canonical GitHub URLs", () => {
  const markdown = readFileSync(README_PATH, "utf8");
  const baseUrl = repoBaseUrl();
  expect(baseUrl).toBe("https://github.com/flyingrobots/parley-vous");
  expect(checkCanonicalLinks(markdown, baseUrl)).toEqual([]);
});

test("packages/parley-vous/README.md first-result snippet imports parley-vous/write", () => {
  const markdown = readFileSync(README_PATH, "utf8");
  const code = extractFirstResultTs(markdown);
  expect(checkFirstResultImport(code)).toEqual([]);
});

test("negative control: broken import or relative link fails the README check", () => {
  const markdown = readFileSync(README_PATH, "utf8");
  const brokenImport = extractFirstResultTs(markdown).replace('from "parley-vous/write"', 'from "parley-vous/nonexistent"');
  expect(checkFirstResultImport(brokenImport).length).toBeGreaterThan(0);

  const baseUrl = repoBaseUrl();
  expect(checkCanonicalLinks("See [spec](../../spec/parley-vous-v0.3.md).", baseUrl).length).toBeGreaterThan(0);
  expect(checkSectionOrder("## Installation\n## Prerequisites").length).toBeGreaterThan(0);
});
