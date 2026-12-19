// Bounded Holmes probe for PR #658 runner schemas.
// Reads the sealed worktree; writes only stdout. Does not mutate $TMPDIR/…
import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { checkRecord, schemaSubsetGap } from "$TMPDIR/…";

const ROOT = "$TMPDIR/…";

function isSha256(text: string): boolean {
  if (text.length !== 64) return false;
  for (let i = 0; i < text.length; i++) {
    const code = text.charCodeAt(i);
    const digit = code >= 0x30 && code <= 0x39;
    const hexLower = code >= 0x61 && code <= 0x66;
    if (!digit && !hexLower) return false;
  }
  return true;
}
function isAbsolutePath(text: string): boolean {
  return text.startsWith("/");
}
function isRelativePath(text: string): boolean {
  if (text.length === 0 || text.startsWith("/")) return false;
  for (const ch of text) {
    const cp = ch.codePointAt(0);
    if (cp !== undefined && cp < 0x20) return false;
  }
  for (const seg of text.split("/")) {
    if (seg === "" || seg === "." || seg === "..") return false;
  }
  return true;
}

function makeAjv(): Ajv2020 {
  const ajv = new Ajv2020({ strict: true, allErrors: true });
  ajv.addFormat("parley-vous-sha256", isSha256);
  ajv.addFormat("parley-vous-absolute-path", isAbsolutePath);
  ajv.addFormat("parley-vous-relative-path", isRelativePath);
  return ajv;
}

function load(path: string): unknown {
  return JSON.parse(readFileSync(resolve(ROOT, path), "utf8"));
}

function loadJsonl(path: string): { name: string; record: Record<string, unknown>; check_core?: boolean }[] {
  return readFileSync(resolve(ROOT, path), "utf8")
    .split("\n")
    .filter((l) => l.trim() !== "")
    .map((l) => JSON.parse(l));
}

const started = load("runner/schemas/parley_runner.started.schema.json") as Record<string, unknown>;
const artifact = load("runner/schemas/parley_runner.artifact.schema.json") as Record<string, unknown>;
const completed = load("runner/schemas/parley_runner.completed.schema.json") as Record<string, unknown>;

const ajv = makeAjv();
const vStarted = ajv.compile(started);
const vArtifact = ajv.compile(artifact);
const vCompleted = ajv.compile(completed);

type Verdict = { ajv: boolean; check: unknown };

function judge(validate: { (v: unknown): boolean; errors?: unknown }, schema: unknown, record: unknown): Verdict {
  const ok = validate(record);
  return { ajv: ok, check: checkRecord(record, schema) };
}

function clone<T>(v: T): T {
  return JSON.parse(JSON.stringify(v)) as T;
}

const startedPos = loadJsonl("runner/fixtures/started.positive.jsonl");
const artifactPos = loadJsonl("runner/fixtures/artifact.positive.jsonl");
const completedPos = loadJsonl("runner/fixtures/completed.positive.jsonl");

const baseStarted = clone(startedPos[0]!.record);
const baseArtifact = clone(artifactPos[0]!.record);
const retained16 = clone(artifactPos.find((f) => f.name === "artifact-retained-exact-16mib-zero-gap")!.record);
const truncated = clone(artifactPos.find((f) => f.name === "artifact-truncated-16mib-plus-1-byte-gap")!.record);
const discarded = clone(artifactPos.find((f) => f.name === "artifact-discarded-on-success")!.record);
const baseCompleted = clone(completedPos[0]!.record);
const handled = clone(completedPos.find((f) => f.name === "completed-handled-interrupt")!.record);

const cases: { id: string; schema: "started" | "artifact" | "completed"; record: Record<string, unknown>; expect_invalid_by_contract: string }[] = [];

function add(id: string, schema: "started" | "artifact" | "completed", record: Record<string, unknown>, expect_invalid_by_contract: string) {
  cases.push({ id, schema, record, expect_invalid_by_contract });
}

// RFC arithmetic / custody relations
{
  const r = clone(baseArtifact);
  (r.counts as Record<string, unknown>).complete = true;
  (r.counts as Record<string, unknown>).sanitized_bytes = 520;
  (r.counts as Record<string, unknown>).retained_bytes = 520;
  (r.counts as Record<string, unknown>).omitted_bytes = 0;
  add("artifact-complete-sanitized-mismatch", "artifact", r, "RFC 0002 §5: complete stream sanitized = retained + omitted");
}
{
  const r = clone(baseArtifact);
  (r.artifact as Record<string, unknown>).bytes = 1;
  add("artifact-retained-bytes-ne-artifact-bytes", "artifact", r, "digest/bytes describe retained sanitized bytes");
}
{
  const r = clone(truncated);
  (r.gap as Record<string, unknown>).omitted_bytes = 99;
  add("artifact-gap-omitted-ne-counts-omitted", "artifact", r, "gap omitted_bytes vs counts.omitted_bytes");
}
{
  const r = clone(baseArtifact);
  r.retained_ranges = [{ start: 10, end: 5 }];
  add("artifact-range-start-after-end", "artifact", r, "range start/end ordering");
}
{
  const r = clone(truncated);
  r.retained_ranges = [{ start: 0, end: 100 }, { start: 50, end: 16777216 }];
  add("artifact-overlapping-ranges", "artifact", r, "head/tail ranges");
}
{
  const r = clone(retained16);
  r.gap = { start: 0, end: 1, omitted_bytes: 1 };
  r.retained_ranges = [{ start: 0, end: 8 }, { start: 9, end: 16777216 }];
  (r.counts as Record<string, unknown>).omitted_bytes = 1;
  r.loss_reasons = ["truncated_budget"];
  add("artifact-exact-16mib-with-gap-present", "artifact", r, "exact 16 MiB capture with zero gap");
}
{
  const r = clone(discarded);
  (r.counts as Record<string, unknown>).retained_bytes = 0;
  r.loss_reasons = ["truncated_budget"];
  add("artifact-discarded-wrong-loss-reason", "artifact", r, "policy discard recorded separately");
}
{
  const r = clone(baseArtifact);
  r.payload = "raw-bytes-under-other-name";
  add("artifact-open-field-raw-payload", "artifact", r, "raw bytes out of protocol sidecars / open schema");
}

