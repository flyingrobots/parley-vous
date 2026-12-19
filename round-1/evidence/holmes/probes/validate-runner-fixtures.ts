// Validate complete parley_runner.* records in the #630 fixtures against runner/schemas.
// Incomplete truncated.jsonl tail is recorded separately and is not treated as a schema instance.
import Ajv2020 from "ajv/dist/2020.js";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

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

const ajv = new Ajv2020({ strict: true, allErrors: true });
ajv.addFormat("parley-vous-sha256", isSha256);
ajv.addFormat("parley-vous-absolute-path", isAbsolutePath);
ajv.addFormat("parley-vous-relative-path", isRelativePath);

const schemas = {
  "parley_runner.started": JSON.parse(readFileSync(resolve(ROOT, "runner/schemas/parley_runner.started.schema.json"), "utf8")),
  "parley_runner.artifact": JSON.parse(readFileSync(resolve(ROOT, "runner/schemas/parley_runner.artifact.schema.json"), "utf8")),
  "parley_runner.completed": JSON.parse(readFileSync(resolve(ROOT, "runner/schemas/parley_runner.completed.schema.json"), "utf8")),
} as const;
const validators = {
  "parley_runner.started": ajv.compile(schemas["parley_runner.started"]),
  "parley_runner.artifact": ajv.compile(schemas["parley_runner.artifact"]),
  "parley_runner.completed": ajv.compile(schemas["parley_runner.completed"]),
};

const files = ["golden.jsonl", "history.jsonl", "mixed.jsonl", "conflict.jsonl", "truncated.jsonl"];
let failures = 0;
for (const name of files) {
  const path = resolve(ROOT, "runner/fixtures/explicit-project", name);
  const bytes = readFileSync(path);
  const sha = createHash("sha256").update(bytes).digest("hex");
  const text = bytes.toString("utf8");
  const endsWithNewline = bytes.length > 0 && bytes[bytes.length - 1] === 0x0a;
  const rawLines = text.split("\n");
  console.log(`FILE ${name} sha256=${sha} bytes=${bytes.length} endswith_newline=${endsWithNewline}`);
  rawLines.forEach((line, idx) => {
    if (line.length === 0) return;
    const last = idx === rawLines.length - 1;
    if (name === "truncated.jsonl" && last && !endsWithNewline) {
      console.log(`  LINE ${idx + 1} UNTERMINATED_FRAGMENT bytes=${Buffer.byteLength(line)} parseable=${(() => { try { JSON.parse(line); return true; } catch { return false; } })()}`);
      return;
    }
    const rec = JSON.parse(line) as { _schema?: { id?: string } };
    const id = rec._schema?.id ?? "";
    if (!id.startsWith("parley_runner.")) {
      console.log(`  LINE ${idx + 1} protocol_or_other id=${id}`);
      return;
    }
    const validate = validators[id as keyof typeof validators];
    if (!validate) {
      failures++;
      console.log(`  LINE ${idx + 1} UNKNOWN_RUNNER_SCHEMA ${id}`);
      return;
    }
    const ok = validate(rec);
    if (!ok) {
      failures++;
      console.log(`  LINE ${idx + 1} INVALID ${id} ${JSON.stringify(validate.errors)}`);
    } else {
      console.log(`  LINE ${idx + 1} VALID ${id}`);
    }
  });
}
console.log(`FAILURES ${failures}`);
process.exit(failures === 0 ? 0 : 1);
