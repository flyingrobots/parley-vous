import { describeException, describeHandlerException } from "./callback-error.ts";
// The package-side lifetime of one prepared invocation. The core owns every output sink.
import type { DeclaredRunInput, HookReply, HookRequest, InvocationSelection, StartConfiguration, StartOutcome, StartupResolution } from "../bridge.generated.ts";
import { declareTool, loadWriterBridge, planInvocation } from "./writer-plan.ts";
import { captureConsole } from "../write/console-capture.ts";
import { exactNoHooks, parseExact, plain, unwritableClause, unwritablePlain } from "../write/exact.ts";
import { isHistorySink } from "./host-helpers.ts";
import type { HistorySink, HistoryTransform } from "./contracts.ts";
import type { MainOptions, ToolSpec } from "../write/tool.ts";
import { isHistoryRefusal } from "../write/refusal.ts";
import { ParleyRedactionConflict } from "../write/run-contract.ts";
import { appendHistorySegment, nodePorts } from "./node-host.ts";
import { ABORT, CAPTURE, CLOSE, REPORT, Run, response } from "./opened-run.ts";

interface Hooks {
  sink?: HistorySink;
  managedHistory?: boolean;
  human?: (line: Record<string, unknown>) => string | null;
  verbatim?: boolean;
  history?: { transform: HistoryTransform; name?: string };
}

const encode = (value: unknown): Uint8Array => Buffer.from(exactNoHooks(value));

