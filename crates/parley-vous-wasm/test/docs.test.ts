// docs/ARCHITECTURE.md's Table 1f (return-area layouts) and Table 1g (integer codes), held to the
// WIT (flyingrobots/parley-vous#249). The layouts are computed here from
// `wasm-tools component wit wit/ --json` by the canonical ABI's size, alignment and discriminant
// rules, and the codes are the cases' positions; a table that disagrees, or a WIT change the
// tables do not follow, fails. The core signatures of Tables 1d and 1e are checked against the
// module by the Python test, whose runtime reports them.
//
// Runs only when PARLEY_VOUS_WIT_JSON names that JSON: the cargo job in CI writes it.

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";

const witJson = process.env.PARLEY_VOUS_WIT_JSON;
const architecture = new URL("../../../docs/ARCHITECTURE.md", import.meta.url);

type TypeRef = string | number;
type WitType = { name: string | null; kind: Record<string, unknown> };
type Resolve = {
  types: WitType[];
  interfaces: { name: string | null; types: Record<string, number>; functions: Record<string, { result?: TypeRef | null }> }[];
};
type Layout = { size: number; align: number; leaves: [string, number][] };

const PRIMITIVES: Record<string, number> = { bool: 1, u8: 1, s8: 1, u16: 2, s16: 2, u32: 4, s32: 4, f32: 4, char: 4, u64: 8, s64: 8, f64: 8 };

const alignTo = (n: number, align: number): number => Math.ceil(n / align) * align;
const join = (prefix: string, leaf: string): string => (prefix && leaf ? `${prefix}.${leaf}` : prefix || leaf);
const prefixed = (prefix: string, leaves: [string, number][], offset: number): [string, number][] =>
  leaves.map(([path, at]) => [join(prefix, path), at + offset]);

/** Table rows under the header that starts with `header`, each cell as written. */
function rawRows(header: string): string[][] {
  const lines = readFileSync(architecture, "utf8").split("\n");
  const start = lines.findIndex((line) => line.startsWith(header));
  if (start < 0) throw new Error(`docs/ARCHITECTURE.md has no table headed "${header}"`);
  const rows: string[][] = [];
  for (const line of lines.slice(start + 2)) {
    if (!line.startsWith("|")) break;
    rows.push(line.split("|").slice(1, -1).map((cell) => cell.trim()));
  }
  return rows;
}

