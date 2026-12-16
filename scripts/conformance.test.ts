// The conformance corpus of RFC 0001's section 8: its layout, its index and its runner
// (flyingrobots/parley-vous#558, task T2). The owners below are copied from the task plan's Table 2c
// and the sets from its Table 3 (`docs/rfc/0001-task-plan.md`), not from the index, so an index
// row that names the wrong owner or set fails here.
import { describe, expect, spyOn, test } from "bun:test";
import * as reader from "../packages/parley-vous/src/read/index.ts";
import Ajv2020 from "ajv/dist/2020.js";
import { chmodSync, copyFileSync, cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  ARTIFACTS,
  DEFERRED,
  OUTPUT_SCHEMA,
  loadIndex,
  run,
  stamp,
  validateIndex,
  type Adapters,
  type IndexRow,
  type Line,
} from "./conformance.ts";

const ROOT = "conformance/og";
const CASES = Array.from({ length: 64 }, (_, i) => `OG-${String(i + 1).padStart(2, "0")}`);
const rows = loadIndex(join(ROOT, "index.jsonl"));
const row = (id: string): IndexRow => {
  const found = rows.find((r) => r.case === id);
  if (!found) throw new Error(`no row for ${id}`);
  return found;
};
const portion = (id: string, name: string) => {
  const found = row(id).portions?.find((p) => p.name === name);
  if (!found) throw new Error(`${id} has no portion ${name}`);
  return found;
};
const of = <E extends Line["event"]>(lines: Line[], event: E) =>
  lines.filter((l): l is Extract<Line, { event: E }> => l.event === event);

// Table 3: the cases marked (c), and OG-54, which is in no row (it gates adopting a generated
// encoder after the release, not the freeze).
const CAPABILITY = ["OG-07", "OG-22", "OG-26", "OG-27", "OG-34", "OG-39", "OG-40", "OG-41", "OG-42", "OG-43", "OG-52", "OG-54"];

// The owner of each gate case: Table 2c where it names one, otherwise the one task whose evidence
// line names the case. The issues are the task issues filed on 2026-12-10.
const OWNERS: Record<string, string> = {
  "OG-01": "T7a", "OG-02": "T7a", "OG-03": "T6", "OG-04": "T8d", "OG-05": "T10b", "OG-06": "T8a1",
  "OG-08": "T8a1", "OG-09": "T4a", "OG-10": "T11c", "OG-11": "T11d", "OG-12": "T6", "OG-13": "T8c3",
  "OG-14": "T15a", "OG-15": "T8c1", "OG-16": "T5a", "OG-17": "T7a", "OG-18": "T10b", "OG-19": "T8a1",
  "OG-20": "T8a1", "OG-21": "T8a1", "OG-23": "T8b2", "OG-24": "T15a", "OG-25": "T15a", "OG-28": "T18",
  "OG-29": "T11d", "OG-30": "T12", "OG-31": "T8a2", "OG-32": "T9", "OG-33": "T10b", "OG-35": "T8a1",
  "OG-36": "T8c1", "OG-37": "T8c3", "OG-38": "T8b2", "OG-44": "T8b2", "OG-45": "T15a", "OG-46": "T4c",
  "OG-47": "T10a", "OG-48": "T11e", "OG-49": "T16", "OG-50": "T10b", "OG-51": "T8b2", "OG-53": "T11c",
  "OG-55": "T7b", "OG-56": "T11d", "OG-57": "T5a", "OG-58": "T4b", "OG-59": "T8c1", "OG-60": "T8a2",
  "OG-61": "T8c4", "OG-62": "T11c", "OG-63": "T8c1", "OG-64": "T11a",
};
const ISSUES: Record<string, number> = {
  T2: 558, T15a: 561, T4a: 564, T4b: 565, T4c: 566, T5a: 567, T6: 569, T10a: 570, T10b: 571,
  T7a: 572, T7b: 573, T11a: 574, T11c: 576, T11d: 577, T11e: 578, T8b1: 580, T8b2: 581, T8a1: 582,
  T8a2: 583, T8c1: 584, T8d: 586, T18: 587, T8c3: 588, T8c4: 589, T8c2: 590, T12: 591, T9: 592, T16: 595,
};

/** A row that passes `validateIndex` alone, for the negative cases. */
function gateRow(id: string, over: Partial<IndexRow> = {}): IndexRow {
  return {
    case: id, set: "gate", rows: ["F1"], owner: "T8a1", issue: "flyingrobots/parley-vous#582",
    path: `${ROOT}/${id}`, ...over,
  } as IndexRow;
}

function deferredRow(id: string): IndexRow {
  return {
    case: id, set: "capability", rows: ["F4"], owner: DEFERRED, path: `${ROOT}/${id}`,
    deferral: { reason: "needs a policy that excludes evidence", activation: "before such a policy is advertised" },
  } as IndexRow;
}

/** A scratch corpus: one directory per row, and the given fixtures. */
function scratchCorpus(index: IndexRow[], fixtures: Record<string, object> = {}): string {
  const root = mkdtempSync(join(tmpdir(), "og-corpus-"));
  for (const r of index) mkdirSync(join(root, r.path), { recursive: true });
  for (const [path, body] of Object.entries(fixtures)) {
    mkdirSync(join(root, path, ".."), { recursive: true });
    writeFileSync(join(root, path), JSON.stringify(body));
  }
  return root;
}

