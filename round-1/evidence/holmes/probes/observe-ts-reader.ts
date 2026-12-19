// Observe TypeScript reader answers over the explicit-project fixtures.
// Scratch worlds are created by the suite harness under the OS temp directory.
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { loadReceipts, queryReceipts, readReceiptFile } from "$TMPDIR/…";
import {
  HISTORY_DAY,
  RUN,
  emptyWorld,
  writeGoldenReceipt,
  writeHistoryFixtures,
  writeMixedReceipt,
} from "$TMPDIR/…";

const wasmPath = "$TMPDIR/…";
const wasmSha = createHash("sha256").update(readFileSync(wasmPath)).digest("hex");
console.log(`WASM_SHA256 ${wasmSha}`);
console.log(`WASM_PATH ${wasmPath}`);

const WIDE = { from: 0, to: 1_900_000_000_000 };

function summarizeQuery(label: string, outcome: Awaited<ReturnType<typeof queryReceipts>>): void {
  if (outcome.refused) {
    console.log(`${label} REFUSED ${outcome.refusals.map((r) => r.code).join(",")}`);
    return;
  }
  if (outcome.declined) {
    console.log(`${label} DECLINED ${outcome.decline.problem}`);
    return;
  }
  const warningCodes = outcome.lines
    .map((line) => {
      try {
        const rec = JSON.parse(line) as { event?: string; code?: string };
        return rec.event === "warning" ? rec.code ?? "" : "";
      } catch {
        return "";
      }
    })
    .filter((code) => code.length > 0);
  console.log(
    JSON.stringify({
      label,
      bound: outcome.digest.loss.bound,
      excluded: outcome.digest.loss.excluded,
      loadDefects: outcome.load.defects.map((d) => d.code),
      quarantined: outcome.load.quarantined.map((d) => d.code),
      bundleDefects: outcome.load.bundles.flatMap((b) => b.defects.map((d) => d.code)),
      warningCodes,
      runs: outcome.load.bundles.map((b) => b.run),
    }),
  );
}

const golden = emptyWorld();
writeGoldenReceipt(golden);
const goldenRead = readReceiptFile(golden.receiptPath);
console.log(
  JSON.stringify({
    label: "golden-named-file",
    defects: goldenRead.bundles.flatMap((b) => b.defects.map((d) => d.code)),
    ids: goldenRead.bundles.flatMap((b) =>
      b.records.map((r) => (r.record._schema as { id?: string } | undefined)?.id ?? ""),
    ),
    validations: goldenRead.bundles.flatMap((b) =>
      b.records
        .filter((r) => String((r.record._schema as { id?: string } | undefined)?.id ?? "").startsWith("parley_runner."))
        .map((r) => r.validation),
    ),
  }),
);

const mixed = emptyWorld();
writeMixedReceipt(mixed);
const mixedRead = readReceiptFile(mixed.receiptPath);
console.log(
  JSON.stringify({
    label: "mixed-named-file",
    defects: mixedRead.bundles.flatMap((b) => b.defects.map((d) => d.code)),
    ids: mixedRead.bundles.flatMap((b) =>
      b.records.map((r) => (r.record._schema as { id?: string } | undefined)?.id ?? ""),
    ),
  }),
);

const discovered = loadReceipts({ cwd: golden.nativeDir, env: golden.env, home: golden.root });
console.log(
  JSON.stringify({
    label: "default-discovery",
    files: discovered.files.map((f) => f.file),
    runs: discovered.bundles.map((b) => b.run),
    containsProjectReceipt: discovered.files.some((f) => f.file === golden.receiptPath),
    containsRun: discovered.bundles.some((b) => b.run === RUN),
    nativeParleyVousExists: existsSync(join(golden.nativeDir, ".parley-vous")),
  }),
);

const history = emptyWorld();
writeGoldenReceipt(history);
writeHistoryFixtures(history);
const missing = join(history.projectDir, "history", "2026-12-17.jsonl");
const truncated = join(history.projectDir, "history", `truncated-${HISTORY_DAY}.jsonl`);
const conflict = join(history.projectDir, "history", `conflict-${HISTORY_DAY}.jsonl`);
const complete = history.historyPath;

summarizeQuery(
  "history-complete-named",
  await queryReceipts(
    { asker: { tool: "holmes-probe" }, view: "everything", window: WIDE, budget: { records: 1000 } },
    { cwd: history.nativeDir, env: history.env, home: history.root, history: [complete] },
  ),
);
summarizeQuery(
  "history-missing-named",
  await queryReceipts(
    { asker: { tool: "holmes-probe" }, view: "everything", window: WIDE, budget: { records: 1000 } },
    { cwd: history.nativeDir, env: history.env, home: history.root, history: [missing] },
  ),
);
summarizeQuery(
  "history-truncated-named",
  await queryReceipts(
    { asker: { tool: "holmes-probe" }, view: "everything", window: WIDE, budget: { records: 1000 } },
    { cwd: history.nativeDir, env: history.env, home: history.root, history: [truncated] },
  ),
);
summarizeQuery(
  "history-conflict-named",
  await queryReceipts(
    { asker: { tool: "holmes-probe" }, view: "everything", window: WIDE, budget: { records: 1000 } },
    { cwd: history.nativeDir, env: history.env, home: history.root, history: [conflict] },
  ),
);

// Pointing cwd at the project directory looks for <project>/.parley-vous/receipts.
const projectCwd = loadReceipts({ cwd: history.projectDir, env: history.env, home: history.root });
console.log(
  JSON.stringify({
    label: "cwd-at-project-dir",
    files: projectCwd.files.map((f) => f.file),
    runs: projectCwd.bundles.map((b) => b.run),
    containsProjectReceipt: projectCwd.files.some((f) => f.file === history.receiptPath),
  }),
);
