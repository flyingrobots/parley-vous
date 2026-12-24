#!/usr/bin/env bun
// The migration oracle for the core's doctor (flyingrobots/parley-vous#436): each case is a
// captured run built from the doctor's fixtures, written under CASES_DIR as the files the doctor
// reads, beside `oracle.json`, which is what scripts/doctor.ts says of it. The Rust core's doctor
// is tested against these files (crates/parley-vous-core/tests/doctor_oracle.rs); a case where
// the specification says the TypeScript doctor is wrong carries a hand-written `divergence.json`
// instead, which this script never writes. `bun run scripts/doctor-oracle.ts` writes the cases;
// scripts/doctor-oracle.test.ts fails when a committed case is not what this script writes.

import { readFileSync } from "node:fs";
import { doctor, type Summary, type Verdict, type Violation } from "./doctor.ts";

export const CASES_DIR = "crates/parley-vous-core/tests/fixtures/doctor";

/** One captured run: the streams given, and a receipt that is given, absent (named and missing) or not named. */
export interface Case {
  name: string;
  stdout?: string;
  stderr?: string;
  receipt?: string;
  receiptAbsent?: boolean;
}

const F = "scripts/fixtures/doctor";
const read = (c: string, s: string) => readFileSync(`${F}/${c}/${s}.jsonl`, "utf8");
const lines = (s: string) => s.split("\n").filter(Boolean);
const edit = (s: string, i: number, f: (o: Record<string, unknown>) => Record<string, unknown> | null) => {
  const ls = lines(s); const o = JSON.parse(ls[i] ?? ""); const r = f(o);
  if (r === null) ls.splice(i, 1); else ls[i] = JSON.stringify(r);
  return ls.join("\n") + "\n";
};
const replaceLine = (s: string, i: number, ...with_: string[]) => { const ls = lines(s); ls.splice(i, 1, ...with_); return ls.join("\n") + "\n"; };
const unredacted = (r: string, status: number) => {
  const head = edit(r, 0, (o) => { const { redacted: _, ...rest } = o; return rest; });
  return edit(edit(head, 5, () => null), 5, (o) => ({ ...o, status, redacted: true }));
};
const runless = (r: string) => edit(r, 0, (o) => { const { run: _, ...rest } = o; return rest; });
const RUN = "01JD3KN8A3B6C1D4E9F2G7H5J8";
const FOREIGN = "01JD3KS9T4U8V1W5X2Y7Z3A6B9";
const late = `{"event":"receipt.step","t":1795326412402,"seq":8,"run":"${RUN}","producer":{"tool":"count","v":"0.1.0","hostname":"unknown"},"decision":"late","because":"x","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}\n`;
const note = (seq: number, run: string, extra = "") => `{"event":"x.note","t":1795326412353,"seq":${seq},"run":${run},"producer":{"tool":"count","v":"0.1.0","hostname":"unknown"}${extra},"_schema":{"id":"x.note","version":"1.0.0"}}`;
const nest = (depth: number, leaf: string) => '{"a":'.repeat(depth) + leaf + "}".repeat(depth);

type Streams = { stdout: string; stderr: string; receipt: string };
const conforming = (): Streams => ({ stdout: read("conforming", "stdout"), stderr: read("conforming", "stderr"), receipt: read("conforming", "receipt") });

