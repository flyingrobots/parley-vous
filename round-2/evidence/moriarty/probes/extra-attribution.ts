import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const pkg = process.env.PROBE_PKG;
if (!pkg) throw new Error("PROBE_PKG is required");
const { loadReceipts, queryReceipts } = await import(join(pkg, "src/read/index.ts"));

const T0 = 1795326412346;
const DAY = 86_400_000;
const WINDOW = { from: 0, to: T0 + 1000 };
const runId = (n: number) => `01M81NYC9E28S33150VJB${String(n).padStart(5, "0")}`;
const headLine = (run: string, at: number) =>
  `{"event":"receipt.head","t":${at},"seq":1,"run":"${run}","tool":"t","v":"0.0.1","argv":["t","count"],"resolved":{"command":"count"},"inputs":[],"inv":"inv_same","_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}`;
const resultLine = (run: string, at: number, valueText: string, seq: number | string = 2) =>
  `{"event":"result","t":${at},"seq":${seq},"run":"${run}","value":${valueText},"_schema":{"id":"t.count","version":"1.0.0"}}`;
const endLine = (run: string, at: number, path: string, seq = 3) =>
  `{"event":"end","t":${at},"seq":${seq},"run":"${run}","status":0,"receipt":${JSON.stringify(path)},"redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`;

function scratch() {
  const dir = mkdtempSync(join(tmpdir(), "moriarty-extra-"));
  const state = mkdtempSync(join(tmpdir(), "moriarty-extra-state-"));
  const receipts = join(dir, ".parley-vous", "receipts");
  mkdirSync(receipts, { recursive: true });
  return { dir, receipts, env: { XDG_STATE_HOME: state } as Record<string, string> };
}
function writeRun(receipts: string, name: string, lines: string[]) {
  writeFileSync(join(receipts, `${name}.jsonl`), lines.join("\n") + "\n");
}
function ordinary(receipts: string, n: number, valueText: string) {
  const run = runId(n);
  const at = T0 - (10 - n) * DAY;
  const path = join(receipts, `${run}.jsonl`);
  writeRun(receipts, run, [headLine(run, at), resultLine(run, at + 2, valueText), endLine(run, at + 3, path)]);
  return run;
}
async function warningsOf(dir: string, env: Record<string, string>, history?: string[]) {
  const outcome = await queryReceipts(
    { asker: { tool: "t" }, view: "everything", window: WINDOW, budget: { records: 1000 } },
    { cwd: dir, env, ...(history ? { history } : {}) },
  );
  if (outcome.refused || outcome.declined) throw new Error(JSON.stringify(outcome));
  const own = loadReceipts({ cwd: dir, env, ...(history ? { history } : {}) }).bundles.find((b: { run: string }) => b.run === outcome.run);
  const warnings = own.records.filter((rec: { event: string }) => rec.event === "warning").map((rec: { record: { code: string; detail: unknown } }) => rec.record);
  return {
    status: outcome.status,
    number: warnings.find((w: { code: string }) => w.code === "read.number_unrepresentable")?.detail ?? null,
    depth: warnings.find((w: { code: string }) => w.code === "read.beyond_reader_limit")?.detail ?? null,
  };
}

const results: Record<string, unknown> = {};

// Nameless beyond-limit line in a file of two ordinary runs, plus a separate number run.
{
  const { dir, receipts, env } = scratch();
  const numberRun = ordinary(receipts, 1, "0.1000000000000000055");
  const a = runId(2), b = runId(3);
  const at = T0 - 7 * DAY;
  const deep = "[".repeat(127) + "]".repeat(127);
  writeRun(receipts, "shared", [
    headLine(a, at),
    headLine(b, at),
    resultLine(a, at + 2, "1"),
    resultLine(b, at + 2, "1"),
    `{"event":"x","t":${at + 3},"seq":9,"x":${deep}}`,
    endLine(a, at + 4, join(receipts, "shared.jsonl"), 3),
    endLine(b, at + 4, join(receipts, "shared.jsonl"), 3),
  ]);
  const load = loadReceipts({ cwd: dir, env });
  results.namelessDepth = {
    numberRun, a, b,
    held: load.quarantined.filter((d: { code: string }) => d.code === "line.beyond_reader_limit").map((d: { run: string | null }) => d.run),
    reuse: load.bundles.filter((x: { run: string }) => [a, b, numberRun].includes(x.run)).map((x: { run: string; reuse: unknown }) => ({ run: x.run, reuse: x.reuse })),
    warnings: await warningsOf(dir, env),
  };
}

// History segment carries an unrepresentable number for run 1; run 2 is depth-only in its receipt.
{
  const { dir, receipts, env } = scratch();
  const r1 = ordinary(receipts, 1, "1");
  const r2 = ordinary(receipts, 2, "[".repeat(127) + "]".repeat(127));
  const seg = join(dir, "segment.jsonl");
  writeFileSync(seg, resultLine(r1, T0 - 9 * DAY + 5, "0.10000000000000001", 9) + "\n");
  const load = loadReceipts({ cwd: dir, env, history: [seg] });
  results.historyNumber = {
    r1, r2,
    defects: load.bundles.find((b: { run: string }) => b.run === r1).defects.map((d: { code: string }) => d.code),
    warnings: await warningsOf(dir, env, [seg]),
  };
}

console.log(JSON.stringify({ pkg, results }, null, 2));
