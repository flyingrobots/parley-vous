import type { QueryPlan, QueryRequest } from "../read/query.ts";
// A preflight has no Git, clock, filesystem or stream effects. Only the bundled artifact is loaded.
import type { OpenPlanOutcome, OpenPlanRequest, QueryPlanRequest, QueryPlanOutcome } from "../bridge.generated.ts";
import { loadBundledCore } from "../core-loader.ts";
import type { OpenPlan, OpenRequest } from "../read/open.ts";
import { exactText } from "../write/exact.ts";
import { instantiateBridge, type Bridge } from "./bridge.ts";
import { nodePorts } from "./node-host.ts";
import { response } from "./opened-run.ts";

let planner: Bridge | undefined;
const utf8 = new TextEncoder();

export function planWithCore(request: OpenRequest): OpenPlan {
  const { asker, view, window, note, budget, records } = request;
  // A record reference accepts unknown values for validation. Do not serialize arbitrary host
  // objects, boxed numbers or bigint as if they were a caller's string run or number seq.
  const ids = Array.isArray(records) ? records.map((id: { run?: unknown; seq?: unknown } | null) => ({
    run: typeof id?.run === "string" ? id.run : null,
    seq: typeof id?.seq === "number" && Number.isFinite(id.seq) ? id.seq : null,
  })) : undefined;
  const payload: OpenPlanRequest = { request: {
    ...(asker == null ? {} : { asker: { tool: asker.tool, cwd: asker.cwd, task: asker.task } }),
    view, window: window && { from: window.from, to: window.to }, note,
    budget: budget && { bytes: budget.bytes, ms: budget.ms }, records: ids,
  } };
  const raw = preflight("planOpen",payload);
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

export function planQueryWithCore({asker, view, window, budget, note, fold}: QueryRequest): QueryPlan {
  const payload: QueryPlanRequest = { request: {
    asker: asker && {tool:asker.tool,cwd:asker.cwd,task:asker.task}, view,
    window: window && {from:window.from,to:window.to},
    budget: budget && {records:budget.records,bytes:budget.bytes,ms:budget.ms}, note,fold,
  }};
  const result = response<QueryPlanOutcome>(preflight("planQuery",payload));
  if (result.query) return {refused:false,query:result.query as unknown as Extract<QueryPlan,{refused:false}>["query"]};
  if (result.refusals) return {refused:true,refusals:result.refusals as Extract<QueryPlan,{refused:true}>["refusals"]};
  throw new TypeError(`Core refused the planning payload: ${result.outcome.code}`);
}
