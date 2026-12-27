// The line vectors (conformance/lines/cases.jsonl, spec 1.5) are one file that every consumer runs.
// This checks the file against the spec's own rule, independently of the consumers, and then runs
// each consumer with PARLEY_VECTORS_REPORT set: every consumer must report every case exactly
// once, with the verdict the file gives it, unless the consumer pins the case by name as a gap
// of its own (and the reader and the writer pin none). A consumer that stops running a case, or
// stops asserting, no longer produces that report.
import { liftDefaultTimeout } from "./test-timeout";
import { describe, expect, test } from "bun:test";
import { existsSync, mkdtempSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Ajv2020 from "ajv/dist/2020.js";

liftDefaultTimeout();

interface Case { name: string; rule: string; line: string; valid: boolean; field?: string; value?: string; pair?: string }
const FILE = "conformance/lines/cases.jsonl";
const cases = readFileSync(FILE, "utf8").trimEnd().split("\n").map((l) => JSON.parse(l) as Case);
const MAX = 9007199254740991n;
const SPELLING = /^(0|-?[1-9][0-9]*)$/;

/** The text of an integer field of the `end` template (conformance/README.md), up to the member after it. */
function member(line: string, name: string): string {
  const next: Record<string, string> = { t: ',"seq":', seq: ',"run":', status: ',"receipt":' };
  const from = line.indexOf(`"${name}":`) + name.length + 3;
  return line.slice(from, line.indexOf(next[name]!, from));
}

describe("line vectors (spec 1.5)", () => {
  test("the file is well formed, covers each rule, and each case is a line the spec's rule judges the same way", () => {
    expect(new Set(cases.map((c) => c.name)).size).toBe(cases.length);
    expect([...new Set(cases.map((c) => c.rule))].sort()).toEqual(["1", "2", "3", "limits"]);
    for (const c of cases) {
      expect(Object.keys(c).every((k) => ["name", "rule", "line", "valid", "field", "value", "pair"].includes(k))).toBe(true);
      expect(c.valid ? "value" in c || c.field === undefined || c.rule !== "1" : !("value" in c)).toBe(true);
    }
    for (const c of cases.filter((x) => x.rule === "1")) {
      const text = member(c.line, c.field!);
      const [min, max] = c.field === "status" ? [0n, 255n] : c.field === "seq" && c.pair !== "unknown" ? [1n, MAX] : [0n, MAX];
      const ok = SPELLING.test(text) && BigInt(text) >= min && BigInt(text) <= max && (c.field !== "seq" || c.pair === "unknown" || BigInt(text) >= 1n);
      expect({ name: c.name, valid: ok }).toEqual({ name: c.name, valid: c.valid });
      if (c.valid) expect(c.value).toBe(BigInt(text).toString());
    }
    for (const c of cases.filter((x) => x.rule === "2" && x.valid)) expect(JSON.parse(c.line)).toBeDefined();
  });

  /** The only cases a consumer may report `n/a` for, declared here and nowhere else (conformance/README.md). */
  const notApplicable: Record<string, (c: Case) => boolean> = {
    typescript: () => false,
    rust: () => false,
  };

  const consumers: { name: string; pinsNone: boolean; run: (report: string) => { status: number | null; out: string } }[] = [
    { name: "typescript", pinsNone: true, run: (report) => {
      const r = spawnSync("bun", ["test", "packages/parley-vous/test/read/line-vectors.test.ts"], { encoding: "utf8", env: { ...process.env, PARLEY_VECTORS_REPORT: report } });
      return { status: r.status, out: r.stdout + r.stderr };
    } },
    { name: "rust", pinsNone: false, run: (report) => {
      const r = spawnSync("cargo", ["test", "-p", "parley-vous-core", "--test", "line_vectors"], { encoding: "utf8", env: { ...process.env, PARLEY_VECTORS_REPORT: report } });
      return { status: r.status, out: r.stdout + r.stderr };
    } },
  ];

  for (const consumer of consumers) {
    test(`${consumer.name} runs every case, once, and gives it the file's verdict unless it pins it`, () => {
      if (consumer.name === "rust" && spawnSync("cargo", ["--version"]).status !== 0) { console.warn("cargo is not installed: the Rust consumer was not run"); return; }
      const report = join(mkdtempSync(join(tmpdir(), "parley-vectors-")), `${consumer.name}.tsv`);
      const { status, out } = consumer.run(report);
      expect({ status, out: status === 0 ? "" : out.slice(-2000) }).toEqual({ status: 0, out: "" });
      expect(existsSync(report)).toBe(true);
      const rows = readFileSync(report, "utf8").trimEnd().split("\n").map((l) => l.split("\t") as [string, string, string, string]);
      expect(rows.every((r) => r[0] === consumer.name)).toBe(true);
      expect(rows.map((r) => r[1]).sort()).toEqual(cases.map((c) => c.name).sort());
      for (const [, name, verdict, pinned] of rows) {
        const c = cases.find((x) => x.name === name)!;
        // `n/a` is allowed exactly for the cases declared above, and required for them.
        expect({ name, na: verdict === "n/a" }).toEqual({ name, na: notApplicable[consumer.name]!(c) });
        if (verdict === "n/a") continue;
        if (pinned === "true") { expect(consumer.pinsNone).toBe(false); expect({ name, valid: c.valid }).toEqual({ name, valid: false }); continue; }
        expect({ name, verdict }).toEqual({ name, verdict: String(c.valid) });
      }
    }, 600000);
  }

  test("no active consumer declares n/a after legacy parley_emit.py retirement", () => {
    expect(cases.filter(notApplicable.typescript!)).toEqual([]);
    expect(cases.filter(notApplicable.rust!)).toEqual([]);
  });

  test("documented end template expansions parse and validate as end records", () => {
    const readme = readFileSync("conformance/README.md", "utf8");
    const template = readme.split("\n").find((l) => l.startsWith('{"event":"end",'));
    expect(template).toBeDefined();

    const ajv = new Ajv2020({ strict: true, allErrors: true });
    ajv.addFormat("parley-vous-absolute-path", (text: string) => text.startsWith("/"));
    const schema = JSON.parse(readFileSync("schemas/released/parley-vous.end/1.0.0.schema.json", "utf8")) as object;
    const validate = ajv.compile(schema);

    const base = template!.replace('"t":T', '"t":1').replace('"seq":Q', '"seq":4').replace('"status":S', '"status":0');
    for (const [label, extra] of [["empty-extra", ""], ["with-extra", ',"extra":1']] as const) {
      const line = base.replace("<extra>", extra);
      let parsed: unknown;
      expect(() => { parsed = JSON.parse(line); }).not.toThrow();
      const valid = validate(parsed);
      expect({ label, valid, errors: validate.errors ?? [] }).toEqual({ label, valid: true, errors: [] });
    }
  });
});
