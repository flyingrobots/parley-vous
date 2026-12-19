import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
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

/**
 * Independent decision-table oracle for contracts Tables 3a-i, 3a-ii and 3a-iii.
 */
function oracleProducerPosture(
  inventory: "established" | "unknown",
  lossBy: LossEntry[],
): {
  coverage_inventory: "established" | "unknown";
  coverage_examined: "whole" | "partial" | "unknown";
  loss_bound: "none_in_scope" | "count_only" | "unknown";
} {
  if (inventory === "unknown") {
    return { coverage_inventory: "unknown", coverage_examined: "unknown", loss_bound: "unknown" };
  }
  const hasNotExamined = lossBy.some((e) => NOT_EXAMINED_KINDS.has(e.kind));
  const hasNotClassified = lossBy.some(
    (e) => !NOT_EXAMINED_KINDS.has(e.kind) && !EXAMINED_COARSER_KINDS.has(e.kind),
  );
  const coverage_examined: "whole" | "partial" | "unknown" = hasNotExamined
    ? "partial"
    : hasNotClassified
      ? "unknown"
      : "whole";

  const hasInexact = lossBy.some((e) => e.quantity !== "exact");
  const loss_bound: "none_in_scope" | "count_only" | "unknown" = hasInexact
    ? "unknown"
    : lossBy.length > 0
      ? "count_only"
      : "none_in_scope";

  return { coverage_inventory: "established", coverage_examined, loss_bound };
}

