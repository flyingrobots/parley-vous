// Validation suite for the three draft runner tool-record schemas (RFC 0002 §5 & §7, ADR 0012, #628).
//
// Enforces:
// 1. Strict JSON Schema 2020-12 compilation and meta-validation with real spec §4.7 format checks.
// 2. Full compatibility with Parley-vous's writer schema subset (`schemaSubsetGap` and core WRITER_KEYWORDS:
//    no `pattern`, no `$ref`, no `$defs`), so Phase 0 Rust/TS writer fixtures (#629, #630) can register
//    these schemas directly without hitting an undecided construct.
// 3. Complete isolation from the 17 protocol schemas under `schemas/` and `generated/manifest.json`.
// 4. Positive and negative fixture tables covering every acceptance criterion and test-plan edge.
// 5. Validation of every `parley_runner.*` fenced example in `docs/topics/runner-schemas/README.md`.

import { describe, expect, test } from "bun:test";
import Ajv2020, { type ValidateFunction } from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { basename, resolve } from "node:path";
import { checkRecord, schemaSubsetGap } from "../packages/parley-vous/src/write/check.ts";
import { readSchemaText } from "./json-value.ts";
import { schemaFiles } from "./check-examples.ts";

interface PositiveFixture {
  readonly name: string;
  readonly oracle: string;
  readonly record: Record<string, unknown>;
}

interface NegativeFixture {
  readonly name: string;
  readonly oracle: string;
  readonly check_core: boolean;
  readonly record: Record<string, unknown>;
}

interface RunnerSchemaSpec {
  readonly id: string;
  readonly version: string;
  readonly event: string;
  readonly schemaPath: string;
  readonly positivePath: string;
  readonly negativePath: string;
}

const RUNNER_SCHEMAS: readonly RunnerSchemaSpec[] = [
  {
    id: "parley_runner.started",
    version: "1.0.0",
    event: "runner.started",
    schemaPath: "runner/schemas/parley_runner.started.schema.json",
    positivePath: "runner/fixtures/started.positive.jsonl",
    negativePath: "runner/fixtures/started.negative.jsonl",
  },
  {
    id: "parley_runner.artifact",
    version: "1.0.0",
    event: "runner.artifact",
    schemaPath: "runner/schemas/parley_runner.artifact.schema.json",
    positivePath: "runner/fixtures/artifact.positive.jsonl",
    negativePath: "runner/fixtures/artifact.negative.jsonl",
  },
  {
    id: "parley_runner.completed",
    version: "1.0.0",
    event: "runner.completed",
    schemaPath: "runner/schemas/parley_runner.completed.schema.json",
    positivePath: "runner/fixtures/completed.positive.jsonl",
    negativePath: "runner/fixtures/completed.negative.jsonl",
  },
];

// Exact WRITER_KEYWORDS from crates/parley-vous-core/src/schema/declared.rs (no `pattern`, no `$ref`).
const CORE_WRITER_KEYWORDS = new Set([
  "$schema",
  "$id",
  "$anchor",
  "$comment",
  "title",
  "description",
  "examples",
  "default",
  "deprecated",
  "readOnly",
  "writeOnly",
  "type",
  "const",
  "enum",
  "required",
  "properties",
  "additionalProperties",
  "items",
  "minItems",
  "maxItems",
  "minLength",
  "maxLength",
  "minimum",
  "maximum",
  "exclusiveMinimum",
  "exclusiveMaximum",
  "minProperties",
  "maxProperties",
  "format",
  "not",
  "anyOf",
  "allOf",
  "oneOf",
  "if",
  "then",
  "else",
]);

// Spec §4.7 format checkers implemented in plain code (matching crates/parley-vous-core/src/format.rs),
// never `() => true` stubs, so strict Ajv validation genuinely enforces format constraints.
function isSha256(text: string): boolean {
  if (text.length !== 64) return false;
  for (let i = 0; i < text.length; i++) {
    const code = text.charCodeAt(i);
    const digit = code >= 0x30 && code <= 0x39;
    const hexLower = code >= 0x61 && code <= 0x66;
    if (!digit && !hexLower) return false;
  }
  return true;
}

