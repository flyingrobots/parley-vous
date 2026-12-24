#!/usr/bin/env bun
// parley doctor: checks a captured run (stdout, stderr, receipt) against the specification and
// names the violated rule and the offending line. Output is JSON Lines; --human switches to prose.
// This is repository tooling (see AGENTS.md): it reads parley output and does not itself claim to
// be a conforming parley program until the writer library (flyingrobots/parley#1) exists.
//
// Exit: 0 conforming, 1 violations found, 2 the check could not run.

import Ajv2020 from "ajv/dist/2020.js";
import addFormats from "ajv-formats";
import { readFileSync, existsSync } from "node:fs";
import { loadSchemas } from "./check-examples.ts";
import { PARLEY_VOUS_FORMATS } from "../packages/parley-vous/src/write/check.ts";

export const OUTPUT_SCHEMA = { id: "parley-vous.tooling.doctor", version: "1.1.0" } as const;
export type Stream = "stdout" | "stderr" | "receipt";
/** A segment of the shared history stream (spec §8) is a fourth thing a line can come from. */
export type Source = Stream | "history";
export interface Violation { event: "doctor.violation"; rule: string; section: string; stream: Source; line: number; problem: string }
export interface Summary { event: "doctor.summary"; passed: boolean; violations: number; lines: Record<Stream, number>; run: string | null; status: number | null; partial: number }
/** A run whose copy in a segment is a projection, and what projected it (spec §8, informative). */
export interface Projection { event: "doctor.projection"; run: string; name: string; sha256: string; line: number }
/** A seq a run's copy in a segment does not carry: a withheld line, or one stored as a sidecar. */
export interface Gap { event: "doctor.gap"; run: string; seq: number }
export interface SegmentSummary { event: "doctor.segment"; passed: boolean; lines: number; runs: number; projected: number; gaps: number; torn: number; incomplete: number }
export type Verdict = Violation | Summary;
export type SegmentVerdict = Violation | Projection | Gap | SegmentSummary;

interface Line { stream: Source; n: number; raw: string; obj?: Record<string, unknown>; }
const ENVELOPE = ["event", "t", "seq", "run", "producer", "_schema"] as const;

export function splitLines(stream: Source, text: string): { lines: Line[]; unterminated: Line | null } {
  // §1.4 and §5.4: a line is newline-terminated; a trailing fragment is not a line.
  const parts = text.split("\n");
  const last = parts.pop() ?? "";
  const lines = parts.map((raw, i) => ({ stream, n: i + 1, raw }));
  const unterminated = last.length ? { stream, n: parts.length + 1, raw: last } : null;
  return { lines, unterminated };
}

function parse(l: Line): Record<string, unknown> | null {
  try { const v = JSON.parse(l.raw); return v && typeof v === "object" && !Array.isArray(v) ? v : null; } catch { return null; }
}

