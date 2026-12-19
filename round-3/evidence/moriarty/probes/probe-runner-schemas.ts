// Moriarty probe for bs-2026-12-18-pr-658-r1.
// Independent Ajv 2020-12 + spec §4.7 format oracles against runner schemas.
// Reads the disposable clone; writes JSON Lines to stdout only.

import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { checkRecord, schemaSubsetGap } from "./tree/packages/parley-vous/src/write/check.ts";

const ROOT = resolve(import.meta.dir, "tree");

function isSha256(text: string): boolean {
  return text.length === 64 && /^[0-9a-f]+$/.test(text);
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
  return text.split("/").every((seg) => seg !== "" && seg !== "." && seg !== "..");
}

function makeAjv(): Ajv2020 {
  const ajv = new Ajv2020({ strict: true, allErrors: true });
  ajv.addFormat("parley-vous-sha256", isSha256);
  ajv.addFormat("parley-vous-absolute-path", isAbsolutePath);
  ajv.addFormat("parley-vous-relative-path", isRelativePath);
  ajv.addFormat("parley-vous-code", () => true);
  ajv.addFormat("parley-vous-startup-code", () => true);
  ajv.addFormat("parley-vous-semver", () => true);
  ajv.addFormat("json-pointer", () => true);
  return ajv;
}

function load(path: string): Record<string, unknown> {
  return JSON.parse(readFileSync(resolve(ROOT, path), "utf8")) as Record<string, unknown>;
}

const started = load("runner/schemas/parley_runner.started.schema.json");
const artifact = load("runner/schemas/parley_runner.artifact.schema.json");
const completed = load("runner/schemas/parley_runner.completed.schema.json");

const ajv = makeAjv();
const vStarted = ajv.compile(started);
const vArtifact = ajv.compile(artifact);
const vCompleted = ajv.compile(completed);

type Rec = Record<string, unknown>;

function startedBase(over: Rec = {}): Rec {
  return {
    event: "runner.started",
    t: 1766091600000,
    seq: 2,
    run: "01MA6E00000000000000000001",
    request: { executable: { state: "literal", value: "cargo" }, args: [] },
    cwd: "/workspace/demo",
    project: {
      key: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
      scope: "git_common_dir",
    },
    capture_policy: {
      mode: "pipes",
      stdout: "on_failure",
      stderr: "on_failure",
      max_bytes: 16777216,
      heuristics: "enabled",
    },
    _schema: { id: "parley_runner.started", version: "1.0.0" },
    ...over,
  };
}

function artifactRetained(over: Rec = {}): Rec {
  return {
    event: "runner.artifact",
    t: 1766091601000,
    seq: 3,
    run: "01MA6E00000000000000000001",
    stream: "stdout",
    mode: "pipes",
    disposition: "retained",
    storage: "artifact_file",
    filter: { heuristics: "enabled", declared_secrets_applied: true, replacements: 0, complete: true },
    counts: {
      observed_bytes: 64,
      sanitized_bytes: 64,
      retained_bytes: 64,
      omitted_bytes: 0,
      complete: true,
    },
    retained_ranges: [{ start: 0, end: 64 }],
    artifact: {
      path: "stdout.log",
      sha256: "1111111111111111111111111111111111111111111111111111111111111111",
      bytes: 64,
    },
    _schema: { id: "parley_runner.artifact", version: "1.0.0" },
    ...over,
  };
}

function completedBase(over: Rec = {}): Rec {
  return {
    event: "runner.completed",
    t: 1766091602000,
    seq: 5,
    run: "01MA6E00000000000000000001",
    duration_ms: 10,
    termination: { kind: "exit_code", code: 0 },
    _schema: { id: "parley_runner.completed", version: "1.0.0" },
    ...over,
  };
}

interface Case {
  id: string;
  schema: "started" | "artifact" | "completed";
  expectAjv: boolean;
  note: string;
  record: Rec;
}

