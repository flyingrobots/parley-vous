// Rule (A) of spec §4.5, held to an oracle written before the comparator: the numeric corpus in
// conformance/numbers/cases.jsonl, which states for each text whether its numbers can be held and
// the text an exact writer emits for its value. Two texts of one case state one value; adjacent
// integers that share a double are different values; an unrepresentable text is refused.
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { readSchemaText, sameJsonValue } from "./json-value.ts";

interface Case { id: string; text: string; outcome: "exact" | "unrepresentable"; emit?: string; tokens?: string[] }
const corpus: Case[] = readFileSync("conformance/numbers/cases.jsonl", "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l) as Case);
const byId = new Map(corpus.map((c) => [c.id, c]));
const caseText = (id: string): string => { const c = byId.get(id); if (!c) throw new Error(`no corpus case ${id}`); return c.text; };

/** The value a text states, or a failure naming the text: a refusal is never read as a value. */
function valueOf(text: string): unknown {
  const r = readSchemaText(text);
  if (!r.ok) throw new Error(`${text.slice(0, 80)} was refused: ${r.problem}`);
  return r.value;
}
const same = (a: string, b: string) => sameJsonValue(valueOf(a), valueOf(b));

describe("json-value: the numeric corpus (conformance/numbers)", () => {
  test("the corpus is the one its README describes: 39 exact and 11 unrepresentable cases", () => {
    expect([corpus.filter((c) => c.outcome === "exact").length, corpus.filter((c) => c.outcome === "unrepresentable").length]).toEqual([39, 11]);
  });

  const exact = corpus.filter((c) => c.outcome === "exact");
  test.each(exact.map((c) => [c.id, c] as const))("%s: the text and the text an exact writer emits state one value", (_id, c) => {
    expect(same(c.text, c.emit ?? "")).toBe(true);
  });

  // Adjacent integers beyond 2^53 share a double; each is its own value (corpus: "unsafe-adjacent").
  const neighbours: [string, string][] = [
    ["unsafe-first", "unsafe-adjacent"],
    ["unsafe-adjacent", "unsafe-adjacent-next"],
    ["uint64-max", "uint64-max-plus-one"],
    ["negative-unsafe-first", "negative-unsafe-adjacent"],
  ];
  test.each(neighbours)("%s and %s are different values", (a, b) => {
    expect(same(caseText(a), caseText(b))).toBe(false);
  });

  const unrepresentable = corpus.filter((c) => c.outcome === "unrepresentable");
  test.each(unrepresentable.map((c) => [c.id, c] as const))("%s is refused, naming each number it cannot hold", (_id, c) => {
    const r = readSchemaText(c.text);
    expect(r.ok).toBe(false);
    if (!r.ok) for (const t of c.tokens ?? []) expect(r.problem).toContain(t.length > 64 ? t.slice(0, 64) : t);
  });
});

describe("json-value: pairs with fixed verdicts", () => {
  // Each verdict is JSON Schema 2020-12's instance equality (core §4.2.2), decided by hand.
  const equal: [string, string, string][] = [
    ["an integer and its decimal spelling", "1", "1.0"],
    ["an integer and its exponent spelling", "1", "1e0"],
    ["a thousand two ways", "1e3", "1000"],
    ["zero and negative zero", "0", "-0"],
    ["members in another order", '{"a":1,"b":[1,2]}', '{"b":[1,2],"a":1}'],
    ["a member name written with a \\u escape", '{"\\u0061":1}', '{"a":1}'],
    ["a string written with a \\u escape", '"\\u006fbject"', '"object"'],
    ["an own __proto__ member", '{"__proto__":1}', '{"__proto__":1}'],
  ];
  test.each(equal)("one value: %s", (_name, a, b) => {
    expect(same(a, b)).toBe(true);
    expect(same(b, a)).toBe(true);
  });

  const different: [string, string, string][] = [
    ["2^53 and 2^53+1", "9007199254740992", "9007199254740993"],
    ["2^64-1 and 2^64", "18446744073709551615", "18446744073709551616"],
    ["1e400 and 2e400", "1e400", "2e400"],
    ["1e400 and null", "1e400", "null"],
    ["a number and the string of its digits", "1", '"1"'],
    ["true and 1", "true", "1"],
    ["an empty array and an empty object", "[]", "{}"],
    ["arrays of different lengths", "[1,2]", "[1]"],
    ["arrays in another order", "[1,2]", "[2,1]"],
    ["an object with a member more", '{"a":1,"b":2}', '{"a":1}'],
    ["an own __proto__ member and none", '{"__proto__":1}', "{}"],
    ["strings that differ only in case", '"Object"', '"object"'],
    ["a string in NFC and in NFD", '"\\u00e9"', '"e\\u0301"'],
  ];
  test.each(different)("two values: %s", (_name, a, b) => {
    expect(same(a, b)).toBe(false);
    expect(same(b, a)).toBe(false);
  });

  // RFC 8259 §4 leaves a repeated name's meaning to the parser, so the text states no one value.
  const repeated: [string, string, string][] = [
    ["at the top", '{"description":"evil","description":"ok"}', "/description"],
    ["nested", '{"properties":{"a":{"type":"string","type":"integer"}}}', "/properties/a/type"],
    ["written once with a \\u escape", '{"a":1,"\\u0061":2}', "/a"],
    ["inside an array", '[{"a":1},{"b":1,"b":1}]', "/1/b"],
  ];
  test.each(repeated)("a member name repeated in one object is refused: %s", (_name, text, pointer) => {
    const r = readSchemaText(text);
    expect(r.ok).toBe(false);
    if (!r.ok) expect(r.at).toContain(pointer);
  });

  test("the same name in two different objects is not a repetition", () => {
    expect(readSchemaText('{"a":{"a":1},"b":{"a":2}}').ok).toBe(true);
  });
});