export function doctor(input: { stdout?: string; stderr?: string; receipt?: string; receiptPresent?: boolean }, schemasDir = "schemas"): Verdict[] {
  const out: Violation[] = [];
  const V = (rule: string, section: string, stream: Source, line: number, problem: string) => out.push({ event: "doctor.violation", rule, section, stream, line, problem });
  const index = loadSchemas(schemasDir);
  const ajv = new Ajv2020({ strict: false, allErrors: true }); addFormats(ajv); for (const name of PARLEY_VOUS_FORMATS) ajv.addFormat(name, true); // spec §4.7: the core decides them
  const compiled = new Map<string, ReturnType<typeof ajv.compile>>();
  const validateExact = (key: string, obj: unknown) => { let v = compiled.get(key); if (!v) { v = ajv.compile(index.byKey.get(key)!); compiled.set(key, v); } return v(obj) ? null : (v.errors ?? []).map((e) => `${e.instancePath || "/"} ${e.message}`).join("; "); };

  const streams: Stream[] = ["stdout", "stderr", "receipt"];
  const all: Line[] = []; const counts: Record<Stream, number> = { stdout: 0, stderr: 0, receipt: 0 };
  let partial = 0;
  for (const s of streams) {
    const text = input[s]; if (text === undefined) continue;
    const { lines, unterminated } = splitLines(s, text);
    counts[s] = lines.length;
    if (unterminated) V("R1.unterminated", "§5.4", s, unterminated.n, `final line has no newline; ignored as not written`);
    for (const l of lines) {
      if (l.raw.trim() === "") { V("R1.blank", "§1.1", s, l.n, "blank line"); continue; }
      const obj = parse(l);
      if (!obj) { V(s === "stdout" ? "R1.stdout_not_json" : "R1.quarantined", s === "stdout" ? "§1" : "§1.4", s, l.n, s === "stdout" ? "not a JSON object on stdout: contract failure" : "not a JSON object; quarantined, not a protocol line"); continue; }
      l.obj = obj; all.push(l);
    }
  }

  // R2 envelope on every protocol line
  for (const l of all) {
    const o = l.obj!;
    for (const k of ENVELOPE) if (!(k in o)) V("R2.envelope", "§1.3", l.stream, l.n, `missing ${k}`);
    if ("t" in o && !(Number.isInteger(o.t) && (o.t as number) >= 0)) V("R2.t", "§1.3", l.stream, l.n, "t is not a non-negative integer");
    if ("seq" in o && !(Number.isInteger(o.seq) && (o.seq as number) >= 0)) V("R2.seq", "§1.3", l.stream, l.n, "seq is not a non-negative integer");
    const sch = o._schema as Record<string, unknown> | undefined;
    if (sch && (typeof sch.id !== "string" || typeof sch.version !== "string")) V("R2.schema_shape", "§1.3", l.stream, l.n, "_schema needs string id and version");
  }

  // R3 exact-pair validation for parley-vous.* ids; tool-owned ids are partial
  for (const l of all) {
    const o = l.obj!; const sch = o._schema as { id?: string; version?: string } | undefined;
    if (!sch || typeof sch.id !== "string" || typeof sch.version !== "string") continue;
    if (!sch.id.startsWith("parley-vous.")) { partial++; continue; }
    const key = `${sch.id}@${sch.version}`;
    if (!index.byKey.has(key)) { V("R3.unknown_pair", "§4.5", l.stream, l.n, `no schema for ${key}; reported as unvalidated, never as validated`); partial++; continue; }
    const err = validateExact(key, o); if (err) V("R3.invalid", "§4.5", l.stream, l.n, `${key}: ${err}`);
  }

  // R4 bootstrap or startup failure
  const stdout = all.filter((l) => l.stream === "stdout"); const stderr = all.filter((l) => l.stream === "stderr"); const receipt = all.filter((l) => l.stream === "receipt");
  let run: string | null = null; let boot: Record<string, unknown> | null = null;
  // A receipt read alone: the record of a run whose streams were prose under --human (§1.1), or one
  // whose streams were not kept. The rules that need stdout are not applicable and are not run.
  const receiptOnly = input.stdout === undefined && input.stderr === undefined && (input.receipt !== undefined || input.receiptPresent === false);
  if (receiptOnly) {
    if (input.receipt === undefined) V("R5.receipt_missing", "§3.1", "receipt", 0, "the receipt to check does not exist");
    const alone = input.receipt === undefined ? { run: null, status: null } : receiptAlone(receipt, counts.receipt, V);
    return [...out, { event: "doctor.summary", passed: out.length === 0, violations: out.length, lines: counts, run: alone.run, status: alone.status, partial }];
  }
  const startup = stderr.find((l) => l.obj!.event === "startup.failed");
  if (startup) {
    run = describe(startup.obj!.run ?? "");
    if (stdout.length || receipt.length || stderr.length > 1) V("R4.startup_alone", "§3.2", "stderr", startup.n, "startup.failed must be the only line the run emits");
    if (startup.obj!.seq !== 0) V("R4.startup_seq", "§3.2", "stderr", startup.n, "startup.failed is seq 0");
  } else {
    const first = stdout[0];
    if (!first) V("R4.no_bootstrap", "§3.1", "stdout", 0, "no stdout lines; a run that bootstrapped has at least the bootstrap line and end");
    else {
      boot = first.obj!;
      if (boot.event !== "run") V("R4.first_not_bootstrap", "§3.1", "stdout", first.n, `first stdout line is ${describe(boot.event)}, not the bootstrap line`);
      if (boot.seq !== 0) V("R4.bootstrap_seq", "§1.3", "stdout", first.n, "bootstrap line is seq 0");
      run = typeof boot.run === "string" ? boot.run : null;
      if (receipt.some((l) => l.obj!.event === "run")) V("R4.bootstrap_mirrored", "§3.1", "receipt", receipt.find((l) => l.obj!.event === "run")!.n, "bootstrap line is stdout only");
    }
  }

  // A receipt with no bootstrap and no startup failure beside it: a failed bootstrap write (§3.4)
  // can leave an empty stdout and a receipt that ends with status 4. R4 has reported the missing
  // bootstrap; R5, R6 and R7 judge the receipt as when it is checked alone, under the run its head
  // names (or its first line's, when the head is missing).
  const unbootstrapped = !boot && !startup && input.receipt !== undefined;
  if (unbootstrapped) { const named = receipt[0]?.obj?.run; run = typeof named === "string" ? named : null; }
  // The named-run rule, on every path that judges a run. The named run is the bootstrap's `run`, or,
  // with no bootstrap, the receipt head's, and every R7, R8 and R9 judgement is about it alone. A line of another run is reported as R6.run and is excluded from
  // the named run's evidence: it never satisfies or receives the named run's R7 or R8 judgements, and
  // its status, `redacted` and errors are never used. The checks that stand on their own still apply
  // to it: R6's copy checks under its own (run, seq), and the receipt's physical last line, which
  // is complete only if it is an `end` of the named run. With no run named, every line is evidence.
  const ofNamedRun = (l: Line) => !(boot || unbootstrapped) || run === null || l.obj!.run === run;

  // R5 receipt head
  if ((boot || unbootstrapped) && input.receipt !== undefined) {
    const headLine = receipt[0]; const head = headLine?.obj;
    if (!headLine || !head || head.event !== "receipt.head") V("R5.head_first", "§5", "receipt", headLine?.n ?? 0, "first receipt line is not receipt.head");
    else {
      if (boot && head.run !== boot.run) V("R5.head_run", "§5", "receipt", headLine.n, "receipt head run differs from bootstrap");
      if (boot && (head.tool !== boot.tool || head.v !== boot.v)) V("R5.head_tool", "§5", "receipt", headLine.n, "receipt head tool/v differ from bootstrap");
      if (head.seq !== 1 && head.seq !== undefined && !(Number.isInteger(head.seq) && (head.seq as number) >= 1)) V("R5.head_seq", "§1.3", "receipt", headLine.n, "receipt head seq is at least 1");
    }
  } else if (boot && input.receiptPresent === false) V("R5.receipt_missing", "§3.1", "receipt", 0, `receipt announced at ${describe(typeof boot.paths === "object" && boot.paths !== null ? (boot.paths as Record<string, unknown>).receipt : undefined)} does not exist`);

  // R6 one run, one counter; mirrored copies agree. A receipt with no bootstrap is checked even when
  // its head names no run: a repeated line and copies that disagree need no run id.
  // The copy contract: a copy is the same (run, seq) (§1.3), and only a line whose `run` is a string
  // can be a copy of another. A line whose `run` is missing or not a string is judged alone, never
  // grouped (R2, R3 and R6.run report its envelope). The key is the line's own (run, seq), so a line
  // of another run is never compared with this run's; with a run id it is reported as R6.run. No value in
  // a line is serialized or compared by recursion: copies are compared by `sameJson`, which walks
  // with its own stack, and messages describe a value by `describe`, which never recurses.
  if (run !== null || unbootstrapped) {
    const bySeq = new Map<string, { seq: number; lines: Line[] }>();
    for (const l of all) {
      const o = l.obj!;
      if (run !== null && o.run !== run) V("R6.run", "§1.3", l.stream, l.n, `run ${describe(o.run)} is not this run's ${run}`);
      const key = eventKey(o);
      if (key === null) continue;
      const seq = o.seq as number;
      const group = bySeq.get(key);
      if (group) group.lines.push(l); else bySeq.set(key, { seq, lines: [l] });
    }
    for (const { seq, lines: ls } of bySeq.values()) {
      if (ls.length < 2) continue;
      const firstLine = ls[0];
      if (!firstLine) continue;
      const first = firstLine.obj!;
      // Any two copies that both carry a field agree on it (§1.3): each field is compared with the
      // first value any copy in the group gave it, not only with the first copy's.
      const fields = new Map<string, unknown>(Object.entries(first));
      for (const l of ls.slice(1)) {
        const o = l.obj!;
        if (o.event !== first.event || o.t !== first.t) { V("R6.copies_disagree", "§1.3", l.stream, l.n, `seq ${seq} appears with different event or t on ${firstLine.stream}:${firstLine.n}`); continue; }
        for (const [k, v] of Object.entries(o)) if (!fields.has(k)) fields.set(k, v); else if (!sameJson(v, fields.get(k))) V("R6.copies_disagree", "§1.3", l.stream, l.n, `seq ${seq}: copies disagree on ${k}`);
        if (ls.some((x) => x.stream === l.stream && x !== l)) V("R6.duplicate", "§1.3", l.stream, l.n, `seq ${seq} appears twice on ${l.stream}`);
      }
    }
  }

  // R7 terminal event
  let status: number | null = null;
  if (boot) {
    const mine = all.filter(ofNamedRun);
    // Each stream's last line is its last newline-terminated line, parsed or not (§5.4), and is
    // complete only as an `end` of the named run (the named-run rule).
    const lastOutLine = stdout[stdout.length - 1]; const lastRecLine = receipt[receipt.length - 1];
    const isEndOf = (l: Line | undefined, count: number) => l !== undefined && l.n === count && l.obj!.event === "end" && ofNamedRun(l);
    const lastOutN = lastOutLine?.n ?? 0; const lastRecN = lastRecLine?.n ?? 0;
    const lastOut = isEndOf(lastOutLine, counts.stdout) ? lastOutLine!.obj : undefined;
    const lastRec = isEndOf(lastRecLine, counts.receipt) ? lastRecLine!.obj : undefined;
    const ends = mine.filter((l) => l.obj!.event === "end");
    // The receipt's completeness is its own, judged whether or not stdout ends with end.
    if (input.receipt !== undefined && !lastRec) V("R7.receipt_no_end", "§3.3", "receipt", counts.receipt, "last receipt line is not end");
    if (!lastOut) V("R7.no_end", "§3.3", "stdout", counts.stdout, "last stdout line is not end: incomplete lifecycle evidence, EOF is not success");
    else {
      status = Number.isInteger(lastOut.status) ? (lastOut.status as number) : null;
      if (lastRec && lastRec.seq !== lastOut.seq) V("R7.end_seq", "§3.3", "receipt", lastRecN, "end seq differs between stdout and receipt");
      const maxSeq = finalSeq(mine.map((l) => l.obj!));
      if (lastOut.seq !== maxSeq) V("R7.end_not_final", "§3.3", "stdout", lastOutN, `end seq ${describe(lastOut.seq)} is not the run's final seq ${maxSeq}`);
      // Compared only with an integer end seq, as with no bootstrap: comparing a line's seq with an
      // array coerces the array to a string by recursion. R2.seq reports an end seq that is not one.
      const endSeq = lastOut.seq;
      if (typeof endSeq === "number" && Number.isInteger(endSeq)) for (const l of mine) if (Number.isInteger(l.obj!.seq) && (l.obj!.seq as number) > endSeq) V("R7.after_end", "§3.3", l.stream, l.n, "event after end");
      const errors = stderr.filter((l) => l.obj!.event === "error" && ofNamedRun(l)).length;
      if (status === 2 && errors === 0) V("R7.status2_no_error", "§3.4", "stdout", lastOutN, "status 2 but no structured error was emitted");
      if (status === 0 && errors > 0) V("R7.status0_with_error", "§3.4", "stdout", lastOutN, "status 0 but an error was emitted; a recovered condition is a warning");
      if (ends.length > 2) V("R7.multiple_end", "§3.3", "stdout", lastOutN, "more than one end event");
    }
    // R9 receipt copies of results, errors and warnings
    if (input.receipt !== undefined) {
      // A copy is the same event, (run, seq); a sidecar stands for its `source` seq of its own run.
      const copies = new Set(receipt.map((l) => eventKey(l.obj!)));
      const sidecarFor = new Set(receipt.filter((l) => l.obj!.event === "sidecar").map((l) => eventKey({ run: l.obj!.run, seq: l.obj!.source })));
      // Only the named run's lines owe a copy; a line of another run is R6.run.
      for (const l of [...stdout.filter((x) => x.obj!.event !== "run"), ...stderr].filter(ofNamedRun)) {
        const o = l.obj!; const key = eventKey(o); if (key === null) continue;
        if (!copies.has(key) && !sidecarFor.has(key)) V("R9.not_retained", "§5", l.stream, l.n, `${describe(o.event)} seq ${describe(o.seq)} has no copy or sidecar in the receipt`);
      }
    }
  }

  // R7's receipt part with no bootstrap: the receipt ends with `end`, which carries the run's final
  // `seq`, nothing follows its first `end` in the receipt or by `seq` on any stream, and its status agrees with the errors on stderr and in the receipt
  // (a copy of one error, one `seq`, counts once).
  // Only the named run's lines are evidence here (the named-run rule above; §1.3, §3.4, §5).
  if (unbootstrapped) {
    const mine = all.filter(ofNamedRun); const myReceipt = receipt.filter(ofNamedRun);
    // The physical last line: the last newline-terminated one, parsed or not (§5.4), is an `end` of
    // the named run.
    const lastRec = receipt[receipt.length - 1];
    if (!lastRec || lastRec.n !== counts.receipt || lastRec.obj!.event !== "end" || !ofNamedRun(lastRec)) V("R7.receipt_no_end", "§3.3", "receipt", counts.receipt, "last receipt line is not end: incomplete lifecycle evidence, EOF is not success");
    const end = myReceipt.find((l) => l.obj!.event === "end");
    if (end) {
      const e = end.obj!;
      const seqOf = (o: Record<string, unknown>): number | null => (typeof o.seq === "number" && Number.isInteger(o.seq) ? o.seq : null);
      status = typeof e.status === "number" && Number.isInteger(e.status) ? e.status : null;
      const endSeq = seqOf(e);
      const maxSeq = finalSeq(mine.map((l) => l.obj!));
      if (endSeq !== maxSeq) V("R7.end_not_final", "§3.3", "receipt", end.n, `end seq ${describe(e.seq)} is not the run's final seq ${maxSeq}`);
      // After end is a receipt line below the first `end` (another `end` included, §3.3 allows no
      // replacement), or a line on any stream with a later `seq`. Each line is reported once.
      for (const l of mine) {
        const seq = seqOf(l.obj!);
        const below = l.stream === "receipt" && l.n > end.n;
        const later = endSeq !== null && seq !== null && seq > endSeq;
        if (below || later) V("R7.after_end", "§3.3", l.stream, l.n, "event after end");
      }
      const errors = new Set(mine.filter((l) => l.stream !== "stdout" && l.obj!.event === "error").map((l) => l.obj!.seq)).size;
      if (status === 2 && errors === 0) V("R7.status2_no_error", "§3.4", "receipt", end.n, "status 2 but no structured error was recorded");
      if (status === 0 && errors > 0) V("R7.status0_with_error", "§3.4", "receipt", end.n, "status 0 but an error was recorded; a recovered condition is a warning");
    }
  }

  // R8 redacted aggregate: every `end` present, on stdout and in the receipt, whether or not
  // stdout held a bootstrap line or R7 found an `end` missing. Copies of one event (one `seq`)
  // are judged once, stdout's first; one event is one (run, seq), as in R6, which reports copies that
  // disagree. An `end` whose run is not a string is no copy of another and is judged alone. The
  // evidence and the ends judged are the named run's alone (the named-run rule).
  if (input.receipt !== undefined) {
    // The head's `redacted` is evidence only when the head is the named run's (R5 reports one that is not).
    const headLine = receipt[0];
    const headRedacted = headLine !== undefined && headLine.obj!.event === "receipt.head" && ofNamedRun(headLine) && headLine.obj!.redacted !== undefined;
    const anyRedaction = receipt.some((l) => l.obj!.event === "redaction" && ofNamedRun(l));
    const judged = new Set<string>();
    for (const l of [...stdout, ...receipt]) {
      const o = l.obj!;
      if (o.event !== "end" || !ofNamedRun(l) || typeof o.redacted !== "boolean") continue;
      const key = eventKey(o);
      if (key !== null) { if (judged.has(key)) continue; judged.add(key); }
      const endStatus = typeof o.status === "number" && Number.isInteger(o.status) ? o.status : null;
      if (!redactedAgrees(o.redacted, headRedacted || anyRedaction, endStatus)) V("R8.redacted_aggregate", "§3.3", l.stream, l.n, `end.redacted is ${String(o.redacted)} but the receipt says ${headRedacted || anyRedaction}`);
    }
  }

  // R10 a discovery run that succeeded names the startup failure among the error types (§4.2,
  // flyingrobots/parley#92): every command can produce one, so `--help` lists its schema, and
  // `--schema` lists every schema. A discovery run that failed part-way owes no complete list.
  const firstCommand = stdout.find((l) => l.obj!.event === "command");
  if (firstCommand && status === 0 && !stdout.some((l) => l.obj!.event === "schema" && l.obj!.id === "parley-vous.startup.failed")) V("R10.help_startup_failed", "§4.2", "stdout", firstCommand.n, "a discovery run has no schema line for parley-vous.startup.failed, an error type every command can produce");

  const summary: Summary = { event: "doctor.summary", passed: out.length === 0, violations: out.length, lines: counts, run, status, partial };
  return [...out, summary];
}

