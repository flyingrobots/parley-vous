import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { loadVerifiedCore, readCoreRecord } from "$TMPDIR/…";

const wasmPath = process.env.PROBE_WASM;
const identityPath = process.env.PROBE_IDENTITY;
if (!wasmPath || !identityPath) throw new Error("PROBE_WASM and PROBE_IDENTITY required");

const bytes = readFileSync(wasmPath);
const identityBytes = readFileSync(identityPath);
const digest = createHash("sha256").update(bytes).digest("hex");
const pins = readCoreRecord(identityBytes, "bridge.core_digest_mismatch");

const identityExport = "parley-vous:core/bridge#identity";
function identityOnly(module: WebAssembly.Module): { identity(): Uint8Array } {
  const imports: WebAssembly.Imports = Object.create(null);
  for (const needed of WebAssembly.Module.imports(module)) {
    if (needed.kind !== "function") throw new Error("unexpected non-function import");
    const namespace = (imports[needed.module] ??= Object.create(null));
    namespace[needed.name] = () => { throw new Error("core identity unexpectedly called a host port"); };
  }
  const { exports } = new WebAssembly.Instance(module, imports);
  const get = exports[identityExport], post = exports[`cabi_post_${identityExport}`], memory = exports.memory;
  if (typeof get !== "function" || typeof post !== "function" || !(memory instanceof WebAssembly.Memory)) {
    throw new Error("identity ABI missing");
  }
  return {
    identity() {
      const address: unknown = get();
      if (typeof address !== "number") throw new Error("invalid return area");
      const area = new DataView(memory.buffer, address >>> 0, 8);
      const out = new Uint8Array(memory.buffer, area.getUint32(0, true), area.getUint32(4, true)).slice();
      post(address);
      return out;
    },
  };
}

const bridge = loadVerifiedCore(bytes, pins, identityOnly);
const exported = readCoreRecord(bridge.identity(), "bridge.schema_set_mismatch");
console.log(JSON.stringify({
  wasmPath,
  identityPath,
  bytes: bytes.length,
  digest,
  pin: pins.coreSha256,
  digestMatchesPin: digest === pins.coreSha256,
  exported,
  exportedMatchesPins: exported.core === pins.core && exported.schemaSetDigest === pins.schemaSetDigest && exported.bridgeSetDigest === pins.bridgeSetDigest,
}, null, 2));
