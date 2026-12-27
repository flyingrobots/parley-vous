import { describe, expect, test } from "bun:test";
import {
  existsSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  symlinkSync,
  utimesSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { nodePorts, pathPorts } from "../../src/core/node-host.ts";
import { response } from "../../src/core/opened-run.ts";
import { declareTool, loadWriterBridge, planInvocation } from "../../src/core/writer-plan.ts";
import { exactNoHooks } from "../../src/write/exact.ts";
import type { Outcome, StartOutcome } from "../../src/bridge.generated.ts";
import { main, type ToolSpec } from "../../src/write/index.ts";

const DAY_MS = 86_400_000;
const NOW = Date.UTC(2026, 0, 10, 12, 0, 0);

const SPEC: ToolSpec = {
  name: "t",
  version: "0.0.1",
  retention: { count: 100 },
  commands: {
    count: {
      intent: "Count items",
      effects: { reads: [], writes: [], network: false, idempotent: true },
      emits: [{ id: "t.count", version: "1.0.0" }],
    },
  },
};

function makeScratch() {
  const dir = mkdtempSync(join(tmpdir(), "pv-610-history-"));
  const state = join(dir, "state");
  const hist = join(dir, "history");
  mkdirSync(state);
  mkdirSync(hist);
  return { dir, hist, env: { XDG_STATE_HOME: state } };
}

function makeSink() {
  const lines: string[] = [];
  return {
    lines,
    write(line: string) {
      lines.push(line);
    },
    objs() {
      return lines.join("").split("\n").filter(Boolean).map((l) => JSON.parse(l) as Record<string, unknown>);
    },
  };
}

function plantSegment(hist: string, name: string, mtimeMs: number, contents = "{}\n"): string {
  const path = join(hist, name);
  writeFileSync(path, contents);
  const sec = Math.floor(mtimeMs / 1000);
  utimesSync(path, sec, sec);
  return path;
}

function receiptRecords(path: string): Record<string, unknown>[] {
  return readFileSync(path, "utf8")
    .trimEnd()
    .split("\n")
    .filter(Boolean)
    .map((l) => JSON.parse(l) as Record<string, unknown>);
}

function historySteps(records: Record<string, unknown>[]): Record<string, unknown>[] {
  return records.filter(
    (r) => r.event === "receipt.step" && /^history retention:/.test(String(r.decision ?? "")),
  );
}

describe("TypeScript adapter history-segment retention (#610)", () => {
  test("pathPorts without directory-relative operations emits history.unavailable and preserves all segments", () => {
    const { dir, hist, env } = makeScratch();
    const oldMs = NOW - 9 * DAY_MS;
    const oldest = plantSegment(hist, "2026-01-01.jsonl", oldMs, '{"old":1}\n');
    const second = plantSegment(hist, "2026-01-02.jsonl", oldMs + DAY_MS, '{"old":2}\n');

    const stdout = makeSink();
    const stderr = makeSink();
    const ports = pathPorts({
      cwd: dir,
      env: { ...env, PARLEY_VOUS_HISTORY: hist, PARLEY_VOUS_HISTORY_DAYS: "3" },
      stdout,
      stderr,
      now: () => NOW,
    });
    expect(ports.supportsRenameIn()).toBe(false);

    const bridge = loadWriterBridge(ports);
    const declaration = declareTool(SPEC);
    const plan = planInvocation(bridge, declaration, ["count"]);
    expect(plan.selection).toBeDefined();

    const start = response<StartOutcome>(
      bridge.start(
        declaration,
        Buffer.from(exactNoHooks({ argv: ["count"], hostname: "test", pid: 1 })),
      ),
    );
    expect(start.outcome.code).toBe("run.started");
    expect(start.run).toBeDefined();
    expect(start.receiptPath).toBeDefined();
    const run = start.run!;
    const receiptPath = start.receiptPath!;
    try {
      const endResult = response<{ outcome: Outcome; status?: number }>(bridge.end(run, 0));
      expect(endResult.status).toBe(0);
    } finally {
      bridge.close(run);
    }

    expect(existsSync(oldest)).toBe(true);
    expect(existsSync(second)).toBe(true);
    expect(readFileSync(oldest, "utf8")).toBe('{"old":1}\n');
    expect(readFileSync(second, "utf8")).toBe('{"old":2}\n');
    expect(readdirSync(hist).sort()).toEqual([
      "2026-01-01.jsonl",
      "2026-01-02.jsonl",
    ]);

    const records = receiptRecords(receiptPath);
    const warnings = records.filter(
      (r) => r.event === "warning" && r.code === "history.unavailable",
    );
    expect(warnings.length).toBe(1);
    expect(String(warnings[0]!.problem)).toContain("cannot hold the shared history stream's directory open");
    expect(
      stderr.objs().filter((r) => r.event === "warning" && r.code === "history.unavailable").length,
    ).toBe(1);
    expect(historySteps(records)).toEqual([]);
  });

  const hasNative = nodePorts({ cwd: "/" }).supportsRenameIn();

  test.skipIf(!hasNative)("live mode deletes eligible old segments and preserves recent, active, and non-segment files", async () => {
    const { dir, hist, env } = makeScratch();
    const oldest = plantSegment(hist, "2026-01-01.jsonl", NOW - 9 * DAY_MS);
    const second = plantSegment(hist, "2026-01-02.jsonl", NOW - 8 * DAY_MS);
    // Old segment name but recently modified by the filesystem clock (simulates a live writer behind on clock).
    const activeOld = plantSegment(hist, "2026-01-03.jsonl", Date.now() - 60_000, '{"active":true}\n');
    const recent = plantSegment(hist, "2026-01-09.jsonl", NOW - DAY_MS, '{"recent":true}\n');
    const nonSegment = plantSegment(hist, "notes.txt", NOW - 30 * DAY_MS, "keep\n");

    const stdout = makeSink();
    const stderr = makeSink();
    const status = await main(SPEC, ["t", "count"], async () => {}, {
      cwd: dir,
      env: { ...env, PARLEY_VOUS_HISTORY: hist, PARLEY_VOUS_HISTORY_DAYS: "3" },
      stdout,
      stderr,
      now: () => NOW,
    });
    expect(status).toBe(0);

    expect(existsSync(oldest)).toBe(false);
    expect(existsSync(second)).toBe(false);
    expect(existsSync(activeOld)).toBe(true);
    expect(readFileSync(activeOld, "utf8")).toBe('{"active":true}\n');
    expect(existsSync(recent)).toBe(true);
    expect(readFileSync(recent, "utf8")).toBe('{"recent":true}\n');
    expect(existsSync(nonSegment)).toBe(true);
    expect(existsSync(join(hist, "2026-01-10.jsonl"))).toBe(true);
    expect(readdirSync(hist).sort()).toEqual([
      "2026-01-03.jsonl",
      "2026-01-09.jsonl",
      "2026-01-10.jsonl",
      "notes.txt",
    ]);

    const receiptPath = (stdout.objs()[0] as { paths: { receipt: string } }).paths.receipt;
    const steps = historySteps(receiptRecords(receiptPath));
    expect(steps.length).toBe(1);
    expect(steps[0]!.decision).toBe("history retention: deleted 2 segment(s)");
    const detail = steps[0]!.detail as { days: number; segments: string[]; spared?: string[] };
    expect(detail.days).toBe(3);
    expect(detail.segments).toEqual(["2026-01-01.jsonl", "2026-01-02.jsonl"]);
    expect(detail.spared).toEqual(["2026-01-03.jsonl"]);
  });

  test.skipIf(!hasNative)("dry-run mode deletes nothing and reports a truthful would delete receipt step", async () => {
    const { dir, hist, env } = makeScratch();
    const oldest = plantSegment(hist, "2026-01-01.jsonl", NOW - 9 * DAY_MS, '{"old":1}\n');
    const second = plantSegment(hist, "2026-01-02.jsonl", NOW - 8 * DAY_MS, '{"old":2}\n');
    const activeOld = plantSegment(hist, "2026-01-03.jsonl", Date.now() - 60_000, '{"active":true}\n');
    const recent = plantSegment(hist, "2026-01-09.jsonl", NOW - DAY_MS, '{"recent":true}\n');

    const stdout = makeSink();
    const stderr = makeSink();
    const status = await main(SPEC, ["t", "count", "--dry-run"], async () => {}, {
      cwd: dir,
      env: { ...env, PARLEY_VOUS_HISTORY: hist, PARLEY_VOUS_HISTORY_DAYS: "3" },
      stdout,
      stderr,
      now: () => NOW,
    });
    expect(status).toBe(0);

    expect(readFileSync(oldest, "utf8")).toBe('{"old":1}\n');
    expect(readFileSync(second, "utf8")).toBe('{"old":2}\n');
    expect(readFileSync(activeOld, "utf8")).toBe('{"active":true}\n');
    expect(readFileSync(recent, "utf8")).toBe('{"recent":true}\n');
    expect(readdirSync(hist).sort()).toEqual([
      "2026-01-01.jsonl",
      "2026-01-02.jsonl",
      "2026-01-03.jsonl",
      "2026-01-09.jsonl",
      "2026-01-10.jsonl",
    ]);

    const receiptPath = (stdout.objs()[0] as { paths: { receipt: string } }).paths.receipt;
    const steps = historySteps(receiptRecords(receiptPath));
    expect(steps.length).toBe(1);
    expect(steps[0]!.decision).toBe("history retention: would delete 2 segment(s)");
    expect(String(steps[0]!.because)).toContain("dry run performs no retention deletion");
    const detail = steps[0]!.detail as { days: number; segments: string[]; spared?: string[] };
    expect(detail.days).toBe(3);
    expect(detail.segments).toEqual(["2026-01-01.jsonl", "2026-01-02.jsonl"]);
    expect(detail.spared).toEqual(["2026-01-03.jsonl"]);
  });

  test.skipIf(!hasNative)("symlink segment pointing outside the history directory is preserved and its target is untouched", async () => {
    const { dir, hist, env } = makeScratch();
    const outsideDir = mkdtempSync(join(tmpdir(), "pv-610-outside-"));
    const outsideFile = join(outsideDir, "precious.jsonl");
    writeFileSync(outsideFile, '{"precious":true}\n');
    const oldSec = Math.floor((NOW - 9 * DAY_MS) / 1000);
    utimesSync(outsideFile, oldSec, oldSec);

    const linkPath = join(hist, "2026-01-01.jsonl");
    symlinkSync(outsideFile, linkPath);
    const realOld = plantSegment(hist, "2026-01-02.jsonl", NOW - 8 * DAY_MS);

    const stdout = makeSink();
    const stderr = makeSink();
    const status = await main(SPEC, ["t", "count"], async () => {}, {
      cwd: dir,
      env: { ...env, PARLEY_VOUS_HISTORY: hist, PARLEY_VOUS_HISTORY_DAYS: "3" },
      stdout,
      stderr,
      now: () => NOW,
    });
    expect(status).toBe(0);

    expect(existsSync(outsideFile)).toBe(true);
    expect(readFileSync(outsideFile, "utf8")).toBe('{"precious":true}\n');
    expect(lstatSync(linkPath).isSymbolicLink()).toBe(true);
    expect(existsSync(realOld)).toBe(false);

    const receiptPath = (stdout.objs()[0] as { paths: { receipt: string } }).paths.receipt;
    const steps = historySteps(receiptRecords(receiptPath));
    expect(steps.length).toBe(1);
    expect(steps[0]!.decision).toBe("history retention: deleted 1 segment(s)");
    const detail = steps[0]!.detail as { segments: string[]; spared?: string[] };
    expect(detail.segments).toEqual(["2026-01-02.jsonl"]);
    expect(detail.spared).toEqual(["2026-01-01.jsonl"]);
  });

  test.skipIf(!hasNative)("safety margin spares yesterday even when PARLEY_VOUS_HISTORY_DAYS is 1 and mtime is old", async () => {
    const { dir, hist, env } = makeScratch();
    const oldMs = NOW - 9 * DAY_MS;
    const oldest = plantSegment(hist, "2026-01-01.jsonl", oldMs);
    const yesterday = plantSegment(hist, "2026-01-09.jsonl", oldMs, '{"yesterday":true}\n');

    const stdout = makeSink();
    const stderr = makeSink();
    const status = await main(SPEC, ["t", "count"], async () => {}, {
      cwd: dir,
      env: { ...env, PARLEY_VOUS_HISTORY: hist, PARLEY_VOUS_HISTORY_DAYS: "1" },
      stdout,
      stderr,
      now: () => NOW,
    });
    expect(status).toBe(0);

    expect(existsSync(oldest)).toBe(false);
    expect(existsSync(yesterday)).toBe(true);
    expect(readFileSync(yesterday, "utf8")).toBe('{"yesterday":true}\n');

    const receiptPath = (stdout.objs()[0] as { paths: { receipt: string } }).paths.receipt;
    const steps = historySteps(receiptRecords(receiptPath));
    expect(steps.length).toBe(1);
    expect(steps[0]!.decision).toBe("history retention: deleted 1 segment(s)");
    const detail = steps[0]!.detail as { days: number; segments: string[]; spared?: string[] };
    expect(detail.days).toBe(1);
    expect(detail.segments).toEqual(["2026-01-01.jsonl"]);
    expect(detail.spared).toEqual(["2026-01-09.jsonl"]);
  });
});