/**
 * An event's identity, its (run, seq) (spec §1.3), as a key: R6, R8 and R9 name one event by it.
 * A line whose run is not a string or whose seq is not an integer has none, and is judged alone.
 */
function eventKey(o: Record<string, unknown>): string | null {
  return typeof o.run === "string" && typeof o.seq === "number" && Number.isInteger(o.seq) ? `${o.seq}\u0000${o.run}` : null;
}

/**
 * Whether two parsed JSON values are equal: the same scalars, arrays of equal items in order, and
 * objects with the same keys (in any order) and equal values. It walks with its own stack, not by
 * recursion, so a deeply nested value cannot overflow the engine's; it never serializes.
 */
function sameJson(a: unknown, b: unknown): boolean {
  const pending: [unknown, unknown][] = [[a, b]];
  for (let pair = pending.pop(); pair; pair = pending.pop()) {
    const [x, y] = pair;
    if (x === y) continue;
    if (typeof x !== "object" || typeof y !== "object" || x === null || y === null) return false;
    if (Array.isArray(x) || Array.isArray(y)) {
      if (!Array.isArray(x) || !Array.isArray(y) || x.length !== y.length) return false;
      for (let i = 0; i < x.length; i++) pending.push([x[i], y[i]]);
      continue;
    }
    const xs = Object.entries(x); const ys = new Map(Object.entries(y));
    if (xs.length !== ys.size) return false;
    for (const [k, v] of xs) { if (!ys.has(k)) return false; pending.push([v, ys.get(k)]); }
  }
  return true;
}