/** The OG-06 fixture T2 wrote. */
const OG06 = `${ROOT}/OG-06/unreadable-receipt/fixture.json`;

/**
 * The corpus as T2 left it, copied into a scratch root: the index, one directory per case, and the
 * OG-06 unreadable-receipt fixture with its receipts. Fixtures later tasks add are not copied.
 */
function scaffold(): string {
  const root = mkdtempSync(join(tmpdir(), "og-scaffold-"));
  mkdirSync(join(root, ROOT), { recursive: true });
  copyFileSync(join(ROOT, "index.jsonl"), join(root, ROOT, "index.jsonl"));
  for (const id of CASES) mkdirSync(join(root, ROOT, id), { recursive: true });
  const og06 = `${ROOT}/OG-06/unreadable-receipt`;
  mkdirSync(join(root, og06), { recursive: true });
  copyFileSync(join(og06, "fixture.json"), join(root, og06, "fixture.json"));
  cpSync(join(og06, "receipts"), join(root, og06, "receipts"), { recursive: true });
  return root;
}

const FAKE =(verdict: "match" | "differ"): Adapters => ({
  "fake.kind": Object.fromEntries(ARTIFACTS.map((a) => [a, async () => ({
    status: "observed" as const, lens: { m: verdict === "match" ? 1 : 2 }, warnings: [],
  })])),
});
const fakeFixture = (id: string, extra: object = {}) => ({
  case: id, name: "fake", kind: "fake.kind", artifacts: [...ARTIFACTS],
  expected: { lens: [{ member: "m", equals: 1, because: "by hand" }] }, ...extra,
});

