// Independent oracle probes for RFC 0002 §5/§7 field contracts vs runner schemas.
// Oracle: RFC text + issue #628 acceptance (not the PR's fixture oracles).
import { readFileSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import Ajv2020 from "ajv/dist/2020.js";

const ROOT = "$TMPDIR/…";
const __dir = dirname(fileURLToPath(import.meta.url));

function isSha256(text) {
  if (text.length !== 64) return false;
  for (let i = 0; i < text.length; i++) {
    const code = text.charCodeAt(i);
    if (!((code >= 0x30 && code <= 0x39) || (code >= 0x61 && code <= 0x66))) return false;
  }
  return true;
}
function isRelativePath(text) {
  if (text.length === 0 || text.startsWith("/")) return false;
  for (const seg of text.split("/")) {
    if (seg === "" || seg === "." || seg === "..") return false;
  }
  return true;
}

const formats = {
  "parley-vous-sha256": isSha256,
  "parley-vous-relative-path": isRelativePath,
  "parley-vous-absolute-path": (t) => t.startsWith("/"),
};

function makeAjv() {
  const ajv = new Ajv2020({ strict: true, allErrors: true });
  for (const [n, fn] of Object.entries(formats)) ajv.addFormat(n, fn);
  return ajv;
}

function loadSchema(name) {
  const path = resolve(ROOT, `runner/schemas/${name}.schema.json`);
  return JSON.parse(readFileSync(path, "utf8"));
}

const stamp = (id) => ({
  _schema: { id, version: "1.0.0" },
});

const baseArtifact = {
  event: "runner.artifact",
  t: 1,
  seq: 3,
  run: "01MA6E00000000000000000099",
  stream: "stdout",
  mode: "pipes",
  disposition: "retained",
  storage: "artifact_file",
  filter: {
    heuristics: "enabled",
    declared_secrets_applied: true,
    replacements: 0,
    complete: true,
  },
  counts: {
    observed_bytes: 100,
    sanitized_bytes: 100,
    retained_bytes: 100,
    omitted_bytes: 0,
    complete: true,
  },
  retained_ranges: [{ start: 0, end: 100 }],
  artifact: {
    path: "out.log",
    sha256: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    bytes: 100,
  },
  ...stamp("parley_runner.artifact"),
};

const baseCompleted = {
  event: "runner.completed",
  t: 1,
  seq: 5,
  run: "01MA6E00000000000000000099",
  duration_ms: 10,
  termination: { kind: "exit_code", code: 0 },
  ...stamp("parley_runner.completed"),
};

const probes = [
  {
    id: "arith-sanitized-not-sum",
    schema: "parley_runner.artifact",
    contract: "RFC §5: for fully processed stream sanitized_bytes = retained_bytes + omitted_bytes",
    record: {
      ...baseArtifact,
      counts: {
        ...baseArtifact.counts,
        sanitized_bytes: 50,
        retained_bytes: 40,
        omitted_bytes: 5,
        complete: true,
      },
    },
    oracleExpectValid: false,
  },
  {
    id: "arith-artifact-bytes-mismatch",
    schema: "parley_runner.artifact",
    contract: "RFC §5: artifact bytes hash exactly the retained sanitized bytes (bytes field matches retained_bytes)",
    record: {
      ...baseArtifact,
      artifact: { ...baseArtifact.artifact, bytes: 999 },
    },
    oracleExpectValid: false,
  },
  {
    id: "arith-gap-count-mismatch",
    schema: "parley_runner.artifact",
    contract: "RFC §5: gap omitted_bytes matches excluded span and counts.omitted_bytes",
    record: {
      ...baseArtifact,
      counts: {
        observed_bytes: 16777217,
        sanitized_bytes: 16777217,
        retained_bytes: 16777216,
        omitted_bytes: 1,
        complete: true,
      },
      retained_ranges: [
        { start: 0, end: 4194304 },
        { start: 4194305, end: 16777217 },
      ],
      gap: { start: 4194304, end: 4194305, omitted_bytes: 99 },
      loss_reasons: ["truncated_budget"],
    },
    oracleExpectValid: false,
  },
  {
    id: "arith-ranges-sum-not-retained",
    schema: "parley_runner.artifact",
    contract: "RFC §5: retained_ranges cover exactly retained_bytes in artifact",
    record: {
      ...baseArtifact,
      retained_ranges: [{ start: 0, end: 50 }],
      counts: { ...baseArtifact.counts, retained_bytes: 100 },
    },
    oracleExpectValid: false,
  },
  {
    id: "digest-sha-on-discarded",
    schema: "parley_runner.artifact",
    contract: "RFC §7: relative reference with digest only when retained",
    record: {
      ...baseArtifact,
      disposition: "discarded",
      storage: "none",
      counts: {
        observed_bytes: 10,
        sanitized_bytes: 10,
        retained_bytes: 0,
        omitted_bytes: 10,
        complete: true,
      },
      loss_reasons: ["policy_discard"],
      retained_ranges: undefined,
      gap: undefined,
      artifact: {
        path: "x.log",
        sha256: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
        bytes: 0,
      },
    },
    oracleExpectValid: false,
  },
  {
    id: "completed-interrupt-unobserved-drain-truncated",
    schema: "parley_runner.completed",
    contract: "RFC §4 interruption consistency: unobserved interruption cannot claim downstream effects",
    record: {
      ...baseCompleted,
      interruption: {
        observed: false,
        forwarded: false,
        escalated: false,
        grace_expired: false,
        child_handled: false,
        drain_truncated: true,
      },
    },
    oracleExpectValid: false,
  },
  {
    id: "completed-stage-nonlaunch-present",
    schema: "parley_runner.completed",
    contract: "RFC §4: stage field is not part of completed child termination record",
    record: {
      ...baseCompleted,
      stage: "recording",
      termination: { kind: "exit_code", code: 0 },
    },
    oracleExpectValid: false,
  },
  {
    id: "artifact-retained-zero-bytes-with-digest",
    schema: "parley_runner.artifact",
    contract: "RFC §7: retained disposition implies artifact reference when bytes retained",
    record: {
      ...baseArtifact,
      counts: {
        observed_bytes: 0,
        sanitized_bytes: 0,
        retained_bytes: 0,
        omitted_bytes: 0,
        complete: true,
      },
      retained_ranges: [{ start: 0, end: 0 }],
      artifact: {
        path: "empty.log",
        sha256: "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
        bytes: 0,
      },
    },
    oracleExpectValid: false,
  },
  {
    id: "artifact-omitted-zero-with-loss-reasons",
    schema: "parley_runner.artifact",
    contract: "#628: loss_reasons required when omitted_bytes > 0 only",
    record: {
      ...baseArtifact,
      counts: { ...baseArtifact.counts, omitted_bytes: 0 },
      loss_reasons: ["truncated_budget"],
    },
    oracleExpectValid: false,
  },
];

const ajv = makeAjv();
const validators = new Map();
for (const name of [
  "parley_runner.artifact",
  "parley_runner.completed",
  "parley_runner.started",
]) {
  const doc = loadSchema(name);
  validators.set(name, ajv.compile(doc));
}

const results = [];
for (const p of probes) {
  const validate = validators.get(p.schema);
  const schemaSaysValid = validate(p.record);
  const mismatch =
    schemaSaysValid !== p.oracleExpectValid
      ? schemaSaysValid && p.oracleExpectValid === false
        ? "SCHEMA_ACCEPTS_CONTRACT_VIOLATION"
        : "SCHEMA_REJECTS_VALID"
      : "ALIGNED";
  results.push({
    probe: p.id,
    schema: p.schema,
    contract: p.contract,
    oracleExpectValid: p.oracleExpectValid,
    schemaValid: schemaSaysValid,
    mismatch,
    errors: schemaSaysValid ? [] : validate.errors,
  });
}

const outPath = resolve(__dir, "../evidence/moriarty/adversarial_probe_results.json");
import { writeFileSync } from "node:fs";
writeFileSync(outPath, JSON.stringify(results, null, 2) + "\n");
let violations = results.filter((r) => r.mismatch === "SCHEMA_ACCEPTS_CONTRACT_VIOLATION");
console.log(JSON.stringify({ total: results.length, schemaAcceptsViolations: violations.length, violations: violations.map((v) => v.probe) }, null, 2));
process.exit(violations.length > 0 ? 0 : 0);