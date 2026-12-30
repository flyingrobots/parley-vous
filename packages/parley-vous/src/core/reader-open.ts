// The recorded drill-down: the host supplies only the ports and materialises references into
// the core's complete load. The same loaded object is returned for repeated ids and held records.
import type { CompleteOpenedRecord, OpenedSidecar, OpenStandaloneOutcome, OpenStandaloneRequest, ValidateRecordOutcome, ValidateRecordRequest } from "../bridge.generated.ts";
import { loadBundledCore } from "../core-loader.ts";
import type { Bundle, Load, LoadedRecord, SidecarResolution } from "../read/load.ts";
import { exactNoHooks } from "../write/exact.ts";
import { instantiateBridge, type Bridge } from "./bridge.ts";
import type { OpenAnswer, OpenDeclined, Opened, OpenOptions, OpenOutcome, OpenPlan, OpenRefusal, RecordRef } from "./contracts.ts";
import type { AuthorityRefusalCode } from "../read/query.ts";
import { nodePorts } from "./node-host.ts";
import { response } from "./opened-run.ts";
import { restoredBy, sidecarMatch } from "./reader-order.ts";
import { recordRead } from "./reader-session.ts";

let standalone: Bridge | undefined;
const utf8 = new TextEncoder();

function standaloneBridge(): Bridge {
  standalone ??= loadBundledCore(new URL("../../core/", import.meta.url), (module) =>
    instantiateBridge(module, nodePorts({ cwd: "/" })));
  return standalone;
}

export function validateWithCore(request: ValidateRecordRequest): ValidateRecordOutcome {
  const bytes = utf8.encode(exactNoHooks(request));
  const bridge = standaloneBridge();
  let raw: Uint8Array;
  try {
    raw = bridge.validateRecord(bytes);
  } catch (error) {
    standalone = undefined;
    throw error;
  }
  const result = response<ValidateRecordOutcome>(raw);
  if (result.outcome.code !== "read.validated") {
    throw Object.assign(new TypeError(`Core refused validation: ${result.outcome.code}`), { outcome: result.outcome });
  }
  return result;
}

function callOpenStandalone(request: OpenStandaloneRequest): OpenStandaloneOutcome {
  const bytes = utf8.encode(exactNoHooks(request));
  const bridge = standaloneBridge();
  let raw: Uint8Array;
  try {
    raw = bridge.openStandalone(bytes);
  } catch (error) {
    standalone = undefined;
    throw error;
  }
  const result = response<OpenStandaloneOutcome>(raw);
  if (result.outcome.code !== "read.opened") {
    throw Object.assign(new TypeError(`Core refused standalone open: ${result.outcome.code}`), { outcome: result.outcome });
  }
  return result;
}

function openOneRecordStub(raw: Record<string, unknown>): Record<string, unknown> {
  // open-one only inspects `event`, `_schema.id` (for `is_protocol_record("sidecar")`), and the
  // top-level sidecar pointer fields (`source`, `path`, `bytes`, `sha256`). Sending a shallow
  // stub avoids pushing near-127-level records over `serde_json`'s recursion limit when wrapped
  // in `bundlesJson`, while openOneWithCore returns the original `LoadedRecord` object directly.
  const stub: Record<string, unknown> = {};
  if (typeof raw["event"] === "string") stub["event"] = raw["event"];
  const schema = raw["_schema"];
  if (schema !== null && typeof schema === "object" && !Array.isArray(schema)) {
    const id = (schema as Record<string, unknown>)["id"];
    if (typeof id === "string") stub["_schema"] = { id };
  }
  const isNonNegInt = (v: unknown): v is number | bigint =>
    (typeof v === "number" && Number.isInteger(v) && v >= 0) || (typeof v === "bigint" && v >= 0n);
  if (isNonNegInt(raw["source"])) stub["source"] = raw["source"];
  if (typeof raw["path"] === "string") stub["path"] = raw["path"];
  if (isNonNegInt(raw["bytes"])) stub["bytes"] = raw["bytes"];
  if (typeof raw["sha256"] === "string") stub["sha256"] = raw["sha256"];
  return stub;
}

