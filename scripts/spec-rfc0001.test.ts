// The specification states the rules RFC 0001 gives it (task T3a, flyingrobots/parley-vous#559).
// The sentences the owner approved are taken from their governing documents at test time and
// must appear in the specification unchanged, apart from the bold the specification puts on an
// RFC 2119 keyword. A §10 question is closed only by pointing at a heading that exists. No
// regular expression: sections are found by their heading lines.
import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, normalize } from "node:path";
import querySchema from "../schemas/parley-vous.query.schema.json";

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

  // Table 0a whole, row by row, with only the review marks (**[R1]**, **[U3]** and the like) removed.
  let unmarked = table(RFC_C10, "| Vocabulary |");
  for (const mark of ["R1", "U3", "U4", "U5"]) unmarked = unmarked.replaceAll(` **[${mark}]**`, "");
  expect(unmarked.includes("**[")).toBe(false);
  const rfcRows = unmarked.split("\n");
  expect(rfcRows.length).toBe(15);
  expect(table(SPEC_1_2A, "| Vocabulary |").split("\n")).toEqual(rfcRows);
});

test("§1.2a states the three obligations the Law is read as, and that unknown is a claim", () => {
  const lines = SPEC_1_2A.split("\n");
  for (const heading of ["- **Non-amplification.** ", "- **Non-substitution.** ", "- **Conservation of material limitations.** "]) {
    expect([heading, lines.some((line) => line.startsWith(heading))]).toEqual([heading, true]);
  }
  expect(SPEC_1_2A).toContain("Unknown is a claim, too.");
});

test("§1.3 states C7's rule for `seq` and `t` and no longer lets `t` order runs", () => {
  const text = plain(SPEC_1_3);
  expect(text).not.toContain("ordering across runs MAY use `t`");
  expect(text).toContain("`seq` orders the records within a run; it does not necessarily order the real-world times of the effects they describe. Ordering within a run MUST use `seq`.");
  // The normative sentence whole, with its bold keywords, so that flipping MUST NOT to MUST fails.
  expect(SPEC_1_3).toContain("`t` records the writer's clock. Across runs, `t` **MAY** define a named display order or a writer-reported temporal window, and it **MUST NOT** be taken to establish happens-before or data dependence between runs");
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
  for (const name of ["### 2.3", "### 5.3", "### 5.4"]) {
    // Here "replay" appears only to say reuse is not it: in the sentence, and in RFC 0001 C6's anchor.
    const remainder = section(SPEC, name, ["### ", "## "]).toLowerCase().replaceAll("it is not replay", "").replaceAll("reuse-is-not-replay", "");
    expect([name, remainder.includes("replay")]).toEqual([name, false]);
  }
  // The cross-references elsewhere that name the §2.3 operation, as this revision renamed them.
  const text = plain(SPEC);
  for (const reference of [
    "is what buys reuse and change detection",
    "which is why §2.3 and §5.3 forbid reusing a result from a redacted receipt",
    "and that it is eligible for reuse (§2.3, §5.3)",
    "so this one flag is the aggregate a reuse decision (§2.3) reads",
    "treat the bundle as unavailable for reuse (§2.3)",
    "or may have reached it in part, so a reuse decision has one place to look",
  ]) expect(text).toContain(reference);
});

test("§5.3 limits equivalence across secret values to a computed invocation identity", () => {
  const secretReuse = section(SPEC, "### 5.3", ["### ", "## "]).split("\n")
    .find((line) => line.startsWith("- A reader **MUST NOT** reuse a result from, or serve a cached answer for"));
  expect(secretReuse).toBeDefined();
  expect(secretReuse).not.toContain("identical receipts");
  expect(secretReuse).toContain("when both compute an `inv`");
});

test("each paragraph or list item this revision edited is on one source line", () => {
  const lines = SPEC.split("\n");
  const oneLine = (start: string, end: string): boolean => lines.some((line) => line.includes(start) && line.includes(end));
  const edited: [string, string][] = [
    ["Knowing they *were* the same question is what buys reuse", "Collapsing the two identifiers loses one or the other."],
    ["`inv` **MUST NOT** incorporate the value of any declared secret", "forbid reusing a result from a redacted receipt."],
    ["A run opens with one line and closes with one line.", "None implies another."],
    ["- `redacted` is `true` when a receipt head that carries `redacted`", "the receipt is to be read as redacted."],
    ["- A reader that finds a sidecar missing", "unavailable for reuse (§2.3)."],
    ["- A reader **MUST NOT** reuse a result from, or serve a cached answer for", "and their answers may differ."],
    ["`in` is the `seq` of the affected record", "so a reuse decision has one place to look."],
    ["A reader **MUST** ignore a final line that is not newline-terminated", "termination alone is none of those."],
  ];
  for (const [start, end] of edited) expect([start, oneLine(start, end)]).toEqual([start, true]);
});

