// Probe the warning run lists through the public TypeScript reader.
// Oracle is independent of respond.rs: a run is named by a warning only when that
// warning's defect is present on that run.
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { loadReceipts, queryReceipts } from "parley-vous/read";

const T0 = 1795326412346;
const DAY = 86_400_000;
const WINDOW = { from: 0, to: T0 + 1000 };
const runId = (n: number) => `01M81NYC9E28S33150VJB${String(n).padStart(5, "0")}`;
const headLine = (run: string, at: number) =>
  `{"event":"receipt.head","t":${at},"seq":1,"run":"${run}","tool":"t","v":"0.0.1","argv":["t","count"],"resolved":{"command":"count"},"inputs":[],"inv":"inv_same","_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}`;
const resultLine = (run: string, at: number, valueText: string) =>
  `{"event":"result","t":${at},"seq":2,"run":"${run}","value":${valueText},"_schema":{"id":"t.count","version":"1.0.0"}}`;
const endLine = (run: string, at: number, path: string) =>
  `{"event":"end","t":${at},"seq":3,"run":"${run}","status":0,"receipt":${JSON.stringify(path)},"redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`;

function scratch() {
  const dir = mkdtempSync(join(tmpdir(), "baker-466-"));
  const state = mkdtempSync(join(tmpdir(), "baker-466-state-"));
  return { dir, receipts: join(dir, ".parley-vous", "receipts"), env: { XDG_STATE_HOME: state } as Record<string, string> };
}

function writeRun(receipts: string, n: number, valueText: string) {
  mkdirSync(receipts, { recursive: true });
  const run = runId(n);
  const at = T0 - (10 - n) * DAY;
  const path = join(receipts, `${run}.jsonl`);
  writeFileSync(path, [headLine(run, at), resultLine(run, at + 2, valueText), endLine(run, at + 3, path)].join("\n") + "\n");
  return run;
}

const deep = "[".repeat(127) + "]".repeat(127);
const INEXACT = "0.1000000000000000055";

async function readWarnings(setup: (receipts: string) => Record<string, string>) {
  const { dir, receipts, env } = scratch();
  const names = setup(receipts);
  const outcome = await queryReceipts(
    { asker: { tool: "t" }, view: "everything", window: WINDOW, budget: { records: 1000 } },
    { cwd: dir, env },
  );
  if (outcome.refused || outcome.declined) throw new Error(JSON.stringify(outcome));
  const own = loadReceipts({ cwd: dir, env }).bundles.find((b) => b.run === outcome.run);
  if (!own) throw new Error("missing own run");
  const warnings = own.records.filter((rec) => rec.event === "warning").map((rec) => rec.record);
  const pick = (code: string) => warnings.find((w) => w.code === code) ?? null;
  return { status: outcome.status, names, warnings, number: pick("read.number_unrepresentable"), depth: pick("read.beyond_reader_limit") };
}

function runsOf(warning: Record<string, unknown> | null): string[] {
  const detail = warning?.detail as { runs?: string[]; runs_total?: number; lines?: number } | undefined;
  return detail?.runs ?? [];
}

const cases: { id: string; run: () => Promise<unknown> }[] = [];

cases.push({
  id: "mixed-number-and-depth",
  run: async () => {
    const got = await readWarnings((receipts) => {
      const numberRun = writeRun(receipts, 1, INEXACT);
      const depthRun = writeRun(receipts, 2, deep);
      return { numberRun, depthRun };
    });
    return {
      ...got,
      oracle: {
        number_runs: [got.names.numberRun],
        number_runs_total: 1,
        number_lines: 1,
        depth_runs: [got.names.depthRun],
        depth_excludes: got.names.numberRun,
        number_excludes: got.names.depthRun,
      },
    };
  },
});

cases.push({
  id: "depth-only",
  run: async () => {
    const got = await readWarnings((receipts) => ({ depthRun: writeRun(receipts, 2, deep) }));
    return { ...got, oracle: { number: null, depth_runs: [got.names.depthRun] } };
  },
});

cases.push({
  id: "number-only",
  run: async () => {
    const got = await readWarnings((receipts) => ({ numberRun: writeRun(receipts, 1, INEXACT) }));
    return { ...got, oracle: { depth: null, number_runs: [got.names.numberRun], number_runs_total: 1 } };
  },
});

cases.push({
  id: "same-run-both-defects",
  run: async () => {
    const got = await readWarnings((receipts) => {
      mkdirSync(receipts, { recursive: true });
      const run = runId(3);
      const at = T0 - 7 * DAY;
      const path = join(receipts, `${run}.jsonl`);
      writeFileSync(
        path,
        [
          headLine(run, at),
          resultLine(run, at + 2, INEXACT),
          `{"event":"result","t":${at + 3},"seq":3,"run":"${run}","value":${deep},"_schema":{"id":"t.count","version":"1.0.0"}}`,
          `{"event":"end","t":${at + 4},"seq":4,"run":"${run}","status":0,"receipt":${JSON.stringify(path)},"redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`,
        ].join("\n") + "\n",
      );
      return { bothRun: run };
    });
    return { ...got, oracle: { number_runs: [got.names.bothRun], depth_runs: [got.names.bothRun] } };
  },
});

cases.push({
  id: "two-number-one-depth",
  run: async () => {
    const got = await readWarnings((receipts) => {
      const a = writeRun(receipts, 1, INEXACT);
      const b = writeRun(receipts, 4, INEXACT);
      const d = writeRun(receipts, 2, deep);
      return { a, b, d };
    });
    const expected = [got.names.a, got.names.b].sort();
    return { ...got, oracle: { number_runs_sorted: expected, number_runs_total: 2, depth_runs: [got.names.d] } };
  },
});

cases.push({
  id: "toMatchObject-array-extra",
  run: async () => {
    const { expect } = await import("bun:test");
    let extraPasses = false;
    try {
      expect({ runs: ["a", "b"] }).toMatchObject({ runs: ["a"] });
      extraPasses = true;
    } catch {
      extraPasses = false;
    }
    let exactPasses = false;
    try {
      expect({ runs: ["a"] }).toMatchObject({ runs: ["a"] });
      exactPasses = true;
    } catch {
      exactPasses = false;
    }
    return { extraPasses, exactPasses };
  },
});

const results = [];
for (const c of cases) {
  try {
    results.push({ id: c.id, ok: true, result: await c.run() });
  } catch (error) {
    results.push({ id: c.id, ok: false, error: String(error) });
  }
}
console.log(JSON.stringify(results, null, 2));