function serializeBundle(bundle: Bundle) {
  return {
    run: bundle.run,
    records: bundle.records.map((r) => {
      const provenance = restoredBy(r);
      return {
        run: r.run,
        seq: r.seq,
        ...(r.event === undefined ? {} : { event: r.event }),
        ...(typeof r.t === "number" && Number.isSafeInteger(r.t) && r.t >= 0 ? { t: r.t } : {}),
        file: r.file,
        line: r.line,
        copies: r.copies,
        fromSidecar: r.fromSidecar,
        ...(provenance === undefined ? {} : { restoredBy: [...provenance] }),
        ...(r.projected === undefined ? {} : { projected: r.projected }),
        ...(r.runHeldBack === undefined ? {} : { runHeldBack: r.runHeldBack }),
        record: openOneRecordStub(r.record),
      };
    }),
    sidecars: bundle.sidecars.map((s) => {
      const match = sidecarMatch(s);
      return {
        source: s.source,
        seq: s.seq,
        path: s.path,
        resolved: s.resolved,
        state: s.state,
        declared: s.declared,
        ...(s.actual === undefined ? {} : { actual: s.actual }),
        matchesRecord: match.matchesRecord,
        disagrees: match.disagrees,
      };
    }),
    defects: bundle.defects.map((d) => ({
      code: d.code,
      file: d.file,
      line: d.line,
      ...(d.seq === undefined ? {} : { seq: d.seq }),
      problem: d.problem,
      ...(d.run === undefined ? {} : { run: d.run }),
      ...(typeof d.raw === "string" ? { raw: d.raw } : {}),
    })),
    terminated: bundle.terminated,
    status: bundle.status,
    redacted: bundle.redacted,
    reuse: bundle.reuse,
  };
}

interface StandaloneOpenedWire {
  id: RecordRef;
  outcome: Opened["outcome"];
  record?: Record<string, unknown>;
  held?: Record<string, unknown>;
  sidecar?: OpenedSidecar;
  bytes?: number | bigint;
  bundle?: { terminated: boolean; status: number | null; redacted: boolean; reuse: Bundle["reuse"] };
  problem?: string;
  remedy?: string;
}

export function openOneWithCore(id: RecordRef, bundles: ReadonlyMap<string, Bundle>): Opened {
  const bundle = bundles.get(id.run);
  const res = callOpenStandalone({
    operation: "open-one",
    ids: [{ run: id.run, seq: id.seq }],
    bundlesJson: exactNoHooks(bundle ? [serializeBundle(bundle)] : []),
  });
  const parsed = JSON.parse(res.openedJson ?? "[]") as StandaloneOpenedWire[];
  const entry = parsed[0];
  if (!entry) throw new TypeError("Core returned an empty open-one result");
  const recordAt = (seq: number | bigint) => bundle?.records.find((r) => r.seq === Number(seq));
  const record = entry.record === undefined
    ? undefined
    : entry.outcome === "sidecar_unavailable" && entry.sidecar !== undefined
      ? recordAt(entry.sidecar.seq)
      : recordAt(entry.id.seq);
  const held = entry.held === undefined || entry.sidecar?.source === undefined
    ? undefined
    : recordAt(entry.sidecar.source);
  return {
    id,
    outcome: entry.outcome,
    ...(record === undefined ? {} : { record }),
    ...(held === undefined ? {} : { held }),
    ...(entry.sidecar === undefined ? {} : { sidecar: sidecar(entry.sidecar) }),
    ...(entry.bytes === undefined ? {} : { bytes: Number(entry.bytes) }),
    ...(entry.bundle === undefined ? {} : { bundle: { ...entry.bundle, status: entry.bundle.status ?? null } }),
    ...(entry.problem === undefined ? {} : { problem: entry.problem }),
    ...(entry.remedy === undefined ? {} : { remedy: entry.remedy }),
  };
}

export function applyBudgetWithCore(outcomes: readonly Opened[], bytes: number | undefined): Opened[] {
  if (bytes === undefined) return [...outcomes];
  const res = callOpenStandalone({
    operation: "apply-budget",
    outcomesJson: exactNoHooks(outcomes.map((o) => ({
      id: o.id,
      outcome: o.outcome,
      ...(o.record === undefined ? {} : { record: o.record }),
      ...(o.held === undefined ? {} : { held: o.held }),
      ...(o.bundle === undefined ? {} : { bundle: o.bundle }),
    }))),
    budgetBytes: bytes,
  });
  const parsed = JSON.parse(res.openedJson ?? "[]") as StandaloneOpenedWire[];
  return parsed.map((entry, i) => {
    const original = outcomes[i]!;
    if (original.outcome === "over_budget" || entry.outcome !== "over_budget") return original;
    return {
      id: original.id,
      outcome: "over_budget" as const,
      bytes: Number(entry.bytes),
      ...(original.bundle === undefined ? {} : { bundle: original.bundle }),
      ...(entry.problem === undefined ? {} : { problem: entry.problem }),
      ...(entry.remedy === undefined ? {} : { remedy: entry.remedy }),
    };
  });
}