/**
 * A run's final `seq`: the greatest integer `seq` among its lines, whatever its sign, or -1 when
 * none has one. A loop, not a spread into Math.max: one argument per line of a large receipt
 * exceeds the engine's stack.
 */
function finalSeq(lines: Record<string, unknown>[]): number {
  let max: number | null = null;
  for (const o of lines) if (typeof o.seq === "number" && Number.isInteger(o.seq) && (max === null || o.seq > max)) max = o.seq;
  return max ?? -1;
}

/** A value for a message: a scalar as itself, anything else by its kind, never by walking it. */
function describe(v: unknown): string {
  if (v === undefined) return "missing";
  if (v === null || typeof v === "string" || typeof v === "number" || typeof v === "boolean") return String(v);
  return Array.isArray(v) ? "an array" : "an object";
}

/** A value's kind alone, never the value itself: for a finding that must not echo what it found. */
function kindOf(v: unknown): string {
  if (v === undefined) return "missing";
  if (v === null) return "null";
  if (Array.isArray(v)) return "an array";
  switch (typeof v) {
    case "string": return "a string";
    case "number": return "a number";
    case "boolean": return "a boolean";
    default: return "an object";
  }
}

/**
 * R8: whether `end.redacted` agrees with the redactions the receipt records. A recorded one always
 * needs `true`. `true` with none recorded is the fail-closed case of spec §3.3: an append of the
 * head's `redacted` or a `redaction` event may have left bytes, which is a failed sink, so only a
 * run that closed with status 4 can have it.
 */