test("§9 names asker, principal, view, budget, authority, evidence and scope apart", () => {
  const rows = firstCells(table(SPEC_9, "| Coordinate |"));
  expect(rows).toEqual(["**Asker**", "**Principal**", "**View**", "**Budget**", "**Authority**", "**Evidence**", "**Scope**"]);
});

test("§9 illustrates a view with a token from the query schema", () => {
  const example = SPEC_9.split("\n").find((line) => line.startsWith("- The view **shapes the result**"));
  const token = example?.split("`")[1];
  expect(token).toBeDefined();
  expect(querySchema.properties.view.enum).toContain(token ?? "");
});

test("§9 makes no same-answer promise from asker, view, budget and window alone", () => {
  // Authority, disclosure and the evidence held change an answer, and so do the records a drill-down asks for.
  expect(SPEC_9).not.toContain("get the same answer");
  expect(SPEC_9).not.toContain("two askers requesting the same view");
});

test("§9 says what an excluded count counts, and never counts a withheld run's records", () => {
  const bullets = SPEC_9.split("\n").filter((line) => line.startsWith("- "));
  const reports = bullets.find((line) => line.startsWith("- A result reports what it excluded"));
  const overFiltering = bullets.find((line) => line.startsWith("- **Over-filtering.**"));
  for (const bullet of [reports, overFiltering]) {
    expect(bullet).toBeDefined();
    expect(bullet).toContain("records the reader loaded and examined");
    expect(bullet).toContain("does not name");
    expect(bullet).toContain("other than those of a withheld run");
  }
});

test("§9 leaves the disposition of an unloaded unit to contracts Tables 3 and 3d, and a withheld unit only its marker", () => {
  // A drill-down for a missing (run, seq) of a withheld run makes no loss entry (contracts Table 3d, row 3).
  expect(SPEC_9).not.toContain("did not load is reported as a loss");
  const reports = SPEC_9.split("\n").find((line) => line.startsWith("- A result reports what it excluded")) ?? "";
  expect(reports).toContain("contracts Table 3");
  expect(reports).toContain("a unit of a withheld run has no loss entry of its own");
  expect(reports).toContain("represented only by the fixed marker");
});

test("§9's scope is the window on a digest read and the records asked for on a drill-down", () => {
  const scope = table(SPEC_9, "| Coordinate |").split("\n").find((row) => row.startsWith("| **Scope** |")) ?? "";
  expect(scope).toContain("on a read that answers with a digest, the window on its stated axis");
  expect(scope).toContain("on a drill-down, the records asked for by `(run, seq)`");
  expect(scope).toContain("the window is still recorded and selects nothing");
  expect(scope).toContain("what the reader examined within that scope");
});

test("§9 never says the task id is inferred", () => {
  // The caller's task id is supplied and never inferred (flyingrobots/parley#61; the query schema's asker.task).
  expect(SPEC_9).not.toContain("current task id");
  const asker = table(SPEC_9, "| Coordinate |").split("\n").find((row) => row.startsWith("| **Asker** |")) ?? "";
  expect(asker).toContain("the task id when the caller states it");
});

test("§9 says a lens names the window or the records a drill-down asked for", () => {
  const lens = SPEC_9.split("\n").find((line) => line.startsWith("- A result carries its own lens")) ?? "";
  expect(lens).toContain("the window or the records asked for");
});

test("§9 keeps the related-work note informative and links to the source comparison", () => {
  const note = quotes(SPEC_9).join("\n");
  const target = "../docs/topics/related-work/observer-geometry.md";
  expect(note).toContain("This section remains informative.");
  expect(note).toContain(`](${target})`);
  expect(existsSync(join(dirname(SPEC_PATH), target))).toBe(true);
  expect(note).not.toContain("under correction");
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

test("§10 question 3 links to the contract that separates the asker and principal", () => {
  const question = SPEC_10.split("\n").find((line) => line.startsWith("3. ")) ?? "";
  expect(links(question)).toContain("../docs/rfc/0001-contracts.md#parley-vousquery");
  expect(links(question)).not.toContain("../docs/topics/reader/README.md#three-fields-not-two");
});

test("the anchor helper follows GitHub's rule on the headings these references use", () => {
  expect(slug("C11. A projection is a derived artifact, not original history")).toBe("c11-a-projection-is-a-derived-artifact-not-original-history");
  expect(slug("Three fields, not two")).toBe("three-fields-not-two");
  expect(slug("`parley-vous.lens`")).toBe("parley-vouslens");
  expect(slug("9. Reading history is an act (informative)")).toBe("9-reading-history-is-an-act-informative");
});
