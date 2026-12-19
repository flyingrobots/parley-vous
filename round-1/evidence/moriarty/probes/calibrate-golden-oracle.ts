// Mutation calibration: drop parley_runner.completed from a scratch copy of golden.jsonl
// and apply the suite's named-load oracle. Expected RED: loaded records miss parley_runner.completed.
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readReceiptFile } from "$TMPDIR/…";

const SRC = "$TMPDIR/…";
const root = mkdtempSync(join(realpathSync(tmpdir()), "moriarty-mut-"));
const receipt = join(root, "golden-drops-completed.jsonl");
const lines = readFileSync(SRC, "utf8").trimEnd().split("\n").filter((line) => {
  const id = (JSON.parse(line) as { _schema?: { id?: string } })._schema?.id;
  return id !== "parley_runner.completed";
});
writeFileSync(receipt, lines.join("\n") + "\n");
copyFileSync(receipt, join("$TMPDIR/…", "golden-drops-completed.jsonl"));

const read = readReceiptFile(receipt);
const loaded = read.bundles.flatMap((bundle) =>
  bundle.records.map((record) => (record.record._schema as { id?: string } | undefined)?.id ?? ""),
);
const wanted = ["parley_runner.started", "parley_runner.artifact", "parley_runner.completed"];
const missing = wanted.filter((id) => !loaded.includes(id));
const result = {
  mutant: "golden-drops-completed",
  loaded,
  missing,
  defects: read.bundles.flatMap((bundle) => bundle.defects.map((d) => d.code)),
  oracleWouldFail: missing.length > 0,
};
console.log(JSON.stringify(result, null, 2));
if (!result.oracleWouldFail) process.exit(2);
