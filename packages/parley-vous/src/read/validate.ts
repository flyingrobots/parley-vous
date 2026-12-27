// Validation, under spec §4.5 and §4.6. Three rules do all the work here:
//
//   1. Full validation is against the schema for the **exact** advertised `(id, version)` pair.
//      Another version's schema, even the latest of the same major, is not validation.
//   2. With no schema for the exact pair, a reader MAY check the version-independent core — the
//      §1.3 envelope and the shape of `_schema` — and MUST report that as *partial*.
//   3. A line whose `_schema.id` is not ours at all, such as a tool's own result type, is parsed
//      and passed through, and the reader says it did not validate it.
//
// `_schema.id` and `_schema.version` are identifiers, not fetch instructions: the pair resolves
// against the schemas this package ships (`src/schemas.ts`, pinned by commit and digest) and
// nothing is fetched.
import Ajv2020, { type ErrorObject, type ValidateFunction } from "ajv/dist/2020.js";
import addFormats from "ajv-formats";
import { validateWithCore } from "../core/reader-open.ts";
import { decider } from "./decide.ts";
import { exactNoHooks } from "../write/exact.ts";
import { holdsExact } from "../write/index.ts";
import { SCHEMAS } from "../schemas.ts";
import type { Path } from "./strict.ts";
import type { SchemaRef as GeneratedSchemaRef } from "../messages.generated.ts";

const isLowerHexByte = (c: number): boolean => (c >= 0x30 && c <= 0x39) || (c >= 0x61 && c <= 0x66);
const isAsciiDigit = (c: number): boolean => c >= 0x30 && c <= 0x39;
const isCodeChar = (c: number): boolean => (c >= 0x61 && c <= 0x7a) || isAsciiDigit(c) || c === 0x5f;

const allChars = (text: string, predicate: (code: number) => boolean): boolean => {
  for (let i = 0; i < text.length; i++) if (!predicate(text.charCodeAt(i))) return false;
  return true;
};

const isCode = (text: string): boolean => {
  const segments = text.split(".");
  return segments.length >= 2 && segments.every((seg) => seg.length > 0 && allChars(seg, isCodeChar));
};

// Parley-vous's own formats (spec §4.7), matching `crates/parley-vous-core/src/format.rs`.
const PARLEY_VOUS_FORMATS: Readonly<Record<string, (text: string) => boolean>> = {
  "parley-vous-sha256": (text) => text.length === 64 && allChars(text, isLowerHexByte),
  "parley-vous-hex": (text) => text.length % 2 === 0 && allChars(text, isLowerHexByte),
  "parley-vous-code": isCode,
  "parley-vous-startup-code": (text) => isCode(text) && text.split(".")[0] === "startup",
  "parley-vous-semver": (text) => {
    const segments = text.split(".");
    return segments.length === 3 && segments.every(
      (seg) => seg.length > 0 && allChars(seg, isAsciiDigit) && !(seg.length > 1 && seg.charCodeAt(0) === 0x30),
    );
  },
  "parley-vous-absolute-path": (text) => text.startsWith("/"),
  "parley-vous-relative-path": (text) => {
    if (text.length === 0) return false;
    for (let i = 0; i < text.length; i++) if (text.charCodeAt(i) < 0x20) return false;
    return text.split("/").every((seg) => seg !== "" && seg !== "." && seg !== "..");
  },
};

/** A message type's `(id, version)` pair, as `_schema` carries it (spec §4.5). */
export type SchemaRef = Readonly<GeneratedSchemaRef>;

/** The fields §1.3 puts on every line. */
export const ENVELOPE = ["event", "t", "seq", "run", "producer", "_schema"] as const;
/** A `_schema.id` outside this prefix belongs to a tool, not to the protocol (§4.6). */
export const PROTOCOL_PREFIX = "parley-vous.";

export type Validation =
  /** Validated against the schema for this exact pair. */
  | { readonly state: "validated"; readonly schema: SchemaRef }
  /** The exact pair's schema rejected the line. */
  | { readonly state: "invalid"; readonly schema: SchemaRef; readonly errors: readonly string[] }
  /**
   * The core was checked and the contract was not (§4.5). Without `why`: a `parley-vous.*` pair this
   * reader ships no schema for. With `why: "number_undecided"`: the schema is shipped, the record
   * holds an integer beyond the safe range (a `bigint`), no constraint was found to fail, and at
   * least one that applies to such an integer could not be decided exactly (`decide.ts`). It is
   * not a finding that the record violates its schema, and it is never reported as validated
   * (flyingrobots/parley#159, flyingrobots/parley#172).
   */
  | { readonly state: "partial"; readonly schema: SchemaRef; readonly missing: readonly string[]; readonly why?: "number_undecided" }
  /** Not validated at all: a tool's own type, or a line that advertises no pair. */
  | { readonly state: "unvalidated"; readonly schema: SchemaRef | null; readonly why: "tool_owned" | "no_schema_ref" };

