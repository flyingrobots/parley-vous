import { expect, test } from "bun:test";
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
  const failure = loaded("second", 1, "error", "parley-vous.error");
  expect(onFailureSurface(reported)).toBe(false);
  expect(runOutcomes([reported, failure])).toEqual({ first: "undetermined", second: "failed" });
  const ranking = rankRecords({ view: "what-changed" }, [reported, failure, reported]);
  expect(ranking.ranked.map((entry) => entry.tier)).toEqual(["failure", "surface", "surface"]);
  expect(ranking.records[0]).toBe(failure);
  expect(ranking.records[1]).toBe(reported);
  expect(ranking.records[2]).toBe(reported);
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
