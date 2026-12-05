// The recorded drill-down: the host supplies only the ports and materialises references into
// the core's complete load. The same loaded object is returned for repeated ids and held records.
import type { CompleteOpenedRecord, OpenedSidecar, ReadAnswer, ReadRequest } from "../bridge.generated.ts";
import { loadBundledCore } from "../core-loader.ts";
import type { Load, LoadedRecord, SidecarResolution } from "../read/load.ts";
import type { OpenAnswer, OpenDeclined, Opened, OpenOptions, OpenPlan } from "../read/open.ts";
import { MONOTONIC, QUERY_SCHEMA, READER, Tee } from "../read/query.ts";
import { exactText, parseExact } from "../write/exact.ts";
import { instantiateBridge } from "./bridge.ts";
import { nodePorts } from "./node-host.ts";
import { captureReadOrder } from "./reader-order.ts";
import { validatorCallback } from "./reader-validator.ts";
import { response } from "./opened-run.ts";

type Accepted = Extract<OpenPlan, { refused: false }>;
const utf8 = new TextEncoder();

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
  const stdout = new Tee(opts.stdout);
  const stderr = new Tee(opts.stderr);
  const ports = nodePorts({ cwd, env: opts.env, home: opts.home, stdout, stderr });
  const { recordOrder, restore } = captureReadOrder(ports);
  if (opts.validate) ports.invokeCallback = validatorCallback(opts.validate, recordOrder);
  const clock = opts.clock ?? MONOTONIC;
  // The caller took the first clock reading at its public entry point. Pass the elapsed time;
  // a scripted clock may start negative, and only differences are part of the public contract.
  let first = true;
  ports.monotonic = () => {
    if (first) { first = false; return 0n; }
    return BigInt(Math.max(0, Math.round((clock() - started) * 1e6)));
  };
  if (opts.now) { const now = opts.now; ports.wall = () => BigInt(now()); }
  const bridge = loadBundledCore(new URL("../../core/", import.meta.url), module => instantiateBridge(module, ports));
  const { asker, view, window, note, budget } = plan.query;
  const { bytes, ms } = budget;
  const request: ReadRequest = {
    reader: opts.tool ?? READER, complete: true,
    load: { javascriptNumbers: true, ...(opts.validate ? { validatorSlot: 1 } : {}), history: opts.history && [...opts.history], sidecars: opts.sidecars },
    query: { event: "query", _schema: QUERY_SCHEMA, asker, view, window, note,
      budget: { bytes, ms }, records: plan.records, session: opts.session },
  };
  const result = response<ReadAnswer>(bridge.read(utf8.encode(exactText(request))));
  if (result.outcome.code === "read.validator_failed") {
    throw new Error(`the drill-down did not complete: status ${result.status}; see the receipt it recorded`);
  }
  const detail = result.complete;
  if (!detail || typeof result.status !== "number") {
    throw Object.assign(new Error(`the drill-down did not complete: ${result.outcome.code}`), { outcome: result.outcome });
  }
  const lines = stdout.lines.flatMap(line => {
    const parsed = parseExact(line);
    return parsed.ok && parsed.value && typeof parsed.value === "object" && !Array.isArray(parsed.value)
      ? [parsed.value as Record<string, unknown>] : [];
  });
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
