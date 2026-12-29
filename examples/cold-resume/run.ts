import { mkdtempSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import {
  openRecords,
  queryReceipts,
  recordBytes,
  type Digest,
  type LoadedRecord,
} from "../../packages/parley-vous/src/read/index.ts";

export interface RunSummary {
  readonly label: string;
  readonly tool: string;
  readonly runId: string;
  readonly inv: string;
  readonly exitStatus: number;
  readonly hasEnd: boolean;
  readonly warnings: number;
  readonly errorCodes: readonly string[];
  readonly wordCount?: number;
  readonly lines: readonly Record<string, unknown>[];
}

export interface ReadSummary {
  readonly kind: "query" | "open";
  readonly view: string;
  readonly asker: { readonly tool: string; readonly cwd?: string; readonly task?: string };
  readonly window: { readonly axis?: string; readonly from?: number; readonly to?: number };
  readonly budget: { readonly records?: number; readonly bytes?: number; readonly ms?: number };
  readonly bytesReturned: number;
  readonly digest?: Digest;
  readonly askedCount?: number;
  readonly openedCount?: number;
  readonly queryLines: readonly Record<string, unknown>[];
}

export interface ColdResumeResult {
  readonly dir: string;
  readonly runs: readonly RunSummary[];
  readonly reads: readonly ReadSummary[];
}

const HERE = import.meta.dir;
const CHECK_NOTE_SCRIPT = resolve(HERE, "check-note.ts");
const WORD_COUNT_SCRIPT = resolve(HERE, "word-count.ts");

function runTool(
  script: string,
  args: readonly string[],
  cwd: string,
  stateDir: string,
  extraEnv: Record<string, string> = {},
): { exitStatus: number; stdout: string; stderr: string } {
  const proc = Bun.spawnSync(["bun", "run", script, ...args], {
    cwd,
    env: {
      ...process.env,
      XDG_STATE_HOME: stateDir,
      PARLEY_VOUS_HISTORY: "off",
      ...extraEnv,
    },
    stdout: "pipe",
    stderr: "pipe",
  });
  return {
    exitStatus: proc.exitCode,
    stdout: proc.stdout.toString(),
    stderr: proc.stderr.toString(),
  };
}

function findReceiptDir(cwd: string, stateDir: string): string {
  const local = join(cwd, ".parley-vous", "receipts");
  try {
    readdirSync(local);
    return local;
  } catch {
    // Fall back to XDG state directory if writer placed receipts there.
  }
  const parleyRoot = join(stateDir, "parley-vous");
  const entries = readdirSync(parleyRoot, { withFileTypes: true });
  for (const entry of entries) {
    if (!entry.isDirectory()) continue;
    const candidate = join(parleyRoot, entry.name, "receipts");
    try {
      readdirSync(candidate);
      return candidate;
    } catch {
      continue;
    }
  }
  throw new Error(`No receipts directory found under ${local} or ${parleyRoot}`);
}

function readNewReceiptLines(
  receiptDir: string,
  seen: Set<string>,
): { file: string; lines: Record<string, unknown>[] } {
  const files = readdirSync(receiptDir).filter((f) => f.endsWith(".jsonl")).sort();
  const created = files.filter((f) => !seen.has(f));
  if (created.length !== 1) {
    throw new Error(`Expected exactly 1 new receipt file, found ${created.length}: ${created.join(", ")}`);
  }
  const file = created[0]!;
  seen.add(file);
  const raw = readFileSync(join(receiptDir, file), "utf8").trim();
  const lines = raw.length === 0 ? [] : raw.split("\n").map((line) => JSON.parse(line) as Record<string, unknown>);
  return { file, lines };
}

function summarizeRun(label: string, exitStatus: number, lines: readonly Record<string, unknown>[]): RunSummary {
  const head = lines.find((l) => l.event === "receipt.head");
  if (!head) throw new Error(`Run ${label} is missing receipt.head`);
  const producer = head.producer as { tool: string };
  const warnings = lines.filter((l) => l.event === "warning").length;
  const errorCodes = lines
    .filter((l) => l.event === "error" && typeof l.code === "string")
    .map((l) => l.code as string);
  const resultLine = lines.find((l) => l.event === "result");
  const hasEnd = lines.some((l) => l.event === "end");
  const inputsLine = lines.find((l) => l.event === "receipt.inputs");
  const inv = typeof inputsLine?.inv === "string" ? inputsLine.inv : typeof head.inv === "string" ? head.inv : "";
  return {
    label,
    tool: producer.tool,
    runId: String(head.run),
    inv,
    exitStatus,
    hasEnd,
    warnings,
    errorCodes,
    ...(typeof resultLine?.words === "number" ? { wordCount: resultLine.words } : {}),
    lines,
  };
}

export async function runColdResume(baseDir?: string): Promise<ColdResumeResult> {
  const dir = baseDir ?? mkdtempSync(join(tmpdir(), "parley-cold-resume-"));
  const stateDir = join(dir, "state");
  const cleanNote = join(dir, "clean.md");
  const todoNote = join(dir, "todo.md");
  const emptyNote = join(dir, "empty.md");
  const sampleText = join(dir, "sample.txt");
  const offsetFile = join(dir, "ambient-offset.txt");

  writeFileSync(cleanNote, "# Release notes\n\nAll checks passed.\n");
  writeFileSync(todoNote, "# Draft\n\nTODO: confirm the release date.\n");
  writeFileSync(emptyNote, "   \n");
  writeFileSync(sampleText, "parley makes tool output readable\n");

  const seen = new Set<string>();
  const runs: RunSummary[] = [];

  // 1. check-note clean success
  const r1 = runTool(CHECK_NOTE_SCRIPT, [cleanNote], dir, stateDir);
  const receiptDir = findReceiptDir(dir, stateDir);
  runs.push(summarizeRun("check-note-clean", r1.exitStatus, readNewReceiptLines(receiptDir, seen).lines));

  // 2. check-note warning + success
  const r2 = runTool(CHECK_NOTE_SCRIPT, [todoNote], dir, stateDir);
  runs.push(summarizeRun("check-note-warning", r2.exitStatus, readNewReceiptLines(receiptDir, seen).lines));

  // 3. check-note meaningful failure (note.empty, exit 2)
  const r3 = runTool(CHECK_NOTE_SCRIPT, [emptyNote], dir, stateDir);
  runs.push(summarizeRun("check-note-empty-failure", r3.exitStatus, readNewReceiptLines(receiptDir, seen).lines));

  // 4. word-count interrupted run (no end record)
  const r4 = runTool(WORD_COUNT_SCRIPT, [sampleText, "--interrupt"], dir, stateDir);
  runs.push(summarizeRun("word-count-interrupted", r4.exitStatus, readNewReceiptLines(receiptDir, seen).lines));

  // 5. word-count divergent pair: same inv, different results (undeclared ambient offset changes)
  writeFileSync(offsetFile, "0\n");
  const r5 = runTool(WORD_COUNT_SCRIPT, [sampleText], dir, stateDir, {
    PARLEY_WALKTHROUGH_OFFSET_FILE: offsetFile,
  });
  runs.push(summarizeRun("word-count-divergent-a", r5.exitStatus, readNewReceiptLines(receiptDir, seen).lines));

  writeFileSync(offsetFile, "1\n");
  const r6 = runTool(WORD_COUNT_SCRIPT, [sampleText], dir, stateDir, {
    PARLEY_WALKTHROUGH_OFFSET_FILE: offsetFile,
  });
  runs.push(summarizeRun("word-count-divergent-b", r6.exitStatus, readNewReceiptLines(receiptDir, seen).lines));

  const timestamps = runs.flatMap((r) =>
    r.lines
      .map((l) => l.t)
      .filter((t): t is number => typeof t === "number"),
  );
  const window = {
    from: Math.min(...timestamps) - 1000,
    to: Math.max(...timestamps) + 1000,
  };

  const asker = {
    tool: "cold-resume-walkthrough",
    cwd: dir,
    task: "flyingrobots/parley-vous#139",
  };

  const reads: ReadSummary[] = [];

  const authority = {
    selection: { kind: "named" as const, id: "local-user", version: "1.0.0" },
    host: { kind: "established" as const, sources: [receiptDir], allowBuiltinDiscovery: false },
    sources: { explicitSources: [receiptDir], builtinDiscovery: false },
  };

  // Read 1: what-ran (default folding enabled)
  const q1 = await queryReceipts(
    { asker, view: "what-ran", budget: { records: 50 }, window, note: "Establish what ran and which runs diverged" },
    { cwd: dir, authority },
  );
  if (q1.refused || q1.declined) {
    throw new Error(`what-ran query failed: ${JSON.stringify(q1)}`);
  }
  reads.push({
    kind: "query",
    view: "what-ran",
    asker: q1.asker,
    window: q1.window,
    budget: q1.budget,
    bytesReturned: q1.digestBytes,
    digest: q1.digest,
    queryLines: q1.lines,
  });

  // Read 2: what-failed
  const q2 = await queryReceipts(
    { asker, view: "what-failed", budget: { records: 50 }, window, note: "Surface failures, warnings, and incomplete runs" },
    { cwd: dir, authority },
  );
  if (q2.refused || q2.declined) {
    throw new Error(`what-failed query failed: ${JSON.stringify(q2)}`);
  }
  reads.push({
    kind: "query",
    view: "what-failed",
    asker: q2.asker,
    window: q2.window,
    budget: q2.budget,
    bytesReturned: q2.digestBytes,
    digest: q2.digest,
    queryLines: q2.lines,
  });

  // Read 3: drill-down on the supporting records for failure, warning, interrupted run, and divergent pair
  const targets: { run: string; seq: number }[] = [];
  for (const run of runs) {
    if (run.label === "check-note-empty-failure") {
      const err = run.lines.find((l) => l.event === "error");
      if (err) targets.push({ run: run.runId, seq: Number(err.seq) });
    } else if (run.label === "check-note-warning") {
      const warn = run.lines.find((l) => l.event === "warning");
      if (warn) targets.push({ run: run.runId, seq: Number(warn.seq) });
    } else if (run.label === "word-count-interrupted") {
      const step = run.lines.find((l) => l.event === "receipt.step");
      if (step) targets.push({ run: run.runId, seq: Number(step.seq) });
    } else if (run.label === "word-count-divergent-a" || run.label === "word-count-divergent-b") {
      const res = run.lines.find((l) => l.event === "result");
      if (res) targets.push({ run: run.runId, seq: Number(res.seq) });
    }
  }

  const openRes = await openRecords(
    { asker, view: "what-failed", window, records: targets, note: "Open supporting records" },
    { cwd: dir, authority },
  );
  if (openRes.refused || openRes.declined) {
    throw new Error(`openRecords failed: ${JSON.stringify(openRes)}`);
  }

  const openBytes = openRes.opened.reduce(
    (sum, item) => sum + (item.record ? recordBytes(item.record as LoadedRecord) : 0),
    0,
  );
  reads.push({
    kind: "open",
    view: "what-failed",
    asker: openRes.asker,
    window: openRes.window,
    budget: openRes.budget,
    bytesReturned: openBytes,
    askedCount: openRes.counts.asked,
    openedCount: openRes.counts.opened,
    queryLines: openRes.lines,
  });

  return { dir, runs, reads };
}

if (import.meta.main) {
  const result = await runColdResume();
  if (process.argv.includes("--json")) {
    console.log(JSON.stringify(result, null, 2));
  } else {
    console.log(`Cold-resume walkthrough completed in ${result.dir}`);
    console.log(`Runs (${result.runs.length}):`);
    for (const run of result.runs) {
      console.log(
        `  - ${run.label}: tool=${run.tool} run=${run.runId} status=${run.exitStatus} hasEnd=${run.hasEnd} warnings=${run.warnings} errors=[${run.errorCodes.join(",")}]${run.wordCount !== undefined ? ` words=${run.wordCount}` : ""} inv=${run.inv}`,
      );
    }
    console.log(`Reads (${result.reads.length}):`);
    for (const read of result.reads) {
      console.log(`  - ${read.kind} view=${read.view} bytesReturned=${read.bytesReturned}`);
    }
  }
}