describe("the corpus's layout and index", () => {
  test("the index has one row for each case from OG-01 to OG-64, in order", () => {
    expect(rows.map((r) => r.case)).toEqual(CASES);
  });

  test("the index validates, and every case has its own directory", () => {
    expect(validateIndex(rows, { complete: true })).toEqual([]);
    for (const r of rows) {
      expect(r.path).toBe(`${ROOT}/${r.case}`);
      expect(existsSync(r.path)).toBe(true);
    }
  });

  test("each case's set is Table 3's: the cases marked (c), and OG-54, are capability", () => {
    expect(rows.filter((r) => r.set === "capability").map((r) => r.case)).toEqual(CAPABILITY);
  });

  test("each gate case has the one owner Table 2c and the evidence lines give, named by its issue", () => {
    for (const id of CASES.filter((c) => !CAPABILITY.includes(c))) {
      const r = row(id);
      expect({ id, owner: r.owner }).toEqual({ id, owner: OWNERS[id]! });
      expect({ id, issue: r.issue }).toEqual({ id, issue: `flyingrobots/parley-vous#${ISSUES[OWNERS[id]!]}` });
      expect(r.deferral).toBeUndefined();
    }
  });

  test("a capability case, and OG-54, is unassigned (deferred) with its reason and activation", () => {
    for (const id of CAPABILITY) {
      const r = row(id);
      expect(r.owner).toBe(DEFERRED);
      expect(r.issue).toBeUndefined();
      expect(r.deferral?.reason.length).toBeGreaterThan(0);
      expect(r.deferral?.activation.length).toBeGreaterThan(0);
    }
    expect(row("OG-54").deferral?.reason).toContain("generated encoder");
  });

  test("where two tasks take part, one owns and the other is listed as observing", () => {
    for (const id of ["OG-01", "OG-02", "OG-55", "OG-18"]) {
      expect(row(id).observers?.map((o) => o.task)).toEqual(["T12"]);
      expect(row(id).observers?.[0]?.observes.length).toBeGreaterThan(0);
    }
    expect(row("OG-01").owner).toBe("T7a");
    expect(row("OG-55").owner).toBe("T7b");
  });

  test("two named halves and three named parts each show one owner, the others as portions", () => {
    expect(row("OG-50").owner).toBe("T10b");
    expect(row("OG-50").portions?.map((p) => [p.owner, p.set])).toEqual([["T12", "gate"]]);
    expect(row("OG-56").owner).toBe("T11d");
    expect(row("OG-56").portions?.map((p) => [p.owner, p.set])).toEqual([["T11e", "gate"]]);
    expect(row("OG-64").owner).toBe("T11a");
    expect(row("OG-64").portions?.map((p) => [p.owner, p.set])).toEqual([["T11c", "gate"], ["T16", "gate"]]);
  });

  test("the portions a second task owns inside another owner's directory are named", () => {
    const reader33 = row("OG-33").portions?.find((p) => p.owner === "T8c3");
    expect(reader33?.path).toStartWith(`${ROOT}/OG-33/`);
    const pairs = row("OG-38").portions?.find((p) => p.owner === "T8c2");
    expect(pairs?.name).toContain("rows 1 to 4, 6 and 7");
    expect(pairs?.path).toStartWith(`${ROOT}/OG-38/`);
    const row5 = row("OG-60").portions?.find((p) => p.owner === "T8c2");
    expect(row5?.name).toContain("row 5");
    expect(row5?.path).toStartWith(`${ROOT}/OG-60/`);
    expect(row("OG-51").portions?.map((p) => p.owner)).toEqual(["T8b1"]);
    expect(row("OG-59").portions?.map((p) => p.owner)).toEqual(["T18"]);
    // The first-release portion of OG-43 is shown in OG-23, T8b2's directory.
    expect(portion("OG-43", "first-release portion")).toMatchObject({ owner: "T8b2", set: "gate", path: `${ROOT}/OG-23` });
  });

  test("the deferred halves are unassigned portions with their reason and activation", () => {
    for (const [id, name] of [["OG-15", "verification half"], ["OG-20", "stable half"], ["OG-38", "full case"], ["OG-48", "reader's half"]] as const) {
      const p = portion(id, name);
      expect({ id, owner: p.owner, set: p.set }).toEqual({ id, owner: DEFERRED, set: "capability" });
      expect(p.deferral?.activation.length).toBeGreaterThan(0);
    }
  });

  test("every gate case and gate portion has exactly one task owner, and each task one issue", () => {
    const issueOf = new Map<string, string>();
    for (const r of rows) {
      for (const unit of [r, ...(r.portions ?? [])]) {
        if (unit.set !== "gate") continue;
        expect(unit.owner).not.toBe(DEFERRED);
        expect(unit.issue).toMatch(/^flyingrobots\/parley-vous#\d+$/);
        const seen = issueOf.get(unit.owner);
        if (seen) expect({ task: unit.owner, issue: unit.issue }).toEqual({ task: unit.owner, issue: seen });
        issueOf.set(unit.owner, unit.issue!);
      }
    }
  });

  test("a state written into the index is refused: the runner computes it", () => {
    const problems = validateIndex([{ ...gateRow("OG-01"), state: "passing" } as unknown as IndexRow]);
    expect(problems.join("\n")).toContain("state");
  });

  test("a gate case without a task, and a deferred case without its reason, are refused", () => {
    expect(validateIndex([gateRow("OG-01", { owner: DEFERRED, issue: undefined })]).length).toBeGreaterThan(0);
    const noReason = { ...deferredRow("OG-07"), deferral: { reason: "", activation: "x" } };
    expect(validateIndex([noReason]).length).toBeGreaterThan(0);
    expect(validateIndex([gateRow("OG-01", { set: "capability" })]).length).toBeGreaterThan(0);
  });

  test("an incomplete or out-of-order index is refused as a whole", () => {
    expect(validateIndex(rows.slice(1), { complete: true }).length).toBeGreaterThan(0);
    expect(validateIndex([rows[1]!, rows[0]!, ...rows.slice(2)], { complete: true }).length).toBeGreaterThan(0);
  });
});

describe("the runner", () => {
  // The live corpus grows as each owning task adds its fixtures, so no test here may name what it
  // holds beyond the scaffold: an owner's first commit must not have to edit this file.
  test("the live corpus gives one result per case and artifact, and no problem", async () => {
    const lines = await run({ root: ".", env: {} });
    expect(of(lines, "index.problem")).toEqual([]);
    const results = of(lines, "result").filter((r) => r.portion === undefined);
    for (const id of CASES) expect(results.filter((r) => r.case === id).map((r) => r.artifact)).toEqual([...ARTIFACTS]);
    expect(results.length).toBe(CASES.length * ARTIFACTS.length);
    expect(of(lines, "summary")[0]?.passed).toBe(true);
  }, 60_000);

  test("golden, over the scaffold as T2 left it: OG-06 present and every other case absent", async () => {
    const root = scaffold();
    const lines = await run({ root, env: {} });
    expect(of(lines, "index.problem")).toEqual([]);
    const results = of(lines, "result").filter((r) => r.portion === undefined);
    expect(results.length).toBe(CASES.length * ARTIFACTS.length);
    for (const id of CASES) {
      expect(results.filter((r) => r.case === id).map((r) => r.artifact)).toEqual([...ARTIFACTS]);
      const absent = results.filter((r) => r.case === id && r.result === "absent").length;
      expect({ id, absent }).toEqual({ id, absent: id === "OG-06" ? 0 : ARTIFACTS.length });
    }
    const states = of(lines, "case").filter((c) => c.portion === undefined);
    expect(states.filter((c) => c.state !== "absent").map((c) => c.case)).toEqual(["OG-06"]);
    // No result is required of OG-06 in advance; only that each reader was asked or said why not.
    for (const r of results.filter((x) => x.case === "OG-06")) expect(["passing", "failing", "unavailable"]).toContain(r.result);
    expect(of(lines, "summary")[0]?.passed).toBe(true);
  }, 60_000);

  test("OG-06 is compared member by member in each reader that ran", async () => {
    // The Rust reader runs here when PARLEY_VOUS_CLI names the built command.
    const lines = await run({ root: ".", env: { PARLEY_VOUS_CLI: process.env.PARLEY_VOUS_CLI } });
    const fixture = JSON.parse(readFileSync(OG06, "utf8")) as { expected: { lens: { member: string }[] } };
    for (const artifact of ARTIFACTS) {
      const verdict = of(lines, "fixture").find((f) => f.fixture === OG06 && f.artifact === artifact);
      expect(verdict).toBeDefined();
      if (verdict?.verdict === "unavailable") continue;
      const members = of(lines, "member").filter((m) => m.fixture === OG06 && m.artifact === artifact);
      expect(members.map((m) => m.member)).toEqual(fixture.expected.lens.map((e) => e.member));
      // What a reader printed is kept, with the store's temporary path replaced: an observation is
      // committed as a record, and names no machine-local path.
      const observed = of(lines, "observed").find((o) => o.fixture === OG06 && o.artifact === artifact);
      expect(observed).toBeDefined();
      expect(JSON.stringify(observed)).not.toContain("og-store-");
      expect((observed?.lens.asker as { cwd?: string } | undefined)?.cwd).toBe("<store>");
    }
  }, 60_000);

  test("every line it prints validates against its output schema", async () => {
    const lines = await run({ root: ".", env: {} });
    const schema = JSON.parse(readFileSync("scripts/conformance.schema.json", "utf8")) as { $id: string };
    expect(schema.$id).toContain(`${OUTPUT_SCHEMA.id}/${OUTPUT_SCHEMA.version}`);
    const validate = new Ajv2020({ strict: false }).compile(schema);
    for (const line of lines.map(stamp)) expect({ line, ok: validate(line), errors: validate.errors }).toMatchObject({ ok: true });
  }, 60_000);

  test("an absent fixture of a gate case does not fail it before T17", async () => {
    const index = [gateRow("OG-01"), deferredRow("OG-07")];
    const lines = await run({ root: scratchCorpus(index), rows: index, env: {} });
    expect(of(lines, "case").map((c) => c.state)).toEqual(["absent", "absent"]);
    expect(of(lines, "summary")[0]?.passed).toBe(true);
  });

  test("from T17 on, an absent gate case fails it and a deferred capability case does not", async () => {
    const both = [gateRow("OG-01"), deferredRow("OG-07")];
    expect(of(await run({ root: scratchCorpus(both), rows: both, phase: "integration", env: {} }), "summary")[0]?.passed).toBe(false);
    const deferredOnly = [deferredRow("OG-07")];
    expect(of(await run({ root: scratchCorpus(deferredOnly), rows: deferredOnly, phase: "integration", env: {} }), "summary")[0]?.passed).toBe(true);
  });

  test("from T17 on, an absent gate portion fails it, and an absent deferred half does not", async () => {
    const withGatePortion = [gateRow("OG-50", {
      portions: [{ name: "reader's half", owner: "T12", issue: "flyingrobots/parley-vous#591", set: "gate", path: `${ROOT}/OG-50/reader` }],
    })];
    const root = scratchCorpus(withGatePortion, { [`${ROOT}/OG-50/writer/fixture.json`]: fakeFixture("OG-50") });
    const lines = await run({ root, rows: withGatePortion, phase: "integration", adapters: FAKE("match"), env: {} });
    expect(of(lines, "case").map((c) => [c.portion ?? "", c.state])).toEqual([["", "passing"], ["reader's half", "absent"]]);
    expect(of(lines, "summary")[0]?.passed).toBe(false);

    const withDeferredHalf = [gateRow("OG-20", {
      portions: [{ name: "stable half", owner: DEFERRED, set: "capability", path: `${ROOT}/OG-20/stable`, deferral: { reason: "r", activation: "a" } }],
    })];
    const root2 = scratchCorpus(withDeferredHalf, { [`${ROOT}/OG-20/basis/fixture.json`]: fakeFixture("OG-20") });
    const lines2 = await run({ root: root2, rows: withDeferredHalf, phase: "integration", adapters: FAKE("match"), env: {} });
    expect(of(lines2, "summary")[0]?.passed).toBe(true);
  });

  test("a case's state is computed from what the runner observed, never read from the index", async () => {
    const index = [gateRow("OG-01")];
    const fixtures = { [`${ROOT}/OG-01/one/fixture.json`]: fakeFixture("OG-01") };
    const passing = await run({ root: scratchCorpus(index, fixtures), rows: index, adapters: FAKE("match"), env: {} });
    expect(of(passing, "case")[0]?.state).toBe("passing");
    expect(of(passing, "result").map((r) => r.result)).toEqual(ARTIFACTS.map(() => "passing"));
    const failing = await run({ root: scratchCorpus(index, fixtures), rows: index, adapters: FAKE("differ"), env: {} });
    expect(of(failing, "case")[0]?.state).toBe("failing");
    expect(of(failing, "member").map((m) => m.verdict)).toEqual(ARTIFACTS.map(() => "differ"));
    // Development phase: a failing fixture does not fail the run either.
    expect(of(failing, "summary")[0]?.passed).toBe(true);
    const strict = await run({ root: scratchCorpus(index, fixtures), rows: index, adapters: FAKE("differ"), phase: "integration", env: {} });
    expect(of(strict, "summary")[0]?.passed).toBe(false);
  });

  test("a fixture under a portion's path counts for that portion and not for the case", async () => {
    const index = [gateRow("OG-33", {
      portions: [{ name: "reader's portion", owner: "T8c3", issue: "flyingrobots/parley-vous#588", set: "gate", path: `${ROOT}/OG-33/reader` }],
    })];
    const root = scratchCorpus(index, { [`${ROOT}/OG-33/reader/one/fixture.json`]: fakeFixture("OG-33", { portion: "reader's portion" }) });
    const lines = await run({ root, rows: index, adapters: FAKE("match"), env: {} });
    expect(of(lines, "case").map((c) => [c.portion ?? "", c.state])).toEqual([["", "absent"], ["reader's portion", "passing"]]);
  });

  test("an unknown portion fails its declared case in a shared case directory", async () => {
    const index = [row("OG-23"), row("OG-43")];
    const path = `${ROOT}/OG-23`;
    const root = scratchCorpus(index, {
      [`${path}/direct/fixture.json`]: fakeFixture("OG-23"),
      [`${path}/portion/fixture.json`]: fakeFixture("OG-43", { portion: "first-release portion" }),
      [`${path}/bad/fixture.json`]: fakeFixture("OG-23", { portion: "typo", artifacts: ["ts-reader"] }),
    });
    const lines = await run({ root, rows: index, adapters: FAKE("match"), env: {} });
    expect(of(lines, "index.problem")[0]?.problem).toContain("names portion typo, which OG-23 does not have");
    expect(of(lines, "result").filter((r) => r.artifact === "ts-reader")).toEqual([
      { event: "result", case: "OG-23", artifact: "ts-reader", result: "failing" },
      { event: "result", case: "OG-43", artifact: "ts-reader", result: "absent" },
      { event: "result", case: "OG-43", portion: "first-release portion", artifact: "ts-reader", result: "passing" },
    ]);
  });

  test("a TypeScript read with status 4 cannot pass with a matching lens", async () => {
    const index = [gateRow("OG-01")];
    const root = scratchCorpus(index, { [`${ROOT}/OG-01/fixture.json`]: {
      case: "OG-01", name: "nonzero TypeScript status", kind: "read.lens", artifacts: ["ts-reader"],
      read: { view: "everything", window: { axis: "writer_t", from: 0, to: 1 }, budget: { records: 1 } },
      expected: { lens: [{ member: "view", equals: "everything", because: "matches the request" }] },
    } });
    const query = reader.queryReceipts;
    // Keep the real reader's answer and streams. Present the final status of a failed receipt close.
    const read = spyOn(reader, "queryReceipts").mockImplementation(async (...args) => {
      const result = await query(...args);
      return result.refused ? result : { ...result, status: 4 };
    });
    try {
      const lines = await run({ root, rows: index, env: {} });
      expect(read).toHaveBeenCalledTimes(1);
      expect(of(lines, "fixture")[0]).toMatchObject({ verdict: "failing", detail: expect.stringContaining("status 4") });
      expect(of(lines, "observed")).toEqual([]);
    } finally {
      read.mockRestore();
    }
  });

  test("a misplaced fixture fails its containing case without failing its claimed case", async () => {
    const index = [gateRow("OG-01"), gateRow("OG-02")];
    const root = scratchCorpus(index, {
      [`${ROOT}/OG-01/valid/fixture.json`]: fakeFixture("OG-01"),
      [`${ROOT}/OG-02/valid/fixture.json`]: fakeFixture("OG-02"),
      [`${ROOT}/OG-01/misplaced/fixture.json`]: fakeFixture("OG-02", { artifacts: ["ts-reader"] }),
    });
    const lines = await run({ root, rows: index, adapters: FAKE("match"), env: {} });
    expect(of(lines, "index.problem")[0]?.problem).toContain("names case OG-02 but is not under");
    expect(of(lines, "result").filter((r) => r.artifact === "ts-reader").map((r) => [r.case, r.result])).toEqual([
      ["OG-01", "failing"], ["OG-02", "passing"],
    ]);
    expect(of(lines, "case").map((c) => [c.case, c.state])).toEqual([["OG-01", "failing"], ["OG-02", "passing"]]);
    expect(of(lines, "summary")[0]).toMatchObject({ passed: false });
  });

  test("a fixture that names the wrong case, or a portion it is not under, is a problem", async () => {
    const index = [gateRow("OG-01")];
    const wrong = await run({ root: scratchCorpus(index, { [`${ROOT}/OG-01/x/fixture.json`]: fakeFixture("OG-02") }), rows: index, adapters: FAKE("match"), env: {} });
    expect(of(wrong, "index.problem").length).toBeGreaterThan(0);
    expect(of(wrong, "summary")[0]?.passed).toBe(false);
    const stray = await run({ root: scratchCorpus(index, { [`${ROOT}/OG-01/x/fixture.json`]: fakeFixture("OG-01", { portion: "nope" }) }), rows: index, adapters: FAKE("match"), env: {} });
    expect(of(stray, "index.problem").length).toBeGreaterThan(0);
  });

  test("a reader that cannot be run is reported unavailable, not passing", async () => {
    const lines = await run({ root: ".", env: {} });
    const rust = of(lines, "fixture").find((f) => f.fixture === OG06 && f.artifact === "rust-reader");
    // PARLEY_VOUS_CLI is not given here, so the Rust command is not run.
    expect(rust?.verdict).toBe("unavailable");
    expect(of(lines, "case").find((c) => c.case === "OG-06" && c.portion === undefined)?.state).toBe("failing");
  }, 60_000);

  test("a fixture that names no artifact is a problem, and cannot let its case pass", async () => {
    const index = [gateRow("OG-01")];
    const root = scratchCorpus(index, {
      [`${ROOT}/OG-01/one/fixture.json`]: fakeFixture("OG-01"),
      [`${ROOT}/OG-01/two/fixture.json`]: fakeFixture("OG-01", { artifacts: [] }),
    });
    for (const phase of ["development", "integration"] as const) {
      const lines = await run({ root, rows: index, phase, adapters: FAKE("match"), env: {} });
      expect(of(lines, "index.problem").map((p) => p.problem).join("\n")).toContain(`${ROOT}/OG-01/two/fixture.json`);
      expect(of(lines, "case")[0]?.state).not.toBe("passing");
      // It names no artifact, so no artifact may keep the first fixture's pass.
      expect(of(lines, "result").map((r) => [r.artifact, r.result])).toEqual(ARTIFACTS.map((a) => [a, "failing"]));
      expect(of(lines, "summary")[0]?.passed).toBe(false);
    }
  });

  test("an invalid fixture fails the artifacts it names, beside a passing one", async () => {
    const index = [gateRow("OG-01")];
    const root = scratchCorpus(index, {
      [`${ROOT}/OG-01/one/fixture.json`]: fakeFixture("OG-01", { artifacts: ["ts-reader"] }),
      [`${ROOT}/OG-01/two/fixture.json`]: fakeFixture("OG-01", { artifacts: ["ts-reader"], expected: { lens: [] } }),
    });
    const lines = await run({ root, rows: index, adapters: FAKE("match"), env: {} });
    expect(of(lines, "index.problem").map((p) => p.problem).join("\n")).toContain(`${ROOT}/OG-01/two/fixture.json`);
    expect(of(lines, "result").map((r) => [r.artifact, r.result])).toEqual([["ts-reader", "failing"], ["rust-reader", "not_applicable"]]);
    expect(of(lines, "case")[0]?.state).toBe("failing");
  });

  test("a fixture whose form is wrong is a problem, never a crash or an unavailable reader", async () => {
    const index = [gateRow("OG-01")];
    const good = { case: "OG-01", name: "x", kind: "read.lens", artifacts: ["ts-reader"], store: { receipts: [] },
      read: { view: "everything", window: { axis: "writer_t", from: 0, to: 1 }, budget: { records: 1 } },
      expected: { lens: [{ member: "view", equals: "everything", because: "by hand" }] } };
    const bad: Record<string, unknown> = {
      "null": null,
      "portion-not-a-string": { ...good, portion: 5 },
      "member-missing": { ...good, expected: { lens: [{ equals: 1, because: "x" }] } },
      "because-missing": { ...good, expected: { lens: [{ member: "view", equals: "everything" }] } },
      "receipt-missing": { ...good, store: { receipts: [{ file: "receipts/none.jsonl", access: "readable" }] } },
      "receipt-escapes": { ...good, store: { receipts: [{ file: "../../index.jsonl", access: "readable" }] } },
      "read-missing": { ...good, read: undefined },
    };
    for (const [name, body] of Object.entries(bad)) {
      const root = scratchCorpus(index);
      mkdirSync(join(root, ROOT, "OG-01", name), { recursive: true });
      writeFileSync(join(root, ROOT, "OG-01", name, "fixture.json"), JSON.stringify(body));
      const lines = await run({ root, rows: index, env: {} });
      expect({ name, problems: of(lines, "index.problem").length > 0 }).toEqual({ name, problems: true });
      expect({ name, unavailable: of(lines, "fixture").filter((f) => f.verdict === "unavailable").length }).toEqual({ name, unavailable: 0 });
      expect({ name, state: of(lines, "case")[0]?.state }).toEqual({ name, state: "failing" });
      expect(of(lines, "summary")[0]?.passed).toBe(false);
    }
  });

  test("an adapter that throws after it started fails the fixture; it is not unavailable", async () => {
    const index = [gateRow("OG-01")];
    const root = scratchCorpus(index, { [`${ROOT}/OG-01/one/fixture.json`]: fakeFixture("OG-01", { artifacts: ["ts-reader"] }) });
    const throwing: Adapters = { "fake.kind": { "ts-reader": async () => { throw new Error("boom"); } } };
    const lines = await run({ root, rows: index, adapters: throwing, env: {} });
    expect(of(lines, "fixture")[0]).toMatchObject({ verdict: "failing" });
    expect(of(lines, "fixture")[0]?.detail).toContain("boom");
  });

  test("a structurally malformed index row is skipped with a problem; the other cases still run", async () => {
    const good = gateRow("OG-01");
    for (const bad of [
      { ...gateRow("OG-02"), observers: {} },
      (({ path: _, ...rest }) => rest)(gateRow("OG-02")),
      { ...gateRow("OG-02"), portions: [null] },
      { ...gateRow("OG-02"), portions: "x" },
      { ...gateRow("OG-02"), observers: [7] },
    ] as unknown as IndexRow[]) {
      const root = scratchCorpus([good]);
      const lines = await run({ root, rows: [good, bad], env: {} });
      expect(of(lines, "index.problem").some((p) => p.problem.startsWith("OG-02"))).toBe(true);
      expect(of(lines, "case").map((c) => c.case)).toEqual(["OG-01"]);
      expect(of(lines, "result").filter((r) => r.case === "OG-01").length).toBe(ARTIFACTS.length);
      expect(of(lines, "summary")[0]).toMatchObject({ passed: false });
    }
  });

  test("a dangling fixture symlink is diagnosed and the other cases still run", async () => {
    const index = [gateRow("OG-01"), gateRow("OG-02")];
    const missing = `${ROOT}/OG-01/fixture.json`;
    const root = scratchCorpus(index, { [`${ROOT}/OG-02/fixture.json`]: fakeFixture("OG-02") });
    symlinkSync("missing.json", join(root, missing));
    const lines = await run({ root, rows: index, adapters: FAKE("match"), env: {} });
    expect(of(lines, "index.problem").map((problem) => problem.problem)).toContain(`${missing}: symbolic links are not followed`);
    expect(of(lines, "case").map((r) => [r.case, r.state])).toEqual([["OG-01", "failing"], ["OG-02", "passing"]]);
    expect(of(lines, "summary")[0]).toMatchObject({ passed: false });
  });

  test("fixture discovery does not enter symlinked directories", async () => {
    const index = [gateRow("OG-01")];
    const file = `${ROOT}/OG-01/real/fixture.json`;
    const linked = `${ROOT}/OG-01/linked`;
    const root = scratchCorpus(index, { [file]: fakeFixture("OG-01") });
    symlinkSync("real", join(root, linked), "dir");
    const lines = await run({ root, rows: index, adapters: FAKE("match"), env: {} });
    expect(of(lines, "observed").map((r) => r.fixture)).toEqual(ARTIFACTS.map(() => file));
    expect(of(lines, "index.problem").map((problem) => problem.problem)).toContain(`${linked}: symbolic links are not followed`);
    expect(of(lines, "summary")[0]).toMatchObject({ passed: false });
  });

  test.each([
    { file: "linked.jsonl", name: "linked.jsonl", target: "real/receipt.jsonl" },
    { file: "linked/receipt.jsonl", name: "linked", target: "real" },
  ])("linked receipt path $file is rejected before dispatch", async ({ file, name, target }) => {
    const index = [gateRow("OG-01")];
    const dir = `${ROOT}/OG-01`;
    const fixture = {
      case: "OG-01", name: "linked receipt", kind: "read.lens", artifacts: ["ts-reader"],
      store: { receipts: [{ file, access: "readable" }] },
      read: { view: "everything", window: { axis: "writer_t", from: 0, to: 1 }, budget: { records: 1 } },
      expected: { lens: [{ member: "view", equals: "everything", because: "by hand" }] },
    };
    const root = scratchCorpus(index, { [`${dir}/fixture.json`]: fixture });
    mkdirSync(join(root, dir, "real"));
    writeFileSync(join(root, dir, "real", "receipt.jsonl"), "{}\n");
    symlinkSync(target, join(root, dir, name));
    const lines = await run({ root, rows: index, env: {} });
    expect(of(lines, "fixture")).toEqual([]);
    expect(of(lines, "result").find((entry) => entry.artifact === "ts-reader")?.result).toBe("failing");
    expect(of(lines, "summary")[0]).toMatchObject({ passed: false });
  });

  test("a linked corpus root is diagnosed before reading its default index", async () => {
    const root = mkdtempSync(join(tmpdir(), "og-linked-corpus-"));
    mkdirSync(join(root, "conformance", "actual", "OG-01"), { recursive: true });
    writeFileSync(join(root, "conformance", "actual", "index.jsonl"), JSON.stringify(gateRow("OG-01")));
    symlinkSync("actual", join(root, ROOT), "dir");
    const lines = await run({ root, env: {} });
    expect(of(lines, "index.problem").map((entry) => entry.problem)).toContain(`${ROOT}: symbolic links are not followed`);
    expect(of(lines, "case")).toEqual([]);
    expect(of(lines, "summary")[0]).toMatchObject({ passed: false });
  });

  test("a linked default index is diagnosed before reading its rows", async () => {
    const row = gateRow("OG-01");
    const root = scratchCorpus([row]);
    writeFileSync(join(root, ROOT, "actual.jsonl"), JSON.stringify(row));
    symlinkSync("actual.jsonl", join(root, ROOT, "index.jsonl"));
    const lines = await run({ root, env: {} });
    expect(of(lines, "index.problem").map((entry) => entry.problem)).toContain(`${ROOT}/index.jsonl: symbolic links are not followed`);
    expect(of(lines, "case")).toEqual([]);
    expect(of(lines, "summary")[0]).toMatchObject({ passed: false });
  });

  test("a store with colliding receipt basenames is rejected before a reader runs", async () => {
    const index = [gateRow("OG-01")];
    const dir = `${ROOT}/OG-01`;
    const fixture = {
      case: "OG-01", name: "duplicate receipts", kind: "read.lens", artifacts: ["ts-reader"],
      store: { receipts: [
        { file: "first/receipt.jsonl", access: "readable" },
        { file: "second/receipt.jsonl", access: "readable" },
      ] },
      read: { view: "everything", window: { axis: "writer_t", from: 0, to: 1 }, budget: { records: 1 } },
      expected: { lens: [{ member: "view", equals: "everything", because: "by hand" }] },
    };
    const root = scratchCorpus(index, { [`${dir}/fixture.json`]: fixture });
    for (const folder of ["first", "second"]) {
      mkdirSync(join(root, dir, folder));
      writeFileSync(join(root, dir, folder, "receipt.jsonl"), JSON.stringify(folder));
    }
    const lines = await run({ root, rows: index, env: {} });
    expect(of(lines, "index.problem").map((problem) => problem.problem)).toContain(`${dir}/fixture.json: duplicate receipt basename receipt.jsonl`);
    expect(of(lines, "fixture")).toEqual([]);
    expect(of(lines, "result").map((result) => result.result)).toEqual(["failing", "not_applicable"]);
  });

  test("a malformed index line is a problem line, not a crash", async () => {
    const root = scratchCorpus([gateRow("OG-01")]);
    writeFileSync(join(root, ROOT, "index.jsonl"), `${JSON.stringify(gateRow("OG-01"))}\n{"case": "OG-02",\n`);
    const lines = await run({ root, env: {} });
    const problems = of(lines, "index.problem").map((p) => p.problem);
    expect(problems.some((p) => p.includes("line 2"))).toBe(true);
    expect(of(lines, "summary")[0]?.passed).toBe(false);
  });

  describe("the Rust reader's command must finish cleanly for its lens to count", () => {
    // A stub stands in for the command: it prints a lens that matches the fixture, then exits as told.
    const LENS = `echo '{"event":"lens","view":"everything"}'`;
    const stub = (exit: string, print = LENS) => {
      const dir = mkdtempSync(join(tmpdir(), "og-stub-"));
      const path = join(dir, "parley-vous");
      writeFileSync(path, `#!/bin/sh\n${print}\n${exit}\n`);
      chmodSync(path, 0o755);
      return path;
    };
    const index = [gateRow("OG-01")];
    const fixture = {
      case: "OG-01", name: "stub", kind: "read.lens", artifacts: ["rust-reader"],
      store: { receipts: [] }, read: { view: "everything", window: { axis: "writer_t", from: 0, to: 1 }, budget: { records: 1 } },
      expected: { lens: [{ member: "view", equals: "everything", because: "by hand" }] },
    };
    const verdictWith = async (exit: string, print?: string) => {
      const root = scratchCorpus(index, { [`${ROOT}/OG-01/stub/fixture.json`]: fixture });
      const lines = await run({ root, rows: index, env: { PARLEY_VOUS_CLI: stub(exit, print) } });
      return of(lines, "fixture")[0];
    };

    test("a clean exit is scored", async () => {
      expect((await verdictWith("exit 0"))?.verdict).toBe("passing");
    });

    test("a nonzero exit is failing, whatever lens it printed", async () => {
      const v = await verdictWith("exit 1");
      expect(v?.verdict).toBe("failing");
      expect(v?.detail).toContain("status 1");
    });

    test("a command killed by a signal is failing", async () => {
      const v = await verdictWith("kill -9 $$");
      expect(v?.verdict).toBe("failing");
      expect(v?.detail).toContain("SIGKILL");
    });

    test("a clean exit that printed nothing is failing, not unavailable", async () => {
      const v = await verdictWith("exit 0", ":");
      expect(v?.verdict).toBe("failing");
      expect(v?.detail).toContain("no lens line");
    });

    test("a clean exit that printed a line that is not JSON is failing, not unavailable", async () => {
      const v = await verdictWith("exit 0", "echo '{not json'");
      expect(v?.verdict).toBe("failing");
      expect(v?.detail).toContain("not JSON");
    });

    test("a command that cannot be started is unavailable", async () => {
      const dir = mkdtempSync(join(tmpdir(), "og-stub-"));
      const path = join(dir, "parley-vous");
      writeFileSync(path, "not a program\n");
      chmodSync(path, 0o644);
      const root = scratchCorpus(index, { [`${ROOT}/OG-01/stub/fixture.json`]: fixture });
      const lines = await run({ root, rows: index, env: { PARLEY_VOUS_CLI: path } });
      expect(of(lines, "fixture")[0]?.verdict).toBe("unavailable");
    });
  });

  test("each read's temporary store and state are removed after it", async () => {
    const count = () => readdirSync(tmpdir()).filter((n) => n.startsWith("og-store-") || n.startsWith("og-state-")).length;
    const before = count();
    await run({ root: scaffold(), env: {} });
    expect(count()).toBe(before);
  }, 60_000);
});
