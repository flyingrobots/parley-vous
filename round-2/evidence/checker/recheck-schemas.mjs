// Checker replay of schema counterexamples, extra shape gaps, and CodeRabbit source claims.
// Reads only the sealed worktree. Writes nothing outside stdout.
import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { basename, resolve } from "node:path";

const ROOT = "$TMPDIR/…";

function isSha256(text) {
  if (text.length !== 64) return false;
  for (let i = 0; i < text.length; i++) {
    const c = text.charCodeAt(i);
    if (!((c >= 0x30 && c <= 0x39) || (c >= 0x61 && c <= 0x66))) return false;
  }
  return true;
}
function isAbsolutePath(text) {
  return text.startsWith("/");
}
function isRelativePath(text) {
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

const ajv = new Ajv2020({ strict: true, allErrors: true });
ajv.addFormat("parley-vous-sha256", isSha256);
ajv.addFormat("parley-vous-absolute-path", isAbsolutePath);
ajv.addFormat("parley-vous-relative-path", isRelativePath);

const artifact = ajv.compile(JSON.parse(readFileSync(resolve(ROOT, "runner/schemas/parley_runner.artifact.schema.json"), "utf8")));
const completed = ajv.compile(JSON.parse(readFileSync(resolve(ROOT, "runner/schemas/parley_runner.completed.schema.json"), "utf8")));
const started = ajv.compile(JSON.parse(readFileSync(resolve(ROOT, "runner/schemas/parley_runner.started.schema.json"), "utf8")));

const artifactBase = {
  event: "runner.artifact",
  t: 1,
  seq: 3,
  run: "01MA6E00000000000000000088",
  stream: "stdout",
  mode: "pipes",
  disposition: "retained",
  storage: "artifact_file",
  filter: { heuristics: "enabled", declared_secrets_applied: true, replacements: 0 },
  retained_ranges: [{ start: 0, end: 60 }],
  artifact: {
    path: "stdout.log",
    sha256: "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
    bytes: 60,
  },
  _schema: { id: "parley_runner.artifact", version: "1.0.0" },
};

const completedBase = {
  event: "runner.completed",
  t: 1,
  seq: 5,
  run: "01MA6E00000000000000000095",
  duration_ms: 50,
  termination: { kind: "exit_code", code: 0 },
  _schema: { id: "parley_runner.completed", version: "1.0.0" },
};

const startedBase = JSON.parse(
  readFileSync(resolve(ROOT, "runner/fixtures/started.positive.jsonl"), "utf8").split("\n")[0],
).record;

const cases = [
  {
    id: "sanitized-sum-omitted-zero",
    validate: artifact,
    record: {
      ...artifactBase,
      counts: { observed_bytes: 100, sanitized_bytes: 100, retained_bytes: 60, omitted_bytes: 0 },
    },
  },
  {
    id: "artifact-bytes-mismatch",
    validate: artifact,
    record: {
      ...artifactBase,
      counts: { observed_bytes: 100, sanitized_bytes: 100, retained_bytes: 100, omitted_bytes: 0 },
      retained_ranges: [{ start: 0, end: 100 }],
      artifact: { ...artifactBase.artifact, bytes: 1 },
    },
  },
  {
    id: "gap-vs-counts-mismatch",
    validate: artifact,
    record: {
      ...artifactBase,
      counts: { observed_bytes: 16777217, sanitized_bytes: 16777217, retained_bytes: 16777216, omitted_bytes: 1 },
      retained_ranges: [
        { start: 0, end: 4194304 },
        { start: 4194305, end: 16777217 },
      ],
      gap: { start: 4194304, end: 4194305, omitted_bytes: 99 },
      loss_reasons: ["truncated_budget"],
      artifact: { ...artifactBase.artifact, bytes: 16777216 },
    },
  },
  {
    id: "rfc-20mib-wrong-ranges",
    validate: artifact,
    record: {
      ...artifactBase,
      counts: { observed_bytes: 20971520, sanitized_bytes: 20971520, retained_bytes: 16777216, omitted_bytes: 4194304 },
      retained_ranges: [
        { start: 0, end: 4194304 },
        { start: 4194304, end: 20971520 },
      ],
      gap: { start: 4194304, end: 8388608, omitted_bytes: 4194304 },
      loss_reasons: ["truncated_budget"],
      artifact: { ...artifactBase.artifact, bytes: 16777216 },
    },
  },
  {
    id: "unobserved-with-signals",
    validate: completed,
    record: {
      ...completedBase,
      interruption: { observed: false, signals_received: ["SIGINT"] },
    },
  },
  {
    id: "unobserved-drain-truncated",
    validate: completed,
    record: {
      ...completedBase,
      interruption: { observed: false, drain_truncated: true },
    },
  },
  {
    id: "observed-false-forwarded-true",
    validate: completed,
    record: {
      ...completedBase,
      interruption: { observed: false, forwarded: true },
    },
  },
  {
    id: "exit-127-normal-shape",
    validate: completed,
    record: {
      ...completedBase,
      termination: { kind: "exit_code", code: 127 },
    },
  },
  {
    id: "payload-base64-open",
    validate: artifact,
    record: {
      ...artifactBase,
      counts: { observed_bytes: 60, sanitized_bytes: 60, retained_bytes: 60, omitted_bytes: 0 },
      payload_base64: "aGVsbG8=",
    },
  },
  {
    id: "inverted-retained-range",
    validate: artifact,
    record: {
      ...artifactBase,
      counts: { observed_bytes: 60, sanitized_bytes: 60, retained_bytes: 60, omitted_bytes: 0 },
      retained_ranges: [{ start: 60, end: 0 }],
    },
  },
  {
    id: "inherit-mode-with-always-capture",
    validate: started,
    record: {
      ...startedBase,
      capture_policy: { ...startedBase.capture_policy, mode: "inherit", stdout: "always", stderr: "always" },
    },
  },
  {
    id: "non-hex-head-oid",
    validate: started,
    record: {
      ...startedBase,
      git: { ...startedBase.git, head_oid: "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz" },
    },
  },
  {
    id: "retained-artifact-under-inherit",
    validate: artifact,
    record: {
      ...artifactBase,
      mode: "inherit",
      counts: { observed_bytes: 60, sanitized_bytes: 60, retained_bytes: 60, omitted_bytes: 0 },
    },
  },
];

const results = cases.map((c) => {
  const valid = c.validate(c.record);
  return { id: c.id, valid, errors: valid ? [] : (c.validate.errors ?? []).slice(0, 4) };
});

const testSrc = readFileSync(resolve(ROOT, "scripts/runner-schemas.test.ts"), "utf8");
const completedSchema = JSON.parse(readFileSync(resolve(ROOT, "runner/schemas/parley_runner.completed.schema.json"), "utf8"));
const thenBranch = completedSchema.properties.interruption.then.properties;
const manifest = JSON.parse(readFileSync(resolve(ROOT, "generated/manifest.json"), "utf8"));
const manifestKeys = Object.keys(manifest.schemas ?? {});

const claims = {
  signals_received_forbidden_when_unobserved: thenBranch.signals_received?.not !== undefined,
  drain_truncated_constrained_when_unobserved: Object.hasOwn(thenBranch, "drain_truncated"),
  manifest_basename_check: testSrc.includes('basename(k).startsWith("parley_runner")'),
  uses_match_not_exec: testSrc.includes("line.match(") && !testSrc.includes(".exec("),
  skips_abridged_before_parse: testSrc.includes('if (label === "abridged")'),
  illustrative_skips_schema: testSrc.includes('if (label === "illustrative") continue;'),
  protocol_manifest_keys: manifestKeys.length,
  protocol_manifest_parley_runner: manifestKeys.filter((k) => basename(k).startsWith("parley_runner") || k.includes("parley_runner")),
};

console.log(JSON.stringify({ results, claims }, null, 2));
