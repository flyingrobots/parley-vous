import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readReceiptFile } from "../helpers/authority.ts";
import { readerRule } from "../../src/core/reader-rank.ts";
import { foldRuns } from "../../src/read/fold.ts";
import type { LoadedRecord } from "../../src/read/load.ts";
import { onFailureSurface, rankRecords, runOutcomes } from "../../src/read/rank.ts";

function loaded(run: string, seq: number, event: string, id: string, fields: Record<string, unknown> = {}): LoadedRecord {
  return {
    run, seq, event, t: seq, file: "/receipt.jsonl", line: seq, copies: 1,
    projected: false, projectedBy: [], fromSidecar: false,
    record: { run, seq, event, t: seq, _schema: { id, version: "1.0.0" }, ...fields },
    validation: { state: "unvalidated", schema: null, why: "no_schema_ref" },
  };
}

test("a tool-owned record named error never supplies protocol failure evidence", () => {
  const reported = loaded("first", 1, "error", "tool.result");
  const failure = loaded("second", 1, "error", "parley-vous.error", {
    producer: { tool: "t", v: "1.0.0", hostname: "localhost" },
    code: "tool.failed",
    problem: "failed",
  });
  expect(onFailureSurface(reported)).toBe(false);
  expect(runOutcomes([reported, failure])).toEqual({ first: "undetermined", second: "failed" });
  const ranking = rankRecords({ view: "what-changed" }, [reported, failure, reported]);
  expect(ranking.ranked.map((entry) => entry.tier)).toEqual(["failure", "surface", "surface"]);
  expect(ranking.records[0]).toBe(failure);
  expect(ranking.records[1]).toBe(reported);
  expect(ranking.records[2]).toBe(reported);
});

test("an invalid protocol end missing required fields yields undetermined in standalone outcomes and ranking", () => {
  const validEnd = loaded("ok", 1, "end", "parley-vous.end", {
    producer: { tool: "t", v: "1.0.0", hostname: "localhost" },
    status: 0,
    receipt: "/ok.jsonl",
    redacted: false,
  });
  const missingRedacted = loaded("bad", 1, "end", "parley-vous.end", {
    producer: { tool: "t", v: "1.0.0", hostname: "localhost" },
    status: 0,
    receipt: "/bad.jsonl",
  });
  expect(runOutcomes([validEnd, missingRedacted])).toEqual({ ok: "succeeded", bad: "undetermined" });
  const ranking = rankRecords({ view: "what-changed" }, [validEnd, missingRedacted]);
  expect(ranking.counts.succeededRuns).toBe(1);
  expect(ranking.counts.undeterminedRuns).toBe(1);
  expect(ranking.counts.failedRuns).toBe(0);
});

test("folding compares the full body of a tool-owned result named sidecar", () => {
  const invocation = "a".repeat(64);
  const records = [
    loaded("first", 1, "receipt.head", "parley-vous.receipt.head", { inv: invocation }),
    loaded("first", 2, "sidecar", "tool.result", { amount: 9007199254740993n }),
    loaded("second", 1, "receipt.head", "parley-vous.receipt.head", { inv: invocation }),
    loaded("second", 2, "sidecar", "tool.result", { amount: 9007199254740994n }),
  ];
  expect(foldRuns(records, { first: "succeeded", second: "succeeded" }, "everything").folded).toBe(0);
});

test("publicly loaded sidecars fold their restored results without exposing bridge provenance", () => {
  const dir = mkdtempSync(join(tmpdir(), "parley-rank-"));
  const runs = ["01M81NYC9E28S33150VJB00001", "01M81NYC9E28S33150VJB00002"];
  const invocation = "a".repeat(64);
  const records = runs.map((run, i) => {
    const t = i + 1;
    mkdirSync(join(dir, run));
    const body = JSON.stringify({ event: "result", run, seq: 2, t, amount: 42 });
    const name = `${run}/2.json`;
    writeFileSync(join(dir, name), body);
    const file = join(dir, `${run}.jsonl`);
    const head = { event: "receipt.head", run, seq: 1, t, inv: invocation, inv_derivation: "core/1", _schema: { id: "parley-vous.receipt.head", version: "1.0.0" } };
    const sidecar = {
      event: "sidecar", run, seq: 3, t, source: 2, path: name,
      bytes: Buffer.byteLength(body), sha256: createHash("sha256").update(body).digest("hex"),
      _schema: { id: "parley-vous.sidecar", version: "1.0.0" },
    };
    const end = { event: "end", run, seq: 4, t, status: 0, redacted: false, _schema: { id: "parley-vous.end", version: "1.0.0" } };
    writeFileSync(file, [head, sidecar, end].map((line) => JSON.stringify(line)).join("\n") + "\n");
    const loaded = readReceiptFile(file).bundles[0]!.records;
    const restored = loaded.find((entry) => entry.event === "result")!;
    expect(restored.fromSidecar).toBe(true);
    expect(Object.hasOwn(restored, "restoredBy")).toBe(false);
    return loaded;
  });
  const both = records.flat();
  const result = foldRuns(both, runOutcomes(both), "everything");
  expect(result.folded).toBe(records[0]!.length);
  expect(result.records[0]).toBe(records[1]![0]!);
  expect(result.folds.get(runs[1]!)).toEqual({ others: 1, records: 4, stands_for: [runs[0]!] });
});

