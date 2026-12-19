import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { run } from "./conformance.ts";

const OG58 = join(import.meta.dir, "..", "conformance", "og", "OG-58");
const TABLES = join(OG58, "tables");

type LossEntry = {
  kind: string;
  unit: string;
  quantity: string;
  count?: number;
};

const NOT_EXAMINED_KINDS = new Set(["unavailable", "invalid", "conflicting", "not_retained", "not_permitted"]);
const EXAMINED_COARSER_KINDS = new Set(["budget", "folded", "filtered", "redacted"]);

function readJson<T>(path: string): T {
  return JSON.parse(readFileSync(path, "utf8")) as T;
}

describe("OG-58 hand-written decision-table corpus (#565)", () => {
  test("producer-combinations covers all 30 valid tuples and excludes the 2 impossible tuples", () => {
    interface ProducerCase {
      id: string;
      dimensions: {
        inventory: "established" | "unknown";
        has_not_examined: boolean;
        has_not_classified: boolean;
        has_examined_coarser: boolean;
        has_inexact_quantity: boolean;
      };
      input: {
        coverage_inventory: "established" | "unknown";
        loss_by: LossEntry[];
      };
      expected: {
        coverage_inventory: "established" | "unknown";
        coverage_examined: "whole" | "partial" | "unknown";
        loss_bound: "none_in_scope" | "count_only" | "unknown";
      };
      because: string;
    }
    interface ProducerTable {
      case: string;
      excluded_nonexistent_combinations: Array<{
        inventory: string;
        has_not_examined: boolean;
        has_not_classified: boolean;
        has_examined_coarser: boolean;
        has_inexact_quantity: boolean;
        because: string;
      }>;
      cases: ProducerCase[];
    }

    const doc = readJson<ProducerTable>(join(TABLES, "producer-combinations.json"));
    expect(doc.case).toBe("OG-58");
    expect(doc.excluded_nonexistent_combinations).toHaveLength(2);
    expect(doc.cases).toHaveLength(30);

    const seenKeys = new Set<string>();
    const seenIds = new Set<string>();
    for (const c of doc.cases) {
      expect(seenIds.has(c.id)).toBe(false);
      seenIds.add(c.id);
      expect(c.because.trim().length).toBeGreaterThan(0);

      const d = c.dimensions;
      const key = `${d.inventory}|${d.has_not_examined}|${d.has_not_classified}|${d.has_examined_coarser}|${d.has_inexact_quantity}`;
      expect(seenKeys.has(key)).toBe(false);
      seenKeys.add(key);

      // Impossible combination (empty loss_by with inexact quantity) must never appear.
      const hasAnyEntry = d.has_not_examined || d.has_not_classified || d.has_examined_coarser;
      if (!hasAnyEntry) {
        expect(d.has_inexact_quantity).toBe(false);
        expect(c.input.loss_by).toHaveLength(0);
      } else {
        expect(c.input.loss_by.length).toBeGreaterThan(0);
      }

      // Input loss_by matches declared boolean dimensions and LossEntry shape rules.
      expect(c.input.coverage_inventory).toBe(d.inventory);
      const actualNotExamined = c.input.loss_by.some((e) => NOT_EXAMINED_KINDS.has(e.kind));
      const actualCoarser = c.input.loss_by.some((e) => EXAMINED_COARSER_KINDS.has(e.kind));
      const actualNotClassified = c.input.loss_by.some(
        (e) => !NOT_EXAMINED_KINDS.has(e.kind) && !EXAMINED_COARSER_KINDS.has(e.kind),
      );
      const actualInexact = c.input.loss_by.some((e) => e.quantity !== "exact");

      expect(actualNotExamined).toBe(d.has_not_examined);
      expect(actualCoarser).toBe(d.has_examined_coarser);
      expect(actualNotClassified).toBe(d.has_not_classified);
      expect(actualInexact).toBe(d.has_inexact_quantity);

      for (const e of c.input.loss_by) {
        if (e.quantity === "exact") {
          expect(typeof e.count).toBe("number");
          expect(e.count!).toBeGreaterThanOrEqual(1);
        } else {
          expect(e.count).toBeUndefined();
        }
        if (e.kind === "not_permitted") {
          expect(e.quantity).toBe("unknown");
          expect(e.count).toBeUndefined();
        }
      }

      expect(c.expected.coverage_inventory).toBe(d.inventory);
    }

    // Verify full 32 - 2 = 30 coverage.
    for (const inv of ["established", "unknown"] as const) {
      for (const ne of [false, true]) {
        for (const nc of [false, true]) {
          for (const co of [false, true]) {
            for (const inex of [false, true]) {
              const key = `${inv}|${ne}|${nc}|${co}|${inex}`;
              const impossible = !ne && !nc && !co && inex;
              expect(seenKeys.has(key)).toBe(!impossible);
            }
          }
        }
      }
    }
  });

  test("policy-table-3a-iv covers all 6 rows including row-4 noninterference pair", () => {
    interface PolicyCase {
      id: string;
      table_row: number;
      situation: string;
      noninterference_pair?: {
        store_with_affected_unit: { affected_unit_present: boolean };
        store_without_affected_unit: { affected_unit_present: boolean };
        must_produce_identical_ledger_and_posture: boolean;
      };
      expected: {
        authority_narrowing?: string;
        loss_by: LossEntry[];
        coverage_inventory: string;
        coverage_examined: string;
        loss_bound: string;
      };
      because: string;
    }

    const doc = readJson<{ case: string; cases: PolicyCase[] }>(join(TABLES, "policy-table-3a-iv.json"));
    expect(doc.case).toBe("OG-58");
    expect(doc.cases.map((c) => c.table_row)).toEqual([1, 2, 3, 4, 5, 6]);

    const row3 = doc.cases[2]!;
    expect(row3.expected.loss_by).toEqual([{ kind: "not_permitted", unit: "sidecar", quantity: "unknown" }]);
    expect(row3.expected.coverage_examined).toBe("partial");
    expect(row3.expected.loss_bound).toBe("unknown");

    const row4 = doc.cases[3]!;
    expect(row4.noninterference_pair?.store_with_affected_unit.affected_unit_present).toBe(true);
    expect(row4.noninterference_pair?.store_without_affected_unit.affected_unit_present).toBe(false);
    expect(row4.noninterference_pair?.must_produce_identical_ledger_and_posture).toBe(true);
    expect(row4.expected.loss_by).toEqual([{ kind: "unknown", unit: "run", quantity: "unknown" }]);
    expect(row4.expected.coverage_examined).toBe("unknown");
    expect(row4.expected.loss_bound).toBe("unknown");
  });

  test("drilldown-records covers all 5 drill-down outcomes under scope records", () => {
    interface DrilldownCase {
      id: string;
      drilldown_outcome: string;
      expected: {
        coverage_scope: string;
        loss_by: LossEntry[];
        coverage_examined: string;
        loss_bound: string;
      };
      because: string;
    }

    const doc = readJson<{ case: string; cases: DrilldownCase[] }>(join(TABLES, "drilldown-records.json"));
    expect(doc.case).toBe("OG-58");
    expect(doc.cases.map((c) => c.drilldown_outcome)).toEqual([
      "opened",
      "over_budget",
      "sidecar_unavailable",
      "run_not_found",
      "seq_not_found",
    ]);

    for (const c of doc.cases) {
      expect(c.expected.coverage_scope).toBe("records");
      if (c.drilldown_outcome === "opened") {
        expect(c.expected.loss_by).toEqual([]);
        expect(c.expected.coverage_examined).toBe("whole");
        expect(c.expected.loss_bound).toBe("none_in_scope");
      } else {
        expect(c.expected.coverage_examined).toBe("partial");
        expect(c.expected.loss_bound).toBe("count_only");
        expect(c.expected.loss_by[0]?.kind).toBe("unavailable");
      }
    }
    const overBudget = doc.cases.find((c) => c.drilldown_outcome === "over_budget")!;
    expect(overBudget.expected.loss_by[0]?.unit).toBe("record");
    const sidecarUnavail = doc.cases.find((c) => c.drilldown_outcome === "sidecar_unavailable")!;
    expect(sidecarUnavail.expected.loss_by[0]?.unit).toBe("sidecar");
  });

  test("consumer-table-3a-v covers all 6 consumer fallback rows with producer/consumer split", () => {
    interface ConsumerCase {
      id: string;
      table_row: number;
      unknown_member: string;
      expected_producer: { coverage_inventory: string; coverage_examined: string; loss_bound: string };
      expected_consumer: {
        coverage_inventory: string;
        coverage_examined: string;
        loss_bound: string;
        line_invalid: boolean;
        rewrite_line: boolean;
      };
      because: string;
    }

    const doc = readJson<{ case: string; cases: ConsumerCase[] }>(join(TABLES, "consumer-table-3a-v.json"));
    expect(doc.case).toBe("OG-58");
    expect(doc.cases.map((c) => c.table_row)).toEqual([1, 2, 3, 4, 5, 6]);
    expect(doc.cases.map((c) => c.unknown_member)).toEqual([
      "loss.by[].kind",
      "loss.by[].quantity",
      "loss.by[].unit",
      "coverage.scope",
      "coverage.basis",
      "window.axis",
    ]);
    for (const c of doc.cases) {
      expect(c.expected_consumer.line_invalid).toBe(false);
      expect(c.expected_consumer.rewrite_line).toBe(false);
    }
    // Row 1: producer whole -> consumer unknown, loss.bound stays count_only.
    expect(doc.cases[0]!.expected_producer.coverage_examined).toBe("whole");
    expect(doc.cases[0]!.expected_consumer.coverage_examined).toBe("unknown");
    expect(doc.cases[0]!.expected_consumer.loss_bound).toBe("count_only");
    // Row 3: unknown unit changes nothing.
    expect(doc.cases[2]!.expected_consumer.coverage_examined).toBe("whole");
    expect(doc.cases[2]!.expected_consumer.loss_bound).toBe("count_only");
  });

  test("edges explicitly records count=0 as invalid", () => {
    const doc = readJson<{ cases: Array<{ id: string; entry: LossEntry; expected: { valid_entry: boolean; minimum_count: number } }> }>(
      join(TABLES, "edges.json"),
    );
    expect(doc.cases).toHaveLength(1);
    expect(doc.cases[0]!.entry.count).toBe(0);
    expect(doc.cases[0]!.expected.valid_entry).toBe(false);
    expect(doc.cases[0]!.expected.minimum_count).toBe(1);
  });

  test("conformance runner discovers all 4 runnable OG-58 fixtures with zero index problems", async () => {
    const lines = await run({ root: join(import.meta.dir, ".."), phase: "development" });
    const problems = lines.filter((l) => l.event === "index.problem");
    expect(problems).toEqual([]);
    const summary = lines.find((l) => l.event === "summary");
    expect(summary?.event === "summary" && summary.passed).toBe(true);
    const og58Case = lines.find((l) => l.event === "case" && l.case === "OG-58" && !l.portion);
    expect(og58Case?.event === "case" && og58Case.state).toBe("failing");
    const og58Fixtures = new Set(
      lines
        .filter((l) => l.event === "fixture" && l.case === "OG-58")
        .map((l) => (l.event === "fixture" ? l.fixture : "")),
    );
    expect(og58Fixtures.size).toBe(4);
  });
});