function isCode(text: string): boolean {
  const segments = text.split(".");
  if (segments.length < 2) return false;
  for (const seg of segments) {
    if (seg.length === 0) return false;
    for (let i = 0; i < seg.length; i++) {
      const c = seg.charCodeAt(i);
      const ok = (c >= 0x61 && c <= 0x7a) || (c >= 0x30 && c <= 0x39) || c === 0x5f;
      if (!ok) return false;
    }
  }
  return true;
}

function isStartupCode(text: string): boolean {
  return isCode(text) && text.split(".")[0] === "startup";
}

function isSemver(text: string): boolean {
  const segments = text.split(".");
  if (segments.length !== 3) return false;
  for (const seg of segments) {
    if (seg.length === 0) return false;
    if (seg.length > 1 && seg[0] === "0") return false;
    for (let i = 0; i < seg.length; i++) {
      const c = seg.charCodeAt(i);
      if (c < 0x30 || c > 0x39) return false;
    }
  }
  return true;
}

function isAbsolutePath(text: string): boolean {
  return text.startsWith("/");
}

function isRelativePath(text: string): boolean {
  if (text.length === 0 || text.startsWith("/")) return false;
  for (const ch of text) {
    const cp = ch.codePointAt(0);
    if (cp !== undefined && cp < 0x20) return false;
  }
  for (const seg of text.split("/")) {
    if (seg === "" || seg === "." || seg === "..") return false;
  }
  return true;
}

function isJsonPointer(text: string): boolean {
  if (text.length === 0) return true;
  if (!text.startsWith("/")) return false;
  for (let i = 0; i < text.length; i++) {
    if (text[i] === "~") {
      const next = text[i + 1];
      if (next !== "0" && next !== "1") return false;
      i++;
    }
  }
  return true;
}

const SPEC_FORMATS: Readonly<Record<string, (value: string) => boolean>> = {
  "parley-vous-sha256": isSha256,
  "parley-vous-code": isCode,
  "parley-vous-startup-code": isStartupCode,
  "parley-vous-semver": isSemver,
  "parley-vous-absolute-path": isAbsolutePath,
  "parley-vous-relative-path": isRelativePath,
  "json-pointer": isJsonPointer,
};

function makeStrictAjv(): Ajv2020 {
  const ajv = new Ajv2020({ strict: true, allErrors: true });
  for (const [name, fn] of Object.entries(SPEC_FORMATS)) {
    ajv.addFormat(name, fn);
  }
  return ajv;
}

function loadJsonl<T>(path: string): T[] {
  const raw = readFileSync(resolve(path), "utf8");
  const lines = raw.split("\n").filter((line) => line.trim() !== "");
  return lines.map((line) => JSON.parse(line) as T);
}

function loadSchema(path: string): { readonly text: string; readonly doc: Record<string, unknown> } {
  const text = readFileSync(resolve(path), "utf8");
  return { text, doc: JSON.parse(text) as Record<string, unknown> };
}

function walkSchemaNodes(
  node: unknown,
  path: string,
  visit: (obj: Record<string, unknown>, at: string) => void,
): void {
  if (typeof node !== "object" || node === null || Array.isArray(node)) return;
  const obj = node as Record<string, unknown>;
  visit(obj, path);
  if (typeof obj.properties === "object" && obj.properties !== null && !Array.isArray(obj.properties)) {
    for (const [k, sub] of Object.entries(obj.properties as Record<string, unknown>)) {
      walkSchemaNodes(sub, `${path}/properties/${k}`, visit);
    }
  }
  for (const key of ["items", "not", "if", "then", "else", "additionalProperties"] as const) {
    if (key in obj) walkSchemaNodes(obj[key], `${path}/${key}`, visit);
  }
  for (const key of ["allOf", "anyOf", "oneOf"] as const) {
    const arr = obj[key];
    if (Array.isArray(arr)) {
      arr.forEach((sub, idx) => walkSchemaNodes(sub, `${path}/${key}/${idx}`, visit));
    }
  }
}

