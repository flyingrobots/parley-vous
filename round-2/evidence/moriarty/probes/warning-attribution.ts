// Bounded probe of held-back warning run attribution.
// Imports the TypeScript reader from PROBE_PKG; the loader hashes that package's core.
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const pkg = process.env.PROBE_PKG;
if (!pkg) throw new Error("PROBE_PKG is required");

const {
  loadReceipts,
  queryReceipts,
} = await import(join(pkg, "src/read/index.ts"));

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
  const dir = mkdtempSync(join(tmpdir(), "moriarty-attr-"));
  const state = mkdtempSync(join(tmpdir(), "moriarty-attr-state-"));
  const receipts = join(dir, ".parley-vous", "receipts");
  mkdirSync(receipts, { recursive: true });
  return { dir, receipts, env: { XDG_STATE_HOME: state } as Record<string, string> };
}

function writeRun(receipts: string, run: string, lines: string[]) {
  const path = join(receipts, `${run}.jsonl`);
  writeFileSync(path, lines.join("\n") + "\n");
  return path;
}

function ordinary(receipts: string, n: number, valueText: string, extra: string[] = []) {
  const run = runId(n);
  const at = T0 - (10 - n) * DAY;
  const path = join(receipts, `${run}.jsonl`);
  writeRun(receipts, run, [headLine(run, at), resultLine(run, at + 2, valueText), ...extra, endLine(run, at + 3, path, extra.length ? 4 : 3)]);
  return run;
}

function deepValue() {
  return "[".repeat(127) + "]".repeat(127);
}

async function readWarnings(dir: string, env: Record<string, string>) {
  const outcome = await queryReceipts(
    { asker: { tool: "t" }, view: "everything", window: WINDOW, budget: { records: 1000 } },
    { cwd: dir, env },
  );
  if (outcome.refused || outcome.declined) {
    throw new Error(`read did not answer: ${JSON.stringify(outcome)}`);
  }
  const own = loadReceipts({ cwd: dir, env }).bundles.find((b: { run: string }) => b.run === outcome.run);
  if (!own) throw new Error("read receipt missing");
  const warnings = own.records
    .filter((rec: { event: string }) => rec.event === "warning")
    .map((rec: { record: Record<string, unknown> }) => rec.record);
  const byCode = Object.fromEntries(warnings.map((w: { code: string }) => [w.code, w]));
  return { status: outcome.status, counts: outcome.counts, warnings, byCode, folded: outcome.digest.runs.filter((r: { folded?: unknown }) => r.folded !== undefined).length };
}

function detail(warning: { detail?: Record<string, unknown> } | undefined) {
  if (!warning) return null;
  const d = warning.detail ?? {};
  return { lines: d.lines, runs: d.runs, runs_total: d.runs_total, runs_escaped: d.runs_escaped ?? null };
}

const results: Record<string, unknown> = {};

// 1. Mixed fixture matching the candidate test: number run vs depth run.
{
  const { dir, receipts, env } = scratch();
  const numberRun = ordinary(receipts, 1, "0.1000000000000000055");
  const depthRun = ordinary(receipts, 2, deepValue());
  const r = await readWarnings(dir, env);
  results.mixed = {
    status: r.status,
    number: detail(r.byCode["read.number_unrepresentable"] as never),
    depth: detail(r.byCode["read.beyond_reader_limit"] as never),
    numberRun,
    depthRun,
    counts: r.counts,
    folded: r.folded,
  };
}

// 2. Inverse ordinary: number only, depth only.
{
  const a = scratch();
  const numberRun = ordinary(a.receipts, 1, "0.1000000000000000055");
  const r = await readWarnings(a.dir, a.env);
  results.numberOnly = {
    status: r.status,
    codes: r.warnings.map((w: { code: string }) => w.code),
    number: detail(r.byCode["read.number_unrepresentable"] as never),
    numberRun,
  };
}
{
  const a = scratch();
  const depthRun = ordinary(a.receipts, 2, deepValue());
  const r = await readWarnings(a.dir, a.env);
  results.depthOnly = {
    status: r.status,
    codes: r.warnings.map((w: { code: string }) => w.code),
    depth: detail(r.byCode["read.beyond_reader_limit"] as never),
    depthRun,
  };
}

// 3. Same run holds both defects.
{
  const { dir, receipts, env } = scratch();
  const run = runId(1);
  const at = T0 - 9 * DAY;
  const path = join(receipts, `${run}.jsonl`);
  writeRun(receipts, run, [
    headLine(run, at),
    resultLine(run, at + 2, "0.1000000000000000055", 2),
    resultLine(run, at + 3, deepValue(), 3),
    endLine(run, at + 4, path, 4),
  ]);
  const other = ordinary(receipts, 2, "1");
  const r = await readWarnings(dir, env);
  results.sameRunBoth = {
    run,
    other,
    number: detail(r.byCode["read.number_unrepresentable"] as never),
    depth: detail(r.byCode["read.beyond_reader_limit"] as never),
  };
}

