import type { QueryPlan, QueryRequest } from "../read/query.ts";
// A preflight has no Git, clock, filesystem or stream effects. Only the bundled artifact is loaded.
import type { OpenPlanOutcome, OpenPlanRequest, QueryPlanRequest, QueryPlanOutcome } from "../bridge.generated.ts";
import { loadBundledCore } from "../core-loader.ts";
import type { OpenPlan, OpenRequest } from "./contracts.ts";
import { exactText } from "../write/exact.ts";
import { instantiateBridge, type Bridge } from "./bridge.ts";
import { nodePorts } from "./node-host.ts";
import { response } from "./opened-run.ts";

let planner: Bridge | undefined;
const utf8 = new TextEncoder();

function plainRecord(value: unknown): Record<string, unknown> | undefined {
  return value !== null && typeof value === "object" && !Array.isArray(value)
    ? value as Record<string, unknown> : undefined;
}

// Planning accepts unknown caller fields for validation. Do not serialize arbitrary host objects,
// boxed primitives, non-finite numbers or bigint as if they were a caller's primitives.
const scalarString = (value: unknown): string | undefined =>
  value === undefined ? undefined : typeof value === "string" ? value : "";

const scalarNumber = (value: unknown): number | null | undefined =>
  value === undefined ? undefined : typeof value === "number" && Number.isFinite(value) ? value : null;

const scalarBoolean = (value: unknown): boolean | null | undefined =>
  value === undefined ? undefined : typeof value === "boolean" ? value : null;

function sanitizeAsker(asker: unknown) {
  if (asker == null) return undefined;
  const obj = plainRecord(asker);
  if (!obj) return { tool: "" };
  return {
    tool: scalarString(obj["tool"]),
    cwd: scalarString(obj["cwd"]),
    task: scalarString(obj["task"]),
    on_behalf_of: scalarString(obj["on_behalf_of"]),
  };
}

function sanitizeWindow(window: unknown) {
  if (window === undefined) return undefined;
  const obj = plainRecord(window);
  if (!obj) return { from: null, to: null };
  return {
    axis: obj["axis"] === undefined ? undefined : typeof obj["axis"] === "string" ? obj["axis"] : null,
    from: scalarNumber(obj["from"]),
    to: scalarNumber(obj["to"]),
  };
}

function sanitizeBudget(budget: unknown, withRecords: boolean) {
  if (budget === undefined) return undefined;
  const obj = plainRecord(budget);
  if (!obj) return withRecords ? { records: null } : { bytes: null };
  return {
    ...(withRecords ? { records: scalarNumber(obj["records"]) } : {}),
    bytes: scalarNumber(obj["bytes"]),
    ms: scalarNumber(obj["ms"]),
  };
}

export function planWithCore(request: OpenRequest): OpenPlan {
  const { asker, view, window, note, budget, records } = request;
  const ids = records === undefined ? undefined
    : Array.isArray(records) ? records.map((raw) => {
        const id = plainRecord(raw);
        return {
          run: typeof id?.["run"] === "string" ? id["run"] : null,
          seq: typeof id?.["seq"] === "number" && Number.isFinite(id["seq"]) ? id["seq"] : null,
        };
      })
    : [{ run: null, seq: null }];
  const payload: OpenPlanRequest = { request: {
    asker: sanitizeAsker(asker),
    view: scalarString(view),
    window: sanitizeWindow(window),
    note: scalarString(note),
    budget: sanitizeBudget(budget, false),
    records: ids,
  } };
  const raw = preflight("planOpen", payload);
  const result = response<OpenPlanOutcome>(raw);
  if (result.outcome.code === "open.planned" && result.query && result.records) {
    return { refused: false, query: result.query as unknown as Extract<OpenPlan, { refused: false }>["query"], records: result.records };
  }
  if (result.outcome.code === "open.refused" && result.refusals) {
    return { refused: true, refusals: result.refusals as Extract<OpenPlan, { refused: true }>["refusals"] };
  }
  throw new TypeError(`Core refused the planning payload: ${result.outcome.code}`);
}

function preflight(operation: "planQuery" | "planOpen", payload: QueryPlanRequest | OpenPlanRequest): Uint8Array {
  const bytes = utf8.encode(exactText(payload));
  planner ??= loadBundledCore(new URL("../../core/", import.meta.url), (module) =>
    instantiateBridge(module, nodePorts({ cwd: "/" })));
  let raw: Uint8Array;
  try {
    raw = planner[operation](bytes);
  } catch (error) {
    planner = undefined;
    throw error;
  }
  return raw;
}

export function planQueryWithCore({ asker, view, window, budget, note, fold }: QueryRequest): QueryPlan {
  const payload: QueryPlanRequest = { request: {
    asker: sanitizeAsker(asker),
    view: scalarString(view),
    window: sanitizeWindow(window),
    budget: sanitizeBudget(budget, true),
    note: scalarString(note),
    fold: scalarBoolean(fold),
  } };
  const result = response<QueryPlanOutcome>(preflight("planQuery", payload));
  if (result.query) return { refused: false, query: result.query as unknown as Extract<QueryPlan, { refused: false }>["query"] };
  if (result.refusals) return { refused: true, refusals: result.refusals as Extract<QueryPlan, { refused: true }>["refusals"] };
  throw new TypeError(`Core refused the planning payload: ${result.outcome.code}`);
}