export interface Validator {
  /** True when this reader ships the schema for exactly this pair. */
  has(id: string, version: string): boolean;
  validate(record: Record<string, unknown>): Validation;
  /**
   * Which of these places in a record hold an integer under the schema for its pair (spec 1.5:
   * where the spelling of a number is bound). A place counts when the schema refuses a number
   * that is not an integer there. Empty when this reader has no schema for the pair.
   */
  integerPlaces(record: Record<string, unknown>, places: ReadonlyArray<Path>): Path[];
}

/** The largest integer a double holds exactly, and the bound spec 1.5 gives an integer. */
export const MAX_INTEGER = 9007199254740991n;

/**
 * What 1.5 says of the envelope's `t` and `seq` whatever schema the line has, or none: an integer
 * above 2^53-1 is invalid. A reader lacking the schema still holds these two fields (1.3).
 */
export function envelopeBound(record: Record<string, unknown>): string[] {
  const errors: string[] = [];
  for (const key of ["t", "seq"]) {
    const v = record[key];
    if ((typeof v === "bigint" && v > MAX_INTEGER) || (typeof v === "number" && v > Number(MAX_INTEGER))) errors.push(`/${key} must be <= ${MAX_INTEGER}`);
  }
  return errors;
}

function describe(errors: ErrorObject[] | null | undefined): string[] {
  return (errors ?? []).map((e) => `${e.instancePath || "/"} ${e.message ?? ""}`.trim());
}

/** The §1.3 envelope fields a line is missing or has malformed; `[]` when the core is sound. */
export function envelopeGaps(record: Record<string, unknown>): string[] {
  const missing: string[] = [];
  for (const key of ENVELOPE) if (!(key in record)) missing.push(key);
  // An integer beyond the safe range (a `bigint`, flyingrobots/parley#159) is still a non-negative integer.
  const count = (v: unknown) => (typeof v === "bigint" ? v >= 0n : Number.isInteger(v) && (v as number) >= 0);
  if ("t" in record && !count(record.t)) missing.push("t");
  if ("seq" in record && !count(record.seq)) missing.push("seq");
  if ("run" in record && !(typeof record.run === "string" && record.run.length > 0)) missing.push("run");
  if ("producer" in record) {
    const p = record.producer;
    const obj = p !== null && typeof p === "object" && !Array.isArray(p) ? (p as Record<string, unknown>) : null;
    const pidOk =
      obj !== null &&
      (!("pid" in obj) ||
        (typeof obj.pid === "bigint"
          ? obj.pid >= 0n && obj.pid <= MAX_INTEGER
          : Number.isSafeInteger(obj.pid) && (obj.pid as number) >= 0));
    const instanceOk =
      obj !== null && (!("instance" in obj) || (typeof obj.instance === "string" && obj.instance.length > 0));
    const ok =
      obj !== null &&
      typeof obj.tool === "string" &&
      obj.tool.length > 0 &&
      typeof obj.v === "string" &&
      obj.v.length > 0 &&
      typeof obj.hostname === "string" &&
      obj.hostname.length > 0 &&
      pidOk &&
      instanceOk;
    if (!ok) missing.push("producer");
  }
  if ("event" in record && typeof record.event !== "string") missing.push("event");
  const stamp = record._schema as Record<string, unknown> | undefined;
  if (stamp !== undefined && !(typeof stamp.id === "string" && typeof stamp.version === "string")) missing.push("_schema");
  return [...new Set(missing)];
}

/** Read a line's advertised pair, or null when it advertises none. */
export function schemaRef(record: Record<string, unknown>): SchemaRef | null {
  const stamp = record._schema as { id?: unknown; version?: unknown } | undefined;
  if (!stamp || typeof stamp.id !== "string" || typeof stamp.version !== "string") return null;
  if (!stamp.id || !stamp.version) return null;
  return { id: stamp.id, version: stamp.version };
}

/**
 * A validator over the schemas this package ships. Compilation is lazy and cached, so a load of a
 * thousand receipts compiles each schema once.
 */
