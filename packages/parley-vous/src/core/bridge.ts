// Synchronous byte transport for the Parley-vous core bridge (ADR 0001).
import { GuestMemory, PREFIX, exportedFunction, hostImports, i32, unsignedBits } from "./abi.ts";
import type { Ports } from "./ports.ts";
export type { Ports } from "./ports.ts";

/**
 * The bridge exports, lifted (flyingrobots/parley-vous#311): each takes its payloads and returns
 * its result as the bytes of one UTF-8 JSON object, which the host compares or reads with a reader
 * that keeps every number exact, never a lossy one. A run handle is a `u32` the core issued.
 */
export interface Bridge {
  directRun(request: Uint8Array): Uint8Array;
  writerOperation(run: number, request: Uint8Array): Uint8Array;
  rankStandalone(request: Uint8Array): Uint8Array;
  canonical(request: Uint8Array): Uint8Array;
  computeInv(request: Uint8Array): Uint8Array;
  scrub(request: Uint8Array): Uint8Array;
  redactSecrets(request: Uint8Array): Uint8Array;
  validateRecord(request: Uint8Array): Uint8Array;
  openStandalone(request: Uint8Array): Uint8Array;
  digestTree(request: Uint8Array): Uint8Array;
  retainHistory(request: Uint8Array): Uint8Array;
  identity(): Uint8Array;
  planInvocation(declaration: Uint8Array, configuration: Uint8Array): Uint8Array;
  identifyStart(declaration: Uint8Array, configuration: Uint8Array): Uint8Array;
  reserveStart(run: number): Uint8Array;
  completeStart(run: number, resolution: Uint8Array): Uint8Array;
  runState(run: number): Uint8Array;
  start(declaration: Uint8Array, configuration: Uint8Array): Uint8Array;
  capture(run: number, request: Uint8Array): Uint8Array;
  uncaught(run: number, request: Uint8Array): Uint8Array;
  input(run: number, request: Uint8Array): Uint8Array;
  emit(run: number, request: Uint8Array): Uint8Array;
  end(run: number, status: number): Uint8Array;
  abort(run: number): Uint8Array;
  close(run: number): Uint8Array;
  loadReceipts(request: Uint8Array): Uint8Array;
  planQuery(request: Uint8Array): Uint8Array;
  planOpen(request: Uint8Array): Uint8Array;
  read(request: Uint8Array): Uint8Array;
}

/** Creates an independent core instance with the supplied host ports. */
export function instantiateBridge(module: WebAssembly.Module, ports: Ports): Bridge {
  return bindBridge(instantiateRuntime(module, ports));
}

/** Internal canonical ABI instance shared by the bridge and the boundary test host. */
export function instantiateRuntime(module: WebAssembly.Module, ports: Ports) {
  let exports: WebAssembly.Exports | undefined;
  let discarded = false;
  let active = false;
  const live = (): WebAssembly.Exports => {
    if (discarded) throw new Error("the WebAssembly instance was discarded after a trap");
    if (!exports) throw new Error("the WebAssembly instance is not ready");
    return exports;
  };
  const memory = (): WebAssembly.Memory => {
    const value = live()["memory"];
    if (!(value instanceof WebAssembly.Memory)) throw new Error("the module exports no memory");
    return value;
  };
  const mem = new GuestMemory(memory, () => exportedFunction(live(), "cabi_realloc"));
  exports = new WebAssembly.Instance(module, hostImports(mem, ports)).exports;

  function enter<T>(operation: (exports: WebAssembly.Exports) => T): T {
    const current = live();
    if (active) throw new Error("a WebAssembly call is already in progress");
    active = true;
    try {
      return operation(current);
    } catch (error) {
      discarded = true;
      exports = undefined;
      throw error;
    } finally {
      active = false;
    }
  }

  function call<T>(iface: string, name: string, lower: () => (number | bigint)[], lift: (ret: number) => T): T {
    return enter((guest) => {
      const symbol = PREFIX + iface + "#" + name;
      const invoke = exportedFunction(guest, symbol);
      const post = exportedFunction(guest, "cabi_post_" + symbol);
      const ret = i32(invoke(...lower()), name) >>> 0;
      try {
        return lift(ret);
      } finally {
        post(ret);
      }
    });
  }
  return { mem, enter, call };
}

/** Binds the bridge exports to an already-instantiated canonical ABI runtime. */
export function bindBridge({ mem, call }: ReturnType<typeof instantiateRuntime>): Bridge {
  const invoke = (name: string, lower: () => number[]) => call("bridge", name, lower, (ret) => mem.bytesAt(ret));
  const run = (handle: number): number => unsignedBits(handle, 32, "run handle");
  return {
    identity: () => invoke("identity", () => []),
    directRun: (request) => invoke("direct-run", () => mem.putBytes(request)),
    writerOperation(handle, request) {
      const id = run(handle);
      return invoke("writer-operation", () => [id, ...mem.putBytes(request)]);
    },
    rankStandalone: (request) => invoke("rank-standalone", () => mem.putBytes(request)),
    canonical: (request) => invoke("canonical", () => mem.putBytes(request)),
    computeInv: (request) => invoke("compute-inv", () => mem.putBytes(request)),
    scrub: (request) => invoke("scrub", () => mem.putBytes(request)),
    redactSecrets: (request) => invoke("redact-secrets", () => mem.putBytes(request)),
    validateRecord: (request) => invoke("validate-record", () => mem.putBytes(request)),
    openStandalone: (request) => invoke("open-standalone", () => mem.putBytes(request)),
    digestTree: (request) => invoke("digest-tree", () => mem.putBytes(request)),
    retainHistory: (request) => invoke("retain-history", () => mem.putBytes(request)),
    planInvocation: (declaration, configuration) => invoke("plan-invocation", () => [...mem.putBytes(declaration), ...mem.putBytes(configuration)]),
    identifyStart: (declaration, configuration) => invoke("identify-start", () => [...mem.putBytes(declaration), ...mem.putBytes(configuration)]),
    reserveStart(handle) {
      const id = run(handle);
      return invoke("reserve-start", () => [id]);
    },
    completeStart(handle, resolution) {
      const id = run(handle);
      return invoke("complete-start", () => [id, ...mem.putBytes(resolution)]);
    },
    runState(handle) {
      const id = run(handle);
      return invoke("run-state", () => [id]);
    },
    start: (declaration, configuration) => invoke("start", () => [...mem.putBytes(declaration), ...mem.putBytes(configuration)]),
    capture(handle, request) {
      const id = run(handle);
      return invoke("capture", () => [id, ...mem.putBytes(request)]);
    },
    uncaught(handle, request) {
      const id = run(handle);
      return invoke("uncaught", () => [id, ...mem.putBytes(request)]);
    },
    input(handle, request) {
      const id = run(handle);
      return invoke("input", () => [id, ...mem.putBytes(request)]);
    },
    emit(handle, request) {
      const id = run(handle);
      return invoke("emit", () => [id, ...mem.putBytes(request)]);
    },
    end(handle, status) {
      const args = [run(handle), unsignedBits(status, 8, "exit status")];
      return invoke("end", () => args);
    },
    abort(handle) {
      const id = run(handle);
      return invoke("abort", () => [id]);
    },
    close(handle) {
      const id = run(handle);
      return invoke("close", () => [id]);
    },
    loadReceipts: (request) => invoke("load-receipts", () => mem.putBytes(request)),
    planQuery: (request) => invoke("plan-query", () => mem.putBytes(request)),
    planOpen: (request) => invoke("plan-open", () => [...mem.putBytes(request)]),
    read: (request) => invoke("read", () => mem.putBytes(request)),
  };
}