function redactedAgrees(redacted: boolean, recorded: boolean, status: number | null): boolean {
  if (recorded) return redacted;
  return !redacted || status === 4;
}

/**
 * R5 to R8 over a receipt with no streams beside it. The head is first; every line names its run;
 * no `seq` appears twice; `end` is last and carries the final `seq`; its status agrees with the
 * errors the receipt holds and its `redacted` with the head and the `redaction` events. R4 and R9
 * need stdout and stderr and are not run, which is why a pass here says less than a full pass.
 */
function receiptAlone(receipt: Line[], lineCount: number, V: (rule: string, section: string, stream: Source, line: number, problem: string) => void): { run: string | null; status: number | null } {
  // Every line here parsed (the caller kept only those), so carry the record beside its line number.
  const rs = receipt.flatMap((l) => (l.obj ? [{ n: l.n, obj: l.obj }] : []));
  const seqOf = (o: Record<string, unknown>): number | null => (typeof o.seq === "number" && Number.isInteger(o.seq) ? o.seq : null);
  const head = rs[0]?.obj;
  if (!head || head.event !== "receipt.head") V("R5.head_first", "§5", "receipt", rs[0]?.n ?? 0, "first receipt line is not receipt.head");
  const first = head?.run;
  const run = typeof first === "string" ? first : null; // the head's run, or the first line's when the head is missing
  const seen = new Set<string>(); // one event is one (run, seq), as in the doctor's R6
  for (const r of rs) {
    if (run !== null && r.obj.run !== run) V("R6.run", "§1.3", "receipt", r.n, `run ${describe(r.obj.run)} is not this run's ${run}`);
    const key = eventKey(r.obj);
    if (key === null) continue;
    if (seen.has(key)) V("R6.duplicate", "§1.3", "receipt", r.n, `seq ${describe(r.obj.seq)} appears twice on receipt`);
    seen.add(key);
  }
  // The named-run rule, as with the streams: only the head's run's lines are evidence for R7 and R8.
  // With no run named, every line is.
  const mine = rs.filter((r) => run === null || r.obj.run === run);
  const last = rs[rs.length - 1];
  // The last line is the last newline-terminated one, parsed or not (§5.4), an `end` of the named run.
  if (!last || last.n !== lineCount || last.obj.event !== "end" || (run !== null && last.obj.run !== run)) V("R7.receipt_no_end", "§3.3", "receipt", lineCount, "last receipt line is not end: incomplete lifecycle evidence, EOF is not success");
  const end = mine.find((r) => r.obj.event === "end");
  if (!end) return { run, status: null };
  const e = end.obj;
  const status = typeof e.status === "number" && Number.isInteger(e.status) ? e.status : null;
  const endSeq = seqOf(e);
  const maxSeq = finalSeq(mine.map((r) => r.obj));
  if (endSeq !== maxSeq) V("R7.end_not_final", "§3.3", "receipt", end.n, `end seq ${describe(e.seq)} is not the run's final seq ${maxSeq}`);
  if (endSeq !== null) for (const r of mine) { const seq = seqOf(r.obj); if (seq !== null && seq > endSeq) V("R7.after_end", "§3.3", "receipt", r.n, "event after end"); }
  const errors = mine.filter((r) => r.obj.event === "error").length;
  if (status === 2 && errors === 0) V("R7.status2_no_error", "§3.4", "receipt", end.n, "status 2 but no structured error was recorded");
  if (status === 0 && errors > 0) V("R7.status0_with_error", "§3.4", "receipt", end.n, "status 0 but an error was recorded; a recovered condition is a warning");
  const headRedacted = head?.event === "receipt.head" && head.redacted !== undefined;
  const anyRedaction = mine.some((r) => r.obj.event === "redaction");
  if (typeof e.redacted === "boolean" && !redactedAgrees(e.redacted, headRedacted || anyRedaction, status)) V("R8.redacted_aggregate", "§3.3", "receipt", end.n, `end.redacted is ${String(e.redacted)} but the receipt says ${headRedacted || anyRedaction}`);
  return { run, status };
}

