// ADR 0001, Decision 3. This boundary proves the module's bytes before compilation and the
// generated types' identity before returning a live bridge. The caller supplies the host ports.
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import type { Identity } from "./bridge.generated.ts";

type Refusal = "bridge.core_digest_mismatch" | "bridge.schema_set_mismatch";

export class CoreIdentityError extends Error {
  constructor(readonly code: Refusal, message: string) {
    super(message);
    this.name = "CoreIdentityError";
  }
}

export interface CorePins extends Identity { coreSha256: string }
interface BridgeIdentity { identity(): Uint8Array }
const digestPattern = /^[0-9a-f]{64}$/;

function object(value: unknown): Record<string, unknown> | undefined {
  return value !== null && typeof value === "object" && !Array.isArray(value)
    ? value as Record<string, unknown> : undefined;
}

/** These two closed records contain strings exclusively. In that grammar every member contributes
 * exactly two string tokens. Counting tokens before accepting JSON.parse's result detects a
 * repeated member (including one spelled with escapes) which JSON.parse otherwise overwrites. */
export function readCoreRecord(bytes: Uint8Array, code: Refusal): Record<string, string> {
  try {
    const text = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes);
    const parsed = object(JSON.parse(text));
    if (parsed && Object.values(parsed).every((value) => typeof value === "string") &&
        (text.match(/"(?:\\.|[^"\\])*"/g)?.length ?? 0) === 2 * Object.keys(parsed).length) {
      return parsed as Record<string, string>;
    }
  } catch {
    // An invalid encoding and invalid JSON have the same identity refusal.
  }
  throw new CoreIdentityError(code, "Expected one UTF-8 identity record with unique string members.");
}

export function corePins(value: unknown): CorePins {
  const record = object(value);
  if (!record || !Object.hasOwn(record, "coreSha256") ||
      typeof record["coreSha256"] !== "string" || !digestPattern.test(record["coreSha256"])) {
    throw new CoreIdentityError("bridge.core_digest_mismatch", "The package needs the SHA-256 of its bundled core.");
  }
  const { core, schemaSetDigest, bridgeSetDigest } = record;
  if (Object.keys(record).length !== 4 ||
      !Object.hasOwn(record, "core") || typeof core !== "string" || core.length === 0 ||
      !Object.hasOwn(record, "schemaSetDigest") || typeof schemaSetDigest !== "string" || !digestPattern.test(schemaSetDigest) ||
      !Object.hasOwn(record, "bridgeSetDigest") || typeof bridgeSetDigest !== "string" || !digestPattern.test(bridgeSetDigest)) {
    throw new CoreIdentityError("bridge.schema_set_mismatch", "The package needs its core version and both generated schema-set digests.");
  }
  return { core, coreSha256: record["coreSha256"], schemaSetDigest, bridgeSetDigest };
}

// Bound compilation to one module per active digest. Only compiled code is shared.
// Each call still reads and hashes the bytes, and receives new memory, ports and handles.
let compiled: { digest: string; module: WebAssembly.Module } | undefined;

/** The verified bytes are also the bytes passed to the compiler, including for a mutable input. */
export function loadVerifiedCore<T extends BridgeIdentity>(
  bytes: Uint8Array, metadata: unknown, instantiate: (module: WebAssembly.Module) => T,
): T {
  const pins = corePins(metadata);
  const snapshot = Uint8Array.from(bytes);
  if (createHash("sha256").update(snapshot).digest("hex") !== pins.coreSha256) {
    throw new CoreIdentityError("bridge.core_digest_mismatch", "The bundled module differs from its package's SHA-256.");
  }
  if (compiled?.digest !== pins.coreSha256) {
    compiled = { digest: pins.coreSha256, module: new WebAssembly.Module(snapshot) };
  }
  const bridge = instantiate(compiled.module);
  // A trap belongs to the host's discard-instance path. Only a response that was actually
  // returned is interpreted as identity data.
  const raw = bridge.identity();
  const identity = readCoreRecord(raw, "bridge.schema_set_mismatch");
  if (Object.keys(identity).length !== 3 || identity["core"] !== pins.core || identity["schemaSetDigest"] !== pins.schemaSetDigest ||
      identity["bridgeSetDigest"] !== pins.bridgeSetDigest) {
    throw new CoreIdentityError("bridge.schema_set_mismatch", "The core version or its schema sets differ from the package's pins.");
  }
  return bridge;
}

/** Load core/identity.json and core/parley-vous.wasm from the installed package. */
export function loadBundledCore<T extends BridgeIdentity>(
  directory: URL, instantiate: (module: WebAssembly.Module) => T,
): T {
  let metadata: unknown;
  try {
    metadata = readCoreRecord(readFileSync(new URL("identity.json", directory)), "bridge.core_digest_mismatch");
  } catch {
    throw new CoreIdentityError("bridge.core_digest_mismatch", "The package's core identity file is missing or unreadable.");
  }
  let bytes: Uint8Array;
  try {
    bytes = readFileSync(new URL("parley-vous.wasm", directory));
  } catch {
    throw new CoreIdentityError("bridge.core_digest_mismatch", "The bundled module is missing or unreadable.");
  }
  return loadVerifiedCore(bytes, metadata, instantiate);
}