if (witJson === undefined) {
  test.skip("docs tables against the WIT: PARLEY_VOUS_WIT_JSON is not set", () => {});
} else {
  const resolve: Resolve = JSON.parse(readFileSync(witJson, "utf8"));
  const typesInterface = resolve.interfaces.find((i) => i.name === "types");
  if (typesInterface === undefined) throw new Error("the WIT has no `types` interface");
  const named = (name: string): number => {
    const index = typesInterface.types[name];
    if (index === undefined) throw new Error(`the WIT's types interface has no ${name}`);
    return index;
  };

  function layoutOf(ref: TypeRef): Layout {
    if (typeof ref === "string") {
      if (ref === "string") return { size: 8, align: 4, leaves: [["ptr", 0], ["len", 4]] };
      const size = PRIMITIVES[ref];
      if (size === undefined) throw new Error(`no layout for ${ref}`);
      return { size, align: size, leaves: [["", 0]] };
    }
    const type = resolve.types[ref];
    if (type === undefined) throw new Error(`no type ${ref}`);
    const [kind, body] = Object.entries(type.kind)[0] ?? [];
    const b = body as Record<string, unknown>; // checked: the shape is wasm-tools' resolve JSON, read per kind below
    switch (kind) {
      case "type":
        return layoutOf(body as TypeRef);
      case "list":
        return { size: 8, align: 4, leaves: [["ptr", 0], ["len", 4]] };
      case "enum": {
        const n = (b.cases as unknown[]).length;
        const size = n <= 256 ? 1 : n <= 65536 ? 2 : 4;
        return { size, align: size, leaves: [["", 0]] };
      }
      case "record": {
        let offset = 0;
        let align = 1;
        const leaves: [string, number][] = [];
        for (const field of b.fields as { name: string; type: TypeRef }[]) {
          const l = layoutOf(field.type);
          offset = alignTo(offset, l.align);
          leaves.push(...prefixed(field.name, l.leaves, offset));
          offset += l.size;
          align = Math.max(align, l.align);
        }
        return { size: alignTo(offset, align), align, leaves };
      }
      case "variant":
        return variantOf((b.cases as { name: string; type: TypeRef | null }[]).map((c) => [c.name, c.type === null ? null : layoutOf(c.type)]));
      case "option":
        return variantOf([["none", null], ["some", layoutOf(body as TypeRef)]]);
      case "result": {
        const ok = (b.ok ?? null) as TypeRef | null;
        const err = (b.err ?? null) as TypeRef | null;
        return variantOf([["ok", ok === null ? null : layoutOf(ok)], ["err", err === null ? null : layoutOf(err)]]);
      }
      default:
        throw new Error(`no layout for a ${kind}`);
    }
  }

  /** The WIT text of a type as Table 1f writes it. */
  function textOf(ref: TypeRef | null): string {
    if (ref === null) return "_";
    if (typeof ref === "string") return ref;
    const type = resolve.types[ref];
    if (type === undefined) throw new Error(`no type ${ref}`);
    if (type.name !== null) return type.name;
    const [kind, body] = Object.entries(type.kind)[0] ?? [];
    const b = body as Record<string, unknown>; // checked: read per kind
    if (kind === "list") return `list<${textOf(body as TypeRef)}>`;
    if (kind === "option") return `option<${textOf(body as TypeRef)}>`;
    if (kind === "result") return `result<${textOf((b.ok ?? null) as TypeRef | null)}, ${textOf((b.err ?? null) as TypeRef | null)}>`;
    if (kind === "type") return textOf(body as TypeRef);
    throw new Error(`no text for a ${kind}`);
  }

  /** Parses a type as Table 1f writes it, resolving names in the WIT's types interface. */
  function parse(text: string): Layout {
    let at = 0;
    const word = (): string => {
      const m = /^[a-z0-9_-]+/.exec(text.slice(at));
      if (m === null) throw new Error(`cannot read a type at "${text.slice(at)}"`);
      at += m[0].length;
      return m[0];
    };
    const args = (): string[] => {
      const out: string[] = [];
      let depth = 0;
      let start = at;
      for (; at < text.length; at++) {
        const c = text[at];
        if (c === "<") depth++;
        if (c === ">" && depth-- === 0) break;
        if (c === "," && depth === 0) {
          out.push(text.slice(start, at).trim());
          start = at + 1;
        }
      }
      out.push(text.slice(start, at).trim());
      at++;
      return out;
    };
    const name = word();
    if (text[at] !== "<") return name === "string" || PRIMITIVES[name] !== undefined ? layoutOf(name) : layoutOf(named(name));
    at++;
    const parts = args();
    const layoutOfText = (t: string): Layout | null => (t === "_" ? null : parse(t));
    if (name === "list") return { size: 8, align: 4, leaves: [["ptr", 0], ["len", 4]] };
    if (name === "option") return variantOf([["none", null], ["some", layoutOfText(parts[0] ?? "_")]]);
    if (name === "result") return variantOf([["ok", layoutOfText(parts[0] ?? "_")], ["err", layoutOfText(parts[1] ?? "_")]]);
    throw new Error(`cannot read ${text}`);
  }

  // The canonical ABI's layout of a variant with at most 256 cases: a one-byte discriminant, then
  // the payload at the largest case alignment.
  function variantOf(cases: [string, Layout | null][]): Layout {
    const align = Math.max(1, ...cases.map(([, l]) => l?.align ?? 1));
    const payloadAt = alignTo(1, align);
    const payloadSize = Math.max(0, ...cases.map(([, l]) => l?.size ?? 0));
    const leaves: [string, number][] = [["case", 0]];
    for (const [name, l] of cases) if (l !== null) leaves.push(...prefixed(name, l.leaves, payloadAt));
    return { size: alignTo(payloadAt + payloadSize, align), align, leaves };
  }

  const table1f = rawRows("| Type | Size | Align | Offsets |").map(([types = "", size = "", align = "", offsets = ""]) => ({
    types: [...types.matchAll(/`([^`]+)`/g)].map((m) => m[1] ?? ""),
    size: Number(size),
    align: Number(align),
    offsets: offsets.replaceAll("`", "").split(",").map((part) => part.trim()).filter((part) => part !== ""),
  }));

  describe("Table 1f is the canonical ABI's layout of the WIT's types", () => {
    test.each(table1f.flatMap((row) => row.types.map((type) => ({ type, row }))))("$type", ({ type, row }) => {
      const layout = parse(type);
      const offsets = layout.leaves.map(([path, offset]) => `${path} ${offset}`);
      expect({ size: row.size, align: row.align, offsets: row.offsets }).toEqual({ size: layout.size, align: layout.align, offsets });
    });

    test("every type returned through a return area, by an import or an export, has a row", () => {
      const documented = new Set(table1f.flatMap((row) => row.types));
      const needed = new Set<string>();
      for (const iface of resolve.interfaces) {
        for (const fn of Object.values(iface.functions)) {
          if (fn.result === undefined || fn.result === null) continue;
          const text = textOf(fn.result);
          if (layoutOf(fn.result).leaves.length > 1) needed.add(text);
        }
      }
      expect(needed.size).toBeGreaterThan(5);
      expect([...needed].filter((text) => !documented.has(text))).toEqual([]);
    });
  });

  describe("Table 1g's codes are the cases' positions in the WIT", () => {
    const rows = rawRows("| WIT type | Port type | Codes |");
    test.each(rows.map(([wit = "", , codes = ""]) => ({ wit: wit.replaceAll("`", ""), codes })))("$wit", ({ wit, codes }) => {
      const type = resolve.types[named(wit)];
      const body = (type?.kind.enum ?? type?.kind.variant) as { cases: { name: string }[] } | undefined; // checked: undefined fails below
      expect(body).toBeDefined();
      const documented = [...codes.matchAll(/(\d+) `([a-z-]+)`/g)].map((m) => [Number(m[1]), m[2]]);
      expect(documented).toEqual((body?.cases ?? []).map((c, i) => [i, c.name]));
    });

    test("every enum and variant of the types interface has a row", () => {
      const documented = new Set(rows.map(([wit = ""]) => wit.replaceAll("`", "")));
      const coded = Object.entries(typesInterface.types)
        .filter(([, index]) => {
          const kind = resolve.types[index]?.kind ?? {};
          return "enum" in kind || "variant" in kind;
        })
        .map(([name]) => name);
      expect(coded.length).toBe(5 + 1);
      expect(coded.filter((name) => !documented.has(name))).toEqual([]);
    });
  });
}
