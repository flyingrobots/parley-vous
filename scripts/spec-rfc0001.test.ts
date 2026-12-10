// The specification states the rules RFC 0001 gives it (task T3a, flyingrobots/parley-vous#559).
// The sentences the owner approved are taken from their governing documents at test time and
// must appear in the specification unchanged, apart from the bold the specification puts on an
// RFC 2119 keyword. A §10 question is closed only by pointing at a heading that exists. No
// regular expression: sections are found by their heading lines.
import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, normalize } from "node:path";

const ROOT = join(import.meta.dir, "..");
const SPEC_PATH = join(ROOT, "spec", "parley-vous-v0.3.md");
const RFC_PATH = join(ROOT, "docs", "rfc", "0001-observer-geometry-compatibility-and-evidence-semantics.md");
const CONTRACTS_PATH = join(ROOT, "docs", "rfc", "0001-contracts.md");

const read = (path: string): string => readFileSync(path, "utf8").replaceAll("\r\n", "\n");
const SPEC = read(SPEC_PATH);
const RFC = read(RFC_PATH);
const CONTRACTS = read(CONTRACTS_PATH);

/** Bold is the specification's mark on a normative keyword; it is not part of the wording. */
const plain = (text: string): string => text.replaceAll("**", "");

/** The text from the line that starts with `start` up to the next line that starts with one of `ends`. */
function section(text: string, start: string, ends: string[]): string {
  const lines = text.split("\n");
  const from = lines.findIndex((line) => line.startsWith(start));
  if (from === -1) throw new Error(`no line starts with ${JSON.stringify(start)}`);
  let to = lines.length;
  for (let i = from + 1; i < lines.length; i++) {
    if (ends.some((end) => (lines[i] ?? "").startsWith(end))) { to = i; break; }
  }
  return lines.slice(from, to).join("\n");
}

/** The block quotes of `text`, each as one string with its `> ` markers removed. */
function quotes(text: string): string[] {
  const found: string[] = [];
  let current: string[] = [];
  for (const line of text.split("\n")) {
    if (line.startsWith(">")) { current.push(line.slice(1).trim()); continue; }
    if (current.length > 0) { found.push(current.filter((part) => part !== "").join(" ")); current = []; }
  }
  if (current.length > 0) found.push(current.filter((part) => part !== "").join(" "));
  return found;
}

/** The contiguous table that starts with the line starting with `header`. */
function table(text: string, header: string): string {
  const lines = text.split("\n");
  const from = lines.findIndex((line) => line.startsWith(header));
  if (from === -1) throw new Error(`no table starts with ${JSON.stringify(header)}`);
  let to = from;
  while (to < lines.length && (lines[to] ?? "").startsWith("|")) to++;
  return lines.slice(from, to).join("\n");
}

/** Table rows (lines starting with `|`) after the header and its delimiter, first cell trimmed. */
function firstCells(table: string): string[] {
  const rows = table.split("\n").filter((line) => line.startsWith("|"));
  return rows.slice(2).map((row) => (row.split("|")[1] ?? "").trim());
}

/** GitHub's heading anchor: lower case, punctuation dropped, spaces to hyphens. */
function slug(heading: string): string {
  let out = "";
  for (const ch of heading.trim().toLowerCase()) {
    if (ch === " ") out += "-";
    else if (ch === "-" || ch === "_" || /* letters and digits of any script */ ch.toUpperCase() !== ch.toLowerCase() || (ch >= "0" && ch <= "9")) out += ch;
  }
  return out;
}

function anchors(markdown: string): Set<string> {
  const found = new Set<string>();
  let fenced = false;
  for (const line of markdown.split("\n")) {
    if (line.startsWith("```")) { fenced = !fenced; continue; }
    if (fenced || !line.startsWith("#")) continue;
    const text = line.slice(line.indexOf(" ") + 1);
    found.add(slug(text));
  }
  return found;
}

/** The destinations of inline links `[text](destination)` in `text`. */
function links(text: string): string[] {
  const found: string[] = [];
  let at = text.indexOf("](");
  while (at !== -1) {
    const end = text.indexOf(")", at);
    if (end === -1) break;
    found.push(text.slice(at + 2, end));
    at = text.indexOf("](", end);
  }
  return found;
}

const SPEC_1_2A = section(SPEC, "### 1.2a", ["### ", "## "]);
const SPEC_1_3 = section(SPEC, "### 1.3", ["### ", "## "]);
const SPEC_3_3 = section(SPEC, "### 3.3", ["### ", "## "]);
const SPEC_9 = section(SPEC, "## 9.", ["## 10."]);
const SPEC_10 = section(SPEC, "## 10.", []);
const RFC_C10 = section(RFC, "### C10.", ["### C11."]);

