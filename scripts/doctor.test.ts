import { liftDefaultTimeout } from "./test-timeout";
import { describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { doctor, inspectSegment, type SegmentVerdict, type Verdict } from "./doctor.ts";

liftDefaultTimeout();

const F = "scripts/fixtures/doctor";
const read = (c: string, s: string) => readFileSync(`${F}/${c}/${s}.jsonl`, "utf8");
const conforming = () => ({ stdout: read("conforming", "stdout"), stderr: read("conforming", "stderr"), receipt: read("conforming", "receipt") });
const rules = (vs: Verdict[]) => vs.filter((v) => v.event === "doctor.violation").map((v) => (v as { rule: string }).rule).sort();
const summary = (vs: Verdict[]) => vs[vs.length - 1] as Extract<Verdict, { event: "doctor.summary" }>;
const lines = (s: string) => s.split("\n").filter(Boolean);
const edit = (s: string, i: number, f: (o: Record<string, unknown>) => Record<string, unknown> | null) => {
  const ls = lines(s); const o = JSON.parse(ls[i] ?? ""); const r = f(o);
  if (r === null) ls.splice(i, 1); else ls[i] = JSON.stringify(r);
  return ls.join("\n") + "\n";
};

/** The receipt with no redaction recorded in it (no head `redacted`, no `redaction` event), its `end` still saying `redacted: true`, and closing with `status`. */
const unredacted = (r: string, status: number) => {
  const head = edit(r, 0, (o) => { const { redacted: _, ...rest } = o; return rest; });
  const noEvent = edit(head, 5, () => null);
  return edit(noEvent, 5, (o) => ({ ...o, status, redacted: true }));
};

describe("parley doctor", () => {
  test("the conforming fixture conforms", () => {
    const vs = doctor(conforming());
    expect(rules(vs)).toEqual([]);
    expect(summary(vs)).toMatchObject({ passed: true, status: 0, partial: 2, lines: { stdout: 3, stderr: 1, receipt: 7 } });
  });
  test("a startup failure alone conforms and has no end", () => {
    const vs = doctor({ stdout: read("startup-failed", "stdout"), stderr: read("startup-failed", "stderr") });
    expect(rules(vs)).toEqual([]);
    expect(summary(vs).status).toBeNull();
  });
  // A real `--help` run, captured from the Python writer's example each time rather than kept as a
  // fixture, so the paths in it are this machine's scratch directory and never a contributor's.
  const helpRun = () => {
    const dir = mkdtempSync(join(tmpdir(), "parley-doctor-help-"));
    const p = spawnSync(process.env.PARLEY_VOUS_PYTHON ?? "python3", [join(import.meta.dir, "..", "packages", "parley-emit-py", "examples", "count.py"), "files", "--help"], { cwd: dir, env: { ...process.env, XDG_STATE_HOME: join(dir, "state") }, encoding: "utf8" });
    const receipt = JSON.parse(lines(p.stdout)[0] ?? "{}").paths.receipt as string;
    return { stdout: p.stdout, stderr: p.stderr, receipt: readFileSync(receipt, "utf8") };
  };
  const pythonCoreDir = () =>
    process.env.PARLEY_VOUS_CORE_DIR ?? join(import.meta.dir, "..", "packages", "parley-emit-py", "parley_vous", "core");
  const pythonCoreAvailable = () => {
    const coreDir = pythonCoreDir();
    if (!existsSync(join(coreDir, "parley-vous.wasm")) || !existsSync(join(coreDir, "identity.json"))) return false;
    const probe = spawnSync(process.env.PARLEY_VOUS_PYTHON ?? "python3", ["-c", "import wasmtime"], { encoding: "utf8" });
    return probe.status === 0;
  };
  const withoutStartupSchema = (s: string) => lines(s).filter((l) => { const o = JSON.parse(l); return !(o.event === "schema" && o.id === "parley-vous.startup.failed"); }).join("\n") + "\n";
  test.skipIf(!pythonCoreAvailable())("a --help run that lists parley-vous.startup.failed conforms", () => {
    expect(rules(doctor(helpRun()))).toEqual([]);
  });
  test.skipIf(!pythonCoreAvailable())("detects: a discovery run with no schema line for parley-vous.startup.failed (flyingrobots/parley#92)", () => {
    const c = helpRun();
    const vs = doctor({ ...c, stdout: withoutStartupSchema(c.stdout), receipt: withoutStartupSchema(c.receipt) });
    expect(rules(vs)).toEqual(["R10.help_startup_failed"]);
  });
  test("every violation and the summary validate against the doctor's output schema", async () => {
    const Ajv2020 = (await import("ajv/dist/2020.js")).default;
    const schema = JSON.parse(readFileSync("scripts/doctor.schema.json", "utf8"));
    const validate = new Ajv2020({ strict: false, allErrors: true }).compile(schema);
    const { stamp } = await import("./doctor.ts");
    const c = conforming();
    const broken = { ...c, stdout: edit(c.stdout, 2, () => null), stderr: c.stderr + "glibc: warning\n" + '{"event":"x"}' };
    for (const v of [...doctor(c), ...doctor(broken)]) expect(validate(stamp(v)), JSON.stringify(validate.errors)).toBe(true);
  });

  test("a segment of the shared stream reports its projections, its gaps and its torn lines", () => {
    const line = (o: Record<string, unknown>) => JSON.stringify(o) + "\n";
    const run = "01JD3KN8A3B6C1D4E9F2G7H5J8";
    const seg =
      line({ event: "history.transform", t: 1, seq: 1, run, name: "drop-detail", sha256: "a".repeat(64), _schema: { id: "parley-vous.history.transform", version: "1.0.0" } }) +
      line({ event: "receipt.head", t: 1, seq: 2, run, tool: "t", v: "1", argv: [], resolved: {}, inputs: [], _schema: { id: "parley-vous.receipt.head", version: "1.0.0" } }) +
      // seq 3 was withheld by the transform: a gap on this copy and nowhere else.
      line({ event: "end", t: 2, seq: 4, run, status: 0, receipt: "/w/r.jsonl", redacted: false, _schema: { id: "parley-vous.end", version: "1.0.0" } }) +
      "glibc: warning\n";
    const vs = inspectSegment(seg);
    expect(vs.filter((v) => v.event === "doctor.projection")).toEqual([{ event: "doctor.projection", run, name: "drop-detail", sha256: "a".repeat(64), line: 1 }]);
    expect(vs.filter((v) => v.event === "doctor.gap")).toEqual([{ event: "doctor.gap", run, seq: 3 }]);
    expect(vs.at(-1)).toEqual({ event: "doctor.segment", passed: false, lines: 4, runs: 1, projected: 1, gaps: 1, torn: 1, incomplete: 0 });
  });

  test("a sidecar accounts for the seq it stands in for, and a copy without end is reported once", () => {
    const line = (o: Record<string, unknown>) => JSON.stringify(o) + "\n";
    const run = "01JD3KN8A3B6C1D4E9F2G7H5J8";
    const seg =
      line({ event: "receipt.head", t: 1, seq: 1, run, tool: "t", v: "1", argv: [], resolved: {}, inputs: [], _schema: { id: "parley-vous.receipt.head", version: "1.0.0" } }) +
      line({ event: "sidecar", t: 1, seq: 3, run, source: 2, path: `${run}/2.json`, bytes: 10, sha256: "b".repeat(64), _schema: { id: "parley-vous.sidecar", version: "1.0.0" } });
    const vs = inspectSegment(seg);
    expect(vs.filter((v) => v.event === "doctor.gap")).toEqual([]);
    expect(vs.at(-1)).toMatchObject({ event: "doctor.segment", passed: true, runs: 1, projected: 0, gaps: 0, incomplete: 1 });
  });

  test("every segment verdict validates against the doctor's output schema", async () => {
    const Ajv2020 = (await import("ajv/dist/2020.js")).default;
    const schema = JSON.parse(readFileSync("scripts/doctor.schema.json", "utf8"));
    const validate = new Ajv2020({ strict: false, allErrors: true }).compile(schema);
    const { stamp } = await import("./doctor.ts");
    const run = "01JD3KN8A3B6C1D4E9F2G7H5J8";
    const seg =
      JSON.stringify({ event: "history.transform", t: 1, seq: 1, run, name: "n", sha256: "c".repeat(64), _schema: { id: "parley-vous.history.transform", version: "1.0.0" } }) + "\n" +
      JSON.stringify({ event: "end", t: 2, seq: 3, run, status: 0, receipt: "/w/r.jsonl", redacted: false, _schema: { id: "parley-vous.end", version: "1.0.0" } }) + "\n" +
      // A transform whose name is not a string and whose sha256 is missing: two findings and no projection line.
      JSON.stringify({ event: "history.transform", t: 1, seq: 1, run: "01JD3KS9T4U8V1W5X2Y7Z3A6B9", name: [[1]], _schema: { id: "parley-vous.history.transform", version: "1.0.0" } }) + "\n" +
      "{}\n" + '{"event":"x","t":1,"seq":9}\n' + '{"broken"';
    const vs: SegmentVerdict[] = inspectSegment(seg);
    expect(vs.length).toBeGreaterThan(4);
    for (const v of vs) expect(validate(stamp(v)), JSON.stringify(validate.errors)).toBe(true);
  });

  // A run under --human writes prose to stdout and stderr by request (spec §1.1); its receipt is
  // still the record, and is checked alone.
  test("a receipt alone conforms: the record of a run whose streams were prose", () => {
    const vs = doctor({ receipt: read("conforming", "receipt") });
    expect(rules(vs)).toEqual([]);
    expect(summary(vs)).toMatchObject({ passed: true, status: 0, run: "01JD3KN8A3B6C1D4E9F2G7H5J8", lines: { stdout: 0, stderr: 0, receipt: 7 } });
  });
  const receiptAlone: [string, (r: string) => string, string[]][] = [
    ["no end", (r) => edit(r, 6, () => null), ["R7.receipt_no_end"]],
    ["head not first", (r) => edit(r, 0, () => null), ["R5.head_first"]],
    ["an event after end", (r) => r + '{"event":"receipt.step","t":1795326412402,"seq":8,"run":"01JD3KN8A3B6C1D4E9F2G7H5J8","producer":{"tool":"t","v":"0.1.0","hostname":"h"},"decision":"late","because":"x","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}\n', ["R7.after_end", "R7.end_not_final", "R7.receipt_no_end"]],
    ["status 2 with no error", (r) => edit(r, 6, (o) => ({ ...o, status: 2 })), ["R7.status2_no_error"]],
    ["end.redacted disagrees", (r) => edit(r, 6, (o) => ({ ...o, redacted: false })), ["R8.redacted_aggregate"]],
    // Fail closed (spec §3.3, flyingrobots/parley-vous#329): `true` with neither the head's
    // `redacted` nor a `redaction` event is a writer's uncertain append, and only a run that
    // recorded a sink failure (status 4) can have had one.
    ["end.redacted true with no redaction in a run that closed 0", (r) => unredacted(r, 0), ["R8.redacted_aggregate"]],
    ["a line from another run", (r) => edit(r, 3, (o) => ({ ...o, run: "01JD3KS9T4U8V1W5X2Y7Z3A6B9" })), ["R6.run"]],
  ];
  test("a receipt alone may say redacted with no redaction in it when the run closed 4", () => {
    expect(rules(doctor({ receipt: unredacted(read("conforming", "receipt"), 4) }))).toEqual([]);
  });
  test("streams and a receipt may say redacted with no redaction in it when the run closed 4", () => {
    const c = conforming();
    const vs = doctor({ ...c, stdout: edit(c.stdout, 2, (o) => ({ ...o, status: 4 })), receipt: unredacted(c.receipt, 4) });
    expect(rules(vs)).toEqual([]);
  });
  test("R8 checks the receipt's end when stdout has none", () => {
    // stdout stops after the bootstrap; the receipt holds a redacted head and an end that says
    // redacted: false. R7 reports the missing stdout end, and R8 still judges the receipt's.
    const c = conforming();
    const vs = doctor({ ...c, stdout: edit(edit(c.stdout, 2, () => null), 1, () => null), receipt: edit(c.receipt, 6, (o) => ({ ...o, redacted: false })) });
    expect(rules(vs)).toContain("R8.redacted_aggregate");
  });
  test("R8 checks the receipt's end when the stdout capture is empty", () => {
    // A failed bootstrap write (§3.4) can leave no stdout and a receipt that ends with status 4.
    // Its head is redacted, so its end must say redacted: true.
    const c = conforming();
    const vs = doctor({ ...c, stdout: "", receipt: edit(c.receipt, 6, (o) => ({ ...o, status: 4, redacted: false })) });
    expect(rules(vs)).toContain("R8.redacted_aggregate");
  });
  // A failed bootstrap write (§3.4) can leave an empty stdout beside a receipt. R4 reports the
  // missing bootstrap; the receipt is still judged as it is when checked alone, under the run id
  // its head names (flyingrobots/parley-vous#337).
  test("with an empty stdout capture, an intact receipt adds nothing to R4 and names the run and status", () => {
    const vs = doctor({ ...conforming(), stdout: "" });
    expect(rules(vs)).toEqual(["R4.no_bootstrap"]);
    expect(summary(vs)).toMatchObject({ run: "01JD3KN8A3B6C1D4E9F2G7H5J8", status: 0 });
  });
  const emptyStdout: [string, (r: string) => string, string[]][] = [
    ["R5: head not first", (r) => edit(r, 0, () => null), ["R5.head_first"]],
    ["R5: head seq below 1", (r) => edit(r, 0, (o) => ({ ...o, seq: 0 })), ["R3.invalid", "R5.head_seq"]],
    ["R6: a line from another run", (r) => edit(r, 3, (o) => ({ ...o, run: "01JD3KS9T4U8V1W5X2Y7Z3A6B9" })), ["R6.run"]],
    ["R6: a seq repeated in the receipt", (r) => edit(r, 3, (o) => ({ ...o, seq: 5 })), ["R6.copies_disagree"]],
    ["R6: a line written twice to the receipt", (r) => { const ls = lines(r); ls.splice(4, 0, ls[3] ?? ""); return ls.join("\n") + "\n"; }, ["R6.duplicate"]],
    ["R7: no end in the receipt", (r) => edit(r, 6, () => null), ["R7.receipt_no_end"]],
    ["R7: an event after end", (r) => r + '{"event":"receipt.step","t":1795326412402,"seq":8,"run":"01JD3KN8A3B6C1D4E9F2G7H5J8","producer":{"tool":"t","v":"0.1.0","hostname":"h"},"decision":"late","because":"x","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}\n', ["R7.after_end", "R7.end_not_final", "R7.receipt_no_end"]],
    ["R7: status 2 with no error", (r) => edit(r, 6, (o) => ({ ...o, status: 2 })), ["R7.status2_no_error"]],
    // §3.3: no replacement end and no line after end. The first end carries the final seq and the
    // receipt's last line is an end, so only the order of the lines shows the second one.
    ["R7: a second end with a lower seq after the first", (r) => edit(r, 6, (o) => ({ ...o, seq: 8 })) + lines(r)[6] + "\n", ["R7.after_end"]],
  ];
  for (const [name, mutate, expected] of emptyStdout) {
    test(`detects with an empty stdout capture: ${name}`, () => {
      const c = conforming();
      expect(rules(doctor({ ...c, stdout: "", receipt: mutate(c.receipt) }))).toEqual(["R4.no_bootstrap", ...expected].sort());
    });
  }
  // A head with no run names no run id, so R6 has no run to compare lines with; a repeated line
  // and copies that disagree are still R6's findings.
  const runless = (r: string) => edit(r, 0, (o) => { const { run: _, ...rest } = o; return rest; });
  test("with an empty stdout capture and a head with no run, a line written twice is R6.duplicate", () => {
    const c = conforming(); const ls = lines(runless(c.receipt)); ls.splice(4, 0, ls[3] ?? "");
    const vs = doctor({ ...c, stdout: "", receipt: ls.join("\n") + "\n" });
    expect(rules(vs)).toEqual(["R2.envelope", "R3.invalid", "R4.no_bootstrap", "R6.duplicate"]);
  });
  test("with an empty stdout capture and a head with no run, two events at one seq are R6.copies_disagree", () => {
    const c = conforming();
    const vs = doctor({ ...c, stdout: "", receipt: edit(runless(c.receipt), 3, (o) => ({ ...o, seq: 5 })) });
    expect(rules(vs)).toEqual(["R2.envelope", "R3.invalid", "R4.no_bootstrap", "R6.copies_disagree"]);
  });
  test("with an empty stdout capture and a head with no run, lines of two runs at one seq are not copies", () => {
    // §1.3: a copy is the same (run, seq). The stderr warning is seq 3 of the conforming run; the
    // receipt's seq 3 belongs to another run, so the two are not copies of one event.
    const c = conforming();
    const vs = doctor({ ...c, stdout: "", receipt: edit(runless(c.receipt), 2, (o) => ({ ...o, run: "01JD3KS9T4U8V1W5X2Y7Z3A6B9" })) });
    expect(rules(vs)).toEqual(["R2.envelope", "R3.invalid", "R4.no_bootstrap"]);
  });
  test("with an empty stdout capture and a head with no run, a deeply nested run is judged without overflowing", () => {
    // JSON.parse reads 100,000 levels of nesting that JSON.stringify cannot write back (Bun 1.4.5
    // overflows its stack at 50,000), so R6 must key a run that is not a string without serializing it.
    const c = conforming(); const depth = 100_000;
    const deep = '{"a":'.repeat(depth) + "1" + "}".repeat(depth);
    const note = `{"event":"x.note","t":1795326412400,"seq":8,"run":${deep},"producer":{"tool":"t","v":"0.1.0","hostname":"h"},"_schema":{"id":"x.note","version":"1.0.0"}}\n`;
    const vs = doctor({ ...c, stdout: "", receipt: runless(c.receipt) + note });
    expect(rules(vs)).toEqual(["R2.envelope", "R3.invalid", "R4.no_bootstrap", "R7.after_end", "R7.end_not_final", "R7.receipt_no_end"]);
    expect(summary(vs).event).toBe("doctor.summary");
  });
  // R6's copy contract (flyingrobots/parley-vous#337, Codex round 5): only lines whose run is a
  // string can be copies of each other, and no value in a line is serialized or compared by
  // recursion, so a deeply nested value is judged without overflowing the stack.
  const nest = (depth: number, leaf: string) => '{"a":'.repeat(depth) + leaf + "}".repeat(depth);
  const nestArray = (depth: number) => "[".repeat(depth) + "]".repeat(depth);
  const note = (seq: number, run: string, extra = "") => `{"event":"x.note","t":1795326412353,"seq":${seq},"run":${run}${extra},"producer":{"tool":"t","v":"0.1.0","hostname":"h"},"_schema":{"id":"x.note","version":"1.0.0"}}`;
  const replaceLine = (r: string, i: number, ...with_: string[]) => { const ls = lines(r); ls.splice(i, 1, ...with_); return ls.join("\n") + "\n"; };
  test("with an empty stdout capture and a head with no run, two lines at one seq whose runs are not strings are not copies", () => {
    const c = conforming();
    const vs = doctor({ ...c, stdout: "", receipt: replaceLine(runless(c.receipt), 3, note(4, "1"), note(4, "2")) });
    expect(rules(vs)).toEqual(["R2.envelope", "R3.invalid", "R4.no_bootstrap"]);
  });
  test("with an empty stdout capture and a head with no run, two lines at one seq with deeply nested runs are judged without overflowing", () => {
    const c = conforming();
    const vs = doctor({ ...c, stdout: "", receipt: replaceLine(runless(c.receipt), 3, note(4, nest(100_000, "1")), note(4, nest(100_000, "2"))) });
    expect(rules(vs)).toEqual(["R2.envelope", "R3.invalid", "R4.no_bootstrap"]);
  });
  test("with an empty stdout capture, copies of one event that share a deeply nested field agree without overflowing", () => {
    const c = conforming(); const run = '"01JD3KN8A3B6C1D4E9F2G7H5J8"'; const deep = `,"x":${nest(100_000, "1")}`;
    const vs = doctor({ ...c, stdout: "", stderr: note(4, run, deep) + "\n", receipt: replaceLine(c.receipt, 3, note(4, run, deep)) });
    expect(rules(vs)).toEqual(["R4.no_bootstrap"]);
  });
  test("with an empty stdout capture, copies of one event whose deeply nested fields differ disagree", () => {
    const c = conforming(); const run = '"01JD3KN8A3B6C1D4E9F2G7H5J8"';
    const vs = doctor({ ...c, stdout: "", stderr: note(4, run, `,"x":${nest(100_000, "1")}`) + "\n", receipt: replaceLine(c.receipt, 3, note(4, run, `,"x":${nest(100_000, "2")}`)) });
    expect(rules(vs)).toEqual(["R4.no_bootstrap", "R6.copies_disagree"]);
  });
  test("with an empty stdout capture, a line whose run is a deeply nested array is R6.run without overflowing", () => {
    const c = conforming();
    const vs = doctor({ ...c, stdout: "", receipt: replaceLine(c.receipt, 3, note(4, nestArray(100_000))) });
    expect(rules(vs)).toEqual(["R4.no_bootstrap", "R6.run"]);
  });
  test("with an empty stdout capture, an end whose seq is a deeply nested array is R7.end_not_final without overflowing", () => {
    const c = conforming();
    const end = lines(c.receipt)[6]!.replace('"seq":7', `"seq":${nestArray(100_000)}`);
    const vs = doctor({ ...c, stdout: "", receipt: replaceLine(c.receipt, 6, end) });
    expect(rules(vs)).toEqual(["R2.seq", "R3.invalid", "R4.no_bootstrap", "R7.end_not_final"]);
  });
  // Once the receipt's head names the run, R6 and R7 judge only that run's lines; a line of another
  // run is R6.run and nothing else (spec §1.3, §3.4).
  const foreign = '"01JD3KS9T4U8V1W5X2Y7Z3A6B9"';
  test("with an empty stdout capture, a line of another run at the receipt's seq is R6.run, not a copy that disagrees", () => {
    const c = conforming();
    const vs = doctor({ ...c, stdout: "", stderr: note(4, foreign) + "\n" });
    expect(rules(vs)).toEqual(["R4.no_bootstrap", "R6.run"]);
  });
  test("with an empty stdout capture, an error of another run neither moves the final seq nor answers status 2", () => {
    const c = conforming();
    const error = `{"event":"error","t":1795326412400,"seq":99,"run":${foreign},"producer":{"tool":"t","v":"0.1.0","hostname":"h"},"code":"x.failed","problem":"another run's error","_schema":{"id":"x.error","version":"1.0.0"}}\n`;
    const vs = doctor({ ...c, stdout: "", stderr: error, receipt: edit(c.receipt, 6, (o) => ({ ...o, status: 2 })) });
    expect(rules(vs)).toEqual(["R4.no_bootstrap", "R6.run", "R7.status2_no_error"]);
  });
  test("with an empty stdout capture, a line of another run after the receipt's end leaves the receipt without a final end", () => {
    // §5: a receipt is incomplete by its actual last line, whichever run that line names.
    const c = conforming();
    const vs = doctor({ ...c, stdout: "", receipt: c.receipt + note(8, foreign) + "\n" });
    expect(rules(vs)).toEqual(["R4.no_bootstrap", "R6.run", "R7.receipt_no_end"]);
  });
  test("with an empty stdout capture, an end of another run at the same seq does not stand in for this run's end in R8", () => {
    // An event is its (run, seq): the other run's end agrees with the redaction evidence and comes
    // first, and this run's end, which says redacted: false of a redacted receipt, is still judged.
    const c = conforming(); const rs = lines(c.receipt);
    const theirs = edit(rs[6]! + "\n", 0, (o) => ({ ...o, run: JSON.parse(foreign) })).trimEnd();
    const ours = edit(rs[6]! + "\n", 0, (o) => ({ ...o, redacted: false })).trimEnd();
    const vs = doctor({ ...c, stdout: "", receipt: [...rs.slice(0, 6), theirs, ours].join("\n") + "\n" });
    expect(rules(vs)).toEqual(["R4.no_bootstrap", "R6.run", "R8.redacted_aggregate"]);
  });
  test("with an empty stdout capture, a receipt whose only end is another run's has no end of its own", () => {
    const c = conforming();
    const vs = doctor({ ...c, stdout: "", receipt: edit(c.receipt, 6, (o) => ({ ...o, run: JSON.parse(foreign) })) });
    expect(rules(vs)).toEqual(["R4.no_bootstrap", "R6.run", "R7.receipt_no_end"]);
  });
  test("with an empty stdout capture, another run's end after this run's is not judged by R8", () => {
    // The last line is the other run's end, so the receipt is incomplete for this run (R7); that
    // end's redacted: false is not this run's evidence and is not judged against this receipt.
    const c = conforming();
    const theirs = edit(lines(c.receipt)[6]! + "\n", 0, (o) => ({ ...o, run: JSON.parse(foreign), redacted: false }));
    const vs = doctor({ ...c, stdout: "", receipt: c.receipt + theirs });
    expect(rules(vs)).toEqual(["R4.no_bootstrap", "R6.run", "R7.receipt_no_end"]);
  });
  test("with an empty stdout capture, lines of another run through a valid receipt are R6.run each and nothing else", () => {
    const c = conforming(); const rs = lines(c.receipt);
    const theirError = `{"event":"error","t":1795326412400,"seq":99,"run":${foreign},"producer":{"tool":"t","v":"0.1.0","hostname":"h"},"code":"x.failed","problem":"another run's error","_schema":{"id":"x.error","version":"1.0.0"}}`;
    const theirEnd = edit(rs[6]! + "\n", 0, (o) => ({ ...o, run: JSON.parse(foreign), status: 2, redacted: false })).trimEnd();
    const theirRedaction = edit(rs[5]! + "\n", 0, (o) => ({ ...o, run: JSON.parse(foreign) })).trimEnd();
    const receipt = [rs[0], rs[1], note(2, foreign), rs[2], theirError, rs[3], theirEnd, rs[4], theirRedaction, rs[5], rs[6]].join("\n") + "\n";
    const vs = doctor({ ...c, stdout: "", receipt });
    expect(rules(vs)).toEqual(["R4.no_bootstrap", "R6.run", "R6.run", "R6.run", "R6.run"]);
  });
  test("with an empty stdout capture, two receipt copies that disagree on a field the first copy lacks disagree", () => {
    // §1.3: any two copies that both carry a field agree on it, not only each copy and the first.
    // stderr's warning (seq 3) has no detail; the receipt holds it twice, with two different details.
    const c = conforming(); const rs = lines(c.receipt);
    const other = edit(rs[2]! + "\n", 0, (o) => ({ ...o, detail: { url: "[elsewhere]" } })).trimEnd();
    const vs = doctor({ ...c, stdout: "", receipt: [...rs.slice(0, 3), other, ...rs.slice(3)].join("\n") + "\n" });
    expect(rules(vs)).toEqual(["R4.no_bootstrap", "R6.copies_disagree", "R6.duplicate", "R6.duplicate"]);
  });
  // §5.4: a newline-terminated line is a line, whatever it holds; an unterminated fragment is not.
  test("with an empty stdout capture, a blank line after the receipt's end is its last line", () => {
    const c = conforming();
    expect(rules(doctor({ ...c, stdout: "", receipt: c.receipt + "\n" }))).toEqual(["R1.blank", "R4.no_bootstrap", "R7.receipt_no_end"]);
  });
  test("with an empty stdout capture, an unterminated fragment after the receipt's end is not its last line", () => {
    const c = conforming();
    expect(rules(doctor({ ...c, stdout: "", receipt: c.receipt + '{"event"' }))).toEqual(["R1.unterminated", "R4.no_bootstrap"]);
  });
  test("a malformed line after the receipt's end is its last line, with the streams", () => {
    const c = conforming();
    expect(rules(doctor({ ...c, receipt: c.receipt + "garbage\n" }))).toEqual(["R1.quarantined", "R7.receipt_no_end"]);
  });
  test("a blank line after the receipt's end is its last line when stdout has no end", () => {
    // The receipt's completeness is its own: it is judged whether or not stdout ends with end.
    const c = conforming();
    expect(rules(doctor({ ...c, stdout: edit(c.stdout, 2, () => null), receipt: c.receipt + "\n" }))).toEqual(["R1.blank", "R7.no_end", "R7.receipt_no_end"]);
  });
  test("a malformed line after the receipt's end is its last line, in a receipt alone", () => {
    const c = conforming();
    expect(rules(doctor({ receipt: c.receipt + "garbage\n" }))).toEqual(["R1.quarantined", "R7.receipt_no_end"]);
  });
  test("a receipt line of another run at a result's seq is not that result's copy (R9)", () => {
    const c = conforming();
    const vs = doctor({ ...c, receipt: edit(c.receipt, 1, (o) => ({ ...o, run: JSON.parse(foreign) })) });
    expect(rules(vs)).toEqual(["R6.run", "R9.not_retained"]);
  });
  test("in a receipt alone, a line of another run at a seq of this run's is R6.run, not a duplicate", () => {
    const c = conforming();
    const vs = doctor({ receipt: edit(c.receipt, 3, (o) => ({ ...o, seq: 5, run: JSON.parse(foreign) })) });
    expect(rules(vs)).toEqual(["R6.run"]);
  });
  // flyingrobots/parley-vous#350: the named-run rule on the bootstrapped path (the run the bootstrap
  // names) and in a receipt alone (the run its head names). A line of another run is R6.run and is
  // never the named run's R7, R8 or R9 evidence; the physical last line of stdout and of the receipt
  // must still be an `end` of the named run (§3.3, §5, §5.4).
  const theirError = (seq: number) => `{"event":"error","t":1795326412400,"seq":${seq},"run":${foreign},"producer":{"tool":"t","v":"0.1.0","hostname":"h"},"code":"x.failed","problem":"another run's error","_schema":{"id":"x.error","version":"1.0.0"}}`;
  const theirEnd = (r: string, extra: Record<string, unknown> = {}) => edit(lines(r)[6]! + "\n", 0, (o) => ({ ...o, run: JSON.parse(foreign), ...extra })).trimEnd();
  const status2 = (o: Record<string, unknown>) => ({ ...o, status: 2 });
  test("with the streams, an error of another run neither moves the final seq nor answers status 2", () => {
    const c = conforming();
    const vs = doctor({ stdout: edit(c.stdout, 2, status2), stderr: c.stderr + theirError(99) + "\n", receipt: edit(c.receipt, 6, status2) });
    expect(rules(vs)).toEqual(["R6.run", "R7.status2_no_error"]);
  });
  test("with the streams, an end of another run as stdout's last line does not end this run's stdout", () => {
    const c = conforming();
    const vs = doctor({ ...c, stdout: c.stdout + theirEnd(c.receipt) + "\n" });
    expect(rules(vs)).toEqual(["R6.run", "R7.no_end"]);
  });
  test("with the streams, an end of another run as the receipt's last line does not end this run's receipt", () => {
    const c = conforming();
    const vs = doctor({ ...c, receipt: c.receipt + theirEnd(c.receipt, { seq: 8 }) + "\n" });
    expect(rules(vs)).toEqual(["R6.run", "R7.receipt_no_end"]);
  });
  test("with the streams, an end of another run in the receipt is not this run's second end, nor judged by R8", () => {
    const c = conforming(); const rs = lines(c.receipt);
    const vs = doctor({ ...c, receipt: [...rs.slice(0, 6), theirEnd(c.receipt, { redacted: false }), rs[6]].join("\n") + "\n" });
    expect(rules(vs)).toEqual(["R6.run"]);
  });
  test("with the streams, a receipt head of another run does not answer this run's end.redacted", () => {
    // Codex round 1 on #354: the head's `redacted` is evidence only when the head is the named run's.
    // With it from another run and the redaction event gone, nothing of this run records a redaction,
    // so its end's redacted: true with status 0 is R8's finding (fail closed, §3.3).
    const c = conforming();
    const receipt = edit(edit(c.receipt, 5, () => null), 0, (o) => ({ ...o, run: JSON.parse(foreign) }));
    expect(rules(doctor({ ...c, receipt }))).toEqual(["R5.head_run", "R6.run", "R8.redacted_aggregate"]);
  });
  test("with the streams, a blank line after stdout's end is its last line", () => {
    const c = conforming();
    expect(rules(doctor({ ...c, stdout: c.stdout + "\n" }))).toEqual(["R1.blank", "R7.no_end"]);
  });
  test("with the streams, a malformed line after stdout's end is its last line", () => {
    const c = conforming();
    expect(rules(doctor({ ...c, stdout: c.stdout + "garbage\n" }))).toEqual(["R1.stdout_not_json", "R7.no_end"]);
  });
  test("in a receipt alone, an error of another run neither moves the final seq nor answers status 2", () => {
    const c = conforming(); const rs = lines(c.receipt);
    const vs = doctor({ receipt: [...rs.slice(0, 6), theirError(99), edit(rs[6]! + "\n", 0, status2).trimEnd()].join("\n") + "\n" });
    expect(rules(vs)).toEqual(["R6.run", "R7.status2_no_error"]);
  });
  test("in a receipt alone, an end of another run as its last line leaves it without a final end", () => {
    const c = conforming();
    expect(rules(doctor({ receipt: c.receipt + theirEnd(c.receipt, { seq: 8 }) + "\n" }))).toEqual(["R6.run", "R7.receipt_no_end"]);
  });
  test("in a receipt alone, an end of another run before this run's does not stand in for it in R8", () => {
    // The other run's end agrees with the redaction evidence and comes first; this run's end, which
    // says redacted: false of a redacted receipt, is the one judged.
    const c = conforming(); const rs = lines(c.receipt);
    const ours = edit(rs[6]! + "\n", 0, (o) => ({ ...o, redacted: false })).trimEnd();
    expect(rules(doctor({ receipt: [...rs.slice(0, 6), theirEnd(c.receipt), ours].join("\n") + "\n" }))).toEqual(["R6.run", "R8.redacted_aggregate"]);
  });
  test("in a receipt alone, a redaction of another run does not answer this run's end.redacted", () => {
    // This run's head carries no `redacted` and its redaction event is gone, so its end must say
    // redacted: false; the other run's redaction is not this run's evidence.
    const c = conforming(); const rs = lines(unredacted(c.receipt, 0));
    const theirRedaction = edit(lines(c.receipt)[5]! + "\n", 0, (o) => ({ ...o, run: JSON.parse(foreign) })).trimEnd();
    const ours = edit(rs[5]! + "\n", 0, (o) => ({ ...o, redacted: false })).trimEnd();
    expect(rules(doctor({ receipt: [...rs.slice(0, 5), theirRedaction, ours].join("\n") + "\n" }))).toEqual(["R6.run"]);
  });
  test("with an empty stdout capture, a receipt of a million events is judged without overflowing", () => {
    // Spreading a million values into one call exceeds the engine's stack (Bun 1.4.5 throws a
    // RangeError at 1,000,000 and not at 500,000), so the final seq is found without one.
    const c = conforming(); const rs = lines(c.receipt); const n = 1_000_000;
    const notes = Array.from({ length: n }, (_, i) => `{"event":"x.note","t":1795326412400,"seq":${7 + i},"run":"01JD3KN8A3B6C1D4E9F2G7H5J8","producer":{"tool":"t","v":"0.1.0","hostname":"h"},"_schema":{"id":"x.note","version":"1.0.0"}}`);
    const end = edit(rs[6] + "\n", 0, (o) => ({ ...o, seq: 7 + n }));
    const vs = doctor({ ...c, stdout: "", receipt: [...rs.slice(0, 6), ...notes].join("\n") + "\n" + end });
    expect(rules(vs)).toEqual(["R4.no_bootstrap"]);
    expect(summary(vs)).toMatchObject({ status: 0, lines: { receipt: n + 7 } });
  });
  // flyingrobots/parley-vous#346: the same million events on the other paths. Each mode finds a
  // run's extreme seq without spreading one argument per line.
  const million = 1_000_000;
  const millionNotes = () => Array.from({ length: million }, (_, i) => `{"event":"x.note","t":1795326412400,"seq":${7 + i},"run":"01JD3KN8A3B6C1D4E9F2G7H5J8","producer":{"tool":"t","v":"0.1.0","hostname":"h"},"_schema":{"id":"x.note","version":"1.0.0"}}`);
  const millionReceipt = (r: string) => { const rs = lines(r); return [...rs.slice(0, 6), ...millionNotes()].join("\n") + "\n" + edit(rs[6] + "\n", 0, (o) => ({ ...o, seq: 7 + million })); };
  test("with the streams, a receipt of a million events is judged without overflowing", () => {
    const c = conforming();
    const vs = doctor({ ...c, stdout: edit(c.stdout, 2, (o) => ({ ...o, seq: 7 + million })), receipt: millionReceipt(c.receipt) });
    expect(rules(vs)).toEqual([]);
    expect(summary(vs)).toMatchObject({ status: 0, lines: { receipt: million + 7 } });
  });
  test("a receipt alone of a million events is judged without overflowing", () => {
    const vs = doctor({ receipt: millionReceipt(read("conforming", "receipt")) });
    expect(rules(vs)).toEqual([]);
    expect(summary(vs)).toMatchObject({ status: 0, lines: { receipt: million + 7 } });
  });
  test("a segment holding a run of a million events is read without overflowing", () => {
    // seq 7 to 1,000,006 are present; seq 1 to 6 are not, so the lowest seq is 7 and there are no gaps.
    const vs = inspectSegment(millionNotes().join("\n") + "\n");
    expect(vs.at(-1)).toEqual({ event: "doctor.segment", passed: true, lines: million, runs: 1, projected: 0, gaps: 0, torn: 0, incomplete: 1 });
  });
  // flyingrobots/parley-vous#346: a message names a line's value by `describe`, never by String(),
  // which walks a nested array by recursion (JSON.parse reads 100,000 levels; String() overflows).
  const deepArray = nestArray(100_000);
  test("a bootstrap line whose event is a deeply nested array is R4.first_not_bootstrap without overflowing", () => {
    const c = conforming(); const first = lines(c.stdout)[0]!.replace('"event":"run"', `"event":${deepArray}`);
    const vs = doctor({ ...c, stdout: replaceLine(c.stdout, 0, first) });
    // R3: the bootstrap's schema wants a string event; R9: a line that is not the bootstrap needs a copy.
    expect(rules(vs)).toEqual(["R3.invalid", "R4.first_not_bootstrap", "R9.not_retained"]);
  });
  test("a startup failure whose run is a deeply nested array is judged without overflowing", () => {
    const s = read("startup-failed", "stderr");
    const vs = doctor({ stdout: read("startup-failed", "stdout"), stderr: lines(s)[0]!.replace(/"run":"[^"]*"/, `"run":${deepArray}`) + "\n" });
    // A run that is not a string is no run id, so the line is R6.run, as it was before; the
    // summary names the run by its kind.
    expect(rules(vs)).toEqual(["R3.invalid", "R6.run"]);
    expect(summary(vs)).toMatchObject({ event: "doctor.summary", run: "an array" });
  });
  test("a missing receipt announced at a deeply nested array is R5.receipt_missing without overflowing", () => {
    const c = conforming(); const first = lines(c.stdout)[0]!.replace(/"paths":\{[^}]*\}/, `"paths":{"receipt":${deepArray}}`);
    const vs = doctor({ ...c, stdout: replaceLine(c.stdout, 0, first), receipt: undefined, receiptPresent: false });
    expect(vs.filter((v) => v.event === "doctor.violation").map((v) => [v.rule, v.problem])).toEqual([["R3.invalid", expect.any(String)], ["R5.receipt_missing", "receipt announced at an array does not exist"]]);
  });
  test("with the streams, an end whose seq is a deeply nested array is R7.end_not_final without overflowing", () => {
    const c = conforming(); const end = lines(c.stdout)[2]!.replace('"seq":7', `"seq":${deepArray}`);
    const vs = doctor({ ...c, stdout: replaceLine(c.stdout, 2, end) });
    expect(rules(vs)).toEqual(["R2.seq", "R3.invalid", "R7.end_not_final", "R7.end_seq"]);
  });
  test("with the streams, a line not retained whose event is a deeply nested array is R9.not_retained without overflowing", () => {
    // stderr's warning (seq 3) with its receipt copy removed, so nothing retains it.
    const c = conforming(); const warning = lines(c.stderr)[0]!.replace('"event":"warning"', `"event":${deepArray}`);
    const vs = doctor({ ...c, stderr: warning + "\n", receipt: edit(c.receipt, 2, () => null) });
    expect(rules(vs)).toEqual(["R3.invalid", "R9.not_retained"]);
  });
  test("in a receipt alone, a line whose run is a deeply nested array is R6.run without overflowing", () => {
    const c = conforming();
    expect(rules(doctor({ receipt: replaceLine(c.receipt, 3, note(4, deepArray)) }))).toEqual(["R6.run"]);
  });
  test("in a receipt alone, an end whose seq is a deeply nested array is R7.end_not_final without overflowing", () => {
    const c = conforming(); const end = lines(c.receipt)[6]!.replace('"seq":7', `"seq":${deepArray}`);
    expect(rules(doctor({ receipt: replaceLine(c.receipt, 6, end) }))).toEqual(["R2.seq", "R3.invalid", "R7.end_not_final"]);
  });
  // flyingrobots/parley-vous#355: a segment's projection names its transform and digest only when
  // they are strings; any other value is a finding named by its kind, never put through String().
  for (const field of ["name", "sha256"] as const) {
    test(`a segment whose transform ${field} is a deeply nested array reports the field and has no projection line`, () => {
      const run = "01JD3KN8A3B6C1D4E9F2G7H5J8";
      const fields = { name: '"drop-detail"', sha256: `"${"a".repeat(64)}"`, [field]: deepArray };
      const seg =
        `{"event":"history.transform","t":1,"seq":1,"run":"${run}","name":${fields.name},"sha256":${fields.sha256},"_schema":{"id":"parley-vous.history.transform","version":"1.0.0"}}\n` +
        JSON.stringify({ event: "end", t: 2, seq: 2, run, status: 0, receipt: "/w/r.jsonl", redacted: false, _schema: { id: "parley-vous.end", version: "1.0.0" } }) + "\n";
      const vs = inspectSegment(seg);
      expect(vs.filter((v) => v.event === "doctor.violation")).toEqual([{ event: "doctor.violation", rule: "R3.invalid", section: "§4.5", stream: "history", line: 1, problem: `history.transform ${field} is not a string (an array)` }]);
      expect(vs.filter((v) => v.event === "doctor.projection")).toEqual([]);
      expect(vs.at(-1)).toEqual({ event: "doctor.segment", passed: false, lines: 2, runs: 1, projected: 1, gaps: 0, torn: 0, incomplete: 0 });
    });
  }
  // Codex round 1 on #364: the finding names a non-string name or sha256 by its kind alone, never
  // by its value, scalars included.
  const kinds: [string, string, string][] = [
    ['"name":987654321', "name", "a number"], ['"sha256":true', "sha256", "a boolean"], ['"name":null', "name", "null"],
    ['"sha256":{"a":1}', "sha256", "an object"], ['"name":[1]', "name", "an array"], ["", "sha256", "missing"],
  ];
  for (const [value, field, kind] of kinds) {
    test(`a segment whose transform ${field} is ${kind} reports the field by its kind alone`, () => {
      const run = "01JD3KN8A3B6C1D4E9F2G7H5J8";
      const fields = { name: '"name":"drop-detail"', sha256: field === "sha256" && !value ? "" : `"sha256":"${"a".repeat(64)}"`, [field]: value };
      const seg = `{"event":"history.transform","t":1,"seq":1,"run":"${run}",${[fields.name, fields.sha256].filter(Boolean).join(",")},"_schema":{"id":"parley-vous.history.transform","version":"1.0.0"}}\n`;
      const vs = inspectSegment(seg);
      expect(vs.filter((v) => v.event === "doctor.violation").map((v) => v.problem)).toEqual([`history.transform ${field} is not a string (${kind})`]);
      expect(vs.filter((v) => v.event === "doctor.projection")).toEqual([]);
    });
  }
  test("in a receipt alone whose seqs are all negative, the end at the greatest of them is final", () => {
    // Codex round 1 on #352: the final seq is the greatest integer seq present (-2 here), not a floor
    // of -1. Each negative seq is R2.seq's finding (§1.3), and R3's for the head and end schemas.
    const rs = lines(read("conforming", "receipt"));
    const receipt = [edit(rs[0]! + "\n", 0, (o) => ({ ...o, seq: -3 })), edit(rs[6]! + "\n", 0, (o) => ({ ...o, seq: -2 }))].join("");
    expect(rules(doctor({ receipt }))).toEqual(["R2.seq", "R2.seq", "R3.invalid", "R3.invalid"]);
  });
  test("a receipt alone that does not exist is a violation, not a pass", () => {
    expect(rules(doctor({ receipt: undefined, receiptPresent: false }))).toEqual(["R5.receipt_missing"]);
  });
  for (const [name, mutate, expected] of receiptAlone) {
    test(`detects in a receipt alone: ${name}`, () => {
      expect(rules(doctor({ receipt: mutate(read("conforming", "receipt")) }))).toEqual([...expected].sort());
    });
  }

  const cases: [string, (c: ReturnType<typeof conforming>) => Partial<ReturnType<typeof conforming>>, string[]][] = [
    ["missing end on stdout", (c) => ({ stdout: edit(c.stdout, 2, () => null) }), ["R7.no_end"]],
    ["missing end in the receipt only", (c) => ({ receipt: edit(c.receipt, 6, () => null) }), ["R7.receipt_no_end", "R9.not_retained"]],
    ["non-JSON line on stderr is quarantined", (c) => ({ stderr: c.stderr + "node: deprecation warning\n" }), ["R1.quarantined"]],
    ["non-JSON line on stdout is a contract failure", (c) => ({ stdout: c.stdout.replace("\n{\"event\":\"end\"", "\nprogress 40/120\n{\"event\":\"end\"") }), ["R1.stdout_not_json"]],
    ["unterminated final line is ignored and reported", (c) => ({ stderr: c.stderr + '{"event":"warning"' }), ["R1.unterminated"]],
    ["bootstrap not first", (c) => ({ stdout: lines(c.stdout).slice(1, 2).concat(lines(c.stdout)[0] ?? "", lines(c.stdout)[2] ?? "").join("\n") + "\n" }), ["R4.bootstrap_seq", "R4.first_not_bootstrap", "R5.head_tool"]],
    ["bootstrap mirrored into the receipt", (c) => ({ receipt: lines(c.stdout)[0] + "\n" + c.receipt }), ["R4.bootstrap_mirrored", "R5.head_first"]],
    ["seq collision with a different event", (c) => ({ receipt: edit(c.receipt, 3, (o) => ({ ...o, seq: 3 })) }), ["R6.copies_disagree", "R6.duplicate"]],
    ["copies disagree on a shared field", (c) => ({ receipt: edit(c.receipt, 1, (o) => ({ ...o, value: 6 })) }), ["R6.copies_disagree"]],
    ["a line from another run", (c) => ({ receipt: edit(c.receipt, 3, (o) => ({ ...o, run: "01JD3KS9T4U8V1W5X2Y7Z3A6B9" })) }), ["R6.run"]],
    ["result not retained in the receipt", (c) => ({ receipt: edit(c.receipt, 1, () => null) }), ["R9.not_retained"]],
    ["end.redacted disagrees with the receipt", (c) => ({ stdout: edit(c.stdout, 2, (o) => ({ ...o, redacted: false })), receipt: edit(c.receipt, 6, (o) => ({ ...o, redacted: false })) }), ["R8.redacted_aggregate"]],
    ["status 2 with no error", (c) => ({ stdout: edit(c.stdout, 2, (o) => ({ ...o, status: 2 })), receipt: edit(c.receipt, 6, (o) => ({ ...o, status: 2 })) }), ["R7.status2_no_error"]],
    ["an event after end", (c) => ({ receipt: c.receipt + '{"event":"receipt.step","t":1795326412402,"seq":8,"run":"01JD3KN8A3B6C1D4E9F2G7H5J8","producer":{"tool":"t","v":"0.1.0","hostname":"h"},"decision":"late","because":"x","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}\n' }), ["R7.after_end", "R7.end_not_final", "R7.receipt_no_end"]],
    ["unknown exact pair is reported, never validated", (c) => ({ stderr: edit(c.stderr, 0, (o) => ({ ...o, _schema: { id: "parley-vous.warning", version: "1.4.0" } })), receipt: edit(c.receipt, 2, (o) => ({ ...o, _schema: { id: "parley-vous.warning", version: "1.4.0" } })) }), ["R3.unknown_pair", "R3.unknown_pair"]],
    ["a line that fails its exact schema", (c) => ({ stderr: edit(c.stderr, 0, (o) => ({ ...o, problem: "" })), receipt: edit(c.receipt, 2, (o) => ({ ...o, problem: "" })) }), ["R3.invalid", "R3.invalid"]],
    ["missing envelope field", (c) => ({ receipt: edit(c.receipt, 3, (o) => { const { run, ...rest } = o; return rest; }) }), ["R2.envelope", "R3.invalid", "R6.run"]],
    ["receipt head from another tool", (c) => ({ receipt: edit(c.receipt, 0, (o) => ({ ...o, v: "0.3.0" })) }), ["R5.head_tool"]],
    ["announced receipt does not exist", (c) => ({ receipt: undefined, receiptPresent: false }), ["R5.receipt_missing"]],
  ];
  for (const [name, mutate, expected] of cases) {
    test(`detects: ${name}`, () => {
      const c = conforming(); const input = { ...c, ...mutate(c) };
      expect(rules(doctor(input))).toEqual([...expected].sort());
    });
  }
});