export function validator(schemas: ReadonlyArray<{ id: string; version: string; schema: Record<string, unknown> }> = SCHEMAS): Validator {
  const pointerOf = (path: Path): string => path.length === 0 ? "" : "/" + path.map((p) => String(p).replace(/~/g, "~0").replace(/\//g, "~1")).join("/");
  if (schemas === SCHEMAS) {
    return {
      has: (id, version) => validateWithCore({ operation: "has", id, version }).has === true,
      validate(record) {
        const res = validateWithCore({ operation: "validate", recordJson: exactNoHooks(record) });
        if (!res.validation) throw new TypeError("Core returned no validation verdict");
        return res.validation as unknown as Validation;
      },
      integerPlaces(record, places) {
        if (places.length === 0) return [];
        const pointers = places.map(pointerOf);
        const res = validateWithCore({ operation: "integer-places", recordJson: exactNoHooks(record), places: pointers });
        const matched = new Set(res.integerPlaces ?? []);
        return places.filter((_, i) => matched.has(pointers[i]!));
      },
    };
  }
  const byPair = new Map<string, Record<string, unknown>>();
  for (const s of schemas) byPair.set(`${s.id}@${s.version}`, s.schema);
  const ajv = new Ajv2020({ strict: false, allErrors: true });
  addFormats(ajv);
  // Parley-vous's own formats (spec §4.7): enforce the same rules as the core here too.
  for (const [name, check] of Object.entries(PARLEY_VOUS_FORMATS)) ajv.addFormat(name, check);
  const compiled = new Map<string, ValidateFunction>();

  const compile = (pair: string): ValidateFunction => {
    let fn = compiled.get(pair);
    if (!fn) { fn = ajv.compile(byPair.get(pair)!); compiled.set(pair, fn); }
    return fn;
  };
  // Subschemas, for the parts of a record that hold no `bigint`. Compiled once each, by identity.
  const parts = new WeakMap<object, ValidateFunction>();
  const decideExact = decider((sub) => {
    let fn = parts.get(sub);
    if (!fn) { fn = ajv.compile(sub); parts.set(sub, fn); }
    return fn;
  });
  /** The record with a number that is not an integer put in place of the value at `path`; the path's containers are copied, nothing else. */
  const withFraction = (value: unknown, path: Path): unknown => {
    if (path.length === 0) return 0.5;
    const [head, ...rest] = path;
    if (Array.isArray(value)) { const copy = [...value]; copy[head as number] = withFraction(copy[head as number], rest); return copy; }
    const copy: Record<string, unknown> = { ...(value as Record<string, unknown>) };
    Object.defineProperty(copy, head as string, { value: withFraction(copy[head as string], rest), enumerable: true, writable: true, configurable: true });
    return copy;
  };
  return {
    has: (id, version) => byPair.has(`${id}@${version}`),
    integerPlaces(record, places) {
      const schema = schemaRef(record);
      if (!schema || !byPair.has(`${schema.id}@${schema.version}`)) return [];
      const pair = `${schema.id}@${schema.version}`;
      return places.filter((place) => {
        const probe = withFraction(record, place) as Record<string, unknown>;
        const at = pointerOf(place);
        if (holdsExact(probe)) {
          const { errors } = decideExact(byPair.get(pair), probe);
          return errors.some((e) => e.startsWith(`${at} must be integer`));
        }
        compile(pair)(probe);
        return (compile(pair).errors ?? []).some((e) => e.keyword === "type" && e.instancePath === at && String(e.params.type).split(",").includes("integer"));
      });
    },
    validate(record) {
      const schema = schemaRef(record);
      const outside = envelopeBound(record);
      if (!schema) return outside.length ? { state: "invalid", schema: { id: "", version: "" }, errors: outside } : { state: "unvalidated", schema: null, why: "no_schema_ref" };
      if (!schema.id.startsWith(PROTOCOL_PREFIX)) return outside.length ? { state: "invalid", schema, errors: outside } : { state: "unvalidated", schema, why: "tool_owned" };
      const pair = `${schema.id}@${schema.version}`;
      if (!byPair.has(pair)) return outside.length ? { state: "invalid", schema, errors: outside } : { state: "partial", schema, missing: envelopeGaps(record) };
      // A record holding an integer beyond the safe range is decided by `decide.ts`: its ordinary
      // parts by this same validator, the integer exactly, and what cannot be decided not at all.
      // Never on a rounded stand-in (flyingrobots/parley#159, flyingrobots/parley#172).
      if (holdsExact(record)) {
        const { verdict, errors } = decideExact(byPair.get(pair), record);
        if (verdict === "invalid") return { state: "invalid", schema, errors };
        if (verdict === "valid") return { state: "validated", schema };
        return { state: "partial", schema, missing: envelopeGaps(record), why: "number_undecided" };
      }
      const fn = compile(pair);
      return fn(record) ? { state: "validated", schema } : { state: "invalid", schema, errors: describe(fn.errors) };
    },
  };
}