// 4. Two number runs plus one depth run: number warning should name both number runs.
{
  const { dir, receipts, env } = scratch();
  const n1 = ordinary(receipts, 1, "0.1000000000000000055");
  const n2 = ordinary(receipts, 2, "1e-400");
  const d = ordinary(receipts, 3, deepValue());
  const r = await readWarnings(dir, env);
  results.twoNumbersOneDepth = {
    n1, n2, d,
    number: detail(r.byCode["read.number_unrepresentable"] as never),
    depth: detail(r.byCode["read.beyond_reader_limit"] as never),
  };
}

// 5. Unrepresentable seq mixed with a depth-only run.
{
  const { dir, receipts, env } = scratch();
  const seqRun = ordinary(receipts, 1, "1");
  // rewrite seqRun with unrepresentable seq on the result
  const at = T0 - 9 * DAY;
  const path = join(receipts, `${seqRun}.jsonl`);
  writeRun(receipts, seqRun, [
    headLine(seqRun, at),
    resultLine(seqRun, at + 2, "1", "9007199254740993"),
    endLine(seqRun, at + 3, path),
  ]);
  const depthRun = ordinary(receipts, 2, deepValue());
  const r = await readWarnings(dir, env);
  results.seqMixed = {
    seqRun, depthRun,
    number: detail(r.byCode["read.number_unrepresentable"] as never),
    depth: detail(r.byCode["read.beyond_reader_limit"] as never),
    quarantined: loadReceipts({ cwd: dir, env }).quarantined.map((q: { code: string; run: string | null }) => ({ code: q.code, run: q.run })),
  };
}

// 6. Surrogate-held run mixed with a number-only run.
{
  const { dir, receipts, env } = scratch();
  const numberRun = ordinary(receipts, 1, "0.1000000000000000055");
  const surrogateRun = runId(2);
  const at = T0 - 8 * DAY;
  const path = join(receipts, `${surrogateRun}.jsonl`);
  writeRun(receipts, surrogateRun, [
    headLine(surrogateRun, at),
    `{"event":"result","t":${at + 2},"seq":2,"run":"${surrogateRun}","value":"\\ud800","_schema":{"id":"t.count","version":"1.0.0"}}`,
    endLine(surrogateRun, at + 3, path),
  ]);
  const r = await readWarnings(dir, env);
  results.surrogateMixed = {
    numberRun, surrogateRun,
    number: detail(r.byCode["read.number_unrepresentable"] as never),
    depth: detail(r.byCode["read.beyond_reader_limit"] as never),
    quarantined: loadReceipts({ cwd: dir, env }).quarantined.map((q: { code: string; run: string | null; problem: string }) => ({ code: q.code, run: q.run, problem: q.problem })),
  };
}

// 7. Fold still refuses both held-back kinds; two ordinary equal runs still fold.
{
  const { dir, receipts, env } = scratch();
  ordinary(receipts, 1, "1");
  ordinary(receipts, 2, "1");
  ordinary(receipts, 3, "0.1000000000000000055");
  ordinary(receipts, 4, deepValue());
  const r = await readWarnings(dir, env);
  const load = loadReceipts({ cwd: dir, env });
  results.foldOrdinary = {
    folded: r.folded,
    reuse: load.bundles
      .filter((b: { run: string }) => [runId(1), runId(2), runId(3), runId(4)].includes(b.run))
      .map((b: { run: string; reuse: unknown }) => ({ run: b.run, reuse: b.reuse })),
    number: detail(r.byCode["read.number_unrepresentable"] as never),
    depth: detail(r.byCode["read.beyond_reader_limit"] as never),
  };
}

// 8. Twenty-one number runs: names first twenty, runs_total 21. Plus one depth run that must not enter the number list.
{
  const { dir, receipts, env } = scratch();
  const numberRuns = [];
  for (let i = 1; i <= 21; i++) numberRuns.push(ordinary(receipts, i, "0.1000000000000000055"));
  const depthRun = ordinary(receipts, 22, deepValue());
  const r = await readWarnings(dir, env);
  const number = detail(r.byCode["read.number_unrepresentable"] as never) as { runs: string[]; runs_total: number; lines: number };
  results.namedCap = {
    depthRun,
    lines: number?.lines,
    runs_total: number?.runs_total,
    named: number?.runs?.length,
    namedIncludesDepth: number?.runs?.includes(depthRun) ?? null,
    namedEqualsFirstTwenty: JSON.stringify(number?.runs) === JSON.stringify(numberRuns.slice().sort().slice(0, 20)),
    depth: detail(r.byCode["read.beyond_reader_limit"] as never),
  };
}

console.log(JSON.stringify({ pkg, results }, null, 2));