type Accepted = Extract<OpenPlan, { refused: false }>;

function sidecar(s: OpenedSidecar): SidecarResolution {
  return { source: Number(s.source ?? -1), seq: Number(s.seq), path: s.path, resolved: s.resolved ?? null,
    state: s.state, declared: { bytes: s.declaredBytes === undefined ? null : Number(s.declaredBytes), sha256: s.declaredSha256 ?? null },
    ...(s.actualBytes === undefined || s.actualSha256 === undefined ? {} : { actual: { bytes: Number(s.actualBytes), sha256: s.actualSha256 } }),
  };
}

function materialise(entries: CompleteOpenedRecord[], load: Load): Opened[] {
  const records = new Map(load.bundles.map(b => [b.run, new Map(b.records.map(r => [r.seq, r]))]));
  return entries.map(e => {
    const lookup = (seq: number | bigint): LoadedRecord => {
      const record = records.get(e.id.run)?.get(Number(seq));
      if (!record) throw new TypeError("Core returned an open record reference absent from its load");
      return record;
    };
    return { id: e.id, outcome: e.outcome,
      ...(e.recordSeq === undefined ? {} : { record: lookup(e.recordSeq) }),
      ...(e.heldSeq === undefined ? {} : { held: lookup(e.heldSeq) }),
      ...(e.bytes === undefined ? {} : { bytes: Number(e.bytes) }),
      ...(e.sidecar === undefined ? {} : { sidecar: sidecar(e.sidecar) }),
      ...(e.bundle === undefined ? {} : { bundle: { ...e.bundle, status: e.bundle.status ?? null } }),
      ...(e.problem === undefined ? {} : { problem: e.problem }), ...(e.remedy === undefined ? {} : { remedy: e.remedy }),
    };
  });
}

function isAuthorityRefusalCode(code: string): code is AuthorityRefusalCode {
  return (
    code === "authority.policy_required" ||
    code === "authority.policy_unsupported" ||
    code === "authority.policy_not_applicable"
  );
}

export function openWithCore(plan: Accepted, cwd: string, started: number, opts: OpenOptions): OpenOutcome {
  const { asker,view,window,note,budget }=plan.query;
  const { bytes, ms }=budget;
  const { result,restore,lines }=recordRead({asker,view,window,note,budget:{bytes,ms},records:plan.records},cwd,started,opts);
  if (isAuthorityRefusalCode(result.outcome.code) && result.refusals && result.refusals.length > 0) {
    const fallbackCode = result.outcome.code;
    const refusals: OpenRefusal[] = result.refusals.map((r) => ({
      code: isAuthorityRefusalCode(r.code) ? r.code : fallbackCode,
      field: "authority",
      problem: r.problem,
      remedy: r.remedy,
      section: r.section,
    }));
    return { refused: true, refusals };
  }
  if (result.outcome.code === "read.validator_failed") {
    throw new Error(`the drill-down did not complete: status ${result.status}; see the receipt it recorded`);
  }
  const detail = result.complete;
  if (!detail || typeof result.status !== "number") {
    throw Object.assign(new Error(`the drill-down did not complete: ${result.outcome.code}`), { outcome: result.outcome });
  }
  // The identity-verified complete-read projection's load and question are carried as objects so
  // nested user records can retain exact, arbitrary members.
  const load = detail.load as unknown as Load;
  restore(load);
  const shared = { refused: false as const, run: detail.run, receipt: detail.receipt, query: detail.query,
    ...(detail.question as unknown as Pick<OpenAnswer, "asker" | "view" | "window" | "note" | "budget">),
    records: detail.records, load, lines, status: result.status };
  if (detail.decline) return { ...shared, declined: true, decline: detail.decline as unknown as OpenDeclined["decline"] };
  if (!detail.counts || !detail.opened) throw new TypeError("Core returned an incomplete drill-down");
  return { ...shared, declined: false, counts: detail.counts as unknown as OpenAnswer["counts"], opened: materialise(detail.opened, load) };
}