test("foldRuns keeps non-candidate runs in rank order while folding shared-inv groups through the core", () => {
  const shared = "b".repeat(64);
  const unique = "c".repeat(64);
  const plain1 = loaded("plain", 1, "receipt.head", "parley-vous.receipt.head");
  const plain2 = loaded("plain", 2, "end", "parley-vous.end", { status: 0, redacted: false });
  const solo1 = loaded("solo", 1, "receipt.head", "parley-vous.receipt.head", { inv: unique, inv_derivation: "core/1" });
  const solo2 = loaded("solo", 2, "end", "parley-vous.end", { status: 0, redacted: false });
  const first1 = loaded("first", 1, "receipt.head", "parley-vous.receipt.head", { inv: shared, inv_derivation: "core/1" });
  const first2 = loaded("first", 2, "end", "parley-vous.end", { status: 0, redacted: false });
  const second1 = loaded("second", 1, "receipt.head", "parley-vous.receipt.head", { inv: shared, inv_derivation: "core/1" });
  const second2 = loaded("second", 2, "end", "parley-vous.end", { status: 0, redacted: false });
  // Interleaved rank order; `first` appears before `second`, and `second` wins by run id tie-break.
  const ranked = [plain1, first1, solo1, second1, plain2, first2, solo2, second2];
  const outcomes = { plain: "succeeded", solo: "succeeded", first: "succeeded", second: "succeeded" } as const;

  const noOutcomes = foldRuns(ranked);
  expect(noOutcomes.records).toBe(ranked);
  expect(noOutcomes.folded).toBe(0);
  expect(noOutcomes.folds.size).toBe(0);

  const folded = foldRuns(ranked, outcomes, "everything");
  expect(folded.folded).toBe(2);
  expect(folded.records).toEqual([plain1, solo1, second1, plain2, solo2, second2]);
  expect(folded.records[0]).toBe(plain1);
  expect(folded.records[2]).toBe(second1);
  expect([...folded.folds.entries()]).toEqual([["second", { others: 1, records: 2, stands_for: ["first"] }]]);

  const held = foldRuns(ranked, outcomes, "everything", new Set(["first"]));
  expect(held.records).toBe(ranked);
  expect(held.folded).toBe(0);
  expect(held.folds.size).toBe(0);
});

test("foldRuns agrees with direct core fold on boxed String inv (with or without bigint), never calls toJSON hooks, and validates invalid outcomes/view", () => {
  const shared = "d".repeat(64);
  for (const extra of [{}, { big: 9007199254740993n }]) {
    const boxedRecords = [
      loaded("r1", 1, "receipt.head", "parley-vous.receipt.head", { inv: new String(shared), ...extra }),
      loaded("r1", 2, "result", "t.res", { n: 1 }),
      loaded("r2", 1, "receipt.head", "parley-vous.receipt.head", { inv: new String(shared), ...extra }),
      loaded("r2", 2, "result", "t.res", { n: 1 }),
    ];
    const outcomes = { r1: "succeeded", r2: "succeeded" } as const;
    const folded = foldRuns(boxedRecords, outcomes, "everything");
    const direct = readerRule("fold", boxedRecords, { outcomes, view: "everything" }).folding as { folded: number };
    expect(folded.folded).toBe(0);
    expect(direct.folded).toBe(0);
  }

  let toJsonCalled = 0;
  const toJsonRecords = [
    loaded("j1", 1, "receipt.head", "parley-vous.receipt.head", { inv: { toJSON() { toJsonCalled++; return shared; } } }),
    loaded("j1", 2, "result", "t.res", { n: 1 }),
    loaded("j2", 1, "receipt.head", "parley-vous.receipt.head", { inv: { toJSON() { toJsonCalled++; return shared; } } }),
    loaded("j2", 2, "result", "t.res", { n: 1 }),
  ];
  const jOutcomes = { j1: "succeeded", j2: "succeeded" } as const;
  expect(foldRuns(toJsonRecords, jOutcomes, "everything").folded).toBe(0);
  expect((readerRule("fold", toJsonRecords, { outcomes: jOutcomes, view: "everything" }).folding as { folded: number }).folded).toBe(0);
  expect(toJsonCalled).toBe(0);

  const uniqueRecords = [loaded("u1", 1, "receipt.head", "parley-vous.receipt.head", { inv: "e".repeat(64) })];
  expect(() => foldRuns(uniqueRecords, { u1: "bogus" as unknown as "succeeded" }, "everything")).toThrow("bridge.payload_invalid");
  expect(() => foldRuns(uniqueRecords, { u1: "succeeded" }, "not-a-view" as unknown as "everything")).toThrow("bridge.payload_invalid");
});
