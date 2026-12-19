// Front-office replay of additional schema-shape combinations at the sealed head.
// Inspired after freeze by later reading of the prior case; each combination is re-executed here.
import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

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
  counts: { observed_bytes: 60, sanitized_bytes: 60, retained_bytes: 60, omitted_bytes: 0 },
  artifact: {
    path: "stdout.log",
    sha256: "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
    bytes: 60,
  },
  _schema: { id: "parley_runner.artifact", version: "1.0.0" },
};

const startedBase = JSON.parse(
  readFileSync(resolve(ROOT, "runner/fixtures/started.positive.jsonl"), "utf8").split("\n")[0],
).record;

const cases = [
  {
    id: "inverted-retained-range",
    validate: artifact,
    record: { ...artifactBase, retained_ranges: [{ start: 60, end: 0 }] },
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
    record: { ...artifactBase, mode: "inherit" },
  },
];

const results = cases.map((c) => {
  const valid = c.validate(c.record);
  return { id: c.id, valid, errors: valid ? [] : (c.validate.errors ?? []).slice(0, 3) };
});

console.log(JSON.stringify({ results }, null, 2));