/**
 * Read one segment of the shared history stream (spec §8, informative) rather than one run's
 * three streams. A segment interleaves whole runs from every tool on the machine, and a copy in
 * it may be a **projection** of the receipt copy written through a history transform, so the
 * questions are different: which runs are here, which of them are projected and by what, and
 * which `seq` of each run the copy does not carry. A gap is not a violation — withholding a line
 * is what a transform is for — so this reports and does not judge. The defects are a line that
 * does not parse, quarantined as §1.4 asks, a line no run can be attributed to, and a transform
 * line whose `name` or `sha256` is not a string.
 */
export function inspectSegment(text: string): SegmentVerdict[] {
  const out: SegmentVerdict[] = [];
  const { lines, unterminated } = splitLines("history", text);
  if (unterminated) out.push({ event: "doctor.violation", rule: "R1.unterminated", section: "§5.4", stream: "history", line: unterminated.n, problem: "final line has no newline; ignored as not written" });
  let torn = 0;
  const order: string[] = [];
  const byRun = new Map<string, Line[]>();
  for (const l of lines) {
    if (l.raw.trim() === "") { torn++; out.push({ event: "doctor.violation", rule: "R1.blank", section: "§1.1", stream: "history", line: l.n, problem: "blank line" }); continue; }
    const obj = parse(l);
    if (!obj) { torn++; out.push({ event: "doctor.violation", rule: "R1.quarantined", section: "§1.4", stream: "history", line: l.n, problem: "not a JSON object; quarantined, not a protocol line" }); continue; }
    l.obj = obj;
    const run = typeof obj.run === "string" ? obj.run : "";
    if (!run) { out.push({ event: "doctor.violation", rule: "R2.envelope", section: "§1.3", stream: "history", line: l.n, problem: "missing run; a line in a shared segment cannot be attributed" }); continue; }
    if (!byRun.has(run)) { byRun.set(run, []); order.push(run); }
    byRun.get(run)!.push(l);
  }
  let projected = 0, gaps = 0, incomplete = 0;
  for (const run of order) {
    const ls = byRun.get(run)!;
    for (const l of ls) {
      const o = l.obj!;
      if (o.event !== "history.transform") continue;
      projected++;
      // A name or digest that is not a string is the transform line's defect (§4.5), reported by
      // its kind alone (kindOf, not describe, which prints a scalar) and never put through
      // String(), which walks a nested array by recursion. A projection always names its
      // transform and digest, so such a line has none.
      const { name, sha256 } = o;
      for (const [field, v] of [["name", name], ["sha256", sha256]] as const) {
        if (typeof v !== "string") out.push({ event: "doctor.violation", rule: "R3.invalid", section: "§4.5", stream: "history", line: l.n, problem: `history.transform ${field} is not a string (${kindOf(v)})` });
      }
      if (typeof name === "string" && typeof sha256 === "string") out.push({ event: "doctor.projection", run, name, sha256, line: l.n });
    }
    const seqs = new Set(ls.map((l) => l.obj!.seq).filter((v): v is number => Number.isInteger(v)));
    // A record stored beside the receipt reaches the stream as its `sidecar` event, so the seq it
    // stood for is accounted for and is not a withheld line (§5).
    const stored = new Set(ls.filter((l) => l.obj!.event === "sidecar").map((l) => l.obj!.source).filter((v): v is number => Number.isInteger(v)));
    if (seqs.size) {
      // A loop, not a spread into Math.min and Math.max: one argument per line exceeds the stack.
      let lo = Infinity, hi = -Infinity;
      for (const seq of seqs) { if (seq < lo) lo = seq; if (seq > hi) hi = seq; }
      for (let seq = lo; seq <= hi; seq++) if (!seqs.has(seq) && !stored.has(seq)) { gaps++; out.push({ event: "doctor.gap", run, seq }); }
    }
    if (ls[ls.length - 1]!.obj!.event !== "end") incomplete++;
  }
  // A gap is not a defect — withholding a line is what a transform is for — so `passed` is about
  // the violations: a line that does not parse, one no run can be attributed to, or a transform
  // line whose name or digest is not a string.
  const summary: SegmentSummary = { event: "doctor.segment", passed: out.every((v) => v.event !== "doctor.violation"), lines: lines.length, runs: order.length, projected, gaps, torn, incomplete };
  return [...out, summary];
}

