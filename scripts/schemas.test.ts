// Invariants every schema under schemas/ must hold, independent of any example.
// These are the spec's own rules (§1.3, §4.5) stated as tests, so a future schema cannot drift.
import { describe, expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import addFormats from "ajv-formats";
import { readFileSync } from "node:fs";
import { check } from "./check-examples.ts";
import { changelogEntries, names as named, snapshotPath } from "./release-check.ts";

import { schemaFiles, loadSchemas, sameJsonValue } from "./check-examples.ts";
import { readSchemaText } from "./json-value.ts";
import { mkdtempSync, mkdirSync, writeFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { PARLEY_VOUS_FORMATS } from "./lib/check.ts";

// Drafts at the top level and released snapshots under released/<id>/<version>.schema.json (spec §4.6).
const relativeSchemaPath = (p: string) => p.replaceAll("\\", "/").replace(/^schemas\//, "");
const paths = schemaFiles("schemas");
const files = paths.map(relativeSchemaPath);
const load = (f: string) => JSON.parse(readFileSync(`schemas/${relativeSchemaPath(f)}`, "utf8"));
// The id a file's location promises: the basename for a draft, the parent directory for a snapshot.
const idOf = (f: string) => {
  const rel = relativeSchemaPath(f);
  return rel.startsWith("released/") ? rel.split("/")[1] ?? "" : rel.replace(/\.schema\.json$/, "");
};
const versionOf = (f: string) => {
  const rel = relativeSchemaPath(f);
  return rel.startsWith("released/") ? (rel.split("/")[2] ?? "").replace(/\.schema\.json$/, "") : null;
};

function walk(node: unknown, path: string, visit: (n: Record<string, unknown>, p: string) => void) {
  if (node && typeof node === "object" && !Array.isArray(node)) {
    visit(node as Record<string, unknown>, path);
    for (const [k, v] of Object.entries(node)) walk(v, `${path}/${k}`, visit);
  }
}

describe("schemas/", () => {
  test("there is at least one schema", () => expect(files.length).toBeGreaterThan(0));

  test("normalizes slash- and backslash-separated draft and released schema paths consistently", () => {
    const draftSlash = "schemas/parley-vous.error.schema.json";
    const draftBackslash = "schemas\\parley-vous.error.schema.json";
    const releasedSlash = "schemas/released/parley-vous.error/1.0.0.schema.json";
    const releasedBackslash = "schemas\\released\\parley-vous.error\\1.0.0.schema.json";

    expect(relativeSchemaPath(draftBackslash)).toBe(relativeSchemaPath(draftSlash));
    expect(relativeSchemaPath(draftBackslash)).toBe("parley-vous.error.schema.json");
    expect(idOf(relativeSchemaPath(draftBackslash))).toBe(idOf(relativeSchemaPath(draftSlash)));
    expect(idOf(draftBackslash)).toBe("parley-vous.error");
    expect(versionOf(relativeSchemaPath(draftBackslash))).toBe(versionOf(relativeSchemaPath(draftSlash)));
    expect(versionOf(draftBackslash)).toBeNull();

    expect(relativeSchemaPath(releasedBackslash)).toBe(relativeSchemaPath(releasedSlash));
    expect(relativeSchemaPath(releasedBackslash)).toBe("released/parley-vous.error/1.0.0.schema.json");
    expect(idOf(relativeSchemaPath(releasedBackslash))).toBe(idOf(relativeSchemaPath(releasedSlash)));
    expect(idOf(releasedBackslash)).toBe("parley-vous.error");
    expect(idOf("released\\parley-vous.error\\1.0.0.schema.json")).toBe("parley-vous.error");
    expect(versionOf(relativeSchemaPath(releasedBackslash))).toBe(versionOf(relativeSchemaPath(releasedSlash)));
    expect(versionOf(releasedBackslash)).toBe("1.0.0");
    expect(versionOf("released\\parley-vous.error\\1.0.0.schema.json")).toBe("1.0.0");
  });

  for (const f of files) {
    const s = load(f);
    const id = idOf(f);
    const isPayload = s.$id === undefined && !f.startsWith("released/");
    const m = /\/schemas\/([^/]+)\/(\d+)\.(\d+)\.(\d+)$/.exec(String(s.$id));

    test(`${f}: compiles under strict ajv and meta-validates`, () => {
      const ajv = new Ajv2020({ strict: true, allErrors: true });
      addFormats(ajv);
      for (const name of PARLEY_VOUS_FORMATS) ajv.addFormat(name, true);
      expect(ajv.validateSchema(s)).toBe(true);
      expect(() => ajv.compile(s)).not.toThrow();
    });

    if (isPayload) continue;

    test(`${f}: $id names its own location and a SemVer version`, () => {
      expect(m).not.toBeNull();
      expect(m![1]).toBe(id);
      const v = versionOf(f);
      if (v) expect(`${m![2]}.${m![3]}.${m![4]}`).toBe(v);
    });

    test(`${f}: envelope fields are required (§1.3)`, () => {
      for (const k of ["event", "t", "seq", "run", "_schema"]) expect(s.required).toContain(k);
    });

    test(`${f}: _schema pins id and the exact version by const (§4.5)`, () => {
      const sch = s.properties._schema;
      expect(sch.additionalProperties).toBe(false);
      expect(sch.properties.id.const).toBe(id);
      expect(sch.properties.version.const).toBe(`${m![2]}.${m![3]}.${m![4]}`);
    });

    test(`${f}: open everywhere except _schema and producer (§4.5)`, () => {
      walk(s, "", (n, p) => {
        if (n.additionalProperties === false) expect(["/properties/_schema", "/properties/producer"]).toContain(p);
      });
    });

    test(`${f}: t is a non-negative integer and identities are non-empty (§1.3, §2.1)`, () => {
      expect(s.properties.t.minimum).toBe(0);
      for (const k of ["run", "tool", "v", "inv", "session"]) if (s.properties[k]) expect(s.properties[k].minLength).toBe(1);
    });

    test(`${f}: seq is const 0 only for the bootstrap and startup-failure lines, otherwise minimum 1 (§1.3)`, () => {
      const seq = s.properties.seq;
      if (s.properties.event?.const === "run" || s.properties.event?.const === "startup.failed") expect(seq.const).toBe(0);
      else {
        expect(seq.const).toBeUndefined();
        expect(seq.minimum).toBeGreaterThanOrEqual(1);
      }
    });
  }

  test("the receipt head names its tool and version (§5)", () => {
    const s = load("parley-vous.receipt.head.schema.json");
    expect(s.required).toContain("tool");
    expect(s.required).toContain("v");
  });

  test("the error code is a dotted identifier and the problem is non-empty (§6)", () => {
    const s = load("parley-vous.error.schema.json");
    expect(s.properties.code.format).toBe("parley-vous-code");
    expect(s.properties.code.pattern).toBeUndefined();
    expect(s.properties.problem.minLength).toBe(1);
  });

  describe("constraints reject what the spec forbids", () => {
    const ajv = new Ajv2020({ strict: true, allErrors: true });
    addFormats(ajv);
    // The six parley-vous-* formats are the core's to decide (spec §4.7); here they only have to be known.
    for (const name of PARLEY_VOUS_FORMATS) ajv.addFormat(name, true);
    const validate = (f: string) => ajv.compile(load(f));
    const error = validate("parley-vous.error.schema.json");
    const head = validate("parley-vous.receipt.head.schema.json");
    const boot = validate("parley-vous.run.bootstrap.schema.json");
    const producer = { tool: "x", v: "1", hostname: "h" };
    const okError = { event: "error", t: 1, seq: 4, run: "r", producer, code: "a.b", problem: "p", _schema: { id: "parley-vous.error", version: "1.0.0" } };
    const okHead = { event: "receipt.head", t: 1, seq: 1, run: "r", producer, tool: "x", v: "1", inv: "i", argv: [], resolved: {}, inputs: [], _schema: { id: "parley-vous.receipt.head", version: "1.0.0" } };
    const okBoot = { event: "run", t: 1, seq: 0, run: "r", producer, tool: "x", v: "1", inv: "i", paths: { receipt: "/p/r.jsonl" }, _schema: { id: "parley-vous.run.bootstrap", version: "1.0.0" } };

    test("baselines validate", () => {
      expect(error(okError)).toBe(true);
      expect(head(okHead)).toBe(true);
      expect(boot(okBoot)).toBe(true);
    });
    test("negative t", () => expect(error({ ...okError, t: -5 })).toBe(false));
    test("empty problem", () => expect(error({ ...okError, problem: "" })).toBe(false));
    test("empty identities", () => {
      expect(boot({ ...okBoot, tool: "" })).toBe(false);
      expect(boot({ ...okBoot, v: "" })).toBe(false);
      expect(boot({ ...okBoot, run: "" })).toBe(false);
      expect(boot({ ...okBoot, inv: "" })).toBe(false);
      expect(head({ ...okHead, v: "" })).toBe(false);
      expect(head({ ...okHead, inv: "" })).toBe(false);
      expect(head({ ...okHead, t: -1 })).toBe(false);
      expect(boot({ ...okBoot, t: -1 })).toBe(false);
      expect(boot({ ...okBoot, session: "" })).toBe(false);
      expect(head({ ...okHead, session: "" })).toBe(false);
    });
    test("another version of the same id does not validate against this schema", () => {
      expect(error({ ...okError, _schema: { id: "parley-vous.error", version: "1.1.0" } })).toBe(false);
      expect(error({ ...okError, _schema: { id: "parley-vous.error", version: "2.0.0" } })).toBe(false);
    });
    test("unknown fields are still accepted at the exact version", () => expect(error({ ...okError, extra: 1 })).toBe(true));
    test("receipt head without tool or v", () => {
      const { tool, ...noTool } = okHead;
      const { v, ...noV } = okHead;
      expect(head(noTool)).toBe(false);
      expect(head(noV)).toBe(false);
    });
    test("inv is optional in v0.2 and inputs may lack a digest", () => {
      const { inv, ...noInv } = okHead;
      expect(head(noInv)).toBe(true);
      const { inv: _b, ...bootNoInv } = okBoot;
      expect(boot(bootNoInv)).toBe(true);
      expect(head({ ...okHead, inputs: [{ path: "vendor/", role: "tree", error: "input.unreadable" }] })).toBe(true);
      expect(head({ ...okHead, inputs: [{ role: "tree" }] })).toBe(false);
    });
    test("each new schema's own constraints reject what the spec forbids", () => {
      const end = validate("parley-vous.end.schema.json"), side = validate("parley-vous.sidecar.schema.json"), start = validate("parley-vous.startup.failed.schema.json"), warn = validate("parley-vous.warning.schema.json"), red = validate("parley-vous.redaction.schema.json");
      const okEnd = { event: "end", t: 1, seq: 9, run: "r", producer, status: 0, receipt: "/w/r.jsonl", redacted: false, _schema: { id: "parley-vous.end", version: "1.0.1" } };
      expect(end(okEnd)).toBe(true);
      for (const status of [-1, 256, 3, "0"]) expect(end({ ...okEnd, status })).toBe(false);
      const { redacted: _r, ...noRedacted } = okEnd; expect(end(noRedacted)).toBe(false);
      const { receipt: _p, ...noReceipt } = okEnd; expect(end(noReceipt)).toBe(false);
      const okSide = { event: "sidecar", t: 1, seq: 8, run: "r", producer, source: 7, path: "r/7.json", bytes: 10, sha256: "a".repeat(64), _schema: { id: "parley-vous.sidecar", version: "1.0.0" } };
      expect(side(okSide)).toBe(true);
      expect(side({ ...okSide, source: 0 })).toBe(false);
      expect(side({ ...okSide, bytes: -1 })).toBe(false);
      const okStart = { event: "startup.failed", t: 1, seq: 0, run: "r", producer, tool: "x", v: "1", code: "startup.receipt_unwritable", problem: "p", _schema: { id: "parley-vous.startup.failed", version: "1.0.0" } };
      expect(start(okStart)).toBe(true);
      const okWarn = { event: "warning", t: 1, seq: 3, run: "r", producer, code: "a.b", problem: "p", _schema: { id: "parley-vous.warning", version: "1.0.0" } };
      expect(warn(okWarn)).toBe(true);
      expect(warn({ ...okWarn, problem: "" })).toBe(false);
      const okRed = { event: "redaction", t: 1, seq: 6, run: "r", producer, in: 4, at: "/detail/url", _schema: { id: "parley-vous.redaction", version: "1.0.1" } };
      expect(red(okRed)).toBe(true);
      expect(red({ ...okRed, in: 0 })).toBe(false);
      expect(red({ ...okRed, at: "token" })).toBe(false);
      expect(head({ ...okHead, dry_run: "yes" })).toBe(false);
      expect(boot({ ...okBoot, dry_run: "yes" })).toBe(false);
      expect(head({ ...okHead, redacted: { argv: [], env: [] } })).toBe(false);
      expect(head({ ...okHead, redacted: { sources: ["netrc"] } })).toBe(true);
      expect(head({ ...okHead, inputs: [{ path: "x", sha256: "a".repeat(64), error: "input.unreadable" }] })).toBe(false);
      expect(head({ ...okHead, redacted: { sources: [""] } })).toBe(false);
      const inputs = validate("parley-vous.receipt.inputs.schema.json");
      const okInputs = { event: "receipt.inputs", t: 1, seq: 5, run: "r", producer, inputs: [{ path: "x", sha256: "a".repeat(64) }], _schema: { id: "parley-vous.receipt.inputs", version: "1.0.0" } };
      expect(inputs(okInputs)).toBe(true);
      expect(inputs({ ...okInputs, inputs: [{ path: "x", sha256: "a".repeat(64), error: "input.unreadable" }] })).toBe(false);
    });
    test("the query record carries asker, view and budget, and the view is a closed set (§9)", () => {
      const query = validate("parley-vous.query.schema.json");
      const okQuery = {
        event: "query", t: 1, seq: 1, run: "r", producer,
        asker: { tool: "claude-code", cwd: "/w", task: "owner/repo#1" },
        authority: { source: "named", policy: { id: "local-user", version: "1.0.0" } },
        view: "what-failed",
        budget: { records: 20 },
        window: { axis: "writer_t", from: 0, to: 2 },
        _schema: { id: "parley-vous.query", version: "2.0.0" },
      };
      expect(query(okQuery)).toBe(true);
      for (const k of ["asker", "view", "budget", "window"]) {
        const { [k]: _dropped, ...without } = okQuery as Record<string, unknown>;
        expect(query(without)).toBe(false);
      }
      expect(query({ ...okQuery, view: "what-i-feel-like" })).toBe(false);
      expect(query({ ...okQuery, view: "" })).toBe(false);
      expect(query({ ...okQuery, asker: { tool: "" } })).toBe(false);
      expect(query({ ...okQuery, asker: {} })).toBe(false);
      expect(query({ ...okQuery, asker: "claude-code" })).toBe(false);
      expect(query({ ...okQuery, budget: {} })).toBe(false);
      expect(query({ ...okQuery, budget: { records: 0 } })).toBe(false);
      expect(query({ ...okQuery, budget: { records: 1.5 } })).toBe(false);
      expect(query({ ...okQuery, budget: 20 })).toBe(false);
      expect(query({ ...okQuery, budget: { records: 20, bytes: 0 } })).toBe(false);
      expect(query({ ...okQuery, budget: { records: 20, bytes: 4096, ms: 250 } })).toBe(true);
      expect(query({ ...okQuery, window: { axis: "writer_t", from: 0 } })).toBe(false);
      expect(query({ ...okQuery, window: { axis: "writer_t", from: -1, to: 2 } })).toBe(false);
      expect(query({ ...okQuery, note: "" })).toBe(false);
      expect(query({ ...okQuery, session: "" })).toBe(false);
    });
    test("a drill-down query names the records it opens by (run, seq), at least one (flyingrobots/parley#51)", () => {
      // The case above compiled this schema on the shared validator; take that one rather than
      // registering its $id a second time.
      const query = ajv.getSchema(String(load("parley-vous.query.schema.json").$id)) ?? validate("parley-vous.query.schema.json");
      const okOpen = {
        event: "query", t: 1, seq: 1, run: "r", producer,
        asker: { tool: "claude-code" },
        authority: { source: "named", policy: { id: "local-user", version: "1.0.0" } },
        view: "what-failed",
        budget: { records: 2 },
        window: { axis: "writer_t", from: 0, to: 2 },
        records: [{ run: "a", seq: 0 }, { run: "b", seq: 7 }],
        _schema: { id: "parley-vous.query", version: "2.0.0" },
      };
      expect(query(okOpen)).toBe(true);
      expect(query({ ...okOpen, records: [] })).toBe(false);
      expect(query({ ...okOpen, records: [{ run: "a" }] })).toBe(false);
      expect(query({ ...okOpen, records: [{ run: "", seq: 1 }] })).toBe(false);
      expect(query({ ...okOpen, records: [{ run: "a", seq: -1 }] })).toBe(false);
      expect(query({ ...okOpen, records: [{ run: "a", seq: 1.5 }] })).toBe(false);
      expect(query({ ...okOpen, records: { run: "a", seq: 1 } })).toBe(false);
    });
    test("a lens names its query, its budget, its loss bound and its records (§9)", () => {
      const lens = validate("parley-vous.lens.schema.json");
      const okLens = {
        event: "lens", t: 1, seq: 2, run: "r", producer,
        query: { run: "r", seq: 1 },
        asker: { tool: "claude-code" },
        authority: { policy: { id: "local-user", version: "1.0.0" }, disclosure: "authorized_scope", narrowing: "none" },
        evidence: { identity: "unidentified", stable: "unknown", sources: [{ key: "repository", kind: "receipts", location: "repository" }] },
        coverage: { scope: "window", basis: "listing", inventory: "established", examined: "whole" },
        validation: { unvalidated: 0 },
        view: "what-failed",
        budget: { records: 20 },
        window: { axis: "writer_t", from: 0, to: 2 },
        loss: { bound: "count_only", by: [{ kind: "budget", unit: "record", quantity: "exact", count: 184 }], excluded: 184 },
        records: [{ run: "q", seq: 4 }],
        _schema: { id: "parley-vous.lens", version: "2.0.0" },
      };
      expect(lens(okLens)).toBe(true);
      for (const k of ["query", "asker", "view", "budget", "window", "loss", "records"]) {
        const { [k]: _dropped, ...without } = okLens as Record<string, unknown>;
        expect(lens(without)).toBe(false);
      }
      expect(lens({ ...okLens, view: "what-i-feel-like" })).toBe(false);
      expect(lens({ ...okLens, budget: {} })).toBe(false);
      expect(lens({ ...okLens, query: { run: "r" } })).toBe(false);
      expect(lens({ ...okLens, query: { run: "r", seq: 0 } })).toBe(false);
      expect(lens({ ...okLens, loss: { bound: "count_only", by: [{ kind: "budget", unit: "record", quantity: "exact", count: 184 }] } })).toBe(false);
      expect(lens({ ...okLens, loss: { by: [{ kind: "budget", unit: "record", quantity: "exact", count: 1 }], excluded: 1 } })).toBe(false);
      expect(lens({ ...okLens, loss: { bound: "measured", by: [{ kind: "budget", unit: "record", quantity: "exact", count: 1 }], excluded: 1 } })).toBe(false);
      expect(lens({ ...okLens, loss: { bound: "count_only", by: [{ kind: "budget", unit: "record", quantity: "exact", count: 1 }], excluded: -1 } })).toBe(false);
      // A lossless view is the identity on its window: nothing excluded, and it must say 0.
      expect(lens({ ...okLens, view: "everything", loss: { bound: "none_in_scope", by: [], excluded: 0 } })).toBe(true);
      expect(lens({ ...okLens, view: "everything", loss: { bound: "none_in_scope", by: [], excluded: 1 } })).toBe(false);
      // The way back to the records is (run, seq) pairs; seq 0 is the bootstrap line.
      expect(lens({ ...okLens, records: [] })).toBe(true);
      expect(lens({ ...okLens, records: [{ run: "q", seq: 0 }] })).toBe(true);
      expect(lens({ ...okLens, records: [{ run: "", seq: 4 }] })).toBe(false);
      expect(lens({ ...okLens, records: [{ seq: 4 }] })).toBe(false);
      expect(lens({ ...okLens, records: [{ run: "q", seq: -1 }] })).toBe(false);
      expect(lens({ ...okLens, records: [{ run: "q" }] })).toBe(false);
      expect(lens({ ...okLens, records: "q/4" })).toBe(false);
      // Each entry may carry a summary of the record it names (flyingrobots/parley#77): the
      // record's event and t, and on an error or warning its code (flyingrobots/parley#83). Each
      // is optional, because a record with no usable event or t is named without one.
      const entry = { run: "q", seq: 4, event: "error", t: 1, code: "git.diff_failed" };
      expect(lens({ ...okLens, records: [entry] })).toBe(true);
      expect(lens({ ...okLens, records: [{ ...entry, event: "" }] })).toBe(false);
      expect(lens({ ...okLens, records: [{ ...entry, event: 7 }] })).toBe(false);
      expect(lens({ ...okLens, records: [{ ...entry, t: -1 }] })).toBe(false);
      expect(lens({ ...okLens, records: [{ ...entry, t: 1.5 }] })).toBe(false);
      expect(lens({ ...okLens, records: [{ ...entry, t: null }] })).toBe(false);
      const { t: _t, event: _e, code: _c, ...bare } = entry;
      expect(lens({ ...okLens, records: [bare] })).toBe(true);
      // Each run the entries name is stated once in runs (flyingrobots/parley#83). In 2.0.0,
      // each run states `reported` and `assessment`; a dropped field is named from the droppable
      // set; the head statement has one value.
      const section = {
        run: "q",
        tool: "footprint",
        v: "0.2.0",
        argv: ["footprint", "HEAD~1..HEAD"],
        inv: "abc",
        reported: { terminal: "end", code: 1, source: { run: "q", seq: 2 } },
        assessment: { status: "failed" },
      };
      expect(lens({ ...okLens, runs: [section] })).toBe(true);
      expect(lens({ ...okLens, runs: [{ run: "q", reported: { terminal: "none_in_window" }, assessment: { status: "not_assessed" } }] })).toBe(true);
      expect(lens({ ...okLens, runs: [{ run: "" }] })).toBe(false);
      expect(lens({ ...okLens, runs: [{ tool: "t" }] })).toBe(false);
      expect(lens({ ...okLens, runs: [{ ...section, reported: { terminal: "unknown" } }] })).toBe(false);
      expect(lens({ ...okLens, runs: [{ ...section, argv: ["t", 7] }] })).toBe(false);
      expect(lens({ ...okLens, runs: [{ ...section, inv: "" }] })).toBe(false);
      expect(lens({ ...okLens, runs: [{ ...section, assessment: { status: "not_established", reason: "terminal_unusable" } }] })).toBe(true);
      expect(lens({ ...okLens, runs: [{ ...section, assessment: { status: "not_established" } }] })).toBe(false);
      expect(lens({ ...okLens, runs: [{ run: "q", reported: { terminal: "none_in_window" }, assessment: { status: "not_assessed" }, head: "not_in_window" }] })).toBe(true);
      expect(lens({ ...okLens, runs: [{ run: "q", reported: { terminal: "none_in_window" }, assessment: { status: "not_assessed" }, head: "in_window" }] })).toBe(false);
      expect(lens({ ...okLens, runs: [{ ...section, dropped: ["argv", "inv"] }] })).toBe(true);
      expect(lens({ ...okLens, runs: [{ ...section, dropped: [] }] })).toBe(false);
      // Five droppable fields since flyingrobots/parley#90, so a sixth name must repeat one.
      expect(lens({ ...okLens, runs: [{ ...section, dropped: ["resolved", "argv", "inv", "v", "tool"] }] })).toBe(true);
      expect(lens({ ...okLens, runs: [{ ...section, dropped: ["resolved", "argv", "inv", "v", "tool", "argv"] }] })).toBe(false);
      // A section may carry the head's resolved, an object of the tool's own shape (flyingrobots/parley#90).
      expect(lens({ ...okLens, runs: [{ ...section, resolved: { command: "footprint", base_commit: "fb09508" } }] })).toBe(true);
      expect(lens({ ...okLens, runs: [{ ...section, resolved: "HEAD~1..HEAD" }] })).toBe(false);
      expect(lens({ ...okLens, runs: [{ ...section, resolved: ["HEAD~1", "HEAD"] }] })).toBe(false);
      expect(lens({ ...okLens, runs: [{ ...section, dropped: ["run"] }] })).toBe(false);
    });
    test("a page with has_more needs a cursor; the last page does not (§7.2)", () => {
      const page = validate("parley-vous.page.schema.json");
      const okPage = { event: "page", t: 1, seq: 7, run: "r", producer, has_more: false, _schema: { id: "parley-vous.page", version: "1.0.0" } };
      expect(page(okPage)).toBe(true);
      expect(page({ ...okPage, has_more: true })).toBe(false);
      expect(page({ ...okPage, has_more: true, cursor: "abc" })).toBe(true);
    });
    test("redacted marker shape", () => {
      expect(head({ ...okHead, redacted: { argv: [5], resolved: ["/token"], env: ["GITHUB_TOKEN"] } })).toBe(true);
      expect(head({ ...okHead, redacted: { argv: [-1] } })).toBe(false);
      expect(head({ ...okHead, redacted: { argv: ["5"] } })).toBe(false);
      expect(head({ ...okHead, redacted: { resolved: [""] } })).toBe(false);
      expect(head({ ...okHead, redacted: { env: [""] } })).toBe(false);
      expect(head({ ...okHead, redacted: {} })).toBe(false);
      expect(head({ ...okHead, redacted: { resolved: ["token"] } })).toBe(false);
      expect(head({ ...okHead, redacted: { resolved: ["/auth/token"], inputs: [0] } })).toBe(true);
      expect(head({ ...okHead, redacted: "argv" })).toBe(false);
      expect(head({ ...okHead, redacted: { inputs: ["0"] } })).toBe(false);
      expect(head({ ...okHead, redacted: { inputs: [-1] } })).toBe(false);
    });
  });

  // The one-time reinvention as Parley-vous (docs/workflows/release-review, flyingrobots/parley-vous#213):
  // the snapshots released under the old `parley.*` ids are deleted, and no snapshot under the old
  // prefix comes back. Every released snapshot is one of the protocol's.
  test("schemas/released/ holds no parley.* snapshot (flyingrobots/parley-vous#213)", () => {
    expect(files.filter((f) => f.startsWith("released/") && !idOf(f).startsWith("parley-vous."))).toEqual([]);
  });

  test("no two schema files claim the same (id, version) pair with different JSON values (§4.5)", () => {
    expect(() => loadSchemas("schemas")).not.toThrow();
  });

  test("the loader resolves a released snapshot by its exact pair and rejects a collision", () => {
    const dir = mkdtempSync(join(tmpdir(), "parley-schemas-"));
    const draft = load("parley-vous.error.schema.json");
    writeFileSync(join(dir, "parley-vous.error.schema.json"), JSON.stringify(draft));
    mkdirSync(join(dir, "released", "parley-vous.error"), { recursive: true });
    const snap = structuredClone(draft);
    snap.$id = "https://flyingrobots.dev/parley-vous/schemas/parley-vous.error/0.9.0";
    snap.properties._schema.properties.version.const = "0.9.0";
    writeFileSync(join(dir, "released", "parley-vous.error", "0.9.0.schema.json"), JSON.stringify(snap));
    expect([...loadSchemas(dir).byKey.keys()].sort()).toEqual(["parley-vous.error@0.9.0", "parley-vous.error@1.0.0"]);
    const changed = structuredClone(draft);
    changed.description = `${changed.description} (changed)`;
    writeFileSync(join(dir, "released", "parley-vous.error", "1.0.0.schema.json"), JSON.stringify(changed));
    expect(() => loadSchemas(dir)).toThrow(/parley-vous.error@1.0.0/);
    rmSync(dir, { recursive: true, force: true });
  });

  // REL-1 (flyingrobots/parley#85): a released version is immutable (§4.5). A top-level file may
  // carry a released pair only with the snapshot's JSON value; any other change needs a version.
  test("a top-level file may carry a released pair with the snapshot's exact bytes", () => {
    const dir = mkdtempSync(join(tmpdir(), "parley-schemas-"));
    const text = readFileSync("schemas/parley-vous.error.schema.json", "utf8");
    writeFileSync(join(dir, "parley-vous.error.schema.json"), text);
    mkdirSync(join(dir, "released", "parley-vous.error"), { recursive: true });
    writeFileSync(join(dir, "released", "parley-vous.error", "1.0.0.schema.json"), text);
    expect([...loadSchemas(dir).byKey.keys()]).toEqual(["parley-vous.error@1.0.0"]);
    rmSync(dir, { recursive: true, force: true });
  });

  // Rule (A) (spec §4.5, flyingrobots/parley-vous#116): a top-level file holds a released version
  // when it parses to the snapshot's JSON value. Member order, whitespace and string escapes are
  // serialisation, not value; array order and every member's value are the definition.
  test("REL-1e: a top-level file that re-serialises a released pair is that released version", () => {
    const dir = mkdtempSync(join(tmpdir(), "parley-schemas-"));
    const text = readFileSync("schemas/parley-vous.error.schema.json", "utf8");
    mkdirSync(join(dir, "released", "parley-vous.error"), { recursive: true });
    writeFileSync(join(dir, "released", "parley-vous.error", "1.0.0.schema.json"), text);
    // Every object's members reversed, four-space indentation, and one letter as a \u escape.
    const reverse = (v: unknown): unknown =>
      Array.isArray(v) ? v.map(reverse) : v && typeof v === "object" ? Object.fromEntries(Object.entries(v).reverse().map(([k, x]) => [k, reverse(x)])) : v;
    const reserialised = JSON.stringify(reverse(JSON.parse(text)), null, 4).replace('"object"', '"\\u006fbject"');
    // The oracle that the two are one value, independent of the loader: bun's deep equality.
    expect(reserialised).not.toBe(text);
    expect(JSON.parse(reserialised)).toEqual(JSON.parse(text));
    writeFileSync(join(dir, "parley-vous.error.schema.json"), reserialised);
    expect([...loadSchemas(dir).byKey.keys()]).toEqual(["parley-vous.error@1.0.0"]);
    rmSync(dir, { recursive: true, force: true });
  });

  const changes: [string, (s: Record<string, unknown>) => void][] = [
    ["a description changed", (s) => { s.description = `${String(s.description)} (changed)`; }],
    ["the order of required changed", (s) => { s.required = [...(s.required as unknown[])].reverse(); }],
    ["a member added", (s) => { s.$comment = "added"; }],
    ["a const retyped", (s) => { (s.properties as { _schema: { properties: { version: { const: unknown } } } })._schema.properties.version.const = 1; }],
    ["a member removed", (s) => { if (!("description" in s)) throw new Error("setup: the schema has no description to remove"); delete s.description; }],
    ["the last item of required removed", (s) => { const r = s.required as unknown[]; if (r.length < 2) throw new Error("setup: required is too short to truncate"); s.required = r.slice(0, -1); }],
    ["a string changed only in case", (s) => { const d = String(s.description), u = d.toUpperCase(); if (u === d) throw new Error("setup: the description has no lower-case letter"); s.description = u; }],
  ];
  test.each(changes)("REL-1b: a top-level file that changes a released pair's value is refused: %s", (_name, change) => {
    const dir = mkdtempSync(join(tmpdir(), "parley-schemas-"));
    const text = readFileSync("schemas/parley-vous.error.schema.json", "utf8");
    mkdirSync(join(dir, "released", "parley-vous.error"), { recursive: true });
    writeFileSync(join(dir, "released", "parley-vous.error", "1.0.0.schema.json"), text);
    const changed = JSON.parse(text) as Record<string, unknown>;
    change(changed);
    writeFileSync(join(dir, "parley-vous.error.schema.json"), JSON.stringify(changed, null, 2));
    expect(() => loadSchemas(dir)).toThrow(/parley-vous.error@1.0.0.*immutable/);
    rmSync(dir, { recursive: true, force: true });
  });

  // Rule (A) reads a number as the value its text states, not the double a parser rounds it to.
  // Each case puts a top-level `maximum` before the schema's own members, as text, so the number
  // is written exactly as given. Oracle: each token's decimal value, decided by hand.
  const bounded = (text: string, n: string) => text.replace(/^\{/, `{\n  "maximum": ${n},`);
  /** A schemas directory holding `current` at the top level and, when given, `snapshot` as its released 1.0.0. */
  function schemasDir(current: string, snapshot?: string): string {
    const dir = mkdtempSync(join(tmpdir(), "parley-schemas-"));
    if (snapshot !== undefined) {
      mkdirSync(join(dir, "released", "parley-vous.error"), { recursive: true });
      writeFileSync(join(dir, "released", "parley-vous.error", "1.0.0.schema.json"), snapshot);
    }
    writeFileSync(join(dir, "parley-vous.error.schema.json"), current);
    return dir;
  }
  const errorText = () => readFileSync("schemas/parley-vous.error.schema.json", "utf8");

  const numberChanges: [string, string, string][] = [
    ["2^53 to 2^53+1, which share a double", "9007199254740992", "9007199254740993"],
    ["2^64-1 to 2^64, which share a double", "18446744073709551615", "18446744073709551616"],
    ["1e400 to 2e400, which overflow a double alike", "1e400", "2e400"],
    ["1 to the string \"1\"", "1", '"1"'],
  ];
  test.each(numberChanges)("REL-1b: a top-level file that changes a released pair's value is refused: %s", (_name, was, now) => {
    const dir = schemasDir(bounded(errorText(), now), bounded(errorText(), was));
    expect(() => loadSchemas(dir)).toThrow(/parley-vous.error@1.0.0.*immutable/);
    rmSync(dir, { recursive: true, force: true });
  });

  const numberSpellings: [string, string, string][] = [
    ["1 as 1.0", "1", "1.0"],
    ["1 as 1e0", "1", "1e0"],
    ["0 as -0", "0", "-0"],
    ["2^53+1 as 9007199254740993.0", "9007199254740993", "9007199254740993.0"],
  ];
  test.each(numberSpellings)("REL-1e: a top-level file that spells a released pair's number another way is that released version: %s", (_name, was, now) => {
    const dir = schemasDir(bounded(errorText(), now), bounded(errorText(), was));
    expect([...loadSchemas(dir).byKey.keys()]).toEqual(["parley-vous.error@1.0.0"]);
    rmSync(dir, { recursive: true, force: true });
  });

  // REL-1f: a schema text that states no single value is refused before any comparison, released
  // or not: a number the repository cannot hold exactly (conformance/numbers), or a member name
  // repeated in one object (RFC 8259 §4 leaves its meaning to the parser).
  const unreadable: [string, string][] = [
    ["a decimal no double states", "0.10000000000000001"],
    ["a decimal that underflows", "1e-400"],
  ];
  test.each(unreadable)("REL-1f: a schema holding a number the repository cannot hold is refused: %s", (_name, n) => {
    const dir = schemasDir(bounded(errorText(), n));
    expect(() => loadSchemas(dir)).toThrow(n);
    rmSync(dir, { recursive: true, force: true });
  });

  test("REL-1f: a top-level file that repeats a member name is refused, though its last value is the snapshot's", () => {
    const text = errorText();
    const repeated = text.replace('"description"', '"description": "evil",\n  "description"');
    expect(repeated).not.toBe(text);
    // What JSON.parse makes of it, keeping the last value: the snapshot's value exactly.
    expect(JSON.parse(repeated)).toEqual(JSON.parse(text));
    const dir = schemasDir(repeated, text);
    expect(() => loadSchemas(dir)).toThrow(/\/description/);
    rmSync(dir, { recursive: true, force: true });
  });

  test("every schema under schemas/ states one exact value: no number it cannot hold, no repeated member name", () => {
    const refused = paths.map((p) => [p, readSchemaText(readFileSync(p, "utf8"))] as const).filter(([, r]) => !r.ok).map(([p, r]) => `${p}: ${r.ok ? "" : r.problem}`);
    expect(refused).toEqual([]);
    expect(paths.length).toBeGreaterThan(0);
  });

  // How the changelog names a schema version is shared with the release-eligibility checker
  // (scripts/release-check.ts), so the two cannot come to read a release differently.
  const { unreleased, dated } = changelogEntries(readFileSync("CHANGELOG.md", "utf8"));

  test("every top-level schema is a released version's JSON value or is a draft under Unreleased", () => {
    for (const f of files.filter((x) => !x.startsWith("released/") && load(x).$id !== undefined)) {
      const id = idOf(f), version = String(load(f)._schema?.version ?? load(f).properties._schema.properties.version.const);
      const snap = snapshotPath(id, version);
      let snapText: string | undefined;
      try { snapText = readFileSync(snap, "utf8"); } catch { snapText = undefined; }
      // Rule (A) (spec §4.5): equal as JSON values, numbers read exactly, so a re-serialised file
      // is the version. A text that states no single value is the invariant above's failure.
      const exact = (t: string) => { const r = readSchemaText(t); return r.ok ? r.value : r.partial; };
      if (snapText !== undefined) expect(sameJsonValue(exact(readFileSync(`schemas/${f}`, "utf8")), exact(snapText)), `${f} claims ${id} ${version}, which is released, and is not its snapshot's JSON value`).toBe(true);
      else expect(named(unreleased, id, version), `${id} ${version} has no snapshot, so it is a draft and must be named under Unreleased`).toBe(true);
    }
  });

  test("every released snapshot is named by a dated release entry", () => {
    const snaps = files.filter((x) => x.startsWith("released/"));
    for (const f of snaps) {
      const id = idOf(f), version = versionOf(f)!;
      expect(named(dated, id, version), `${id} ${version} is snapshotted but no dated entry in CHANGELOG.md names it`).toBe(true);
      expect(named(unreleased, id, version), `${id} ${version} is released and cannot be named under Unreleased`).toBe(false);
    }
  });

  test("every schema is exercised by a validated example in the repository", () => {
    const ok = new Set(
      check(["README.md", "spec", "docs"], "schemas")
        .filter((v) => v.event === "example.ok")
        .map((v) => (v as { schema: string }).schema),
    );
    // Every file under the protocol's prefix, every top-level file among them, needs one.
    const protocol = files.filter((f) => idOf(f).startsWith("parley-vous."));
    expect(protocol.filter((f) => !f.startsWith("released/")).length).toBe(21);
    for (const f of protocol) expect([f, ok.has(idOf(f))]).toEqual([f, true]);
  });
});
