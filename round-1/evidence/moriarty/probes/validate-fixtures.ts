// Validate explicit-project fixture lines against runner and protocol schemas.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import Ajv2020 from "$TMPDIR/…";

const FIXTURES = "$TMPDIR/…";
const SCHEMAS = {
  "parley_runner.started": "$TMPDIR/…",
  "parley_runner.artifact": "$TMPDIR/…",
  "parley_runner.completed": "$TMPDIR/…",
  "parley-vous.receipt.head": "$TMPDIR/…",
  "parley-vous.warning": "$TMPDIR/…",
  "parley-vous.error": "$TMPDIR/…",
  "parley-vous.end": "$TMPDIR/…",
} as const;

const ajv = new Ajv2020({ allErrors: true, strict: false, validateFormats: false });
const validators = Object.fromEntries(
  Object.entries(SCHEMAS).map(([id, path]) => [id, ajv.compile(JSON.parse(readFileSync(path, "utf8")))]),
);

function linesOf(name: string): { n: number; text: string; unterminated: boolean }[] {
  const raw = readFileSync(join(FIXTURES, name));
  const text = raw.toString("utf8");
  const parts = text.split("\n");
  const out: { n: number; text: string; unterminated: boolean }[] = [];
  for (let i = 0; i < parts.length; i++) {
    const part = parts[i]!;
    if (part.length === 0 && i === parts.length - 1) continue;
    const unterminated = i === parts.length - 1 && !text.endsWith("\n");
    out.push({ n: i + 1, text: part, unterminated });
  }
  return out;
}

const files = ["golden.jsonl", "mixed.jsonl", "history.jsonl", "truncated.jsonl", "conflict.jsonl"];
const report: Record<string, unknown> = {};
for (const file of files) {
  report[file] = linesOf(file).map((line) => {
    if (line.unterminated) {
      return { line: line.n, unterminated: true, parseable: (() => { try { JSON.parse(line.text); return true; } catch { return false; } })(), text: line.text };
    }
    const value = JSON.parse(line.text) as { _schema?: { id?: string } };
    const id = value._schema?.id ?? "";
    const validate = validators[id as keyof typeof validators];
    if (!validate) return { line: line.n, id, schema: "none" };
    const ok = validate(value);
    return { line: line.n, id, ok, errors: ok ? [] : validate.errors };
  });
}
console.log(JSON.stringify(report, null, 2));
