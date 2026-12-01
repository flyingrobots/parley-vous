// What a schema text states, and whether two state the same JSON value: rule (A) of spec §4.5.
// One module, used by the schema loader (scripts/check-examples.ts), scripts/schemas.test.ts and
// the release-eligibility checker (scripts/release-check.ts), so the three cannot come to read a
// released version differently.
//
// **Numbers are read exactly**, by `parseExact`, the writer's reading that conformance/numbers pins:
// an integer is a `number` inside the safe range and a `bigint` outside it, however it is spelt, and
// a decimal is a `number` only when the double's own serialisation states the same decimal. So one
// mathematical value always reads as one JavaScript value of one type, and two that a double would
// merge (2^53 and 2^53+1, 1e400 and 2e400) stay apart. A number that reading cannot hold (a decimal
// no double states, an underflow, an integer of more than 4,096 digits) is refused, never rounded.
// The repository tooling imports the writer's source for it, as AGENTS.md foresees for the doctor:
// one reading of a number, not a copy that could drift from it.
//
// **A member name repeated within one object is refused.** RFC 8259 §4 leaves the meaning of such a
// text to the parser, and `JSON.parse` and `parseExact` both keep the last value, so the scan for it
// is here.

import { UNREPRESENTABLE, parseExact } from "../packages/parley-vous/src/write/exact.ts";

/** A schema text read for comparison, or why it states no single value. */
export type SchemaRead =
  | { readonly ok: true; readonly value: unknown }
  /**
   * The text is JSON and states no single exact value. `at` holds the JSON Pointer of each place
   * that is why; `partial` is the value with `UNREPRESENTABLE` where a number could not be held and
   * the last value of a repeated name, for finding the pairs beside them and nothing else.
   */
  | { readonly ok: false; readonly problem: string; readonly at: readonly string[]; readonly partial: unknown };

const pointerToken = (name: string) => name.replace(/~/g, "~0").replace(/\//g, "~1");

/** The JSON Pointer of every place `UNREPRESENTABLE` stands in a partial value. */
function unrepresentableAt(value: unknown, at = ""): string[] {
  if (value === UNREPRESENTABLE) return [at];
  if (Array.isArray(value)) return value.flatMap((x, i) => unrepresentableAt(x, `${at}/${i}`));
  if (value !== null && typeof value === "object") return Object.entries(value).flatMap(([k, x]) => unrepresentableAt(x, `${at}/${pointerToken(k)}`));
  return [];
}

/**
 * The JSON Pointer of every member whose name an earlier member of the same object already has,
 * names compared after unescaping. `text` is already known to be JSON.
 */
function repeatedNames(text: string): string[] {
  const out: string[] = [];
  let i = 0;
  const space = () => { while (i < text.length && (text[i] === " " || text[i] === "\t" || text[i] === "\n" || text[i] === "\r")) i++; };
  const string = (): string => {
    const start = i++;
    while (text[i] !== '"') i += text[i] === "\\" ? 2 : 1;
    i++;
    return JSON.parse(text.slice(start, i)) as string;
  };
  const value = (at: string): void => {
    space();
    const c = text[i];
    if (c === "{") {
      i++; space();
      if (text[i] === "}") { i++; return; }
      const seen = new Set<string>();
      for (;;) {
        space();
        const name = string(), here = `${at}/${pointerToken(name)}`;
        if (seen.has(name)) out.push(here);
        seen.add(name);
        space(); i++; // :
        value(here);
        space();
        if (text[i++] === "}") return; // otherwise a comma
      }
    }
    if (c === "[") {
      i++; space();
      if (text[i] === "]") { i++; return; }
      for (let n = 0; ; n++) {
        value(`${at}/${n}`);
        space();
        if (text[i++] === "]") return;
      }
    }
    if (c === '"') { string(); return; }
    while (i < text.length && !",]} \t\n\r".includes(text[i] ?? "")) i++; // a number, true, false or null
  };
  value("");
  return out;
}

/** Read a schema text for comparison. Throws exactly when `JSON.parse` throws. */
export function readSchemaText(text: string): SchemaRead {
  const read = parseExact(text);
  let repeated: string[];
  try { repeated = repeatedNames(text); } catch {
    // Nesting deeper than the scan's stack: the text is JSON, and no schema nests so deep.
    return { ok: false, problem: "it nests too deeply to be checked for a repeated member name", at: [""], partial: read.ok ? read.value : read.partial };
  }
  const problems: string[] = [];
  if (!read.ok) problems.push(`it holds a number this repository cannot hold exactly (conformance/numbers): ${read.tokens.map((t) => (t.length > 80 ? `${t.slice(0, 64)}… (${t.length} characters)` : t)).join(", ")}`);
  if (repeated.length > 0) problems.push(`it repeats a member name within one object, so it states no single value (RFC 8259 §4), at ${repeated.join(", ")}`);
  if (problems.length === 0 && read.ok) return { ok: true, value: read.value };
  return { ok: false, problem: problems.join("; and "), at: [...(read.ok ? [] : unrepresentableAt(read.partial)), ...repeated], partial: read.ok ? read.value : read.partial };
}

/**
 * Whether two values read by `readSchemaText` are one JSON value, as JSON Schema 2020-12 defines
 * equality (core §4.2.2): objects equal member for member whatever their order, arrays equal item
 * for item in order, and scalars of one type and one value. A number is a `number` or a `bigint`
 * by its value alone, so `===` within one type is exact.
 */
export function sameJsonValue(a: unknown, b: unknown): boolean {
  if (Array.isArray(a) || Array.isArray(b)) {
    return Array.isArray(a) && Array.isArray(b) && a.length === b.length && a.every((x, i) => sameJsonValue(x, b[i]));
  }
  if (a !== null && b !== null && typeof a === "object" && typeof b === "object") {
    const ka = Object.keys(a), kb = Object.keys(b);
    return ka.length === kb.length && ka.every((k) => Object.hasOwn(b, k) && sameJsonValue((a as Record<string, unknown>)[k], (b as Record<string, unknown>)[k]));
  }
  return typeof a === typeof b && a === b;
}