export function stamp(v: Verdict | SegmentVerdict) { return { ...v, _schema: OUTPUT_SCHEMA }; }
function human(v: Verdict | SegmentVerdict): string {
  if (v.event === "doctor.violation") return `${v.rule.padEnd(24)} ${v.section.padEnd(6)} ${v.stream}:${v.line}  ${v.problem}`;
  if (v.event === "doctor.projection") return `PROJECTION  ${v.run}  ${v.name}  ${v.sha256.slice(0, 12)}…  (history:${v.line})`;
  if (v.event === "doctor.gap") return `GAP         ${v.run}  seq ${v.seq} is not in this copy`;
  if (v.event === "doctor.segment") return `${v.passed ? "SEGMENT" : "TORN"}     ${v.lines} line(s); ${v.runs} run(s), ${v.projected} projected, ${v.gaps} gap(s), ${v.incomplete} without end, ${v.torn} unparseable`;
  return `${v.passed ? "CONFORMS" : "VIOLATIONS"}  ${v.violations} violation(s); stdout ${v.lines.stdout}, stderr ${v.lines.stderr}, receipt ${v.lines.receipt} lines; run ${v.run ?? "-"}; status ${v.status ?? "-"}; ${v.partial} line(s) tool-owned or unvalidated`;
}

if (import.meta.main) {
  const a = process.argv.slice(2); const prose = a.includes("--human") || a.includes("--humanize");
  const arg = (k: string) => { const i = a.indexOf(k); return i >= 0 ? a[i + 1] : undefined; };
  const write = (v: object, s: NodeJS.WriteStream) => s.write(JSON.stringify(v) + "\n");
  try {
    const so = arg("--stdout"), se = arg("--stderr"), rc = arg("--receipt"), hi = arg("--history");
    if (hi) {
      const vs = inspectSegment(readFileSync(hi, "utf8"));
      for (const v of vs) process.stdout.write((prose ? human(v) : JSON.stringify(stamp(v))) + "\n");
      process.exit((vs[vs.length - 1] as SegmentSummary).passed ? 0 : 1);
    }
    if (!so && !se && !rc) { write({ event: "error", code: "doctor.usage", problem: "usage: doctor --stdout FILE [--stderr FILE] [--receipt FILE] [--human], doctor --receipt FILE [--human], or doctor --history SEGMENT.jsonl [--human]", _schema: OUTPUT_SCHEMA }, process.stderr); process.exit(2); }
    const input = { stdout: so ? readFileSync(so, "utf8") : undefined, stderr: se ? readFileSync(se, "utf8") : undefined, receipt: rc && existsSync(rc) ? readFileSync(rc, "utf8") : undefined, receiptPresent: rc ? existsSync(rc) : undefined };
    const vs = doctor(input);
    for (const v of vs) process.stdout.write((prose ? human(v) : JSON.stringify(stamp(v))) + "\n");
    process.exit((vs[vs.length - 1] as Summary).passed ? 0 : 1);
  } catch (e) { write({ event: "error", code: "doctor.crashed", problem: (e as Error).message, _schema: OUTPUT_SCHEMA }, process.stderr); process.exit(2); }
}