// started field contracts
{
  const r = clone(baseStarted);
  (r.git as Record<string, unknown>).head_oid = "not-a-hex-object-id-xxxxxxxxxxxx";
  add("started-head-oid-non-hex-40", "started", r, "Git object id spelling");
}
{
  const r = clone(baseStarted);
  r.cwd = "relative/workdir";
  add("started-relative-cwd", "started", r, "cwd absolute path format");
}
{
  const r = clone(baseStarted);
  (r.resolved as Record<string, unknown>).method = "path_lookup";
  delete (r.resolved as Record<string, unknown>).path;
  add("started-path-lookup-without-path", "started", r, "observed resolution");
}

// completed interruption / launch
{
  const r = clone(handled);
  (r.interruption as Record<string, unknown>).observed = false;
  delete (r.interruption as Record<string, unknown>).signals_received;
  (r.interruption as Record<string, unknown>).forwarded = false;
  (r.interruption as Record<string, unknown>).drain_truncated = true;
  add("completed-unobserved-drain-truncated", "completed", r, "unobserved interruption vs drain_truncated");
}
{
  const r = clone(baseCompleted);
  r.termination = { kind: "exit_code", code: 127 };
  add("completed-exit-127-without-launch-markers", "completed", r, "launch failure vs child 127; schema cannot see stage");
}
{
  const r = clone(baseCompleted);
  r.interruption = { observed: true };
  add("completed-observed-interrupt-without-signals", "completed", r, "interruption observations");
}

// integer bound in if-clause: omitted_bytes huge but also in counts
{
  const r = clone(truncated);
  (r.counts as Record<string, unknown>).omitted_bytes = 9007199254740992;
  add("artifact-omitted-bytes-above-2pow53-1", "artifact", r, "spec §1.5 integer bound");
}

const validators = { started: vStarted, artifact: vArtifact, completed: vCompleted };
const schemas = { started, artifact, completed };

const results = cases.map((c) => {
  const v = judge(validators[c.schema], schemas[c.schema], c.record);
  return {
    id: c.id,
    schema: c.schema,
    expect_invalid_by_contract: c.expect_invalid_by_contract,
    ajv_valid: v.ajv,
    ajv_errors: v.ajv ? [] : validators[c.schema].errors,
    checkRecord: v.check,
  };
});

// Format fixtures: checkRecord vs Ajv
const formatNegatives = [
  ...loadJsonl("runner/fixtures/started.negative.jsonl"),
  ...loadJsonl("runner/fixtures/artifact.negative.jsonl"),
].filter((f) => f.check_core === false);

const formatResults = formatNegatives.map((fx) => {
  const schemaName = (fx.record._schema as { id: string }).id.endsWith("started") ? "started" : "artifact";
  return {
    name: fx.name,
    ajv_valid: validators[schemaName](fx.record),
    checkRecord: checkRecord(fx.record, schemas[schemaName]),
  };
});

function harvestIntegers(node: unknown, path: string, out: { path: string; hasMaximum: boolean; maximum: unknown }[]) {
  if (typeof node !== "object" || node === null || Array.isArray(node)) return;
  const obj = node as Record<string, unknown>;
  if (obj.type === "integer") {
    out.push({ path: path || "/", hasMaximum: Object.hasOwn(obj, "maximum"), maximum: obj.maximum ?? null });
  }
  if (typeof obj.properties === "object" && obj.properties !== null && !Array.isArray(obj.properties)) {
    for (const [k, sub] of Object.entries(obj.properties as Record<string, unknown>)) {
      harvestIntegers(sub, `${path}/properties/${k}`, out);
    }
  }
  for (const key of ["items", "not", "if", "then", "else", "additionalProperties"] as const) {
    if (key in obj) harvestIntegers(obj[key], `${path}/${key}`, out);
  }
  for (const key of ["allOf", "anyOf", "oneOf"] as const) {
    const arr = obj[key];
    if (Array.isArray(arr)) arr.forEach((sub, idx) => harvestIntegers(sub, `${path}/${key}/${idx}`, out));
  }
}

const integers: Record<string, { path: string; hasMaximum: boolean; maximum: unknown }[]> = {};
for (const [name, schema] of Object.entries(schemas)) {
  const out: { path: string; hasMaximum: boolean; maximum: unknown }[] = [];
  harvestIntegers(schema, "", out);
  integers[name] = out;
}

const subset = {
  started: schemaSubsetGap(started),
  artifact: schemaSubsetGap(artifact),
  completed: schemaSubsetGap(completed),
};

const fixtureCounts = {
  started_positive: startedPos.length,
  started_negative: loadJsonl("runner/fixtures/started.negative.jsonl").length,
  artifact_positive: artifactPos.length,
  artifact_negative: loadJsonl("runner/fixtures/artifact.negative.jsonl").length,
  completed_positive: completedPos.length,
  completed_negative: loadJsonl("runner/fixtures/completed.negative.jsonl").length,
};

console.log(JSON.stringify({ subset, fixtureCounts, integersMissingMaximum: Object.fromEntries(Object.entries(integers).map(([k, v]) => [k, v.filter((x) => !x.hasMaximum)])), integerCounts: Object.fromEntries(Object.entries(integers).map(([k, v]) => [k, v.length])), formatResults, probes: results }, null, 2));
