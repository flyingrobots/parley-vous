// Isolated coverage queries: one fresh world per case, so a prior query receipt cannot enter the next load.
import { copyFileSync, mkdirSync, mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { loadReceipts, queryReceipts, readReceiptFile } from "$TMPDIR/…";

const FIXTURES = "$TMPDIR/…";
const PROJECT_KEY = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const RUN = "01MA6E00000000000000000001";
const HISTORY_DAY = "2026-12-18";
const WIDE = { from: 0, to: 1_900_000_000_000 };

function world() {
  const root = mkdtempSync(join(realpathSync(tmpdir()), "moriarty-iso-"));
  const nativeDir = join(root, "native");
  const stateDir = join(root, "state");
  const projectDir = join(stateDir, "parley-vous", "projects", PROJECT_KEY);
  mkdirSync(nativeDir, { recursive: true });
  mkdirSync(join(projectDir, "receipts"), { recursive: true });
  mkdirSync(join(projectDir, "history"), { recursive: true });
  copyFileSync(join(FIXTURES, "golden.jsonl"), join(projectDir, "receipts", `${RUN}.jsonl`));
  copyFileSync(join(FIXTURES, "history.jsonl"), join(projectDir, "history", `${HISTORY_DAY}.jsonl`));
  copyFileSync(join(FIXTURES, "truncated.jsonl"), join(projectDir, "history", `truncated-${HISTORY_DAY}.jsonl`));
  copyFileSync(join(FIXTURES, "conflict.jsonl"), join(projectDir, "history", `conflict-${HISTORY_DAY}.jsonl`));
  return { root, nativeDir, stateDir, projectDir, env: { XDG_STATE_HOME: stateDir } };
}

async function query(w: ReturnType<typeof world>, history: string[]) {
  const stderr: string[] = [];
  const outcome = await queryReceipts(
    { asker: { tool: "moriarty-probe" }, view: "everything", window: WIDE, budget: { records: 1000 } },
    {
      cwd: w.nativeDir,
      env: w.env,
      home: w.root,
      history,
      stderr: { write: (line: string) => stderr.push(line) },
    },
  );
  if ("refused" in outcome && outcome.refused) return { kind: "refused", refusals: outcome.refusals };
  if ("declined" in outcome && outcome.declined) return { kind: "declined", decline: outcome.decline };
  const answered = outcome as Extract<typeof outcome, { refused: false; declined: false }>;
  return {
    kind: "answered",
    loss: answered.digest.loss,
    digestRuns: [...new Set(answered.digest.records.map((r) => r.run))],
    digestEvents: answered.digest.records.map((r) => ({ run: r.run, seq: r.seq, event: r.event })),
    loadFiles: answered.load.files.map((f) => f.file),
    loadDefects: answered.load.defects.map((d) => d.code),
    quarantined: answered.load.quarantined.map((d) => d.code),
    bundleDefects: answered.load.bundles.map((b) => ({ run: b.run, defects: b.defects.map((d) => d.code) })),
    warnings: stderr.map((line) => JSON.parse(line) as { event?: string; code?: string }).filter((line) => line.event === "warning").map((line) => line.code),
  };
}

function load(w: ReturnType<typeof world>, history: string[]) {
  const result = loadReceipts({ cwd: w.nativeDir, env: w.env, home: w.root, history });
  return {
    files: result.files.map((f) => ({ file: f.file, where: f.where, lines: f.lines })),
    loadDefects: result.defects.map((d) => d.code),
    quarantined: result.quarantined.map((d) => d.code),
    bundles: result.bundles.map((b) => ({
      run: b.run,
      ids: b.records.map((r) => (r.record._schema as { id?: string } | undefined)?.id ?? null),
      defects: b.defects.map((d) => d.code),
    })),
  };
}

const cases = {
  missing: async () => {
    const w = world();
    const missing = join(w.projectDir, "history", "2026-12-17.jsonl");
    return { load: load(w, [missing]), query: await query(w, [missing]) };
  },
  truncated: async () => {
    const w = world();
    const truncated = join(w.projectDir, "history", `truncated-${HISTORY_DAY}.jsonl`);
    return { load: load(w, [truncated]), query: await query(w, [truncated]) };
  },
  conflict: async () => {
    const w = world();
    const conflict = join(w.projectDir, "history", `conflict-${HISTORY_DAY}.jsonl`);
    return { load: load(w, [conflict]), query: await query(w, [conflict]) };
  },
  completeHistory: async () => {
    const w = world();
    const history = join(w.projectDir, "history", `${HISTORY_DAY}.jsonl`);
    return { load: load(w, [history]), query: await query(w, [history]) };
  },
  namedGoldenBesideMissingHistory: async () => {
    const w = world();
    const missing = join(w.projectDir, "history", "2026-12-17.jsonl");
    const named = readReceiptFile(join(w.projectDir, "receipts", `${RUN}.jsonl`));
    return {
      namedIds: named.bundles.flatMap((b) => b.records.map((r) => (r.record._schema as { id?: string } | undefined)?.id ?? null)),
      load: load(w, [missing]),
      query: await query(w, [missing]),
    };
  },
};

const report: Record<string, unknown> = {};
for (const [name, run] of Object.entries(cases)) report[name] = await run();
console.log(JSON.stringify(report, null, 2));
