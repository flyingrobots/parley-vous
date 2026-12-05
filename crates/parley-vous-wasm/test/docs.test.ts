// docs/ARCHITECTURE.md's Table 1f (return-area layouts) and Table 1g (integer codes), held to the
// WIT (flyingrobots/parley-vous#249). The layouts are computed here from
// `wasm-tools component wit wit/ --json` by the canonical ABI's size, alignment and discriminant
// rules, and the codes are the cases' positions; a table that disagrees, or a WIT change the
// tables do not follow, fails. Table 1d's WIT-signature column and its core signatures' parameter
// names and order are computed from the WIT too, and so are Table 1e's interface exports: their
// parameter names and order, their result and their post-return function. Tables 1h, 1i and 1j, whose values the WIT does
// not carry, are held to known.ts, the values conformance.test.ts runs the module against; the
// names of their imports and exports are held to the WIT. The core signatures' types of Tables 1d
// and 1e are checked against the module by the Python test, whose runtime reports them.
//
// Runs only when PARLEY_VOUS_WIT_JSON names that JSON: the cargo job in CI writes it, and with
// PARLEY_VOUS_REQUIRE_WASM=1 a missing variable is a failure, not a skip (required.test.ts).

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { envPath, missingInput } from "./required.ts";
import { FIXTURE_CANONICAL, FIXTURE_CURRENT_DIR, FIXTURE_FILL, FIXTURE_HELD, FIXTURE_HOME_DIR, FIXTURE_LIST, FIXTURE_METADATA, FIXTURE_METADATA_IN, FIXTURE_MONOTONIC, FIXTURE_OPEN_DIR, FIXTURE_OPEN_DIR_TO_READ, FIXTURE_READ_AT_IN, FIXTURE_READ_BYTES, FIXTURE_VAR_SET, FIXTURE_WALL, FS_ERROR_NAMES, KNOWN_ENTRY_METADATA, KNOWN_METADATA, KNOWN_VAR_SET, SENT, WRITTEN } from "./known.ts";

const witJson = envPath("PARLEY_VOUS_WIT_JSON");
const architecture = new URL("../../../docs/ARCHITECTURE.md", import.meta.url);

type TypeRef = string | number;
type WitType = { name: string | null; kind: Record<string, unknown> };
type Resolve = {
  types: WitType[];
  interfaces: {
    name: string | null;
    types: Record<string, number>;
    functions: Record<string, { params: { name: string; type: TypeRef }[]; result?: TypeRef | null }>;
  }[];
};
type Layout = { size: number; align: number; leaves: [string, number][] };

const PRIMITIVES: Record<string, number> = { bool: 1, u8: 1, s8: 1, u16: 2, s16: 2, u32: 4, s32: 4, f32: 4, char: 4, u64: 8, s64: 8, f64: 8 };

const alignTo = (n: number, align: number): number => Math.ceil(n / align) * align;