export function invokeWriterHook(slot: number, bytes: Uint8Array, hooks: Hooks): Uint8Array {
  const request = parseExact(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
  if (!request.ok) throw new TypeError("Invalid core callback request");
  const { contract, record } = request.value as HookRequest;
  let reply: HookReply;
  try {
    if (slot === 3 && hooks.sink && contract === "history_append_v1" && typeof record.line === "string") {
      hooks.sink.append(record.line);
      reply = { contract, action: "accepted" };
    } else if (slot === 3 && hooks.managedHistory && contract === "history_append_v1"
      && typeof record.line === "string" && typeof record.path === "string" && typeof record.create === "boolean") {
      appendHistorySegment(record.path, record.line, record.create);
      reply = { contract, action: "accepted" };
    } else if (slot === 3 && (hooks.sink || hooks.managedHistory) && contract === "history_close_v1") {
      hooks.sink?.close();
      reply = { contract, action: "accepted" };
    } else if (slot === 1 && contract === "human_v1" && hooks.human) {
      const text = hooks.human(record);
      reply = text == null ? { contract, action: "default_prose" }
        : typeof text === "string" ? { contract, action: "render", text }
        : { contract, action: "failed" };
    } else if (slot === 2 && contract === "history_v1" && hooks.history) {
      const value = hooks.history.transform(record);
      if (value == null) reply = { contract, action: "withhold" };
      else if (isHistoryRefusal(value)) {
        const { code, problem, remedy } = value;
        reply = { contract, action: "refuse", diagnostic: { code, problem, ...(remedy === undefined ? {} : { remedy }) } };
      } else {
        // Snapshot hooks once before JSON can turn NaN or infinity into a valid null.
        const snapshot = plain(value);
        if (!snapshot || typeof snapshot !== "object" || Array.isArray(snapshot)) {
          return encode({ contract, action: "failed" } satisfies HookReply);
        }
        // The receipt owns the envelope. A transform can return arbitrary values in these
        // positions: omit them before transport, and the core reattaches its original values.
        const {event: _event, t: _time, seq: _seq, run: _run, _schema: _stamp, ...body} = snapshot as Record<string, unknown>;
        const why = unwritablePlain(body);
        if (why) reply = { contract, action: why === "integer" ? "oversized_integer" : "nonfinite_number" };
        else reply = { contract, action: "project", record: body };
        return encode(reply);
      }
    } else throw new TypeError("Unregistered callback slot or contract");
    return encode(reply);
  } catch {
    return encode({ contract, action: "failed" } satisfies HookReply);
  }
}


/** Report a failed writer operation, including failure to describe or report the handler's throw. */
function reportWriterFailure(run: Run, failure: unknown, lostDiagnostic: boolean): void {
  const {problem, stack} = describeException(failure, "the writer itself failed: ");
  const remedy = `this is a defect in parley-vous; report it with the receipt at ${run.receiptPath}`;
  try {
    run[REPORT]({contract: lostDiagnostic ? "reporting_failure_v1" : "writer_failure_v1",
      problem, remedy,
      ...(stack === undefined ? {} : {stack})});
  } catch {
    run[REPORT]({contract: "unreported_v1"});
  }
}

type Resolvers = Pick<MainOptions, "resolved" | "inputs">;

function argumentProblem(error: unknown): string {
  try { return String(error instanceof Error ? error.message || error.name : error); }
  catch { return "the thrown value could not be described"; }
}

/** Run only the language-owned callbacks selected by the core, in declaration order. */
async function credentialSources(selection: InvocationSelection, spec: ToolSpec, config: StartupResolution): Promise<void> {
  if (spec.sources) {
    const presentSources: string[] = [];
    for (const source of selection.sources) {
      try { if (await spec.sources[source]?.()) presentSources.push(source); }
      catch { /* A failed credential probe is absent. */ }
    }
    config.presentSources = presentSources;
  }
}

function normalizeInputs(value: unknown): DeclaredRunInput[] {
  if (!Array.isArray(value)) throw new TypeError("inputs must return an array");
  const normalized: DeclaredRunInput[] = [];
  for (let i = 0; i < value.length; i++) {
    const entry = value[i];
    if (!entry || typeof entry !== "object" || Array.isArray(entry)) {
      throw new TypeError(`inputs[${i}] must be an object`);
    }
    const { path, role, exclude, digestAtEnd } = entry as Record<string, unknown>;
    if (typeof path !== "string" || path.length === 0) {
      throw new TypeError(`inputs[${i}].path must be a non-empty string`);
    }
    const item: DeclaredRunInput = { path };
    if (role !== undefined) {
      if (typeof role !== "string" || role.length === 0) {
        throw new TypeError(`inputs[${i}].role must be a non-empty string`);
      }
      item.role = role;
    }
    if (exclude !== undefined) {
      if (!Array.isArray(exclude)) {
        throw new TypeError(`inputs[${i}].exclude must be an array of strings`);
      }
      const excludes: string[] = [];
      for (let j = 0; j < exclude.length; j++) {
        const pattern = exclude[j];
        if (typeof pattern !== "string") {
          throw new TypeError(`inputs[${i}].exclude[${j}] must be a string`);
        }
        excludes.push(pattern);
      }
      item.exclude = excludes;
    }
    if (digestAtEnd !== undefined) {
      if (typeof digestAtEnd !== "boolean") {
        throw new TypeError(`inputs[${i}].digestAtEnd must be a boolean`);
      }
      item.digestAtEnd = digestAtEnd;
    }
    normalized.push(item);
  }
  return normalized;
}

async function resolveInvocation(
  selection: InvocationSelection, options: Resolvers, config: StartupResolution,
): Promise<void> {
  const { args, command } = selection;
  if (selection.discovery !== undefined || command === undefined) return;
  try {
    // Resolvers share the working argument array, as in main(). The handler receives a copy.
    const resolveArgs = options.resolved;
    const resolved = resolveArgs ? await resolveArgs(args, command) : undefined;
    const declareInputs = options.inputs;
    if (declareInputs) {
      config.inputs = normalizeInputs(await declareInputs(args, command));
    }
    if (resolveArgs) {
      const snapshot = plain(resolved, "resolved");
      if (!snapshot || typeof snapshot !== "object" || Array.isArray(snapshot)) {
        throw new TypeError("resolved is not an object once written as JSON");
      }
      const why = unwritablePlain(snapshot, false);
      if (why) throw new TypeError(`resolved carries ${unwritableClause(why)}`);
      config.resolved = snapshot as Record<string, unknown>;
    }
  } catch (error) {
    delete config.resolved;
    delete config.inputs;
    config.argumentFailure = argumentProblem(error);
  }
}

/** Run a prepared declaration against the module shipped beside these sources. A discovery or
 * startup failure is already terminal. Only an open handle is delivered to the handler. */
export async function conductCoreWriter(
  spec: ToolSpec,
  configuration: Omit<StartConfiguration, "humanRenderer" | "historyProjection" | "historySink">,
  options: Parameters<typeof nodePorts>[0] & Resolvers & Pick<MainOptions, "history">,
  handler: (run: Run, args: string[]) => void | Promise<void>,
  history?: Hooks["history"],
  initialize?: () => Pick<StartConfiguration, "captureDirectories" | "interactiveFailure">,
  capture = captureConsole(),
): Promise<number> {
  let run: Run | undefined;
  let pendingStart: number | undefined;
  let bridge: ReturnType<typeof loadWriterBridge> | undefined;
  return capture.run(async () => {
  try {
    const supplied = options.history;
    const settings = supplied === null || (supplied !== undefined && isHistorySink(supplied))
      ? { sink: supplied } : supplied;
    const projection = history ?? (settings?.transform ? {
      transform: settings.transform, ...(settings.name === undefined ? {} : { name: settings.name }),
    } : undefined);
    const hooks: Hooks = {
      ...(spec.human ? { human: spec.human } : {}),
      ...(spec.humanVerbatim === undefined ? {} : { verbatim: spec.humanVerbatim }),
      ...(projection === undefined ? {} : { history: projection }),
      ...(settings?.sink ? { sink: settings.sink } : { managedHistory: settings?.sink !== null }),
    };
    // A callback executes inside the guest call. Its console output must wait until that call returns.
    let inCallback = false;
    const pending: { method: string; text: string }[] = [];
    const ports = nodePorts(options);
    bridge = loadWriterBridge({
      ...ports,
      invokeCallback(slot, bytes) {
        inCallback = true;
        try { return invokeWriterHook(slot, bytes, hooks); }
        finally { inCallback = false; }
      },
    });
    // Keep start tied to the exact declaration and argv used by the plan across async callbacks.
    const declarationBytes = declareTool(spec);
    const config: StartConfiguration = { ...configuration, sourceMemberOrder: true, argv: [...configuration.argv] };
    if (settings?.sink === null) config.historySink = { kind: "off" };
    else if (hooks.sink) config.historySink = { kind: "host", slot: 3, dir: hooks.sink.dir, path: hooks.sink.path };
    else if (!ports.createsAnchored()) config.historySink = { kind: "host", slot: 3 };
    if (hooks.human) config.humanRenderer = { slot: 1, ...(hooks.verbatim === undefined ? {} : { verbatim: hooks.verbatim }) };
    if (hooks.history) {
      const { transform, name } = hooks.history;
      config.historyProjection = { kind: "host", slot: 2, name: (name ?? transform.name).trim() || "anonymous", source: transform.toString() };
    }
    if (initialize) Object.assign(config, initialize());
    const plan = planInvocation(bridge, declarationBytes, config.argv);
    const identified = response<StartOutcome>(bridge.identifyStart(declarationBytes, encode(config)));
    if (identified.outcome.code !== "run.identified" || identified.run === undefined) {
      if (typeof identified.status === "number") return identified.status;
      throw Object.assign(new TypeError(identified.outcome.code), { outcome: identified.outcome });
    }
    pendingStart = identified.run;
    const resolution: StartupResolution = {};
    if (plan.selection) await credentialSources(plan.selection, spec, resolution);
    const reserved = response<StartOutcome>(bridge.reserveStart(pendingStart));
    if (reserved.outcome.code !== "run.reserved") {
      if (typeof reserved.status === "number") return reserved.status;
      throw Object.assign(new TypeError(reserved.outcome.code), { outcome: reserved.outcome });
    }
    if (plan.selection) await resolveInvocation(plan.selection, options, resolution);
    const captured = capture.drain();
    if (captured.length) resolution.captured = captured.map(item => ({ contract: "console_v1" as const, ...item }));
    const start = response<StartOutcome>(bridge.completeStart(pendingStart, encode(resolution)));
    if (start.outcome.code !== "run.started") {
      if (typeof start.status === "number") return start.status;
      throw Object.assign(new TypeError(start.outcome.code), { outcome: start.outcome });
    }
    const opened = new Run(bridge, start, {
      tool: spec.name, version: spec.version, cwd: options.cwd, dryRun: plan.selection?.dryRun ?? false,
      ...(config.session === undefined ? {} : { session: config.session }),
    }, () => {
      for (const item of pending.splice(0)) opened[CAPTURE]({ contract: "console_v1", ...item });
    });
    run = opened;
    pendingStart = undefined;
    if (!plan.selection || plan.selection.command === undefined || plan.selection.discovery !== undefined) {
      throw new TypeError("Core started a run without a matching command selection");
    }
    if (opened.sinkFailed) return opened.end();

    capture.attach({
      get ended() { return opened.ended; },
      write(method, text) {
        if (inCallback) pending.push({ method, text });
        else opened[CAPTURE]({ contract: "console_v1", method, text });
      },
    });
    try {
      await handler(opened, [...plan.selection.args]);
    } catch (error) {
      if (opened.ended) return 4;
      if (!(error instanceof ParleyRedactionConflict)) {
        const remedy = `this is a defect in the tool; report it with the receipt at ${opened.receiptPath}`;
        try { opened[REPORT]({ contract: "uncaught_v1", ...describeHandlerException(error), remedy }); }
        catch (reporting) { reportWriterFailure(opened, reporting, true); }
      }
    }
    return opened.end();
  } catch (failure) {
    // Once the head exists a failed writer operation still owes the receipt its terminal line.
    if (!run) throw failure;
    if (run.ended) return 4;
    try { reportWriterFailure(run, failure, false); }
    catch { return 4; }
    try { return run.end(); }
    catch { return 4; }
  } finally {
    try {
      if (run?.ended) run[CLOSE]();
      else if (run) run[ABORT]();
      else if (pendingStart !== undefined) bridge?.abort(pendingStart);
    } catch {
      // A trapped Wasm instance is already discarded; never mask the root error or override status 4.
    } finally { capture.release(); }
  }
  });
}
