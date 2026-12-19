// Mutation calibration: make the two (run, seq) copies agree.
// Expected RED for the suite conflict oracle: identical copies do not surface copies.disagree.
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { loadReceipts } from "$TMPDIR/…";

const SRC = "$TMPDIR/…";
const RUN = "01MA6E00000000000000000001";
const root = mkdtempSync(join(realpathSync(tmpdir()), "moriarty-mut-"));
const nativeDir = join(root, "native");
const history = join(root, "conflict-agreeing-copies.jsonl");
mkdirSync(nativeDir, { recursive: true });
const lines = readFileSync(SRC, "utf8").trimEnd().split("\n");
const firstStarted = lines[1]!;
const mutant = [lines[0]!, firstStarted, firstStarted, lines[3]!].join("\n") + "\n";
writeFileSync(history, mutant);
copyFileSync(history, join("$TMPDIR/…", "conflict-agreeing-copies.jsonl"));

const load = loadReceipts({ cwd: nativeDir, history: [history] });
const bundle = load.bundles.find((candidate) => candidate.run === RUN);
const defects = bundle?.defects.map((d) => d.code) ?? [];
const result = {
  mutant: "conflict-agreeing-copies",
  runFound: Boolean(bundle),
  defects,
  oracleWouldFail: !defects.includes("copies.disagree"),
};
console.log(JSON.stringify(result, null, 2));
if (!result.oracleWouldFail) process.exit(2);