describe("OG-58 hand-written decision-table corpus (#565)", () => {
  test("producer-combinations covers all 30 valid tuples and matches Tables 3a-i to 3a-iii oracle", () => {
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

      // Every tuple's expected posture must match Tables 3a-i, 3a-ii and 3a-iii.
      expect(c.expected).toEqual(oracleProducerPosture(c.input.coverage_inventory, c.input.loss_by));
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

  test("policy-table-3a-iv covers all 6 rows including concrete two-store POL04 noninterference pair", () => {
    interface ExpectedLens {
      coverage: { scope: string; basis: string; inventory: string; examined: string };
      window: { axis: string; from: number; to: number };
      loss: { bound: string; by: LossEntry[] };
    }
    interface NoninterferenceStore {
      description: string;
      store_path: string;
      receipt_files: string[];
      affected_unit_present: boolean;
      expected_lens: ExpectedLens;
    }
    interface PolicyCase {
      id: string;
      table_row: number;
      situation: string;
      noninterference_pair?: {
        query: { window: { axis: string; from: number; to: number } };
        policy: { forbids_class: { unit: string; predicate: string }; disclose_whether_affected: boolean };
        store_with_affected_unit: NoninterferenceStore;
        store_without_affected_unit: NoninterferenceStore;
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
    const pair = row4.noninterference_pair!;
    expect(pair).toBeDefined();
    expect(pair.policy.disclose_whether_affected).toBe(false);
    expect(pair.store_with_affected_unit.affected_unit_present).toBe(true);
    expect(pair.store_without_affected_unit.affected_unit_present).toBe(false);
    expect(pair.must_produce_identical_ledger_and_posture).toBe(true);
    expect(row4.expected.loss_by).toEqual([{ kind: "unknown", unit: "run", quantity: "unknown" }]);
    expect(row4.expected.coverage_examined).toBe("unknown");
    expect(row4.expected.loss_bound).toBe("unknown");

    // Both POL04 stores must exist on disk, share identical permitted receipts, differ only by the forbidden run,
    // and declare deeply identical expected lenses matching POL04.expected.
    const withDir = join(OG58, pair.store_with_affected_unit.store_path, "receipts");
    const withoutDir = join(OG58, pair.store_without_affected_unit.store_path, "receipts");
    const withFiles = readdirSync(withDir).sort();
    const withoutFiles = readdirSync(withoutDir).sort();
    expect(withFiles).toEqual(["01M81NYC9E28S33150VJB58001.jsonl", "01M81NYC9E28S33150VJB58002.jsonl"]);
    expect(withoutFiles).toEqual(["01M81NYC9E28S33150VJB58001.jsonl"]);

    const permittedWith = readFileSync(join(withDir, "01M81NYC9E28S33150VJB58001.jsonl"), "utf8");
    const permittedWithout = readFileSync(join(withoutDir, "01M81NYC9E28S33150VJB58001.jsonl"), "utf8");
    expect(permittedWith).toBe(permittedWithout);

    const forbiddenHead = JSON.parse(
      readFileSync(join(withDir, "01M81NYC9E28S33150VJB58002.jsonl"), "utf8").split("\n")[0]!,
    ) as { tool: string };
    expect(forbiddenHead.tool).toBe("secret-audit");

    expect(pair.store_with_affected_unit.expected_lens).toEqual(pair.store_without_affected_unit.expected_lens);
    expect(pair.store_with_affected_unit.expected_lens.coverage.inventory).toBe(row4.expected.coverage_inventory);
    expect(pair.store_with_affected_unit.expected_lens.coverage.examined).toBe(row4.expected.coverage_examined);
    expect(pair.store_with_affected_unit.expected_lens.loss.bound).toBe(row4.expected.loss_bound);
    expect(pair.store_with_affected_unit.expected_lens.loss.by).toEqual(row4.expected.loss_by);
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

  test("consumer-table-3a-v covers all 6 consumer fallback rows with verified producer/consumer postures", () => {
    interface ConsumerCase {
      id: string;
      table_row: number;
      unknown_member: string;
      lens_input: {
        coverage: { scope: string; basis: string; inventory: string; examined: string };
        window: { axis: string; from?: number; to?: number };
        loss: { bound: string; by: LossEntry[] };
      };
      expected_producer: { coverage_inventory: string; coverage_examined: string; loss_bound: string };
      expected_consumer: {
        coverage_inventory: string;
        coverage_examined: string;
        loss_bound: string;
        ignores_count?: boolean;
        count_exact_and_incomparable?: boolean;
        interprets_other_window_members?: boolean;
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
      expect(c.lens_input.coverage.inventory).toBe(c.expected_producer.coverage_inventory);
      expect(c.lens_input.coverage.examined).toBe(c.expected_producer.coverage_examined);
      expect(c.lens_input.loss.bound).toBe(c.expected_producer.loss_bound);
    }

    // CON01 (row 1): unknown entry kind -> consumer examined unknown, loss.bound stays count_only.
    expect(doc.cases[0]!.expected_producer).toEqual({
      coverage_inventory: "established",
      coverage_examined: "whole",
      loss_bound: "count_only",
    });
    expect(doc.cases[0]!.expected_consumer).toMatchObject({
      coverage_inventory: "established",
      coverage_examined: "unknown",
      loss_bound: "count_only",
    });

    // CON02 (row 2): non-exact quantity ('at_least') -> Table 3a-iii row 2 gives producer loss.bound unknown;
    // Table 3a-v row 2 gives consumer loss.bound unknown and ignores_count=true, while examined stays whole.
    expect(doc.cases[1]!.lens_input.loss.bound).toBe("unknown");
    expect(doc.cases[1]!.expected_producer).toEqual({
      coverage_inventory: "established",
      coverage_examined: "whole",
      loss_bound: "unknown",
    });
    expect(doc.cases[1]!.expected_consumer).toMatchObject({
      coverage_inventory: "established",
      coverage_examined: "whole",
      loss_bound: "unknown",
      ignores_count: true,
    });

    // CON03 (row 3): unknown unit changes neither examined nor loss.bound.
    expect(doc.cases[2]!.expected_producer).toEqual({
      coverage_inventory: "established",
      coverage_examined: "whole",
      loss_bound: "count_only",
    });
    expect(doc.cases[2]!.expected_consumer).toMatchObject({
      coverage_inventory: "established",
      coverage_examined: "whole",
      loss_bound: "count_only",
      count_exact_and_incomparable: true,
    });

    // CON04 (row 4): unknown coverage.scope -> inventory, examined, loss.bound all unknown.
    expect(doc.cases[3]!.expected_consumer).toMatchObject({
      coverage_inventory: "unknown",
      coverage_examined: "unknown",
      loss_bound: "unknown",
    });

    // CON05 (row 5): unknown coverage.basis -> inventory, examined, loss.bound all unknown.
    expect(doc.cases[4]!.expected_consumer).toMatchObject({
      coverage_inventory: "unknown",
      coverage_examined: "unknown",
      loss_bound: "unknown",
    });

    // CON06 (row 6): unknown window.axis -> inventory stays established; examined and loss.bound unknown.
    expect(doc.cases[5]!.expected_consumer).toMatchObject({
      coverage_inventory: "established",
      coverage_examined: "unknown",
      loss_bound: "unknown",
      interprets_other_window_members: false,
    });
  });

  test("edges explicitly records count=0 and counted not_permitted as invalid", () => {
    const doc = readJson<{
      cases: Array<{
        id: string;
        entry: LossEntry;
        expected: { valid_entry: boolean; minimum_count?: number; forbidden_member?: string };
      }>;
    }>(join(TABLES, "edges.json"));
    expect(doc.cases.map((c) => c.id)).toEqual(["EDGE01", "EDGE02"]);
    expect(doc.cases[0]!.entry.count).toBe(0);
    expect(doc.cases[0]!.expected.valid_entry).toBe(false);
    expect(doc.cases[0]!.expected.minimum_count).toBe(1);
    expect(doc.cases[1]!.entry.kind).toBe("not_permitted");
    expect(doc.cases[1]!.entry.count).toBe(1);
    expect(doc.cases[1]!.expected.valid_entry).toBe(false);
    expect(doc.cases[1]!.expected.forbidden_member).toBe("count");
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
