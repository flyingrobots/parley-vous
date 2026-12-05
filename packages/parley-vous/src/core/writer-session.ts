// The package-side lifetime of one prepared invocation. The core owns every output sink.
import type { HookReply, HookRequest, StartConfiguration, StartOutcome, ToolDeclaration } from "../bridge.generated.ts";
import { loadBundledCore } from "../core-loader.ts";
import { captureConsole } from "../write/console-capture.ts";
import { exactJson, parseExact } from "../write/exact.ts";
import type { HistoryTransform } from "../write/history.ts";
import type { ToolSpec } from "../write/tool.ts";
import { isHistoryRefusal } from "../write/refusal.ts";
import { ParleyRedactionConflict } from "../write/run-contract.ts";
import { instantiateBridge } from "./bridge.ts";
import { nodePorts } from "./node-host.ts";
import { OpenedRun, response } from "./opened-run.ts";

interface Hooks {
  human?: (line: Record<string, unknown>) => string | null;
  verbatim?: boolean;
  history?: { transform: HistoryTransform; name?: string };
}

const encode = (value: unknown): Uint8Array => Buffer.from(exactJson(value));

export function invokeWriterHook(slot: number, bytes: Uint8Array, hooks: Hooks): Uint8Array {
  const request = parseExact(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
  if (!request.ok) throw new TypeError("Invalid core callback request");
  const { contract, record } = request.value as HookRequest;
  let reply: HookReply;
  try {
    if (slot === 1 && contract === "human_v1" && hooks.human) {
      const text = hooks.human(record);
      reply = text === null ? { contract, action: "default_prose" } : { contract, action: "render", text };
    } else if (slot === 2 && contract === "history_v1" && hooks.history) {
      const value = hooks.history.transform(record);
      if (value == null) reply = { contract, action: "withhold" };
      else if (isHistoryRefusal(value)) {
        const { code, problem, remedy } = value;
        reply = { contract, action: "refuse", diagnostic: { code, problem, ...(remedy === undefined ? {} : { remedy }) } };
      } else reply = { contract, action: "project", record: value };
    } else throw new TypeError("Unregistered callback slot or contract");
    return encode(reply);
  } catch {
    return encode({ contract, action: "failed" } satisfies HookReply);
  }
}

function describe(thrown: unknown): { problem: string; stack?: string } {
  try {
    const error = thrown instanceof Error ? thrown : new Error(String(thrown));
    let stack: string | undefined;
    try { if (typeof error.stack === "string") stack = error.stack; } catch { /* optional host evidence */ }
    return { problem: `uncaught ${error.name}: ${error.message || "(no message)"}`, ...(stack === undefined ? {} : { stack }) };
  } catch {
    return { problem: "uncaught value that could not be described" };
  }
}

/** Run a prepared declaration against the module shipped beside these sources. A discovery or
 * startup failure is already terminal. Only an open handle is delivered to the handler. */
export async function conductCoreWriter(
  spec: ToolSpec,
  configuration: Omit<StartConfiguration, "humanRenderer" | "historyProjection">,
  options: Parameters<typeof nodePorts>[0],
  handler: (run: OpenedRun) => void | Promise<void>,
  history?: Hooks["history"],
): Promise<number> {
  const declaration: ToolDeclaration = {
    tool: spec.name, version: spec.version, retention: spec.retention,
    commands: Object.entries(spec.commands).map(([name, command]) => ({
      name, intent: command.intent, effects: command.effects, secrets: [...(command.secrets ?? [])],
      emits: [...command.emits], ...(command.errors === undefined ? {} : { errors: [...command.errors] }),
    })),
  };
  const hooks: Hooks = {
    ...(spec.human ? { human: spec.human } : {}),
    ...(spec.humanVerbatim === undefined ? {} : { verbatim: spec.humanVerbatim }),
    ...(history === undefined ? {} : { history }),
  };
  // A callback executes inside the guest call. Its console output must wait until that call returns.
  let inCallback = false;
  const pending: { method: string; text: string }[] = [];
  const bridge = loadBundledCore(new URL("../../core/", import.meta.url), module => instantiateBridge(module, {
    ...nodePorts(options),
    invokeCallback(slot, bytes) {
      inCallback = true;
      try { return invokeWriterHook(slot, bytes, hooks); }
      finally { inCallback = false; }
    },
  }));
  const config: StartConfiguration = { ...configuration };
  if (hooks.human) config.humanRenderer = { slot: 1, ...(hooks.verbatim === undefined ? {} : { verbatim: hooks.verbatim }) };
  if (hooks.history) {
    const { transform, name } = hooks.history;
    config.historyProjection = { kind: "host", slot: 2, name: (name ?? transform.name).trim() || "anonymous", source: transform.toString() };
  }
  const capture = captureConsole();
  let run: OpenedRun | undefined;
  try {
    const start = response<StartOutcome>(bridge.start(encode(declaration), encode(config)));
    if (start.outcome.code !== "run.started") {
      if (typeof start.status === "number") return start.status;
      throw Object.assign(new TypeError(start.outcome.code), { outcome: start.outcome });
    }
    if (typeof start.run !== "number") throw new TypeError("Core returned no open run handle");
    const opened = new OpenedRun(bridge, start.run, () => {
      for (const item of pending.splice(0)) opened.capture({ contract: "console_v1", ...item });
    });
    run = opened;
    capture.attach({
      get ended() { return opened.ended; },
      write(method, text) {
        if (inCallback) pending.push({ method, text });
        else opened.capture({ contract: "console_v1", method, text });
      },
    });
    try {
      await handler(opened);
    } catch (error) {
      if (opened.ended) return 4;
      if (!(error instanceof ParleyRedactionConflict)) {
        const path = (start.line?.paths as { receipt?: string } | undefined)?.receipt;
        const remedy = path ? `this is a defect in the tool; report it with the receipt at ${path}` : "this is a defect in the tool; report it with the receipt";
        try { opened.report({ contract: "uncaught_v1", ...describe(error), remedy }); }
        catch (reporting) {
          try { opened.report({ contract: "reporting_failure_v1", ...describe(reporting) }); }
          catch { opened.report({ contract: "unreported_v1" }); }
        }
      }
    }
    return opened.end();
  } finally {
    capture.release();
    if (run?.ended) run.close();
    else run?.abort();
  }
}
