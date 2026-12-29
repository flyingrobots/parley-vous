// Host ports and delivery shared by the two recorded reader operations.
import type { ReadAnswer, ReadRequest } from "../bridge.generated.ts";
import { loadBundledCore } from "../core-loader.ts";
import { MONOTONIC, QUERY_SCHEMA, READER, Tee, type QueryOptions } from "../read/query.ts";
import { exactText, parseExact } from "../write/exact.ts";
import { instantiateBridge } from "./bridge.ts";
import { nodePorts } from "./node-host.ts";
import { captureReadOrder } from "./reader-order.ts";
import { validatorCallback } from "./reader-validator.ts";
import { response } from "./opened-run.ts";

const utf8 = new TextEncoder();
export function recordRead(query: ReadRequest["query"], cwd: string, started: number, opts: QueryOptions) {
  const stdout = new Tee(opts.stdout);
  const stderr = new Tee(opts.stderr);
  const env = opts.env ?? process.env;
  const session = (opts.session ?? env["PARLEY_VOUS_SESSION"]) || undefined;
  const ports = nodePorts({
    cwd, env, stdout, stderr,
    ...(opts.home === undefined ? {} : { home: opts.home }),
    ...(opts.now === undefined ? {} : { now: opts.now }),
  });
  const { recordOrder, restore } = captureReadOrder(ports);
  if (opts.validate) ports.invokeCallback = validatorCallback(opts.validate, recordOrder);
  const clock = opts.clock ?? MONOTONIC;
  // The caller took the first clock reading at its public entry point. Pass the elapsed time;
  // a scripted clock may start negative, and only differences are part of the public contract.
  let first = true;
  ports.monotonic = () => {
    if (first) {
      first = false;
      return 0n;
    }
    return BigInt(Math.max(0, Math.round((clock() - started) * 1e6)));
  };
  const bridge = loadBundledCore(new URL("../../core/", import.meta.url), (module) => instantiateBridge(module, ports));
  const request: ReadRequest = {
    reader: opts.tool ?? READER,
    complete: true,
    load: {
      javascriptNumbers: true,
      ...(opts.validate ? { validatorSlot: 1 } : {}),
      ...(opts.history === undefined ? {} : { history: [...opts.history] }),
      ...(opts.sidecars === undefined ? {} : { sidecars: opts.sidecars }),
    },
    query: { event: "query", _schema: QUERY_SCHEMA, ...query, ...(session === undefined ? {} : { session }) },
    authority: {
      selection: { kind: "named", id: "local-user", version: "1.0.0" },
      host: { kind: "established", allowBuiltinDiscovery: true },
      sources: { builtinDiscovery: true },
    },
  };
  const result = response<ReadAnswer>(bridge.read(utf8.encode(exactText(request))));
  const lines = stdout.lines.flatMap((line) => {
    const parsed = parseExact(line);
    return parsed.ok && parsed.value && typeof parsed.value === "object" && !Array.isArray(parsed.value)
      ? [parsed.value as Record<string, unknown>]
      : [];
  });
  return { result, lines, restore };
}
