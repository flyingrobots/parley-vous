// Probe mixed held-back warning attribution through the TypeScript reader
// (queryReceipts -> Wasm core JavaScript profile).
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { loadReceipts, queryReceipts } from "$TMPDIR/…";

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
  const dir = mkdtempSync(join(tmpdir(), "holmes-warn-"));
  const state = mkdtempSync(join(tmpdir(), "holmes-warn-state-"));
  const receipts = join(dir, ".parley-vous", "receipts");
  mkdirSync(receipts, { recursive: true });
  return { dir, receipts, env: { XDG_STATE_HOME: state } as Record<string, string> };
}

function writeRun(receipts: string, n: number, valueText: string) {
  const run = runId(n);
  const at = T0 - (10 - n) * DAY;
  const path = join(receipts, `${run}.jsonl`);
  writeFileSync(path, [headLine(run, at), resultLine(run, at + 2, valueText), endLine(run, at + 3, path)].join("\n") + "\n");
  return run;
}

async function read(dir: string, env: Record<string, string>) {
  const outcome = await queryReceipts(
    { asker: { tool: "t" }, view: "everything", window: WINDOW, budget: { records: 1000 } },
    { cwd: dir, env },
  );
  if (!("run" in outcome) || outcome.refused || outcome.declined) {
    throw new Error(`read did not answer: ${JSON.stringify(outcome)}`);
  }
  const own = loadReceipts({ cwd: dir, env }).bundles.find((b) => b.run === outcome.run)!;
  const warnings = own.records.filter((rec) => rec.event === "warning").map((rec) => rec.record);
  return { status: outcome.status, run: outcome.run, warnings, counts: outcome.counts };
}

const DEEP = "[".repeat(127) + "]".repeat(127);
const NUMBER = "0.1000000000000000055";

const cases: Record<string, (s: ReturnType<typeof scratch>) => string[]> = {
  mixed_number_and_depth: (s) => [writeRun(s.receipts, 1, NUMBER), writeRun(s.receipts, 2, DEEP)],
  number_only: (s) => [writeRun(s.receipts, 1, NUMBER), writeRun(s.receipts, 2, "1")],
  depth_only: (s) => [writeRun(s.receipts, 1, DEEP), writeRun(s.receipts, 2, "1")],
  same_run_both: (s) => {
    const run = runId(1);
    const at = T0 - 9 * DAY;
    const path = join(s.receipts, `${run}.jsonl`);
    writeFileSync(
      path,
      [
        headLine(run, at),
        resultLine(run, at + 2, NUMBER),
        `{"event":"result","t":${at + 3},"seq":3,"run":"${run}","value":${DEEP},"_schema":{"id":"t.count","version":"1.0.0"}}`,
        `{"event":"end","t":${at + 4},"seq":4,"run":"${run}","status":0,"receipt":${JSON.stringify(path)},"redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`,
      ].join("\n") + "\n",
    );
    return [run];
  },
  number_and_quarantine: (s) => {
    const numberRun = writeRun(s.receipts, 1, NUMBER);
    const bad = runId(2);
    const at = T0 - 8 * DAY;
    const path = join(s.receipts, `${bad}.jsonl`);
    writeFileSync(
      path,
      [
        headLine(bad, at),
        `{"event":"result","t":${at + 2},"seq":2,"run":"${bad}","value":1,"value":2,"_schema":{"id":"t.count","version":"1.0.0"}}`,
        endLine(bad, at + 3, path),
      ].join("\n") + "\n",
    );
    return [numberRun, bad];
  },
};

const selected = process.argv[2] ?? "all";
const names = selected === "all" ? Object.keys(cases) : [selected];
const report: unknown[] = [];
for (const name of names) {
  const s = scratch();
  const runs = cases[name]!(s);
  const result = await read(s.dir, s.env);
  report.push({ case: name, planted_runs: runs, ...result });
}
console.log(JSON.stringify({ wasm_note: process.env.HOLMES_WASM_LABEL ?? "worktree-bundled", report }, null, 2));
