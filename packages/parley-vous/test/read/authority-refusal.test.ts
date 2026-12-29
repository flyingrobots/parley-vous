import { describe, expect, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  loadReceipts,
  openRecords,
  queryReceipts,
  readReceiptFile,
} from "../../src/read/index.ts";

const WINDOW = { from: 0, to: 9_007_199_254_740_991 };

describe("omitted authority refusals (RFC 0001 U2)", () => {
  test("queryReceipts returns a structured refusal instead of throwing when authority is omitted", async () => {
    const dir = mkdtempSync(join(tmpdir(), "pv-auth-refusal-query-"));
    try {
      const outcome = await queryReceipts(
        { asker: { tool: "test" }, view: "everything", window: WINDOW },
        { cwd: dir, env: {} },
      );
      expect(outcome.refused).toBe(true);
      if (!outcome.refused) throw new Error("expected refusal");
      expect(outcome.refusals).toHaveLength(1);
      expect(outcome.refusals[0]).toMatchObject({
        code: "authority.policy_required",
        field: "authority",
      });
      expect(outcome.refusals[0]!.problem.length).toBeGreaterThan(0);
      expect(outcome.refusals[0]!.remedy.length).toBeGreaterThan(0);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  test("openRecords returns a structured refusal instead of throwing when authority is omitted", async () => {
    const dir = mkdtempSync(join(tmpdir(), "pv-auth-refusal-open-"));
    try {
      const outcome = await openRecords(
        {
          asker: { tool: "test" },
          view: "everything",
          window: WINDOW,
          records: [{ run: "01M81NYC9E28S33150VJB00001", seq: 1 }],
        },
        { cwd: dir, env: {} },
      );
      expect(outcome.refused).toBe(true);
      if (!outcome.refused) throw new Error("expected refusal");
      expect(outcome.refusals).toHaveLength(1);
      expect(outcome.refusals[0]).toMatchObject({
        code: "authority.policy_required",
        field: "authority",
      });
      expect(outcome.refusals[0]!.problem.length).toBeGreaterThan(0);
      expect(outcome.refusals[0]!.remedy.length).toBeGreaterThan(0);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  test("standalone loaders throw an error carrying authority.policy_required when authority is omitted", () => {
    const dir = mkdtempSync(join(tmpdir(), "pv-auth-refusal-load-"));
    try {
      const file = join(dir, "empty.jsonl");
      writeFileSync(file, "");
      let loadErr: unknown;
      try {
        loadReceipts({ cwd: dir, env: {} });
      } catch (err) {
        loadErr = err;
      }
      expect(loadErr).toBeInstanceOf(Error);
      expect((loadErr as { outcome?: { code?: string } }).outcome?.code).toBe(
        "authority.policy_required",
      );

      let fileErr: unknown;
      try {
        readReceiptFile(file);
      } catch (err) {
        fileErr = err;
      }
      expect(fileErr).toBeInstanceOf(Error);
      expect((fileErr as { outcome?: { code?: string } }).outcome?.code).toBe(
        "authority.policy_required",
      );
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});
