// Identity probe: pin vs module bytes, disagreement, and incomplete files.
import { createHash } from "node:crypto";
import { mkdtempSync, readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const repo = process.argv[2];
if (!repo) {
  console.error("usage: bun identity-probe.ts <repo-root>");
  process.exit(2);
}

const coreDir = join(repo, "packages/parley-vous/core");
const wasm = readFileSync(join(coreDir, "parley-vous.wasm"));
const identityBytes = readFileSync(join(coreDir, "identity.json"));
const identity = JSON.parse(identityBytes.toString("utf8")) as { coreSha256: string };
const digest = createHash("sha256").update(wasm).digest("hex");

const loader = await import(join(repo, "packages/parley-vous/src/core-loader.ts"));
const { loadVerifiedCore, loadBundledCore, CoreIdentityError } = loader as {
  loadVerifiedCore: (bytes: Uint8Array, metadata: unknown, instantiate: (m: WebAssembly.Module) => { identity(): Uint8Array }) => unknown;
  loadBundledCore: (directory: URL, instantiate: (m: WebAssembly.Module) => { identity(): Uint8Array }) => unknown;
  CoreIdentityError: new (code: string, message: string) => Error & { code: string };
};

function capture(label: string, fn: () => unknown) {
  try {
    const value = fn();
    return { label, outcome: "accepted", value: String(value) };
  } catch (error) {
    const err = error as { name?: string; code?: string; message?: string };
    return { label, outcome: "refused", name: err.name, code: err.code, message: err.message };
  }
}

const dummy = () => ({ identity: () => new TextEncoder().encode('{"core":"0.0.0","schemaSetDigest":"854d78a4b6f72d5d47ce39146dede3f431c5520c99cfae254d2c7aca72c5bd23","bridgeSetDigest":"7bc4763896b3c6c620280dace3407586470447553ef8d146fdc4a2d3e4e1a21e"}') });

const disagreeDir = mkdtempSync(join(tmpdir(), "parley-id-disagree-"));
mkdirSync(disagreeDir, { recursive: true });
writeFileSync(join(disagreeDir, "parley-vous.wasm"), wasm);
writeFileSync(join(disagreeDir, "identity.json"), JSON.stringify({ ...identity, coreSha256: "0".repeat(64) }, null, 2) + "\n");

const missingWasmDir = mkdtempSync(join(tmpdir(), "parley-id-missing-"));
writeFileSync(join(missingWasmDir, "identity.json"), identityBytes);

const truncatedDir = mkdtempSync(join(tmpdir(), "parley-id-trunc-"));
writeFileSync(join(truncatedDir, "identity.json"), identityBytes);
writeFileSync(join(truncatedDir, "parley-vous.wasm"), wasm.subarray(0, 64));

const report = {
  repo,
  wasmBytes: wasm.byteLength,
  wasmSha256: digest,
  pin: identity.coreSha256,
  pinMatchesModule: digest === identity.coreSha256,
  matchingLoad: capture("matching-pin-and-bytes", () => loadVerifiedCore(wasm, identity, dummy as never)),
  disagreeingPin: capture("disagreeing-pin", () => loadBundledCore(pathToFileURL(disagreeDir + "/"), dummy as never)),
  missingWasm: capture("missing-wasm", () => loadBundledCore(pathToFileURL(missingWasmDir + "/"), dummy as never)),
  truncatedWasm: capture("truncated-wasm", () => loadBundledCore(pathToFileURL(truncatedDir + "/"), dummy as never)),
};
console.log(JSON.stringify(report, null, 2));
