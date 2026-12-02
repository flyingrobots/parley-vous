// The vectors for the ignore-file rule (spec 5.2): which `.parley-vous/.gitignore` contents are the
// writer's to use and which are a user's file that sends the receipt to the state directory.
//
// `conformance/ignore/negations.jsonl`: one `.gitignore` line and whether it is a negation that can
//   match the directory `receipts`, or that the writer cannot evaluate and so must treat as one
//   that does (`matches`).
// `conformance/ignore/contents.jsonl`: a whole file and what the writer does with it: `use` it, or
//   `relocate` the receipt, with the `reason`.
//
// The verdicts are the TypeScript writer's (`negationReachesReceipts`, packages/parley-vous), which
// the Python writer is held to line for line (its PY-12f), and the contents are the reviewed ones
// of the TypeScript writer's tests (PE-6e, PE-6f), where real git is the oracle. This file derives
// them; `bun run scripts/ignore-vectors.ts --write` writes them and scripts/ignore-vectors.test.ts
// fails when they are stale. The Rust core's writer reads the same files.
import { writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { negationReachesReceipts } from "../packages/parley-vous/src/write/location.ts";

const ROOT = resolve(import.meta.dir, "..");
export const NEGATIONS = "conformance/ignore/negations.jsonl";
export const CONTENTS = "conformance/ignore/contents.jsonl";

const TARGET = "receipts";
const classes = (c: string): string[] => {
  const up = c.toUpperCase(), before = String.fromCharCode(c.charCodeAt(0) - 2), after = String.fromCharCode(c.charCodeAt(0) + 2);
  return [
    `[${c}]`, `[${up}]`, `[^x]`, `[!x]`, `[^${c}]`, `[!${c}]`, `[]${c}]`, `[^]]`, `[!]]`, `[]]`, `[${before}-${after}]`, `[${after}-${before}]`,
    `[${c}-]`, `[-${c}]`, `[a-${before}-${c}]`, `[!-${c}]`, `[^-]`, `[]-a]`, `[--${after}]`, `[%-${after}]`, `[[:alpha:]]`, `[^[:digit:]]`, `[[:lower:]_]`,
    `[_[:lower:]]`, `[[=${c}=]]`, `[[.${c}.]]`, `[[]`, `[[${c}]`, `[${c}[]`, `[]`, `[^]`, `[!]`, `[`, `]`, `[${c}`, `[^${c}`, `[\\${c}]`, `[${c}\u0000]`, `?`, `*`, `**`, `{${c}}`, `\u017f`, `\u212a`, `\t`, " ",
  ];
};

/** About 170 generated lines: each bracket form at three positions of `receipts`, wildcards, slashes, NUL bytes, non-ASCII letters. */
export function negationLines(): string[] {
  const lines: string[] = [];
  for (const at of [0, 3, TARGET.length - 1]) for (const k of classes(TARGET[at]!)) lines.push(`!${TARGET.slice(0, at)}${k}${TARGET.slice(at + 1)}`);
  lines.push("!receipts", "!receipts/", "!/receipts", "!**/receipts", "!**/receipts/**", "!a/receipts", "!receipts ", "! receipts", "!Receipts", "!RECEIPTS", "!r*", "!*s", "!r*s", "!r**s", "!????????", "!?????????", "!???????", "!", "!!receipts", "receipts", "#!receipts", "\\!receipts", "!receipts\u0000", "!receipts\u0000x", "!rece\u0000ipts", "\u0000!receipts", "!keep", "!*.jsonl", "!receipts\r", "!receipt", "!receiptss", "!keep/", "!keep//", "!/keep/", "!receipts//");
  return [...new Set(lines)];
}

const F = "!*.jsonl\n";
/** Contents the writer cannot evaluate exactly, or that match: the receipt must leave the repository. */
const RELOCATED: Record<string, string> = {
  "a POSIX class at the start": `*\n![[:alpha:]]eceipts\n${F}`,
  "a POSIX class in the middle": `*\n!r[[:lower:]]ceipts\n${F}`,
  "a POSIX class beside a literal": `*\n!r[[:alnum:]_]ceipts\n${F}`,
  "a negated POSIX class": `*\n!r[^[:digit:]]ceipts\n${F}`,
  "a NUL byte after the pattern": `*\n!receipts\u0000\n${F}`,
  "an equivalence class": `*\n!r[[=e=]]ceipts\n${F}`,
  "a collating symbol": `*\n!r[[.e.]]ceipts\n${F}`,
  "an unterminated bracket": `*\n![receipts\n${F}`,
  "a negated class whose first member is ]": `*\n![^]]eceipts\n${F}`,
  "the same with !": `*\n![!]]eceipts\n${F}`,
  "a class whose first member is ]": `*\n![]r]eceipts\n${F}`,
  "a range": `*\n!r[a-f]ceipts\n${F}`,
  "a range then a literal dash": `*\n!r[a-e-g]ceipts\n${F}`,
  "a negated class": `*\n!r[!x]ceipts\n${F}`,
  "upper case": `*\n!RECEIPTS\n${F}`,
  "a long s": `*\n!receipt\u017f\n${F}`,
  "a Kelvin sign": `*\n!recei\u212ats\n${F}`,
  "a tab after the pattern": `*\n!receipts\t\n${F}`,
  "CRLF line endings": `*\r\n!receipts\r\n!*.jsonl\r\n`,
  "no final newline": `*\n!receipts\n!*.jsonl`,
  "a matching negation ending in CR with no newline": "*\n!receipts\r",
  "the directory re-included": "*\n!receipts/\n!receipts/**\n",
  "a prefix pattern": "*\n!rec*\n",
  "every directory re-included": "*\n!*/\n",
  "any depth": "*\n!**/receipts\n",
  "everything below": "*\n!receipts/**\n",
  "upper case with slashes": "*\n!/Receipts/\n",
  "a one-member class": "*\n!r[e]ceipts\n",
};
/** Controls the writer evaluates exactly and that cannot match `receipts`: the receipt stays. */
const KEPT: Record<string, string> = {
  "* alone": "*\n",
  "the files re-included, the directory not": `*\n${F}`,
  "another name": `*\n!keep\n${F}`,
  "a reversed range": `*\n!r[f-a]ceipts\n${F}`,
  "a class without the letter": `*\n!r[abc]ceipts\n${F}`,
  "a negated class holding the letter": `*\n!r[!e]ceipts\n${F}`,
  "braces, which git reads literally": `*\n!{receipts}\n${F}`,
  "a comment": `*\n#!receipts\n${F}`,
  "an escaped bang": `*\n\\!receipts\n${F}`,
  "a negation of another name": "*\n!keep\n",
  "a commented negation": "*\n# !receipts/\n",
  "a last line * ending in CR with no newline": "*\r",
  "a negation of another name ending in CR with no newline": "*\n!keep\r",
  "a negation of another name with a trailing slash": "*\n!keep/\n",
};
/** A file with no line consisting of `*` is a user's file whatever else it holds. */
const NO_STAR: Record<string, string> = {
  "an empty file": "",
  "a comment only": "# nothing\n",
  "a star with other text": "*.log\n",
  "a star with trailing space": "* \n",
  "a star in a longer line": "**\n",
};

export type Verdict = { verdict: "use" } | { verdict: "relocate"; reason: "no-star" | "negation" };

/** What the TypeScript writer does with a file: the hygiene rule of location.ts, on content alone. */
export function contentVerdict(text: string): Verdict {
  // A line ends at a newline; a CR before it, or at the end of the file, is not part of the line.
  const lines = text.split("\n").map((l) => (l.endsWith("\r") ? l.slice(0, -1) : l));
  if (!lines.includes("*")) return { verdict: "relocate", reason: "no-star" };
  return lines.some(negationReachesReceipts) ? { verdict: "relocate", reason: "negation" } : { verdict: "use" };
}

const jsonl = (rows: unknown[]): string => rows.map((r) => JSON.stringify(r)).join("\n") + "\n";

export function negationsFile(): string {
  return jsonl(negationLines().map((line, i) => ({ name: `line-${String(i).padStart(3, "0")}`, line, matches: negationReachesReceipts(line) })));
}

export function contentsFile(): string {
  const rows = [
    ...Object.entries(RELOCATED).map(([name, content]) => ({ name, content, ...contentVerdict(content) })),
    ...Object.entries(KEPT).map(([name, content]) => ({ name, content, ...contentVerdict(content) })),
    ...Object.entries(NO_STAR).map(([name, content]) => ({ name, content, ...contentVerdict(content) })),
  ];
  return jsonl(rows);
}

if (import.meta.main) {
  if (process.argv.includes("--write")) {
    writeFileSync(join(ROOT, NEGATIONS), negationsFile());
    writeFileSync(join(ROOT, CONTENTS), contentsFile());
  } else process.stdout.write(negationsFile() + contentsFile());
}
