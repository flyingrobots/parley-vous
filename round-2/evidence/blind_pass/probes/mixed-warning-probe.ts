// Independent mixed-defect probe. Oracle is issue 466 acceptance plus the
// related held-back warning claim in the candidate changelog, not the candidate test.
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

type Warning = { code?: string; detail?: { lines?: number; runs?: string[]; runs_total?: number } };
type CaseResult = {
  name: string;
  status: number | null;
  numberWarning: Warning | null;
  depthWarning: Warning | null;
  defects: { code: string; run: string | null }[];
};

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
const deep = "[".repeat(127) + "]".repeat(127);

function scratch() {
  const dir = mkdtempSync(join(tmpdir(), "parley-blind-"));
  const state = mkdtempSync(join(tmpdir(), "parley-blind-state-"));
  const receipts = join(dir, ".parley-vous", "receipts");
  mkdirSync(receipts, { recursive: true });
  return { dir, receipts, env: { XDG_STATE_HOME: state } as Record<string, string> };
}

function writeRun(receipts: string, n: number, result: string, seq: number | string = 2) {
  const run = runId(n);
  const at = T0 - (10 - n) * DAY;
  const path = join(receipts, `${run}.jsonl`);
  writeFileSync(path, [headLine(run, at), resultLine(run, at + 2, result, seq), endLine(run, at + 3, path)].join("\n") + "\n");
  return run;
}

const pkg = process.argv[2];
if (!pkg) {
  console.error("usage: bun mixed-warning-probe.ts <repo-root>");
  process.exit(2);
}

const read = await import(join(pkg, "packages/parley-vous/src/read/index.ts"));
const { queryReceipts, loadReceipts } = read as {
  queryReceipts: (request: unknown, opts: unknown) => Promise<{ refused?: boolean; declined?: boolean; status: number; run: string }>;
  loadReceipts: (opts: unknown) => {
    bundles: { run: string; records: { event: string; record: Warning }[] }[];
    quarantined: { code: string; run: string | null }[];
  };
};

async function readWarnings(dir: string, env: Record<string, string>) {
  const outcome = await queryReceipts(
    { asker: { tool: "t" }, view: "everything", window: WINDOW, budget: { records: 1000 } },
    { cwd: dir, env },
  );
  if (outcome.refused) throw new Error(`refused ${JSON.stringify(outcome)}`);
  if (outcome.declined) throw new Error(`declined ${JSON.stringify(outcome)}`);
  const load = loadReceipts({ cwd: dir, env });
  const own = load.bundles.find((b) => b.run === outcome.run);
  if (!own) throw new Error("read run missing from load");
  const warnings = own.records.filter((rec) => rec.event === "warning").map((rec) => rec.record);
  return {
    status: outcome.status,
    numberWarning: warnings.find((w) => w.code === "read.number_unrepresentable") ?? null,
    depthWarning: warnings.find((w) => w.code === "read.beyond_reader_limit") ?? null,
    defects: load.quarantined.map((d) => ({ code: d.code, run: d.run })),
  };
}

async function runCase(name: string, build: (s: ReturnType<typeof scratch>) => void): Promise<CaseResult> {
  const s = scratch();
  build(s);
  const observed = await readWarnings(s.dir, s.env);
  return { name, ...observed };
}

const results: CaseResult[] = [];

results.push(await runCase("mixed-number-and-depth", (s) => {
  writeRun(s.receipts, 1, "0.1000000000000000055");
  writeRun(s.receipts, 2, deep);
}));

results.push(await runCase("number-only", (s) => {
  writeRun(s.receipts, 1, "0.1000000000000000055");
}));

results.push(await runCase("depth-only", (s) => {
  writeRun(s.receipts, 2, deep);
}));

results.push(await runCase("ordinary-exact", (s) => {
  writeRun(s.receipts, 1, "1");
  writeRun(s.receipts, 2, "2");
}));

results.push(await runCase("same-run-both-defects", (s) => {
  const run = runId(1);
  const at = T0 - 9 * DAY;
  const path = join(s.receipts, `${run}.jsonl`);
  writeFileSync(path, [
    headLine(run, at),
    resultLine(run, at + 2, "0.1000000000000000055", 2),
    resultLine(run, at + 3, deep, 3),
    endLine(run, at + 4, path, 4),
  ].join("\n") + "\n");
}));

results.push(await runCase("two-number-one-depth", (s) => {
  writeRun(s.receipts, 1, "0.1000000000000000055");
  writeRun(s.receipts, 2, "0.10000000000000001");
  writeRun(s.receipts, 3, deep);
}));

results.push(await runCase("seq-beyond-safe-plus-depth", (s) => {
  writeRun(s.receipts, 1, "1", "9007199254740993");
  writeRun(s.receipts, 2, deep);
}));

results.push(await runCase("sidecar-unrepresentable-plus-depth", (s) => {
  const numberRun = runId(1);
  const stored = resultLine(numberRun, T0 - 8 * DAY + 2, "0.1000000000000000055");
  mkdirSync(join(s.receipts, numberRun), { recursive: true });
  writeFileSync(join(s.receipts, numberRun, "2.json"), stored);
  const path = join(s.receipts, `${numberRun}.jsonl`);
  const digest = createHash("sha256").update(stored).digest("hex");
  writeFileSync(path, [
    headLine(numberRun, T0 - 9 * DAY),
    `{"event":"sidecar","t":${T0 - 9 * DAY + 2},"seq":3,"run":"${numberRun}","source":2,"path":"${numberRun}/2.json","bytes":${Buffer.byteLength(stored)},"sha256":"${digest}","_schema":{"id":"parley-vous.sidecar","version":"1.0.0"}}`,
    endLine(numberRun, T0 - 9 * DAY + 3, path, 4),
  ].join("\n") + "\n");
  writeRun(s.receipts, 2, deep);
}));

results.push(await runCase("number-outside-window-plus-depth-inside", (s) => {
  const numberRun = runId(1);
  const at = T0 + 5000;
  const path = join(s.receipts, `${numberRun}.jsonl`);
  writeFileSync(path, [headLine(numberRun, at), resultLine(numberRun, at + 2, "0.1000000000000000055"), endLine(numberRun, at + 3, path)].join("\n") + "\n");
  writeRun(s.receipts, 2, deep);
}));

console.log(JSON.stringify({ pkg, results }, null, 2));