/** Cases over the three streams, each a change to the conforming run (doctor.test.ts's "detects" table and its neighbours). */
const STREAMS: [string, (c: Streams) => Partial<Case>][] = [
  ["conforming", () => ({})],
  ["stdout-no-end", (c) => ({ stdout: edit(c.stdout, 2, () => null) })],
  ["receipt-no-end", (c) => ({ receipt: edit(c.receipt, 6, () => null) })],
  ["stderr-not-json", (c) => ({ stderr: c.stderr + "node: deprecation warning\n" })],
  ["stdout-not-json", (c) => ({ stdout: c.stdout.replace("\n{\"event\":\"end\"", "\nprogress 40/120\n{\"event\":\"end\"") })],
  ["stderr-unterminated", (c) => ({ stderr: c.stderr + '{"event":"warning"' })],
  ["stderr-blank", (c) => ({ stderr: c.stderr + "\n" })],
  ["bootstrap-not-first", (c) => ({ stdout: lines(c.stdout).slice(1, 2).concat(lines(c.stdout)[0] ?? "", lines(c.stdout)[2] ?? "").join("\n") + "\n" })],
  ["bootstrap-mirrored", (c) => ({ receipt: lines(c.stdout)[0] + "\n" + c.receipt })],
  ["seq-collision", (c) => ({ receipt: edit(c.receipt, 3, (o) => ({ ...o, seq: 3 })) })],
  ["copies-disagree", (c) => ({ receipt: edit(c.receipt, 1, (o) => ({ ...o, value: 6 })) })],
  ["another-run", (c) => ({ receipt: edit(c.receipt, 3, (o) => ({ ...o, run: FOREIGN })) })],
  ["result-not-retained", (c) => ({ receipt: edit(c.receipt, 1, () => null) })],
  ["redacted-disagrees", (c) => ({ stdout: edit(c.stdout, 2, (o) => ({ ...o, redacted: false })), receipt: edit(c.receipt, 6, (o) => ({ ...o, redacted: false })) })],
  ["redacted-closed-4", (c) => ({ stdout: edit(c.stdout, 2, (o) => ({ ...o, status: 4 })), receipt: unredacted(c.receipt, 4) })],
  ["status-2-no-error", (c) => ({ stdout: edit(c.stdout, 2, (o) => ({ ...o, status: 2 })), receipt: edit(c.receipt, 6, (o) => ({ ...o, status: 2 })) })],
  ["status-0-with-error", (c) => {
    const error = `{"event":"error","t":1795326412371,"seq":3,"run":"${RUN}","producer":{"tool":"count","v":"0.1.0","hostname":"unknown"},"code":"x.failed","problem":"it failed","_schema":{"id":"parley-vous.error","version":"1.0.0"}}`;
    return { stderr: error + "\n", receipt: replaceLine(c.receipt, 2, error) };
  }],
  ["event-after-end", (c) => ({ receipt: c.receipt + late })],
  ["unknown-pair", (c) => ({ stderr: edit(c.stderr, 0, (o) => ({ ...o, _schema: { id: "parley-vous.warning", version: "1.4.0" } })), receipt: edit(c.receipt, 2, (o) => ({ ...o, _schema: { id: "parley-vous.warning", version: "1.4.0" } })) })],
  ["schema-invalid", (c) => ({ stderr: edit(c.stderr, 0, (o) => ({ ...o, problem: "" })), receipt: edit(c.receipt, 2, (o) => ({ ...o, problem: "" })) })],
  ["envelope-missing", (c) => ({ receipt: edit(c.receipt, 3, (o) => { const { run: _, ...rest } = o; return rest; }) })],
  ["head-tool", (c) => ({ receipt: edit(c.receipt, 0, (o) => ({ ...o, v: "0.3.0" })) })],
  ["head-run", (c) => ({ receipt: edit(c.receipt, 0, (o) => ({ ...o, run: FOREIGN })) })],
  ["receipt-absent", () => ({ receipt: undefined, receiptAbsent: true })],
  ["stdout-blank-after-end", (c) => ({ stdout: c.stdout + "\n" })],
  ["receipt-garbage-after-end", (c) => ({ receipt: c.receipt + "garbage\n" })],
  ["stdout-end-of-another-run", (c) => ({ stdout: c.stdout + JSON.stringify({ ...JSON.parse(lines(c.stdout)[2] ?? ""), run: FOREIGN }) + "\n" })],
  ["stderr-duplicate", (c) => ({ stderr: c.stderr + c.stderr })],
  ["empty-stdout", () => ({ stdout: "" })],
  ["empty-stdout-head-not-first", (c) => ({ stdout: "", receipt: edit(c.receipt, 0, () => null) })],
  ["empty-stdout-status-2", (c) => ({ stdout: "", receipt: edit(c.receipt, 6, (o) => ({ ...o, status: 2 })) })],
  ["empty-stdout-second-end", (c) => ({ stdout: "", receipt: edit(c.receipt, 6, (o) => ({ ...o, seq: 8 })) + lines(c.receipt)[6] + "\n" })],
  ["empty-stdout-runless-duplicate", (c) => { const ls = lines(runless(c.receipt)); ls.splice(4, 0, ls[3] ?? ""); return { stdout: "", receipt: ls.join("\n") + "\n" }; }],
  ["empty-stdout-redacted-false", (c) => ({ stdout: "", receipt: edit(c.receipt, 6, (o) => ({ ...o, status: 4, redacted: false })) })],
  ["empty-stdout-foreign-error", (c) => ({ stdout: "", stderr: `{"event":"error","t":1795326412400,"seq":99,"run":"${FOREIGN}","code":"x.failed","problem":"another run's error","_schema":{"id":"x.error","version":"1.0.0"}}\n`, receipt: edit(c.receipt, 6, (o) => ({ ...o, status: 2 })) })],
  // Divergences: the specification rules on these, and the TypeScript doctor does not follow it.
  ["repeated-member-name", (c) => ({ stderr: lines(c.stderr)[0]!.replace('"code":', '"code":"x.y","code":') + "\n" })],
  ["t-written-with-a-fraction", (c) => ({ stderr: lines(c.stderr)[0]!.replace('"t":1795326412370', '"t":1795326412370.0') + "\n" })],
  ["t-above-the-largest-integer", (c) => ({ stdout: replaceLine(c.stdout, 1, lines(c.stdout)[1]!.replace('"t":1795326412380', '"t":9007199254740993')), receipt: replaceLine(c.receipt, 1, lines(c.receipt)[1]!.replace('"t":1795326412380', '"t":9007199254740993')) })],
  ["end-receipt-not-absolute", (c) => ({ stdout: edit(c.stdout, 2, (o) => ({ ...o, receipt: "receipts/r.jsonl" })), receipt: edit(c.receipt, 6, (o) => ({ ...o, receipt: "receipts/r.jsonl" })) })],
  ["seq-below-zero", (c) => ({ stderr: edit(c.stderr, 0, (o) => ({ ...o, seq: -1 })) })],
  ["deeply-nested-line", (c) => ({ stdout: "", receipt: replaceLine(c.receipt, 3, note(4, `"${RUN}"`, `,"x":${nest(200, "1")}`)) })],
];

