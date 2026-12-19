// Mutation calibration: restore the missing newline on truncated.jsonl.
// Expected RED for the suite truncated oracle: a newline-terminated last line is no longer line.unterminated.
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { loadReceipts } from "$TMPDIR/…";

const SRC = "$TMPDIR/…";
const root = mkdtempSync(join(realpathSync(tmpdir()), "moriarty-mut-"));
const nativeDir = join(root, "native");
const history = join(root, "truncated-restores-newline.jsonl");
mkdirSync(nativeDir, { recursive: true });
const bytes = readFileSync(SRC);
writeFileSync(history, Buffer.concat([bytes, Buffer.from("\n")]));
copyFileSync(history, join("$TMPDIR/…", "truncated-restores-newline.jsonl"));

const load = loadReceipts({ cwd: nativeDir, history: [history] });
const quarantined = load.quarantined.map((d) => d.code);
const result = {
  mutant: "truncated-restores-newline",
  quarantined,
  loadDefects: load.defects.map((d) => d.code),
  bundleDefects: load.bundles.flatMap((b) => b.defects.map((d) => d.code)),
  oracleWouldFail: !quarantined.includes("line.unterminated"),
};
console.log(JSON.stringify(result, null, 2));
if (!result.oracleWouldFail) process.exit(2);
