// The recorded drill-down: the host supplies only the ports and materialises references into
// the core's complete load. The same loaded object is returned for repeated ids and held records.
import type { CompleteOpenedRecord, OpenedSidecar } from "../bridge.generated.ts";
import type { Load, LoadedRecord, SidecarResolution } from "../read/load.ts";
import type { OpenAnswer, OpenDeclined, Opened, OpenOptions, OpenPlan } from "../read/open.ts";
import { recordRead } from "./reader-session.ts";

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

export function openWithCore(plan: Accepted, cwd: string, started: number, opts: OpenOptions): OpenAnswer | OpenDeclined {
  const { asker,view,window,note,budget }=plan.query;
  const { bytes, ms }=budget;
  const { result,restore,lines }=recordRead({asker,view,window,note,budget:{bytes,ms},records:plan.records},cwd,started,opts);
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
