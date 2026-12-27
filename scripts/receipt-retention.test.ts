// Contract validation suite for `parley-vous.receipt.retention` (1.0.0 draft, #574 / T11a / OG-64).
//
// Validates:
// 1. The generated schema `schemas/parley-vous.receipt.retention.schema.json` compiles under strict
//    Ajv 2020-12 with spec §4.7 format validators, matches the writer subset (`schemaSubsetGap`),
//    pins `_schema` (`id: "parley-vous.receipt.retention"`, `version: "1.0.0"`), keeps `phase`
//    closed to `intended`/`observed`, keeps `persisted` and `custody` reserved-open, and keeps
//    `outcome` closed to `observed_absent`/`observed_present`/`unknown`.
// 2. Every hand-written OG-64 / Table 5d fixture in `conformance/og/OG-64/records.jsonl` satisfies
//    both its schema-level expectation (`schema_valid`) and its Table 5d semantic expectation
//    (`table5d_valid`), including the unknown `persisted` value staying valid.

import { describe, expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { schemaSubsetGap } from "./lib/check.ts";
import { readSchemaText } from "./json-value.ts";

interface RetentionFixture {
  readonly name: string;
  readonly group: "golden" | "schema_negative" | "table5d_negative";
  readonly schema_valid: boolean;
  readonly table5d_valid: boolean;
  readonly because: string;
  readonly record: Record<string, unknown>;
}

const SCHEMA_PATH = resolve("schemas/parley-vous.receipt.retention.schema.json");
const FIXTURES_PATH = resolve("conformance/og/OG-64/records.jsonl");

function isEvenLowerHex(text: string): boolean {
  return text.length % 2 === 0 && /^[0-9a-f]*$/.test(text);
}

function makeStrictAjv(): Ajv2020 {
  const ajv = new Ajv2020({ strict: true, allErrors: true });
  ajv.addFormat("parley-vous-hex", isEvenLowerHex);
  return ajv;
}

function loadFixtures(): RetentionFixture[] {
  return readFileSync(FIXTURES_PATH, "utf8")
    .split("\n")
    .filter((line) => line.trim() !== "")
    .map((line) => JSON.parse(line) as RetentionFixture);
}

function recordKey(run: string, seq: number): string {
  return `${run}:${seq}`;
}

function requiredPartsForSubjectKind(kind: unknown): readonly string[] | null {
  if (kind === "receipt") return ["receipt", "sidecars"];
  if (kind === "segment") return ["segment"];
  return null;
}

function deriveSubjectOutcome(
  partOutcomes: readonly string[],
): "observed_present" | "observed_absent" | "unknown" {
  if (partOutcomes.some((outcome) => outcome === "observed_present")) return "observed_present";
  if (partOutcomes.every((outcome) => outcome === "observed_absent")) return "observed_absent";
  return "unknown";
}

/** Semantic check of Table 5d (docs/rfc/0001-contracts.md) beyond what SDL directives encode. */
function satisfiesTable5d(
  record: Record<string, unknown>,
  recordIndex?: ReadonlyMap<string, Record<string, unknown>>,
): boolean {
  const phase = record.phase;
  const has = (k: string) => Object.hasOwn(record, k);

  if (phase === "intended") {
    if (!has("pass") || !has("policy") || !has("custody") || !has("persisted")) return false;
    if (has("of") || has("outcomes") || has("absent_count") || has("present_count") || has("unknown_count")) {
      return false;
    }
    const hasSubjects = has("subjects");
    const hasSubjectCount = has("subject_count");
    if (hasSubjects === hasSubjectCount) return false;

    if (hasSubjects) {
      const subjects = record.subjects;
      if (!Array.isArray(subjects) || subjects.length === 0) return false;
      const seenSlots = new Set<string>();
      const custody = record.custody;
      for (const item of subjects) {
        if (typeof item !== "object" || item === null || Array.isArray(item)) return false;
        const s = item as Record<string, unknown>;
        if (typeof s.slot !== "string" || s.slot.length === 0) return false;
        if (seenSlots.has(s.slot)) return false;
        seenSlots.add(s.slot);
        if (custody === "history" && s.kind !== "segment") return false;
        if ((custody === "repository-receipts" || custody === "state-receipts") && s.kind !== "receipt") {
          return false;
        }
        if (s.kind === "receipt" && (!s.run || !s.tool)) return false;
        if (s.kind === "segment" && !s.unit) return false;
        if (s.id !== undefined) {
          if (typeof s.id !== "object" || s.id === null || Array.isArray(s.id)) return false;
          const id = s.id as Record<string, unknown>;
          if (id.alg === "sha256" && (typeof id.hex !== "string" || !/^[0-9a-f]{64}$/.test(id.hex))) {
            return false;
          }
        }
      }
      return true;
    }
    return typeof record.subject_count === "number" && record.subject_count >= 1;
  }

  if (phase === "observed") {
    if (!has("of")) return false;
    if (has("pass") || has("policy") || has("custody") || has("subjects") || has("subject_count") || has("persisted")) {
      return false;
    }
    const hasOutcomes = has("outcomes");
    const hasAnyCount = has("absent_count") || has("present_count") || has("unknown_count");
    if (hasOutcomes && hasAnyCount) return false;
    if (!hasOutcomes && !hasAnyCount) return false;
    const ofRef = record.of as { run?: unknown; seq?: unknown };
    const target =
      typeof ofRef?.run === "string" && typeof ofRef?.seq === "number"
        ? recordIndex?.get(recordKey(ofRef.run, ofRef.seq))
        : undefined;

    if (hasOutcomes) {
      const outcomes = record.outcomes;
      if (!Array.isArray(outcomes) || outcomes.length === 0) return false;
      for (const item of outcomes) {
        if (typeof item !== "object" || item === null || Array.isArray(item)) return false;
        const o = item as Record<string, unknown>;
        if (o.outcome !== "observed_absent" && o.outcome !== "observed_present" && o.outcome !== "unknown") {
          return false;
        }
        if (!Array.isArray(o.parts) || o.parts.length === 0) return false;
        const partOutcomes: string[] = [];
        for (const p of o.parts) {
          if (typeof p !== "object" || p === null || Array.isArray(p)) return false;
          const part = p as Record<string, unknown>;
          if (part.outcome !== "observed_absent" && part.outcome !== "observed_present" && part.outcome !== "unknown") {
            return false;
          }
          partOutcomes.push(part.outcome);
        }
        if (o.outcome !== deriveSubjectOutcome(partOutcomes)) return false;
      }
      if (!target) return true;
      if (target.event !== "receipt.retention" || target.phase !== "intended") return false;
      if (!Array.isArray(target.subjects)) return false;

      const intendedSubjects = new Map<string, Record<string, unknown>>();
      for (const item of target.subjects) {
        if (typeof item !== "object" || item === null || Array.isArray(item)) return false;
        const subject = item as Record<string, unknown>;
        if (typeof subject.slot !== "string" || subject.slot.length === 0) return false;
        if (intendedSubjects.has(subject.slot)) return false;
        intendedSubjects.set(subject.slot, subject);
      }

      if (outcomes.length !== intendedSubjects.size) return false;
      const seenSlots = new Set<string>();
      for (const item of outcomes) {
        const o = item as Record<string, unknown>;
        if (typeof o.slot !== "string" || seenSlots.has(o.slot)) return false;
        const subject = intendedSubjects.get(o.slot);
        if (!subject) return false;
        seenSlots.add(o.slot);

        const expectedParts = requiredPartsForSubjectKind(subject.kind);
        if (!expectedParts) return false;
        const parts = o.parts as Array<Record<string, unknown>>;
        if (parts.length !== expectedParts.length) return false;
        const seenParts = new Set<string>();
        for (const part of parts) {
          if (typeof part.part !== "string" || seenParts.has(part.part)) return false;
          if (!expectedParts.includes(part.part)) return false;
          seenParts.add(part.part);
        }
      }
      return seenSlots.size === intendedSubjects.size;
    }

    if (!has("absent_count") || !has("present_count") || !has("unknown_count")) return false;
    if (!target) return true;
    if (target.event !== "receipt.retention" || target.phase !== "intended") return false;
    if (typeof target.subject_count !== "number") return false;
    const total =
      (record.absent_count as number) +
      (record.present_count as number) +
      (record.unknown_count as number);
    return total === target.subject_count;
  }

  return false;
}

describe("parley-vous.receipt.retention 1.0.0 draft (OG-64 / Table 5d, #574)", () => {
  test("generated schema compiles strictly, pins _schema, keeps phase closed and persisted/custody reserved-open", () => {
    const text = readFileSync(SCHEMA_PATH, "utf8");
    expect(readSchemaText(text).ok).toBe(true);
    const schema = JSON.parse(text) as Record<string, unknown>;

    const ajv = makeStrictAjv();
    expect(ajv.validateSchema(schema)).toBe(true);
    expect(() => ajv.compile(schema)).not.toThrow();
    expect(schemaSubsetGap(schema)).toBeNull();

    const required = schema.required as string[];
    expect(required).toContain("phase");
    expect(required).not.toContain("persisted");

    const props = schema.properties as Record<string, Record<string, unknown>>;
    expect(props.phase?.enum).toEqual(["intended", "observed"]);
    expect(props.persisted?.enum).toBeUndefined();
    expect(props.custody?.enum).toBeUndefined();
    expect(props.event?.const).toBe("receipt.retention");

    const schemaRef = props._schema?.properties as Record<string, Record<string, unknown>> | undefined;
    expect(schemaRef?.id?.const).toBe("parley-vous.receipt.retention");
    expect(schemaRef?.version?.const).toBe("1.0.0");
  });

  test("OG-64 fixtures satisfy schema and Table 5d expectations, including unknown persisted", () => {
    const schema = JSON.parse(readFileSync(SCHEMA_PATH, "utf8")) as Record<string, unknown>;
    const validate = makeStrictAjv().compile(schema);
    const fixtures = loadFixtures();
    expect(fixtures.length).toBeGreaterThanOrEqual(50);

    const unknownPersisted = fixtures.find((f) => f.name === "og64-intended-unknown-persisted");
    expect(unknownPersisted).toBeDefined();

    const recordIndex = new Map<string, Record<string, unknown>>();
    for (const fixture of fixtures) {
      if (fixture.schema_valid && fixture.table5d_valid) {
        const { run, seq } = fixture.record;
        if (typeof run === "string" && typeof seq === "number") {
          recordIndex.set(recordKey(run, seq), fixture.record);
        }
      }
    }

    for (const fixture of fixtures) {
      const schemaOk = Boolean(validate(fixture.record));
      expect(schemaOk, `${fixture.name}: schema_valid expected ${fixture.schema_valid} (${JSON.stringify(validate.errors)})`).toBe(
        fixture.schema_valid,
      );
      if (fixture.schema_valid) {
        const tableOk = satisfiesTable5d(fixture.record, recordIndex);
        expect(tableOk, `${fixture.name}: table5d_valid expected ${fixture.table5d_valid}`).toBe(
          fixture.table5d_valid,
        );
      }
    }
  });
});
