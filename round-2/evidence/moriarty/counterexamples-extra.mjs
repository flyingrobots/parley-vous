import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../tree");
const doc = JSON.parse(
  readFileSync(resolve(ROOT, "runner/schemas/parley_runner.artifact.schema.json"), "utf8"),
);

function isSha256(text) {
  if (text.length !== 64) return false;
  for (let i = 0; i < text.length; i++) {
    const c = text.charCodeAt(i);
    if (!((c >= 0x30 && c <= 0x39) || (c >= 0x61 && c <= 0x66))) return false;
  }
  return true;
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
ajv.addFormat("parley-vous-relative-path", isRelativePath);
const validate = ajv.compile(doc);

const base = {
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

const cases = [
  {
    id: "sanitized-sum-omitted-zero",
    counts: { observed_bytes: 100, sanitized_bytes: 100, retained_bytes: 60, omitted_bytes: 0 },
  },
  {
    id: "artifact-bytes-mismatch",
    counts: { observed_bytes: 100, sanitized_bytes: 100, retained_bytes: 100, omitted_bytes: 0 },
    artifact: { path: "stdout.log", sha256: "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff", bytes: 1 },
    retained_ranges: [{ start: 0, end: 100 }],
  },
];

const out = [];
for (const c of cases) {
  const record = {
    ...base,
    ...c,
    counts: c.counts,
    artifact: c.artifact ?? base.artifact,
    retained_ranges: c.retained_ranges ?? base.retained_ranges,
  };
  const ok = validate(record);
  out.push({ id: c.id, valid: ok, errors: validate.errors?.slice(0, 3) ?? [] });
}
console.log(JSON.stringify(out, null, 2));
process.exit(out.some((r) => r.valid) ? 1 : 0);