test("§1.2a holds the Law and the substitution rule as RFC 0001 C10 adopts them", () => {
  const adopted = quotes(RFC_C10);
  const law = adopted.find((quote) => quote.startsWith("A Parley-vous component MUST NOT assert"));
  const substitution = adopted.find((quote) => quote.startsWith("A component MUST NOT substitute"));
  expect(law).toBeDefined();
  expect(substitution).toBeDefined();
  const stated = plain(quotes(SPEC_1_2A).join("\n"));
  expect(stated).toContain(law ?? "");
  expect(stated).toContain(substitution ?? "");
});

test("§1.2a holds Table 0b's substitutions and a row for every vocabulary of Table 0a", () => {
  const tableB = section(RFC_C10, "| Available evidence |", ["_Table 0b."]);
  const rowsB = tableB.split("\n").filter((line) => line.startsWith("|")).slice(2);
  expect(rowsB.length).toBe(5);
  for (const row of rowsB) expect(SPEC_1_2A).toContain(row);

  const tableA = section(RFC_C10, "| Vocabulary |", ["_Table 0a"]);
  const vocabularies = firstCells(tableA).map((cell) => plain(cell).replaceAll("[R1]", "").trim());
  expect(vocabularies.length).toBe(13);
  const specRows = firstCells(table(SPEC_1_2A, "| Vocabulary |")).map(plain);
  expect(specRows).toEqual(vocabularies);
});

test("§1.3 states C7's rule for `seq` and `t` and no longer lets `t` order runs", () => {
  const text = plain(SPEC_1_3);
  expect(text).not.toContain("ordering across runs MAY use `t`");
  expect(text).toContain("`seq` orders the records within a run");
  expect(text).toContain("`t` records the writer's clock");
  expect(text).toContain("named display order or a writer-reported temporal window");
  expect(text).toContain("happens-before");
  expect(text).toContain("data dependence");
});

test("§3.3 holds the two sentences the owner approved after contracts Table 3c, unchanged", () => {
  const afterTable3c = CONTRACTS.slice(CONTRACTS.indexOf("_Table 3c."));
  // The contracts file quotes the approved text as one block quote of two paragraphs.
  const [first, second] = afterTable3c
    .split("\n")
    .filter((line) => line.startsWith("> ") && line.length > 2)
    .map((line) => line.slice(2))
    .slice(0, 2);
  expect(first?.startsWith("A capture that does not contain an `end` record")).toBe(true);
  expect(second?.endsWith("It is not evidence that the process terminated, or of which effects occurred.")).toBe(true);
  const text = plain(SPEC_3_3);
  expect(text).toContain(first ?? "<missing>");
  expect(text).toContain(second ?? "<missing>");
  expect(text).not.toContain("the reader knows the run did not finalise, and nothing more");
});

test("the specification calls the cached-answer operation reuse, and says replay only to say it is not that", () => {
  for (const name of ["### 2.3", "### 5.3", "### 5.4"]) {
    expect(plain(section(SPEC, name, ["### ", "## "])).toLowerCase()).toContain("reuse");
  }
  const lowered = SPEC.toLowerCase();
  // The sentence that says reuse is not replay, and the anchor of RFC 0001 C6's heading, which says the same.
  const remainder = lowered.replaceAll("it is not replay", "").replaceAll("reuse-is-not-replay", "");
  expect(remainder).not.toContain("replay");
});

test("§9 names asker, principal, view, budget, authority, evidence and scope apart", () => {
  const rows = firstCells(table(SPEC_9, "| Coordinate |"));
  expect(rows).toEqual(["**Asker**", "**Principal**", "**View**", "**Budget**", "**Authority**", "**Evidence**", "**Scope**"]);
});

test("§10 questions 3 and 4 are closed, each pointing at a heading that exists", () => {
  const items = SPEC_10.split("\n");
  for (const number of ["3.", "4."]) {
    const at = items.findIndex((line) => line.startsWith(`${number} `));
    expect(at).toBeGreaterThan(-1);
    const item = items[at] ?? "";
    expect(item.startsWith(`${number} **Closed.**`)).toBe(true);
    const targets = links(item).filter((target) => !target.includes("://"));
    expect(targets.length).toBeGreaterThan(0);
    for (const target of targets) {
      const [path, anchor] = target.split("#");
      const file = path === "" ? SPEC_PATH : normalize(join(dirname(SPEC_PATH), path ?? ""));
      expect(existsSync(file)).toBe(true);
      expect(anchor).toBeDefined();
      expect(anchors(read(file)).has(anchor ?? "")).toBe(true);
    }
  }
});

test("the anchor helper follows GitHub's rule on the headings these references use", () => {
  expect(slug("C11. A projection is a derived artifact, not original history")).toBe("c11-a-projection-is-a-derived-artifact-not-original-history");
  expect(slug("Three fields, not two")).toBe("three-fields-not-two");
  expect(slug("`parley-vous.lens`")).toBe("parley-vouslens");
  expect(slug("9. Reading history is an act (informative)")).toBe("9-reading-history-is-an-act-informative");
});
