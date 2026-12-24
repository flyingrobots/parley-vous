import { closeSync, writeSync } from "node:fs";
import { hostname } from "node:os";
import { basename } from "node:path";
import type { DirectRunRequest, StartOutcome } from "../bridge.generated.ts";
import { exactNoHooks, exactText, plain, unwritableClause, unwritablePlain } from "../write/exact.ts";
import type { RunInit } from "../write/run.ts";
import { nodePorts } from "./node-host.ts";
import { ABORT, CLOSE, Run as OpenRun, response } from "./opened-run.ts";
import type { DirHandle, Done } from "./ports.ts";
import { inexactNumbers, loadWriterBridge } from "./writer-plan.ts";
import { invokeWriterHook } from "./writer-session.ts";

function schemaDeclarations(init: RunInit): DirectRunRequest["schemas"] {
  const documents = new Map(init.projection?.schemas);
  for (const [key, document] of init.schemas ?? []) documents.set(key, document);
  return [...documents].flatMap(([key, document]) => {
    const separator = key.lastIndexOf("@");
    if (separator < 1) return [];
    const id = key.slice(0, separator), version = key.slice(separator + 1);
    const copy = plain(document, "schema");
    if (!copy || typeof copy !== "object" || Array.isArray(copy) || unwritablePlain(copy, false)) {
      throw new TypeError(`schema ${key} cannot be represented as a JSON Schema object`);
    }
    const uncertain = inexactNumbers(copy);
    return [{
      id,
      version,
      document: copy as Record<string, unknown>,
      ...(uncertain.length ? { inexactNumbers: uncertain } : {}),
    }];
  });
}

function resolvedText(resolved: RunInit["resolved"]): string | undefined {
  if (resolved === undefined) return undefined;
  const snapshot = plain(resolved, "resolved");
  const why = unwritablePlain(snapshot);
  if (why) throw new TypeError(`resolved carries ${unwritableClause(why)}`);
  return exactText(snapshot);
}

function safeHostname(explicit?: string): string {
  if (explicit) return explicit;
  try {
    return hostname() || "unknown";
  } catch {
    return "unknown";
  }
}

function requestFor(init: RunInit): DirectRunRequest {
  const resolvedJson = resolvedText(init.resolved);
  return {
    tool: init.tool,
    version: init.v,
    hostname: safeHostname(init.hostname),
    pid: init.pid ?? process.pid,
    ...(init.instance === undefined ? {} : { instance: init.instance }),
    runId: init.id,
    ...(init.session === undefined ? {} : { session: init.session }),
    dryRun: init.dryRun,
    cwd: init.cwd,
    receiptPath: init.receiptPath,
    receiptDir: init.receiptDir,
    command: init.command,
    ...(resolvedJson === undefined ? {} : { resolvedJson }),
    inputs: init.inputs.map(({ path, role, exclude, digestAtEnd }) => ({
      path,
      ...(role === undefined ? {} : { role }),
      ...(exclude === undefined ? {} : { exclude: [...exclude] }),
      ...(digestAtEnd === undefined ? {} : { digestAtEnd }),
    })),
    secretValues: [...init.secretValues],
    headRedacted: init.headRedacted,
    schemas: schemaDeclarations(init),
    ...(init.human === undefined ? {} : {
      humanRenderer: { slot: 1, ...(init.humanVerbatim === undefined ? {} : { verbatim: init.humanVerbatim }) },
    }),
    ...(init.projection === undefined ? {} : {
      historyProjection: { kind: "host", slot: 2, name: init.projection.name, source: init.projection.fn.toString() },
    }),
    historySink: init.history === undefined
      ? { kind: "off" }
      : { kind: "host", slot: 3, dir: init.history.dir, path: init.history.path },
  };
}

function attach(init: RunInit) {
  const ports = nodePorts({ cwd: init.cwd, now: init.now, stdout: init.stdout, stderr: init.stderr });
  const receiptName = basename(init.receiptPath);
  let receiptDir: DirHandle | undefined;
  const isReceipt = (dir: DirHandle, path: string) => dir === receiptDir && path === receiptName;
  const appendReceipt = (bytes: Uint8Array): Done => {
    try {
      const written = writeSync(init.receiptFd, bytes);
      return written === bytes.length ? { ok: null }
        : { err: { kind: { tag: "short-write", written: BigInt(written) }, message: "short receipt write" } };
    } catch (error) {
      return { err: { kind: { tag: "other" }, message: error instanceof Error ? error.message : String(error) } };
    }
  };
  const bridge = loadWriterBridge({
    ...ports,
    openDir(path) {
      const opened = ports.openDir(path);
      if (path === init.receiptDir && receiptDir === undefined && "ok" in opened) receiptDir = opened.ok;
      return opened;
    },
    append: (path, bytes, policy) =>
      path === init.receiptPath ? appendReceipt(bytes) : ports.append(path, bytes, policy),
    appendIn: (dir, path, bytes) =>
      isReceipt(dir, path) ? appendReceipt(bytes) : ports.appendIn(dir, path, bytes),
    // An abort must never remove the file the constructor was given by its caller.
    removeFile: path => path === init.receiptPath ? { ok: null } : ports.removeFile(path),
    removeIn: (dir, path) => isReceipt(dir, path) ? { ok: null } : ports.removeIn(dir, path),
    invokeCallback: (slot, bytes) => invokeWriterHook(slot, bytes, {
      ...(init.human === undefined ? {} : { human: init.human }),
      ...(init.history === undefined ? {} : { sink: init.history }),
      ...(init.projection === undefined ? {} : { history: { transform: init.projection.fn } }),
    }),
  });
  const start = response<StartOutcome>(bridge.directRun(Buffer.from(exactNoHooks(requestFor(init)))));
  if (start.outcome.code !== "run.started") {
    throw Object.assign(new TypeError(start.outcome.code), { outcome: start.outcome });
  }
  return { bridge, start };
}

// These descriptors were given to public constructors. Handler runs own their ports through main.
const receiptFds = new WeakMap<OpenRun, number>();
const failedClose = new WeakSet<OpenRun>();

function releaseReceiptFd(run: OpenRun): void {
  const fd = receiptFds.get(run);
  if (fd !== undefined) {
    receiptFds.delete(run);
    try { closeSync(fd); }
    catch { failedClose.add(run); }
  }
}

export class Run extends OpenRun {
  constructor(init: RunInit) {
    const { bridge, start } = attach(init);
    super(bridge, start, { tool: init.tool, version: init.v, cwd: init.cwd, dryRun: init.dryRun,
      ...(init.session === undefined ? {} : { session: init.session }) });
    Object.defineProperty(this, "receiptDir", {
      value: init.receiptDir, configurable: true, enumerable: true, writable: true,
    });
    receiptFds.set(this, init.receiptFd);
  }

  static [Symbol.hasInstance](value: unknown): boolean {
    return this === Run ? value instanceof OpenRun : super[Symbol.hasInstance](value);
  }

  override get status(): number | null {
    return failedClose.has(this) ? 4 : super.status;
  }

  override end(status?: number): number {
    const final = super.end(status);
    releaseReceiptFd(this);
    this[CLOSE]();
    return failedClose.has(this) ? 4 : final;
  }

  override [CLOSE](): void {
    try {
      super[CLOSE]();
    } catch (error) {
      if ((error as { outcome?: { code?: string } })?.outcome?.code !== "bridge.run_open") {
        releaseReceiptFd(this);
      }
      throw error;
    }
    releaseReceiptFd(this);
  }

  override [ABORT](): string[] {
    try { return super[ABORT](); }
    finally { releaseReceiptFd(this); }
  }
}
