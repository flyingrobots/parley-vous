// Moriarty counterexample probe — validates attack hypotheses against runner schemas.
import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../tree");

function isSha256(text) {
  if (text.length !== 64) return false;
  for (let i = 0; i < text.length; i++) {
    const c = text.charCodeAt(i);
    if (!((c >= 0x30 && c <= 0x39) || (c >= 0x61 && c <= 0x66))) return false;
  }
  return true;
}

function isCode(text) {
  const segments = text.split(".");
  if (segments.length < 2) return false;
  for (const seg of segments) {
    if (seg.length === 0) return false;
    for (let i = 0; i < seg.length; i++) {
      const c = seg.charCodeAt(i);
      if (!((c >= 0x61 && c <= 0x7a) || (c >= 0x30 && c <= 0x39) || c === 0x5f)) return false;
    }
  }
  return true;
}

function isStartupCode(text) {
  return isCode(text) && text.split(".")[0] === "startup";
}

function isSemver(text) {
  const segments = text.split(".");
  if (segments.length !== 3) return false;
  for (const seg of segments) {
    if (seg.length === 0) return false;
    if (seg.length > 1 && seg[0] === "0") return false;
    for (let i = 0; i < seg.length; i++) {
      const c = seg.charCodeAt(i);
      if (c < 0x30 || c > 0x39) return false;
    }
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

function isJsonPointer(text) {
  if (text.length === 0) return true;
  if (!text.startsWith("/")) return false;
  for (let i = 0; i < text.length; i++) {
    if (text[i] === "~") {
      const next = text[i + 1];
      if (next !== "0" && next !== "1") return false;
      i++;
    }
  }
  return true;
}

const formats = {
  "parley-vous-sha256": isSha256,
  "parley-vous-code": isCode,
  "parley-vous-startup-code": isStartupCode,
  "parley-vous-semver": isSemver,
  "parley-vous-absolute-path": isAbsolutePath,
  "parley-vous-relative-path": isRelativePath,
  "json-pointer": isJsonPointer,
};

function loadSchema(name) {
  const path = resolve(ROOT, `runner/schemas/${name}.schema.json`);
  return JSON.parse(readFileSync(path, "utf8"));
}

function makeAjv() {
  const ajv = new Ajv2020({ strict: true, allErrors: true });
  for (const [n, fn] of Object.entries(formats)) ajv.addFormat(n, fn);
  return ajv;
}

const ajv = makeAjv();
const artifact = ajv.compile(loadSchema("parley_runner.artifact"));
const completed = ajv.compile(loadSchema("parley_runner.completed"));
const started = ajv.compile(loadSchema("parley_runner.started"));

const schemaStamp = { _schema: { id: "parley_runner.artifact", version: "1.0.0" } };
const completedStamp = { _schema: { id: "parley_runner.completed", version: "1.0.0" } };

const probes = [
  {
    id: "counter-sanitized-sum",
    schema: "artifact",
    expectPass: false,
    oracle: "RFC §5: sanitized_bytes = retained_bytes + omitted_bytes for fully processed stream",
    record: {
      event: "runner.artifact",
      t: 1,
      seq: 3,
      run: "01MA6E00000000000000000099",
      stream: "stdout",
      mode: "pipes",
      disposition: "retained",
      storage: "artifact_file",
      filter: { heuristics: "enabled", declared_secrets_applied: true, replacements: 0 },
      counts: {
        observed_bytes: 100,
        sanitized_bytes: 100,
        retained_bytes: 60,
        omitted_bytes: 30,
      },
      retained_ranges: [{ start: 0, end: 60 }],
      artifact: {
        path: "stdout.log",
        sha256: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        bytes: 60,
      },
      ...schemaStamp,
    },
  },
  {
    id: "counter-gap-vs-counts-mismatch",
    schema: "artifact",
    expectPass: false,
    oracle: "gap.omitted_bytes should match counts.omitted_bytes",
    record: {
      event: "runner.artifact",
      t: 1,
      seq: 3,
      run: "01MA6E00000000000000000098",
      stream: "stdout",
      mode: "pipes",
      disposition: "retained",
      storage: "artifact_file",
      filter: { heuristics: "enabled", declared_secrets_applied: true, replacements: 0 },
      counts: {
        observed_bytes: 16777217,
        sanitized_bytes: 16777217,
        retained_bytes: 16777216,
        omitted_bytes: 1,
      },
      retained_ranges: [
        { start: 0, end: 4194304 },
        { start: 4194305, end: 16777217 },
      ],
      gap: { start: 4194304, end: 4194305, omitted_bytes: 99 },
      loss_reasons: ["truncated_budget"],
      artifact: {
        path: "stdout.log",
        sha256: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
        bytes: 16777216,
      },
      ...schemaStamp,
    },
  },
  {
    id: "counter-rfc-20mib-wrong-ranges",
    schema: "artifact",
    expectPass: false,
    oracle: "RFC §5 worked example: 20 MiB sanitized → ranges [0,4MiB) and [8MiB,20MiB)",
    record: {
      event: "runner.artifact",
      t: 1,
      seq: 3,
      run: "01MA6E00000000000000000097",
      stream: "stdout",
      mode: "pipes",
      disposition: "retained",
      storage: "artifact_file",
      filter: { heuristics: "enabled", declared_secrets_applied: true, replacements: 0 },
      counts: {
        observed_bytes: 20971520,
        sanitized_bytes: 20971520,
        retained_bytes: 16777216,
        omitted_bytes: 4194304,
      },
      retained_ranges: [
        { start: 0, end: 4194304 },
        { start: 4194304, end: 20971520 },
      ],
      gap: { start: 4194304, end: 8388608, omitted_bytes: 4194304 },
      loss_reasons: ["truncated_budget"],
      artifact: {
        path: "stdout.log",
        sha256: "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
        bytes: 16777216,
      },
      ...schemaStamp,
    },
  },
  {
    id: "counter-fictional-exit127-normal-shape",
    schema: "completed",
    expectPass: false,
    oracle: "RFC §7: launch failure must not produce fictional child exit on completed",
    record: {
      event: "runner.completed",
      t: 1,
      seq: 5,
      run: "01MA6E00000000000000000096",
      duration_ms: 1,
      termination: { kind: "exit_code", code: 127 },
      ...completedStamp,
    },
  },
  {
    id: "counter-unobserved-interrupt-drain-truncated",
    schema: "completed",
    expectPass: false,
    oracle: "RFC §4: unobserved interruption should not carry positive interrupt evidence",
    record: {
      event: "runner.completed",
      t: 1,
      seq: 5,
      run: "01MA6E00000000000000000095",
      duration_ms: 50,
      termination: { kind: "exit_code", code: 0 },
      interruption: { observed: false, drain_truncated: true },
      ...completedStamp,
    },
  },
  {
    id: "counter-forbidden-exit-code-field-open",
    schema: "started",
    expectPass: false,
    oracle: "started must not carry exit_code",
    record: {
      event: "runner.started",
      t: 1,
      seq: 2,
      run: "01MA6E00000000000000000094",
      request: { executable: { state: "literal", value: "true" }, args: [] },
      cwd: "/workspace/demo",
      project: {
        key: "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd",
        scope: "reduced",
      },
      capture_policy: {
        mode: "pipes",
        stdout: "on_failure",
        stderr: "on_failure",
        max_bytes: 16777216,
        heuristics: "enabled",
      },
      exit_code: 0,
      _schema: { id: "parley_runner.started", version: "1.0.0" },
    },
  },
  {
    id: "counter-raw-bytes-typosquat",
    schema: "artifact",
    expectPass: false,
    oracle: "raw stream bytes must not appear inline in JSON records",
    record: {
      event: "runner.artifact",
      t: 1,
      seq: 3,
      run: "01MA6E00000000000000000093",
      stream: "stdout",
      mode: "pipes",
      disposition: "retained",
      storage: "artifact_file",
      filter: { heuristics: "enabled", declared_secrets_applied: true, replacements: 0 },
      counts: { observed_bytes: 5, sanitized_bytes: 5, retained_bytes: 5, omitted_bytes: 0 },
      retained_ranges: [{ start: 0, end: 5 }],
      artifact: {
        path: "stdout.log",
        sha256: "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee",
        bytes: 5,
      },
      payload_base64: "aGVsbG8=",
      ...schemaStamp,
    },
  },
];

const results = [];
for (const p of probes) {
  const validate = p.schema === "artifact" ? artifact : p.schema === "completed" ? completed : started;
  const ok = validate(p.record);
  const surprise = ok !== p.expectPass;
  results.push({
    id: p.id,
    schema: p.schema,
    oracle: p.oracle,
    expectedValid: p.expectPass,
    actualValid: ok,
    surprise,
    errors: ok ? [] : validate.errors?.slice(0, 5),
  });
}

console.log(JSON.stringify({ results }, null, 2));
process.exit(results.some((r) => r.surprise) ? 1 : 0);