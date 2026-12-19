// Replayable packed-consumer probe for examples/hello/typescript.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { doctor, type Summary } from "$TMPDIR/…";

const REPO = realpathSync("$TMPDIR/…");
const EXAMPLE = join(REPO, "examples/hello/typescript");
const OUT = "$TMPDIR/…";

function run(bin: string, args: string[], cwd: string, env: Record<string, string | undefined>) {
  const result = spawnSync(bin, args, { cwd, env, encoding: "utf8", timeout: 60_000 });
  return { status: result.status, stdout: result.stdout ?? "", stderr: result.stderr ?? "", error: result.error ? String(result.error) : null };
}

mkdirSync(OUT, { recursive: true });
const scratch = realpathSync(mkdtempSync(join(tmpdir(), "hello-probe-")));
const tarballs = join(scratch, "tarballs");
const consumer = join(scratch, "consumer");
const runDir = join(scratch, "run");
mkdirSync(tarballs, { recursive: true });
mkdirSync(runDir, { recursive: true });
const env = {
  ...process.env,
  HOME: scratch,
  XDG_STATE_HOME: join(scratch, "state"),
  PARLEY_VOUS_HISTORY: "off",
  npm_config_cache: join(scratch, "npm-cache"),
  npm_config_userconfig: join(scratch, "user.npmrc"),
  npm_config_globalconfig: join(scratch, "global.npmrc"),
};

function pack(name: string) {
  const packed = run("npm", ["pack", "--ignore-scripts", "--workspace", name, "--pack-destination", tarballs], REPO, env);
  if (packed.status !== 0) throw new Error(packed.stderr || packed.stdout);
  const filename = packed.stdout.trim().split("\n").pop()!.trim();
  return join(tarballs, filename);
}

const parley = pack("parley-vous");
const shapes = pack("@flyingrobots/secret-shapes");
cpSync(EXAMPLE, consumer, { recursive: true });
const installed = run("npm", ["install", "--ignore-scripts", "--no-audit", "--no-fund", "--prefer-offline", parley, shapes], consumer, env);
if (installed.status !== 0) throw new Error(installed.stderr || installed.stdout);
const built = run("bun", ["run", "build"], consumer, env);
if (built.status !== 0) throw new Error(built.stderr || built.stdout);

const entry = join(consumer, "dist/hello.js");
const cases: Record<string, string[]> = {
  default: ["run", entry, "greet"],
  named: ["run", entry, "greet", "--name", "world"],
  empty: ["run", entry, "greet", "--name", ""],
  unknown: ["run", entry, "greet", "--nope"],
  schema: ["run", entry, "--schema"],
};

const report: Record<string, unknown> = {
  scratch,
  parleyTarballSha256: createHash("sha256").update(readFileSync(parley)).digest("hex"),
  cases: {},
};

for (const [name, args] of Object.entries(cases)) {
  const result = run("bun", args, runDir, env);
  writeFileSync(join(OUT, `${name}.stdout.jsonl`), result.stdout);
  writeFileSync(join(OUT, `${name}.stderr.jsonl`), result.stderr);
  const lines = result.stdout.trimEnd() ? result.stdout.trimEnd().split("\n").map((line) => JSON.parse(line)) : [];
  const receipt = lines[0]?.paths?.receipt as string | undefined;
  let doctorSummary: Summary | undefined;
  if (receipt && existsSync(receipt)) {
    const receiptText = readFileSync(receipt, "utf8");
    writeFileSync(join(OUT, `${name}.receipt.jsonl`), receiptText);
    doctorSummary = doctor({ stdout: result.stdout, stderr: result.stderr, receipt: receiptText }, join(REPO, "schemas")).at(-1) as Summary;
  }
  (report.cases as Record<string, unknown>)[name] = {
    status: result.status,
    events: lines.map((line) => line.event),
    result: lines.find((line) => line.event === "result") ?? null,
    error: lines.find((line) => line.event === "error") ?? null,
    schemaGreeting: lines.find((line) => line.event === "schema" && line.id === "hello.greeting") ?? null,
    doctor: doctorSummary ?? null,
    stderrEmpty: result.stderr === "",
  };
}

const advertised = ((report.cases as Record<string, { schemaGreeting: { schema?: unknown } | null }>).schema.schemaGreeting?.schema) ?? null;
const fileSchema = JSON.parse(readFileSync(join(EXAMPLE, "src/greeting.schema.json"), "utf8"));
report.advertisedEqualsFile = JSON.stringify(advertised) === JSON.stringify(fileSchema);
report.fileSchema = fileSchema;
writeFileSync(join(OUT, "report.json"), JSON.stringify(report, null, 2) + "\n");
console.log(JSON.stringify({ advertisedEqualsFile: report.advertisedEqualsFile, cases: Object.fromEntries(Object.entries(report.cases as Record<string, { status: number | null; events: unknown; doctor: Summary | null }>).map(([k, v]) => [k, { status: v.status, events: v.events, doctorPassed: v.doctor?.passed ?? null, violations: v.doctor?.violations ?? null }])) }, null, 2));
