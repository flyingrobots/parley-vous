// Follow-up probes after two faulty inputs in probe-runner-schemas.ts.
// Reads sealed worktree only.
import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { checkRecord } from "$TMPDIR/…";

const ROOT = "$TMPDIR/…";
const started = JSON.parse(readFileSync(resolve(ROOT, "runner/schemas/parley_runner.started.schema.json"), "utf8"));
const completed = JSON.parse(readFileSync(resolve(ROOT, "runner/schemas/parley_runner.completed.schema.json"), "utf8"));
const artifact = JSON.parse(readFileSync(resolve(ROOT, "runner/schemas/parley_runner.artifact.schema.json"), "utf8"));

function isSha256(text: string): boolean {
  return text.length === 64 && [...text].every((ch) => /[0-9a-f]/.test(ch));
}
const ajv = new Ajv2020({ strict: true, allErrors: true });
ajv.addFormat("parley-vous-sha256", isSha256);
ajv.addFormat("parley-vous-absolute-path", (t: string) => t.startsWith("/"));
ajv.addFormat("parley-vous-relative-path", (t: string) => t.length > 0 && !t.startsWith("/") && t.split("/").every((s) => s !== "" && s !== "." && s !== ".."));

const vStarted = ajv.compile(started);
const vCompleted = ajv.compile(completed);
const vArtifact = ajv.compile(artifact);

const startedFx = JSON.parse(readFileSync(resolve(ROOT, "runner/fixtures/started.positive.jsonl"), "utf8").split("\n")[0]!);
const completedFx = JSON.parse(readFileSync(resolve(ROOT, "runner/fixtures/completed.positive.jsonl"), "utf8").split("\n")[0]!);
const artifactFx = JSON.parse(readFileSync(resolve(ROOT, "runner/fixtures/artifact.positive.jsonl"), "utf8").split("\n")[0]!);

function clone<T>(v: T): T { return JSON.parse(JSON.stringify(v)); }

const head = clone(startedFx.record);
head.git.head_oid = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"; // 40 chars, not hex

const drain = clone(completedFx.record);
drain.interruption = { observed: false, drain_truncated: true };

const completeMismatch = clone(artifactFx.record);
completeMismatch.counts = {
  observed_bytes: 512,
  sanitized_bytes: 999,
  retained_bytes: 520,
  omitted_bytes: 0,
  complete: true,
};

const out = {
  head_oid_40_nonhex: {
    length: head.git.head_oid.length,
    ajv: vStarted(head),
    errors: vStarted.errors,
    checkRecord: checkRecord(head, started),
  },
  unobserved_drain_truncated: {
    ajv: vCompleted(drain),
    errors: vCompleted.errors,
    checkRecord: checkRecord(drain, completed),
  },
  complete_sanitized_mismatch_on_full_fixture: {
    ajv: vArtifact(completeMismatch),
    checkRecord: checkRecord(completeMismatch, artifact),
  },
};
console.log(JSON.stringify(out, null, 2));
