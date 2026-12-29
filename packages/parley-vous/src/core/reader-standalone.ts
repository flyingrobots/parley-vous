// Standalone reads use filesystem and environment ports only. They have no recorded reader run.
import { resolve } from "node:path";
import type { ReadLoadOutcome, ReadLoadRequest } from "../bridge.generated.ts";
import { loadBundledCore } from "../core-loader.ts";
import type { LoadOptions, Load } from "../read/load.ts";
import type { Where } from "./contracts.ts";
import { exactText } from "../write/exact.ts";
import { instantiateBridge } from "./bridge.ts";
import { nodePorts } from "./node-host.ts";
import { response } from "./opened-run.ts";
import { captureReadOrder } from "./reader-order.ts";
import { validatorCallback } from "./reader-validator.ts";

export function standaloneLoad(opts: LoadOptions, file?: string, where?: Where): Load {
  let failure: { error: unknown } | undefined;
  const ports = nodePorts({
    cwd: resolve(opts.cwd ?? process.cwd()),
    ...(opts.env === undefined ? {} : { env: opts.env }),
    ...(opts.home === undefined ? {} : { home: opts.home }),
    onReadError(path, error) {
      if (path === file) failure = { error };
    },
  });
  const { recordOrder, restore } = captureReadOrder(ports);
  if (opts.validate) {
    ports.invokeCallback = validatorCallback(opts.validate, recordOrder, (error) => {
      failure ??= { error };
    });
  }
  const bridge = loadBundledCore(new URL("../../core/", import.meta.url), (module) => instantiateBridge(module, ports));
  const request: ReadLoadRequest = {
    ...(file === undefined ? {} : { file }),
    ...(where === undefined ? {} : { where }),
    load: {
      javascriptNumbers: true,
      ...(file === undefined && opts.history ? { history: [...opts.history] } : {}),
      ...(opts.sidecars === undefined ? {} : { sidecars: opts.sidecars }),
      ...(opts.validate ? { validatorSlot: 1 } : {}),
    },
    ...(opts.authority === undefined ? {} : { authority: opts.authority }),
  };
  const result = response<ReadLoadOutcome>(bridge.loadReceipts(new TextEncoder().encode(exactText(request))));
  if (failure) throw failure.error;
  if (!result.load) {
    const first = result.refusals?.[0];
    const message = first
      ? `${first.code}: ${first.problem}${first.remedy ? ` (${first.remedy})` : ""}`
      : `the load did not complete: ${result.outcome.code}`;
    throw Object.assign(new Error(message), {
      outcome: result.outcome,
      ...(result.refusals === undefined ? {} : { refusals: result.refusals }),
    });
  }
  const load = result.load as unknown as Load;
  restore(load);
  return load;
}