/** Cases of a receipt read alone, with no streams beside it. */
const ALONE: [string, (r: string) => string][] = [
  ["alone-conforming", (r) => r],
  ["alone-no-end", (r) => edit(r, 6, () => null)],
  ["alone-head-not-first", (r) => edit(r, 0, () => null)],
  ["alone-event-after-end", (r) => r + late],
  ["alone-status-2-no-error", (r) => edit(r, 6, (o) => ({ ...o, status: 2 }))],
  ["alone-redacted-false", (r) => edit(r, 6, (o) => ({ ...o, redacted: false }))],
  ["alone-redacted-closed-0", (r) => unredacted(r, 0)],
  ["alone-redacted-closed-4", (r) => unredacted(r, 4)],
  ["alone-another-run", (r) => edit(r, 3, (o) => ({ ...o, run: FOREIGN }))],
  ["alone-garbage-after-end", (r) => r + "garbage\n"],
  ["alone-negative-seqs", (r) => { const rs = lines(r); return [edit(rs[0]! + "\n", 0, (o) => ({ ...o, seq: -3 })), edit(rs[6]! + "\n", 0, (o) => ({ ...o, seq: -2 }))].join(""); }],
];

export function cases(): Case[] {
  const out: Case[] = [];
  for (const [name, change] of STREAMS) out.push({ name, ...conforming(), ...change(conforming()) });
  out.push({ name: "startup-failed", stdout: read("startup-failed", "stdout"), stderr: read("startup-failed", "stderr") });
  // A `parley-vous open --help` run of the crate's command, its working directory renamed /work/site.
  const help = { stdout: read("discovery", "stdout"), stderr: read("discovery", "stderr"), receipt: read("discovery", "receipt") };
  const withoutStartupSchema = (s: string) => lines(s).filter((l) => { const o = JSON.parse(l); return !(o.event === "schema" && o.id === "parley-vous.startup.failed"); }).join("\n") + "\n";
  out.push({ name: "discovery", ...help });
  out.push({ name: "discovery-no-startup-schema", ...help, stdout: withoutStartupSchema(help.stdout), receipt: withoutStartupSchema(help.receipt) });
  for (const [name, change] of ALONE) out.push({ name, receipt: change(read("conforming", "receipt")) });
  out.push({ name: "alone-absent", receiptAbsent: true });
  return out;
}

/** What the TypeScript doctor says of a case: each violation where it is, and the summary. */
export function oracle(c: Case) {
  const vs: Verdict[] = doctor({ stdout: c.stdout, stderr: c.stderr, receipt: c.receipt, receiptPresent: c.receiptAbsent ? false : c.receipt === undefined ? undefined : true });
  const findings = vs.filter((v): v is Violation => v.event === "doctor.violation").map(({ rule, section, stream, line }) => ({ rule, section, stream, line }));
  const { passed, violations, lines: counts, run, status, partial } = vs[vs.length - 1] as Summary;
  return { findings, summary: { passed, violations, lines: counts, run, status, partial } };
}

/** The files a case is written as, by name within its directory. */
export function files(c: Case): Map<string, string> {
  const out = new Map<string, string>();
  for (const s of ["stdout", "stderr", "receipt"] as const) { const text = c[s]; if (text !== undefined) out.set(`${s}.jsonl`, text); }
  if (c.receiptAbsent) out.set("receipt.absent", "");
  out.set("oracle.json", JSON.stringify(oracle(c), null, 2) + "\n");
  return out;
}

if (import.meta.main) {
  const { mkdirSync, writeFileSync } = await import("node:fs");
  for (const c of cases()) {
    const dir = `${CASES_DIR}/${c.name}`;
    mkdirSync(dir, { recursive: true });
    for (const [name, text] of files(c)) writeFileSync(`${dir}/${name}`, text);
  }
}