describe("runner tool-record schemas (#628)", () => {
  test("protocol catalog isolation: runner schemas stay outside schemas/ and generated/manifest.json", () => {
    const protocolFiles = schemaFiles("schemas");
    expect(protocolFiles.filter((f) => f.includes("parley_runner"))).toEqual([]);

    const manifest = JSON.parse(readFileSync(resolve("generated/manifest.json"), "utf8")) as {
      schemas?: Record<string, unknown>;
    };
    const manifestKeys = Object.keys(manifest.schemas ?? {});
    expect(
      manifestKeys.filter((k) => basename(k).startsWith("parley_runner") || k.includes("parley_runner")),
    ).toEqual([]);
  });

  for (const spec of RUNNER_SCHEMAS) {
    describe(spec.id, () => {
      test("compiles under strict JSON Schema 2020-12 and satisfies Parley-vous writer-subset invariants", () => {
        const { text, doc } = loadSchema(spec.schemaPath);

        // Exact JSON representation (spec §4.5: no repeated keys, no inexact numbers).
        const exact = readSchemaText(text);
        expect(exact.ok).toBe(true);

        // Strict Ajv 2020-12 meta-validation and compilation with real §4.7 format validators.
        const ajv = makeStrictAjv();
        expect(ajv.validateSchema(doc)).toBe(true);
        expect(() => ajv.compile(doc)).not.toThrow();

        // $schema and $id pinning under runner-owned namespace.
        expect(doc.$schema).toBe("https://json-schema.org/draft/2020-12/schema");
        expect(doc.$id).toBe(`https://flyingrobots.dev/parley-vous/runner/schemas/${spec.id}/${spec.version}`);

        // Envelope requirements (spec §1.3 & §4.5).
        const required = doc.required as string[];
        for (const field of ["event", "t", "seq", "run", "_schema"]) {
          expect(required).toContain(field);
        }
        const props = doc.properties as Record<string, Record<string, unknown>>;
        expect(props.event?.const).toBe(spec.event);
        expect(props.t?.minimum).toBe(0);
        expect(props.seq?.minimum).toBeGreaterThanOrEqual(1);
        expect(props.run?.minLength).toBe(1);

        // _schema pins id and version by const and is the sole closed object (spec §4.5).
        const stamp = props._schema as {
          additionalProperties?: unknown;
          required?: string[];
          properties?: { id?: { const?: unknown }; version?: { const?: unknown } };
        };
        expect(stamp.additionalProperties).toBe(false);
        expect(stamp.required).toEqual(["id", "version"]);
        expect(stamp.properties?.id?.const).toBe(spec.id);
        expect(stamp.properties?.version?.const).toBe(spec.version);

        // Open everywhere except _schema, and restricted strictly to core WRITER_KEYWORDS
        // (zero `pattern`, zero `$ref`, zero `$defs`).
        const disallowedKeywords: string[] = [];
        const unexpectedClosed: string[] = [];
        const unsupportedFormats: string[] = [];
        walkSchemaNodes(doc, "", (obj, at) => {
          for (const key of Object.keys(obj)) {
            if (!CORE_WRITER_KEYWORDS.has(key)) disallowedKeywords.push(`${at || "/"}/${key}`);
          }
          if (obj.additionalProperties === false && at !== "/properties/_schema") {
            unexpectedClosed.push(at || "/");
          }
          if (typeof obj.format === "string" && !(obj.format in SPEC_FORMATS)) {
            unsupportedFormats.push(`${at || "/"}:${obj.format}`);
          }
        });
        expect(disallowedKeywords).toEqual([]);
        expect(unexpectedClosed).toEqual([]);
        expect(unsupportedFormats).toEqual([]);

        // TypeScript writer bounded checker accepts the schema with zero subset gap.
        expect(schemaSubsetGap(doc)).toBeNull();
      });

      test("all positive fixtures validate under both strict Ajv 2020-12 and Parley-vous checkRecord", () => {
        const { doc } = loadSchema(spec.schemaPath);
        const ajv = makeStrictAjv();
        const validate: ValidateFunction = ajv.compile(doc);
        const fixtures = loadJsonl<PositiveFixture>(spec.positivePath);

        expect(fixtures.length).toBeGreaterThan(0);
        for (const fx of fixtures) {
          const okAjv = validate(fx.record);
          expect(okAjv, `${fx.name} (${fx.oracle}) failed Ajv: ${JSON.stringify(validate.errors)}`).toBe(true);

          const coreCheck = checkRecord(fx.record, doc);
          expect(coreCheck.ok, `${fx.name} (${fx.oracle}) failed checkRecord: ${JSON.stringify(coreCheck)}`).toBe(true);
        }
      });

      test("all negative fixtures fail validation under strict Ajv 2020-12 (and checkRecord where structural)", () => {
        const { doc } = loadSchema(spec.schemaPath);
        const ajv = makeStrictAjv();
        const validate: ValidateFunction = ajv.compile(doc);
        const fixtures = loadJsonl<NegativeFixture>(spec.negativePath);

        expect(fixtures.length).toBeGreaterThan(0);
        for (const fx of fixtures) {
          const okAjv = validate(fx.record);
          expect(okAjv, `${fx.name} (${fx.oracle}) unexpectedly passed Ajv`).toBe(false);

          if (fx.check_core) {
            const coreCheck = checkRecord(fx.record, doc);
            expect(coreCheck.ok, `${fx.name} (${fx.oracle}) unexpectedly passed checkRecord`).toBe(false);
          }
        }
      });
    });
  }

  test("runner schema reference doc exists and every fenced parley_runner.* example validates", () => {
    const docPath = resolve("docs/topics/runner-schemas/README.md");
    const markdown = readFileSync(docPath, "utf8");

    const validators = new Map<string, ValidateFunction>();
    const ajv = makeStrictAjv();
    for (const spec of RUNNER_SCHEMAS) {
      const { doc } = loadSchema(spec.schemaPath);
      validators.set(`${spec.id}@${spec.version}`, ajv.compile(doc));
    }

    const lines = markdown.split("\n");
    let openFence: { kind: "json" | "jsonl"; label: string | null } | null = null;
    let body: string[] = [];
    const seen = new Set<string>();
    let validatedCount = 0;

    for (const line of lines) {
      if (openFence !== null) {
        if (/^```\s*$/.test(line)) {
          const { kind, label } = openFence;
          openFence = null;
          if (label === "abridged") {
            body = [];
            continue;
          }
          const chunks = kind === "json" ? [body.join("\n")] : body.filter((l) => l.trim() !== "");
          for (const chunk of chunks) {
            const value = JSON.parse(chunk) as { _schema?: { id?: string; version?: string } };
            if (label === "illustrative") continue;
            const id = value._schema?.id;
            const version = value._schema?.version;
            if (typeof id === "string" && id.startsWith("parley_runner.") && typeof version === "string") {
              const key = `${id}@${version}`;
              const validate = validators.get(key);
              expect(validate, `unknown runner schema example ${key}`).toBeDefined();
              expect(validate!(value), `doc example for ${key} invalid: ${JSON.stringify(validate!.errors)}`).toBe(true);
              seen.add(key);
              validatedCount++;
            }
          }
          body = [];
        } else {
          body.push(line);
        }
        continue;
      }
      const match = line.match(/^```(jsonl?)(?:\s+(\S+))?\s*$/);
      if (match) {
        openFence = {
          kind: match[1] as "json" | "jsonl",
          label: match[2] ?? null,
        };
        body = [];
      }
    }

    expect(validatedCount).toBeGreaterThanOrEqual(3);
    for (const spec of RUNNER_SCHEMAS) {
      expect(seen.has(`${spec.id}@${spec.version}`), `missing doc example for ${spec.id}@${spec.version}`).toBe(true);
    }
  });
});
