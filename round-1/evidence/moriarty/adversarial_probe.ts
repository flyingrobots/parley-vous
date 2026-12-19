// Independent oracle probes: RFC 0002 §5/§7 vs runner schemas (not PR fixture labels).
import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";

const ROOT = "$TMPDIR/…";
const OUT = resolve(import.meta.dir, "adversarial_probe_results.json");

function isSha256(text: string): boolean {
  if (text.length !== 64) return false;
  for (let i = 0; i < text.length; i++) {
    const code = text.charCodeAt(i);
    if (!((code >= 0x30 && code <= 0x39) || (code >= 0x61 && code <= 0x66))) return false;
  }
  return true;
}
function isRelativePath(text: string): boolean {
  if (text.length === 0 || text.startsWith("/")) return false;
  for (const seg of text.split("/")) {
    if (seg === "" || seg === "." || seg === "..") return false;
  }
  return true;
}

function makeAjv(): Ajv2020 {
  const ajv = new Ajv2020({ strict: true, allErrors: true });
  ajv.addFormat("parley-vous-sha256", isSha256);
  ajv.addFormat("parley-vous-relative-path", isRelativePath);
  ajv.addFormat("parley-vous-absolute-path", (t) => t.startsWith("/"));
  return ajv;
}

function loadSchema(name: string): Record<string, unknown> {
  const path = resolve(ROOT, `runner/schemas/${name}.schema.json`);
  return JSON.parse(readFileSync(path, "utf8")) as Record<string, unknown>;
}

const stamp = (id: string) => ({ _schema: { id, version: "1.0.0" } });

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

interface Probe {
  readonly id: string;
  readonly schema: string;
  readonly contract: string;
  readonly record: Record<string, unknown>;
  readonly oracleExpectValid: boolean;
}

const probes: Probe[] = [
  {
    id: "arith-sanitized-not-sum",
    schema: "parley_runner.artifact",
    contract: "RFC §5: for fully processed stream sanitized_bytes = retained_bytes + omitted_bytes",
    record: {
      ...baseArtifact,
      counts: {
        observed_bytes: 100,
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
    contract: "RFC §5: artifact.bytes matches retained_bytes in finalized artifact",
    record: {
      ...baseArtifact,
      artifact: {
        path: "out.log",
        sha256: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        bytes: 999,
      },
    },
    oracleExpectValid: false,
  },
  {
    id: "arith-gap-count-mismatch",
    schema: "parley_runner.artifact",
    contract: "RFC §5: gap.omitted_bytes consistent with counts.omitted_bytes and span",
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
    contract: "RFC §5: retained_ranges byte span sum equals retained_bytes",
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
    contract: "RFC §7: digest and artifact object only when retained",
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
    contract: "RFC §4: unobserved interruption must not claim post-interrupt effects",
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
    id: "artifact-omitted-zero-with-loss-reasons-only",
    schema: "parley_runner.artifact",
    contract: "#628: loss_reasons when omitted_bytes > 0 (not when zero omission)",
    record: {
      ...baseArtifact,
      counts: { ...baseArtifact.counts, omitted_bytes: 0 },
      loss_reasons: ["truncated_budget"],
    },
    oracleExpectValid: true,
  },
];

const ajv = makeAjv();
const validators = new Map<string, ReturnType<Ajv2020["compile"]>>();
for (const name of ["parley_runner.artifact", "parley_runner.completed"]) {
  validators.set(name, ajv.compile(loadSchema(name)));
}

const results = probes.map((p) => {
  const validate = validators.get(p.schema)!;
  const schemaValid = validate(p.record) as boolean;
  let mismatch: string;
  if (schemaValid === p.oracleExpectValid) mismatch = "ALIGNED";
  else if (schemaValid && !p.oracleExpectValid) mismatch = "SCHEMA_ACCEPTS_CONTRACT_VIOLATION";
  else mismatch = "SCHEMA_REJECTS_VALID";
  return {
    probe: p.id,
    schema: p.schema,
    contract: p.contract,
    oracleExpectValid: p.oracleExpectValid,
    schemaValid,
    mismatch,
    errors: schemaValid ? [] : validate.errors,
  };
});

writeFileSync(OUT, `${JSON.stringify(results, null, 2)}\n`);
const violations = results.filter((r) => r.mismatch === "SCHEMA_ACCEPTS_CONTRACT_VIOLATION");
console.log(
  JSON.stringify({
    total: results.length,
    schemaAcceptsViolations: violations.length,
    violations: violations.map((v) => v.probe),
  }),
);