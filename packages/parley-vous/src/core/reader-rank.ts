// Synchronous standalone reader rules use the same identity-verified core as recorded reads.
import type { StandaloneRankOutcome, StandaloneRankRequest } from "../bridge.generated.ts";
import { loadBundledCore } from "../core-loader.ts";
import type { LoadedRecord } from "../read/load.ts";
import { exactNoHooks } from "../write/exact.ts";
import { instantiateBridge, type Bridge } from "./bridge.ts";
import { nodePorts } from "./node-host.ts";
import { response } from "./opened-run.ts";
import { restoredBy } from "./reader-order.ts";

let reader: Bridge | undefined;
const utf8 = new TextEncoder();

type Operation = "rank" | "outcomes" | "fold" | "tool-owned" | "failure-surface" | "view-surface" | "implies-change";
type Options = Partial<Pick<StandaloneRankRequest, "view" | "outcomes" | "heldBack">>;

function usableT(value: unknown): number | undefined {
  return typeof value === "number" && Number.isSafeInteger(value) && value >= 0 ? value : undefined;
}

export function readerRule(
  operation: Operation,
  records: readonly LoadedRecord[],
  options: Options = {},
): StandaloneRankOutcome {
  const request: StandaloneRankRequest = {
    operation,
    records: records.map((record) => {
      const provenance = restoredBy(record);
      const t = usableT(record.t);
      return {
        run: record.run, seq: record.seq,
        ...(record.event == null ? {} : { event: record.event }),
        ...(t === undefined ? {} : { t }),
        record: record.record,
        ...(record.runHeldBack === undefined ? {} : { runHeldBack: record.runHeldBack }),
        ...(provenance === undefined ? {} : { restoredBy: [...provenance] }),
      };
    }),
    ...options,
  };
  const bytes = utf8.encode(exactNoHooks(request));
  reader ??= loadBundledCore(new URL("../../core/", import.meta.url), (module) =>
    instantiateBridge(module, nodePorts({ cwd: "/" })));
  let raw: Uint8Array;
  try {
    raw = reader.rankStandalone(bytes);
  } catch (error) {
    reader = undefined;
    throw error;
  }
  const result = response<StandaloneRankOutcome>(raw);
  if (result.outcome.code !== "read.rule_applied") {
    throw Object.assign(new TypeError(`Core refused the reader rule: ${result.outcome.code}`), { outcome: result.outcome });
  }
  return result;
}
