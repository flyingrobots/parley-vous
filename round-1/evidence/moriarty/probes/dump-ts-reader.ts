// Independent TypeScript/WASM reader probe for baker-666-r1 Moriarty.
// Does not import the suite's assertions. Oracle is recorded per case.

import { createHash } from "node:crypto";
import {
  chmodSync,
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  realpathSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { loadReceipts, queryReceipts, readHistorySegment, readReceiptFile } from "$TMPDIR/…";

const WASM = "$TMPDIR/…";
const IDENTITY = "$TMPDIR/…";
const FIXTURES = "$TMPDIR/…";
const PROJECT_KEY = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const RUN = "01MA6E00000000000000000001";
const HISTORY_DAY = "2026-12-18";
const WIDE = { from: 0, to: 1_900_000_000_000 };

function sha256(path: string): string {
  return createHash("sha256").update(readFileSync(path)).digest("hex");
}

function world() {
  const root = mkdtempSync(join(realpathSync(tmpdir()), "moriarty-explicit-"));
  const nativeDir = join(root, "native");
  const stateDir = join(root, "state");
  const projectDir = join(stateDir, "parley-vous", "projects", PROJECT_KEY);
  mkdirSync(nativeDir, { recursive: true });
  mkdirSync(join(projectDir, "receipts"), { recursive: true });
  mkdirSync(join(projectDir, "history"), { recursive: true });
  return {
    root,
    nativeDir,
    stateDir,
    projectDir,
    receiptPath: join(projectDir, "receipts", `${RUN}.jsonl`),
    historyPath: join(projectDir, "history", `${HISTORY_DAY}.jsonl`),
    env: { XDG_STATE_HOME: stateDir },
  };
}

function copy(name: string, dest: string) {
  copyFileSync(join(FIXTURES, name), dest);
}

function summariseLoad(load: ReturnType<typeof loadReceipts>) {
  return {
    files: load.files.map((f) => ({ file: f.file, where: f.where, run: f.run, lines: f.lines })),
    loadDefects: load.defects.map((d) => ({ code: d.code, file: d.file, problem: d.problem })),
    quarantined: load.quarantined.map((d) => ({ code: d.code, file: d.file, line: d.line })),
    bundles: load.bundles.map((b) => ({
      run: b.run,
      records: b.records.map((r) => ({
        seq: r.seq,
        id: (r.record._schema as { id?: string } | undefined)?.id ?? null,
        validation: r.validation,
      })),
      defects: b.defects.map((d) => d.code),
      quarantined: b.quarantined.map((d) => d.code),
    })),
    locations: load.locations,
  };
}

async function summariseQuery(
  history: string[] | undefined,
  opts: { cwd: string; env: Record<string, string>; home: string },
) {
  const stderr: string[] = [];
  const stdout: string[] = [];
  const outcome = await queryReceipts(
    { asker: { tool: "moriarty-probe" }, view: "everything", window: WIDE, budget: { records: 1000 } },
    {
      cwd: opts.cwd,
      env: opts.env,
      home: opts.home,
      history,
      stdout: { write: (line: string) => stdout.push(line) },
      stderr: { write: (line: string) => stderr.push(line) },
    },
  );
  if ("refused" in outcome && outcome.refused) {
    return { kind: "refused", refusals: outcome.refusals };
  }
  if ("declined" in outcome && outcome.declined) {
    return { kind: "declined", decline: outcome.decline, receipt: outcome.receipt };
  }
  const answered = outcome as Extract<typeof outcome, { declined: false; refused: false }>;
  const stderrParsed = stderr.map((line) => {
    try {
      return JSON.parse(line) as Record<string, unknown>;
    } catch {
      return { raw: line };
    }
  });
  return {
    kind: "answered",
    status: answered.status,
    receipt: answered.receipt,
    loss: answered.digest.loss,
    digestRecords: answered.digest.records,
    loadDefects: answered.load.defects.map((d) => d.code),
    quarantined: answered.load.quarantined.map((d) => d.code),
    bundleDefects: answered.load.bundles.map((b) => ({ run: b.run, defects: b.defects.map((d) => d.code) })),
    stderrWarnings: stderrParsed
      .filter((line) => line.event === "warning")
      .map((line) => ({ code: line.code, problem: line.problem, detail: line.detail })),
    nativeParleyVous: existsSync(join(opts.cwd, ".parley-vous")),
  };
}

const identity = JSON.parse(readFileSync(IDENTITY, "utf8")) as { coreSha256: string };
const wasmSha = sha256(WASM);
const report: Record<string, unknown> = {
  wasmSha256: wasmSha,
  identityCoreSha256: identity.coreSha256,
  wasmMatchesIdentity: wasmSha === identity.coreSha256,
};

{
  const w = world();
  copy("golden.jsonl", w.receiptPath);
  const named = readReceiptFile(w.receiptPath);
  const defaultLoad = loadReceipts({ cwd: w.nativeDir, env: w.env, home: w.root });
  const projectCwdLoad = loadReceipts({ cwd: w.projectDir, env: w.env, home: w.root });
  const namedHistory = (() => {
    copy("history.jsonl", w.historyPath);
    return loadReceipts({ cwd: w.nativeDir, env: w.env, home: w.root, history: [w.historyPath] });
  })();
  const historyAsReceipt = readHistorySegment(w.historyPath);
  report.golden = {
    named: summariseLoad({
      locations: [],
      files: [{ file: named.file, where: named.where, run: named.run, lines: named.lines, quarantined: named.quarantined }],
      bundles: named.bundles,
      quarantined: named.quarantined,
      defects: named.bundles.flatMap((b) => b.defects),
      counts: {
        bundles: named.bundles.length,
        records: named.bundles.reduce((n, b) => n + b.records.length, 0),
        validated: 0,
        invalid: 0,
        partial: 0,
        unvalidated: 0,
        quarantined: named.quarantined.length,
        duplicates: 0,
      },
    } as ReturnType<typeof loadReceipts>),
    defaultLoad: summariseLoad(defaultLoad),
    projectCwdLoad: summariseLoad(projectCwdLoad),
    namedHistory: summariseLoad(namedHistory),
    historyAsReceipt: {
      records: historyAsReceipt.bundles.flatMap((b) =>
        b.records.map((r) => (r.record._schema as { id?: string } | undefined)?.id ?? null),
      ),
      defects: historyAsReceipt.bundles.flatMap((b) => b.defects.map((d) => d.code)),
    },
    nativeParleyVousAfterCopy: existsSync(join(w.nativeDir, ".parley-vous")),
    endReceiptPath: JSON.parse(readFileSync(w.receiptPath, "utf8").trim().split("\n").at(-1) ?? "{}").receipt,
    actualReceiptPath: w.receiptPath,
  };
}

{
  const w = world();
  copy("mixed.jsonl", w.receiptPath);
  const named = readReceiptFile(w.receiptPath);
  report.mixed = {
    records: named.bundles.flatMap((b) =>
      b.records.map((r) => ({
        seq: r.seq,
        id: (r.record._schema as { id?: string } | undefined)?.id ?? null,
        validation: r.validation,
      })),
    ),
    defects: named.bundles.flatMap((b) => b.defects),
  };
}

{
  const w = world();
  copy("golden.jsonl", w.receiptPath);
  copy("history.jsonl", w.historyPath);
  copy("truncated.jsonl", join(w.projectDir, "history", `truncated-${HISTORY_DAY}.jsonl`));
  copy("conflict.jsonl", join(w.projectDir, "history", `conflict-${HISTORY_DAY}.jsonl`));
  const missing = join(w.projectDir, "history", "2026-12-17.jsonl");
  const truncated = join(w.projectDir, "history", `truncated-${HISTORY_DAY}.jsonl`);
  const conflict = join(w.projectDir, "history", `conflict-${HISTORY_DAY}.jsonl`);
  report.coverage = {
    missingLoad: summariseLoad(loadReceipts({ cwd: w.nativeDir, env: w.env, home: w.root, history: [missing] })),
    missingQuery: await summariseQuery([missing], { cwd: w.nativeDir, env: w.env, home: w.root }),
    truncatedLoad: summariseLoad(loadReceipts({ cwd: w.nativeDir, env: w.env, home: w.root, history: [truncated] })),
    truncatedQuery: await summariseQuery([truncated], { cwd: w.nativeDir, env: w.env, home: w.root }),
    conflictLoad: summariseLoad(loadReceipts({ cwd: w.nativeDir, env: w.env, home: w.root, history: [conflict] })),
    conflictQuery: await summariseQuery([conflict], { cwd: w.nativeDir, env: w.env, home: w.root }),
    completeHistoryQuery: await summariseQuery([w.historyPath], { cwd: w.nativeDir, env: w.env, home: w.root }),
    missingPlusGoldenHistoryQuery: await summariseQuery([w.historyPath, missing], {
      cwd: w.nativeDir,
      env: w.env,
      home: w.root,
    }),
  };
}

{
  const w = world();
  copy("golden.jsonl", w.receiptPath);
  const unreadable = join(w.projectDir, "history", "unreadable.jsonl");
  copy("history.jsonl", unreadable);
  chmodSync(unreadable, 0);
  let chmodLoad: unknown;
  try {
    chmodLoad = summariseLoad(loadReceipts({ cwd: w.nativeDir, env: w.env, home: w.root, history: [unreadable] }));
  } catch (error) {
    chmodLoad = { threw: String(error) };
  }
  let chmodQuery: unknown;
  try {
    chmodQuery = await summariseQuery([unreadable], { cwd: w.nativeDir, env: w.env, home: w.root });
  } catch (error) {
    chmodQuery = { threw: String(error) };
  }
  chmodSync(unreadable, 0o644);

  const dirSegment = join(w.projectDir, "history", "as-dir.jsonl");
  mkdirSync(dirSegment);
  let dirLoad: unknown;
  try {
    dirLoad = summariseLoad(loadReceipts({ cwd: w.nativeDir, env: w.env, home: w.root, history: [dirSegment] }));
  } catch (error) {
    dirLoad = { threw: String(error) };
  }
  let dirQuery: unknown;
  try {
    dirQuery = await summariseQuery([dirSegment], { cwd: w.nativeDir, env: w.env, home: w.root });
  } catch (error) {
    dirQuery = { threw: String(error) };
  }

  const unreadableReceipt = w.receiptPath;
  chmodSync(unreadableReceipt, 0);
  let receiptRead: unknown;
  try {
    const named = readReceiptFile(unreadableReceipt);
    receiptRead = {
      defects: named.bundles.flatMap((b) => b.defects.map((d) => d.code)),
      records: named.bundles.flatMap((b) => b.records.length),
    };
  } catch (error) {
    receiptRead = { threw: String(error) };
  }
  chmodSync(unreadableReceipt, 0o644);

  report.unreadable = { chmodLoad, chmodQuery, dirLoad, dirQuery, receiptRead };
}

{
  const w = world();
  const invalid = join(w.projectDir, "receipts", `${RUN}.jsonl`);
  const lines = readFileSync(join(FIXTURES, "golden.jsonl"), "utf8")
    .trimEnd()
    .split("\n")
    .map((line) => JSON.parse(line) as Record<string, unknown>);
  const started = lines[1]!;
  delete started.capture_policy;
  writeFileSync(invalid, lines.map((line) => JSON.stringify(line)).join("\n") + "\n");
  const named = readReceiptFile(invalid);
  report.invalidToolRecordStillLoads = {
    records: named.bundles.flatMap((b) =>
      b.records.map((r) => ({
        id: (r.record._schema as { id?: string } | undefined)?.id ?? null,
        validation: r.validation,
        hasCapturePolicy: Object.hasOwn(r.record, "capture_policy"),
      })),
    ),
    defects: named.bundles.flatMap((b) => b.defects.map((d) => d.code)),
  };
}

{
  const w = world();
  copy("golden.jsonl", w.receiptPath);
  const missingReceipt = join(w.projectDir, "receipts", "01MA6E00000000000000000099.jsonl");
  let missingNamed: unknown;
  try {
    missingNamed = summariseLoad(
      (() => {
        const named = readReceiptFile(missingReceipt);
        return {
          locations: [],
          files: [],
          bundles: named.bundles,
          quarantined: named.quarantined,
          defects: [],
          counts: {
            bundles: 0,
            records: 0,
            validated: 0,
            invalid: 0,
            partial: 0,
            unvalidated: 0,
            quarantined: 0,
            duplicates: 0,
          },
        } as ReturnType<typeof loadReceipts>;
      })(),
    );
  } catch (error) {
    missingNamed = { threw: String(error) };
  }
  report.missingNamedReceipt = missingNamed;
}

console.log(JSON.stringify(report, null, 2));