/** The core type a result that is one primitive returns directly, with no return area. */
function directResult(ref: TypeRef | null | undefined): string | null {
  if (typeof ref !== "string") return null;
  const size = PRIMITIVES[ref];
  if (size === undefined) return null;
  return size === 8 ? "i64" : "i32";
}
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
  missingInput("PARLEY_VOUS_WIT_JSON", "docs tables against the WIT");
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
      expect(coded.length).toBe(5 + 2);
      expect(coded.filter((name) => !documented.has(name))).toEqual([]);
    });
  });

  describe("the allocation alignments the prose states are the canonical ABI's", () => {
    test("bytes and strings align 1, the array of a list<string> aligns 4", () => {
      const prose = readFileSync(architecture, "utf8").match(/with align (\d+) for bytes and strings and (\d+) for the array of a `list<string>`/);
      expect(prose).not.toBeNull();
      expect([Number(prose?.[1]), Number(prose?.[2])]).toEqual([layoutOf("u8").align, layoutOf("string").align]);
    });
  });

  // ---- Table 1d: parameter names, their order and the WIT-signature column ----

  /** The core parameters one WIT parameter flattens to, named as Table 1d names them. */
  function flatten(name: string, ref: TypeRef): string[] {
    const id = name.replaceAll("-", "_");
    if (typeof ref === "string") {
      if (ref === "string") return [id, `${id}_len`];
      if (ref === "u64" || ref === "s64") return [`${id}: i64`];
      return [id];
    }
    const type = resolve.types[ref];
    if (type === undefined) throw new Error(`no type ${ref}`);
    const [kind, body] = Object.entries(type.kind)[0] ?? [];
    const b = body as Record<string, unknown>; // checked: read per kind
    switch (kind) {
      case "type":
        return flatten(name, body as TypeRef);
      case "list":
        return [id, `${id}_len`];
      case "enum":
        return [id];
      case "record":
        return (b.fields as { name: string; type: TypeRef }[]).flatMap((field) => flatten(field.name, field.type));
      case "variant": {
        const payloads = (b.cases as { name: string; type: TypeRef | null }[]).filter((c) => c.type !== null);
        if (payloads.length !== 1) throw new Error("only a variant with one payload case is flattened here");
        return [id, `${id}_${textOf(payloads[0]?.type ?? null).replaceAll("-", "_")}`];
      }
      default:
        throw new Error(`no flattening for a ${kind}`);
    }
  }

  const IMPORT_INTERFACES = ["filesystem", "streams", "clock", "environment", "randomness", "callbacks"];
  const table1d = rawRows("| Import module | Function | Core signature | WIT signature |").map(([module = "", fn = "", core = "", wit = ""]) => ({
    module: module.replaceAll("`", ""),
    fn: fn.replaceAll("`", ""),
    core: core.replaceAll("`", ""),
    wit: wit.replaceAll("`", ""),
  }));

  describe("Table 1d's parameter names, their order and its WIT signatures are the WIT's", () => {
    const imports = IMPORT_INTERFACES.flatMap((name) => {
      const iface = resolve.interfaces.find((i) => i.name === name);
      if (iface === undefined) throw new Error(`the WIT has no ${name} interface`);
      return Object.entries(iface.functions).map(([fn, def]) => ({ module: `parley-vous:core/${name}`, fn, def }));
    });

    test("it lists exactly the WIT's imports, in the WIT's order", () => {
      expect(table1d.map((row) => `${row.module} ${row.fn}`)).toEqual(imports.map((i) => `${i.module} ${i.fn}`));
    });

    test.each(imports)("$module $fn", ({ module, fn, def }) => {
      const row = table1d.find((r) => r.module === module && r.fn === fn);
      expect(row).toBeDefined();
      const wit = `func(${def.params.map((p) => `${p.name}: ${textOf(p.type)}`).join(", ")})${
        def.result === undefined || def.result === null ? "" : ` -> ${textOf(def.result)}`
      }`;
      expect(row?.wit).toBe(wit);
      const direct = directResult(def.result);
      const needsReturnArea = def.result !== undefined && def.result !== null && direct === null;
      const names = [...def.params.flatMap((p) => flatten(p.name, p.type)), ...(needsReturnArea ? ["ret"] : [])];
      expect(row?.core).toBe(`(${names.join(", ")})${direct === null ? "" : ` -> ${direct}`}`);
    });
  });

  // ---- Table 1e: the probe, conformance and bridge exports' parameter names, results and post-return ----

  const table1e = rawRows("| Export | Core signature | Post-return |").map(([name = "", core = "", post = ""]) => ({
    name: name.replaceAll("`", ""),
    core: core.replaceAll("`", ""),
    post: post.replaceAll("`", ""),
  }));

  describe("Table 1e's interface exports are the WIT's, with their parameter names, results and post-return", () => {
    const exports = ["probe", "conformance", "bridge"].flatMap((name) => {
      const iface = resolve.interfaces.find((i) => i.name === name);
      if (iface === undefined) throw new Error(`the WIT has no ${name} interface`);
      return Object.entries(iface.functions).map(([fn, def]) => ({ name: `parley-vous:core/${name}#${fn}`, def }));
    });

    test("it lists exactly the WIT's interface exports, in the WIT's order", () => {
      expect(table1e.filter((row) => row.name.includes("#")).map((row) => row.name)).toEqual(exports.map((e) => e.name));
    });

    test.each(exports)("$name", ({ name, def }) => {
      const row = table1e.find((r) => r.name === name);
      expect(row).toBeDefined();
      const none = def.result === undefined || def.result === null;
      const direct = directResult(def.result);
      const names = def.params.flatMap((p) => flatten(p.name, p.type));
      expect(row?.core).toBe(`(${names.join(", ")})${none ? "" : direct !== null ? ` -> ${direct}` : " -> ret"}`);
      expect(row?.post).toBe(none || direct !== null ? "none" : `cabi_post_${name}`);
    });
  });

  // ---- Tables 1h, 1i and 1j: the known answers ----

  type Atom = string;
  const s = (text: string): Atom => `s:${text}`;
  const n = (value: bigint | number): Atom => `n:${BigInt(value)}`;
  const w = (word: string): Atom => `w:${word}`;
  const bytes = (values: number[]): Atom => `b:${values.map((v) => v.toString(16).padStart(2, "0")).join(" ")}`;

  /** The comparable content of a table cell: its code spans, numbers, hex byte runs and a few words, in order. */
  function atoms(cell: string): Atom[] {
    const pattern = /`([^`]*)`|\bbytes((?: [0-9a-f]{2})+)(?![\w`])|(?<![\w.])(-?(?:0x[0-9a-fA-F]+|\d+))(?!\w)|\b(none|some|ok|refused|true|false)\b/gi;
    const out: Atom[] = [];
    for (const m of cell.matchAll(pattern)) {
      if (m[1] !== undefined) out.push(s(m[1]));
      else if (m[2] !== undefined) out.push(`b:${m[2].trim().toLowerCase()}`);
      else if (m[3] !== undefined) out.push(n(BigInt(m[3])));
      else if (m[4] !== undefined) out.push(w(m[4].toLowerCase()));
    }
    return out;
  }

  const kebab = (name: string): string => name.replace(/[A-Z]/g, (c) => `-${c.toLowerCase()}`);
  const decoder = new TextDecoder();

  function argAtoms(arg: unknown): Atom[] {
    if (typeof arg === "string") return [s(arg)];
    if (typeof arg === "number" || typeof arg === "bigint") return [n(arg)];
    if (arg instanceof Uint8Array) return [s(decoder.decode(arg))];
    const o = arg as { tag?: string; access?: string; offset?: bigint; maxLen?: number };
    if (o.tag === "fail") return [s("fail")];
    if (o.tag === "create") return [s(`create(${o.access})`)];
    if (o.offset !== undefined) return [n(o.offset), n(o.maxLen ?? 0)];
    throw new Error(`no atoms for ${JSON.stringify(arg)}`);
  }

  type Row = { cells: Atom[][] };
  const rowsOf = (header: string): Row[] => rawRows(header).map((cells) => ({ cells: cells.map(atoms) }));

  const fsErrorRow = (kindPath: Atom): Atom[] => [kindPath];
  const metadataAtoms = (entries: [string, { kind: string; len: bigint; modified: bigint }][]): Atom[] =>
    entries.flatMap(([, m]) => [s(m.kind), n(m.len), n(m.modified)]);
  type Entry = { tag: "entry"; metadata: { kind: string; len: bigint; modified: bigint } } | { tag: "link"; modified: bigint };
  const entryAtoms = (entries: Entry[]): Atom[] =>
    entries.flatMap((e) => (e.tag === "entry" ? [s(e.tag), ...metadataAtoms([["", e.metadata]])] : [s(e.tag), n(e.modified)]));
  const shortWriteAnswer = [s("short-write"), s("short-write"), s("written"), n(WRITTEN)];

  /** Table 1h's rows from SENT: one row per import, its calls' arguments in order. */
  const table1h: Atom[][][] = [];
  for (const call of SENT) {
    const op = kebab(String(call[0]));
    const args = call.slice(1).flatMap(argAtoms);
    const last = table1h[table1h.length - 1];
    if (last !== undefined && last[0]?.[0] === s(op)) last[1] = [...(last[1] ?? []), ...args];
    else table1h.push([[s(op)], args]);
  }
  // `fill`'s row also says the host returns that many bytes.
  const fillRow = table1h.find((row) => row[0]?.[0] === s("fill"));
  if (fillRow?.[1] !== undefined) fillRow[1] = [...fillRow[1], ...fillRow[1]];

  const table1i: Atom[][][] = [
    [[s("metadata")], Object.keys(FIXTURE_METADATA).map(s), metadataAtoms(Object.entries(FIXTURE_METADATA))],
    [[s("read")], [s("/known/bytes")], [bytes(FIXTURE_READ_BYTES)]],
    [[s("read")], fsErrorRow(s("/known/err/<kind>")), [s("<kind>"), s("short-write"), s("written"), n(WRITTEN)]],
    [["create-dir-all", "create-new", "append", "hard-link", "remove-file", "remove-dir-all"].map(s), [s("/known/ok")], [w("ok")]],
    [[s("list-dir")], [s("/known/names")], FIXTURE_LIST.filter((item) => item !== "").map(s)],
    [[s("canonicalize")], [s("/known/canonical")], [s(FIXTURE_CANONICAL)]],
    [
      [s("var")],
      ["UNSET", "SET", "NOT-UNICODE", "UNAVAILABLE"].map(s),
      [w("none"), w("some"), s(FIXTURE_VAR_SET), s("not-unicode"), s("not-unicode"), s("unavailable"), s("unavailable")],
    ],
    [
      ["read-at", "metadata", "list-dir", "canonicalize", "create-dir-all", "create-new", "append", "hard-link", "existing", "remove-dir-all"].map(s),
      [s("/known/err/short-write")],
      [s("short-write"), s("short-write"), s("written"), n(WRITTEN)],
    ],
    [[s("remove-file")], [s("/known/err/<kind>")], [s("<kind>"), s("short-write"), s("written"), n(WRITTEN)]],
    [[s("creates-anchored")], [], [w("true"), w("false")]],
    [[s("supports-rename-in"), s("supports-remove-dir-all-in")], [], [w("true"), w("false")]],
    [[s("open-dir"), s("open-dir-to-read")], [s("/known/handle")], [n(FIXTURE_OPEN_DIR), n(FIXTURE_OPEN_DIR_TO_READ)]],
    [[s("metadata-in")], [n(FIXTURE_HELD), s("file"), s("link")], entryAtoms([FIXTURE_METADATA_IN.file, FIXTURE_METADATA_IN.link])],
    [[s("list-dir-in")], [n(FIXTURE_HELD), s("names")], FIXTURE_LIST.filter((item) => item !== "").map(s)],
    [[s("read-in")], [n(FIXTURE_HELD), s("bytes")], [bytes(FIXTURE_READ_BYTES)]],
    [[s("read-at-in")], [n(FIXTURE_HELD), s("bytes"), n(FIXTURE_READ_AT_IN.offset), n(FIXTURE_READ_AT_IN.maxLen)], [bytes(FIXTURE_READ_BYTES)]],
    [["create-new-in", "append-in", "remove-in", "remove-dir-all-in"].map(s), [n(FIXTURE_HELD), s("ok")], [w("ok")]],
    [[s("rename-in")], [n(FIXTURE_HELD), s("ok"), s("to")], [w("ok")]],
    [[s("open-dir"), s("open-dir-to-read")], [s("/known/err/short-write")], shortWriteAnswer],
    [
      ["metadata-in", "list-dir-in", "read-in", "create-new-in", "append-in", "remove-in", "read-at-in", "remove-dir-all-in", "rename-in", "from"].map(s),
      [n(FIXTURE_HELD), s("err/short-write")],
      shortWriteAnswer,
    ],
    [
      [s("current-dir")],
      [],
      [s(FIXTURE_CURRENT_DIR), s("not-unicode"), s("not-unicode"), s("unavailable"), s("unavailable")],
    ],
    [
      [s("home-dir")],
      [],
      [w("none"), w("some"), s(FIXTURE_HOME_DIR), s("not-unicode"), s("not-unicode"), s("unavailable"), s("unavailable")],
    ],
    [[s("write")], [s("stdout"), s("accept"), s("stderr"), s("refuse")], [w("ok"), w("refused"), s("refused")]],
    [[s("wall"), s("monotonic")], [], [n(FIXTURE_WALL), n(FIXTURE_MONOTONIC)]],
    [[s("fill")], [n(4)], [bytes(FIXTURE_FILL)]],
  ];

  const table1j: Atom[][][] = [
    [[s("known-fs-error")], [s("fs-error-kind")], [s("known <kind>"), s("short-write"), s("written"), n(WRITTEN)]],
    [[s("known-metadata")], Object.keys(KNOWN_METADATA).map(s), metadataAtoms(Object.entries(KNOWN_METADATA))],
    [[s("known-entry-metadata")], Object.keys(KNOWN_ENTRY_METADATA).map(s), entryAtoms(Object.values(KNOWN_ENTRY_METADATA))],
    [
      [s("known-var")],
      ["unset", "set", "not-unicode", "unavailable"].map(s),
      [w("ok"), w("none"), w("ok"), w("some"), s(KNOWN_VAR_SET), s("not-unicode"), s("known not-unicode"), s("unavailable"), s("known unavailable")],
    ],
    [[s("known-stream-error")], [s("stdout"), s("stderr")], [s("stream-error"), s("known <stream>")]],
  ];

  /** Compares a table's rows, cell by cell, with the expected atoms; the first mismatch names its row. */
  function compareTable(header: string, expected: Atom[][][]): void {
    const actual = rowsOf(header).map((row) => row.cells);
    expect(actual.length).toBe(expected.length);
    actual.forEach((cells, i) => {
      const wanted = expected[i] ?? [];
      expect(cells).toEqual(wanted);
    });
  }

  describe("Tables 1h, 1i and 1j hold the known answers conformance.test.ts runs the module against", () => {
    test("Table 1h", () => {
      compareTable("| Import called | Arguments, in order |", table1h);
    });

    test("Table 1i", () => {
      compareTable("| Import called | With | The host answers |", table1i);
    });

    test("Table 1j", () => {
      compareTable("| Export | Called with | Returns |", table1j);
    });

    test.each(["`list-dir`", "`list-dir-in`"])("the empty string in Table 1i's %s row", (name) => {
      expect(FIXTURE_LIST).toContain("");
      const row = rawRows("| Import called | With | The host answers |").find((cells) => cells[0] === name);
      expect(row?.[2]).toContain("the empty string");
    });

    test("the fs-error-kind names are the WIT's cases, in order", () => {
      const type = resolve.types[named("fs-error-kind")];
      const cases = (type?.kind.variant as { cases: { name: string }[] }).cases.map((c) => c.name);
      expect<string[]>([...FS_ERROR_NAMES]).toEqual(cases);
    });

    test("every import and export the tables name is in the WIT", () => {
      const importNames = new Set(IMPORT_INTERFACES.flatMap((name) => Object.keys(resolve.interfaces.find((i) => i.name === name)?.functions ?? {})));
      const conformance = new Set(Object.keys(resolve.interfaces.find((i) => i.name === "conformance")?.functions ?? {}));
      const firstColumn = (header: string): string[] =>
        rawRows(header).flatMap(([cell = ""]) => [...cell.matchAll(/`([^`]+)`/g)].map((m) => m[1] ?? ""));
      for (const header of ["| Import called | Arguments, in order |", "| Import called | With | The host answers |"]) {
        for (const name of firstColumn(header)) {
          if (name !== "existing" && name !== "from") expect(importNames.has(name)).toBe(true);
        }
      }
      for (const name of firstColumn("| Export | Called with | Returns |")) expect(conformance.has(name)).toBe(true);
    });
  });
}
