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

  test("standalone loaders throw an error carrying authority.policy_required and structured refusals when authority is omitted", () => {
    const dir = mkdtempSync(join(tmpdir(), "pv-auth-refusal-load-"));
    try {
      const file = join(dir, "empty.jsonl");
      writeFileSync(file, "");
      const assertStandaloneRefusal = (err: unknown) => {
        expect(err).toBeInstanceOf(Error);
        const typed = err as Error & {
          outcome?: { code?: string; pointers?: string[] };
          refusals?: Array<{ code: string; field: string; problem: string; remedy: string }>;
        };
        expect(typed.outcome?.code).toBe("authority.policy_required");
        expect(typed.outcome?.pointers).toEqual(["/authority"]);
        expect(typed.refusals).toHaveLength(1);
        const refusal = typed.refusals![0]!;
        expect(refusal).toMatchObject({
          code: "authority.policy_required",
          field: "authority",
        });
        expect(refusal.problem.length).toBeGreaterThan(0);
        expect(refusal.remedy.length).toBeGreaterThan(0);
        expect(typed.message).toContain(refusal.problem);
        expect(typed.message).toContain(refusal.remedy);
      };

      let loadErr: unknown;
      try {
        loadReceipts({ cwd: dir, env: {} });
      } catch (err) {
        loadErr = err;
      }
      assertStandaloneRefusal(loadErr);

      let fileErr: unknown;
      try {
        readReceiptFile(file);
      } catch (err) {
        fileErr = err;
      }
      assertStandaloneRefusal(fileErr);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});