const cases: Case[] = [
  {
    id: "ctrl-started-minimal",
    schema: "started",
    expectAjv: true,
    note: "control: omitted git probes outside a repository",
    record: startedBase(),
  },
  {
    id: "ctrl-artifact-retained",
    schema: "artifact",
    expectAjv: true,
    note: "control: retained artifact with digest",
    record: artifactRetained(),
  },
  {
    id: "ctrl-completed-exit-0",
    schema: "completed",
    expectAjv: true,
    note: "control: completed exit 0",
    record: completedBase(),
  },
  {
    id: "neg-started-exit-code",
    schema: "started",
    expectAjv: false,
    note: "started must not carry child exit_code",
    record: startedBase({ exit_code: 0 }),
  },
  {
    id: "neg-unknown-link",
    schema: "started",
    expectAjv: false,
    note: "unknown link relation",
    record: startedBase({
      links: [{ relation: "spawned_by", target_run: "x", declared_by: "runner" }],
    }),
  },
  {
    id: "neg-relative-cwd",
    schema: "started",
    expectAjv: false,
    note: "cwd must be absolute",
    record: startedBase({ cwd: "relative/workdir" }),
  },
  {
    id: "neg-retained-missing-sha",
    schema: "artifact",
    expectAjv: false,
    note: "retained artifact omitting sha256",
    record: artifactRetained({
      artifact: { path: "stdout.log", bytes: 64 },
    }),
  },
  {
    id: "neg-dotdot-path",
    schema: "artifact",
    expectAjv: false,
    note: "parent traversal artifact path",
    record: artifactRetained({
      artifact: {
        path: "../escape.log",
        sha256: "1111111111111111111111111111111111111111111111111111111111111111",
        bytes: 64,
      },
    }),
  },
  {
    id: "neg-absolute-path",
    schema: "artifact",
    expectAjv: false,
    note: "absolute artifact path",
    record: artifactRetained({
      artifact: {
        path: "$TMPDIR/…",
        sha256: "1111111111111111111111111111111111111111111111111111111111111111",
        bytes: 64,
      },
    }),
  },
  {
    id: "neg-omitted-without-loss",
    schema: "artifact",
    expectAjv: false,
    note: "omitted_bytes > 0 without loss_reasons",
    record: artifactRetained({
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
      gap: { start: 4194304, end: 4194305, omitted_bytes: 1 },
      artifact: {
        path: "stdout.log",
        sha256: "1111111111111111111111111111111111111111111111111111111111111111",
        bytes: 16777216,
      },
    }),
  },
  {
    id: "neg-launch-kind",
    schema: "completed",
    expectAjv: false,
    note: "launch_failed kind claiming a child exit code",
    record: completedBase({ termination: { kind: "launch_failed", code: 127 } }),
  },
  {
    id: "neg-unobserved-signals",
    schema: "completed",
    expectAjv: false,
    note: "unobserved interrupt listing signals_received",
    record: completedBase({
      interruption: { observed: false, signals_received: ["SIGINT"] },
    }),
  },
  {
    id: "pos-open-extra-top-level",
    schema: "started",
    expectAjv: true,
    note: "spec §4.5 open schema except _schema",
    record: startedBase({ future_extension: { note: "ignore" } }),
  },
  {
    id: "neg-schema-extra",
    schema: "started",
    expectAjv: false,
    note: "_schema closed",
    record: startedBase({ _schema: { id: "parley_runner.started", version: "1.0.0", extra: true } }),
  },
  // Attacks: RFC arithmetic / gap / consistency the schema may or may not enforce
  {
    id: "atk-truncated-without-gap",
    schema: "artifact",
    expectAjv: false,
    note: "RFC 0002 §5: 16 MiB + 1 byte must store a 1-byte gap; omitted_bytes=1 and loss_reasons present but gap omitted",
    record: artifactRetained({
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
      loss_reasons: ["truncated_budget"],
      artifact: {
        path: "stdout.log",
        sha256: "1111111111111111111111111111111111111111111111111111111111111111",
        bytes: 16777216,
      },
    }),
  },
  {
    id: "atk-count-equation-broken",
    schema: "artifact",
    expectAjv: false,
    note: "RFC 0002 §5: fully processed stream requires sanitized_bytes = retained_bytes + omitted_bytes",
    record: artifactRetained({
      counts: {
        observed_bytes: 100,
        sanitized_bytes: 1,
        retained_bytes: 100,
        omitted_bytes: 100,
        complete: true,
      },
      retained_ranges: [{ start: 0, end: 100 }],
      artifact: {
        path: "stdout.log",
        sha256: "1111111111111111111111111111111111111111111111111111111111111111",
        bytes: 100,
      },
      loss_reasons: ["truncated_budget"],
    }),
  },
  {
    id: "atk-artifact-bytes-mismatch",
    schema: "artifact",
    expectAjv: false,
    note: "artifact.bytes should equal retained_bytes of the hashed retained content",
    record: artifactRetained({
      artifact: {
        path: "stdout.log",
        sha256: "1111111111111111111111111111111111111111111111111111111111111111",
        bytes: 1,
      },
    }),
  },
  {
    id: "atk-range-sum-mismatch",
    schema: "artifact",
    expectAjv: false,
    note: "retained range length should equal retained_bytes",
    record: artifactRetained({
      retained_ranges: [{ start: 0, end: 1 }],
    }),
  },
  {
    id: "atk-raw-payload-open-field",
    schema: "artifact",
    expectAjv: true,
    note: "spec §4.5 open schemas must accept unknown fields; RFC 0002 §7 raw-byte exclusion is only name-based for sidecar/raw_bytes",
    record: artifactRetained({ payload: "hello-raw-bytes" }),
  },
  {
    id: "atk-unlabeled-launch-exit-127",
    schema: "completed",
    expectAjv: true,
    note: "a real child may exit 127; schema cannot tell launch failure from child 127 without a self-declared launch field",
    record: completedBase({ termination: { kind: "exit_code", code: 127 } }),
  },
  {
    id: "atk-unobserved-drain-truncated",
    schema: "completed",
    expectAjv: true,
    note: "drain_truncated is not constrained when interruption.observed is false; drain may be independent of interrupt",
    record: completedBase({
      interruption: { observed: false, drain_truncated: true },
    }),
  },
  {
    id: "atk-handled-interrupt-as-signal-death",
    schema: "completed",
    expectAjv: false,
    note: "child_handled true with fatal signal termination is contradictory",
    record: completedBase({
      termination: { kind: "signal", signal: "SIGINT", signal_number: 2, core_dumped: false },
      interruption: {
        observed: true,
        signals_received: ["SIGINT"],
        forwarded: true,
        child_handled: true,
      },
    }),
  },
  {
    id: "atk-nonhex-head-oid",
    schema: "started",
    expectAjv: true,
    note: "git.head_oid is length-bounded but not hex-constrained; RFC does not name a format",
    record: startedBase({
      git: { probe_method: "git_cli", head_oid: "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz" },
    }),
  },
  {
    id: "atk-checkrecord-dotdot-path",
    schema: "artifact",
    expectAjv: false,
    note: "Ajv rejects .. path; checkRecord currently stubs parley-vous formats as true",
    record: artifactRetained({
      artifact: {
        path: "../escape.log",
        sha256: "1111111111111111111111111111111111111111111111111111111111111111",
        bytes: 64,
      },
    }),
  },
  {
    id: "atk-sidecar-open-bytes-field",
    schema: "artifact",
    expectAjv: true,
    note: "open schema accepts extra bytes_b64; named sidecar/raw_bytes remain forbidden",
    record: artifactRetained({ bytes_b64: "aGVsbG8=" }),
  },
  {
    id: "atk-discarded-nonzero-retained",
    schema: "artifact",
    expectAjv: false,
    note: "docs: discarded requires retained_bytes 0",
    record: {
      event: "runner.artifact",
      t: 1,
      seq: 3,
      run: "r",
      stream: "stdout",
      mode: "pipes",
      disposition: "discarded",
      storage: "none",
      filter: { heuristics: "enabled", declared_secrets_applied: true, replacements: 0 },
      counts: { retained_bytes: 8, omitted_bytes: 0 },
      loss_reasons: ["policy_discard"],
      _schema: { id: "parley_runner.artifact", version: "1.0.0" },
    },
  },
  {
    id: "atk-gap-without-truncated-reason",
    schema: "artifact",
    expectAjv: true,
    note: "gap present with a non-truncation loss reason; schema requires some loss_reasons, not truncated_budget specifically",
    record: artifactRetained({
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
      gap: { start: 4194304, end: 4194305, omitted_bytes: 1 },
      loss_reasons: ["policy_discard"],
      artifact: {
        path: "stdout.log",
        sha256: "1111111111111111111111111111111111111111111111111111111111111111",
        bytes: 16777216,
      },
    }),
  },
];

const validators = { started: vStarted, artifact: vArtifact, completed: vCompleted };
const schemas = { started, artifact, completed };

let mismatches = 0;
for (const c of cases) {
  const validate = validators[c.schema];
  const schema = schemas[c.schema];
  const ajvOk = Boolean(validate(c.record));
  const core = checkRecord(c.record, schema);
  const row = {
    id: c.id,
    expectAjv: c.expectAjv,
    ajvOk,
    ajvErrors: ajvOk ? [] : validate.errors,
    checkRecordOk: core.ok,
    checkRecord: core,
    subsetGap: schemaSubsetGap(schema),
    note: c.note,
    matchedExpectation: ajvOk === c.expectAjv,
  };
  if (!row.matchedExpectation) mismatches++;
  console.log(JSON.stringify(row));
}
console.log(JSON.stringify({ summary: true, cases: cases.length, mismatches }));
process.exit(0);
