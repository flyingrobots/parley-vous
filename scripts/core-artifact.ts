// The release gate and pack step share the identity proof, never its expected inputs: the gate
// takes its digests from the release tree and its candidate bytes from the artifact it opened.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { Identity } from "../packages/parley-vous/src/bridge.generated.ts";
import { corePins, loadVerifiedCore, readCoreRecord, type CorePins } from "../packages/parley-vous/src/core-loader.ts";
import { WHEEL_CORE, WHEEL_HOME } from "./release-check.ts";

const identityExport = "parley-vous:core/bridge#identity";

/** The only export the checker calls. The canonical ABI returns a list<u8> by pointer/length
 * in a result area. The core owns that memory until post-return. Identity uses no host port. */
export function identityOnly(module: WebAssembly.Module): { identity(): Uint8Array } {
  const imports: WebAssembly.Imports = Object.create(null);
  for (const needed of WebAssembly.Module.imports(module)) {
    if (needed.kind !== "function") throw new Error("unexpected non-function import in bundled core");
    const namespace = imports[needed.module] ??= Object.create(null);
    namespace[needed.name] = () => { throw new Error("core identity unexpectedly called a host port"); };
  }
  const { exports } = new WebAssembly.Instance(module, imports);
  const get = exports[identityExport], post = exports[`cabi_post_${identityExport}`], memory = exports.memory;
  if (typeof get !== "function" || typeof post !== "function" || !(memory instanceof WebAssembly.Memory)) {
    throw new Error("the bundled core does not implement the identity ABI");
  }
  return { identity() {
    const address: unknown = get();
    if (typeof address !== "number") throw new Error("invalid return area for core identity");
    const area = new DataView(memory.buffer, address >>> 0, 8);
    const bytes = new Uint8Array(memory.buffer, area.getUint32(0, true), area.getUint32(4, true)).slice();
    post(address);
    return bytes;
  } };
}

/** These values belong to the generated package types and the linked core version. Reading them
 * independently catches a build that bundled a module compiled with a different schema set. */
export function releaseIdentity(repo: string): Identity {
  const manifest = JSON.parse(readFileSync(join(repo, "generated/manifest.json"), "utf8"));
  const cargo = readFileSync(join(repo, "crates/parley-vous-core/Cargo.toml"), "utf8");
  const core = /^version\s*=\s*"([^"]+)"/m.exec(cargo)?.[1];
  const protocol = manifest?.bundle?.schemaSetDigest, bridge = manifest?.bridge?.bridgeSetDigest;
  if (!core || typeof protocol !== "string" || typeof bridge !== "string" ||
      !/^[0-9a-f]{64}$/.test(protocol) || !/^[0-9a-f]{64}$/.test(bridge)) {
    throw new Error("the release tree must name a core version and both generated schema digests");
  }
  return { core, schemaSetDigest: protocol, bridgeSetDigest: bridge };
}

export function buildCorePins(repo: string, bytes: Uint8Array): CorePins {
  const pins = corePins({ ...releaseIdentity(repo), coreSha256: createHash("sha256").update(bytes).digest("hex") });
  loadVerifiedCore(bytes, pins, identityOnly);
  return pins;
}

/** Check a packaged module against the build's recorded byte digest and the release tree's
 * version and schema identities. A coordinated edit to the archive's module and hash cannot
 * supply its own expected digest to this check. */
export function checkCoreMembers(repo: string, sourcePins: string, metadata: Uint8Array, bytes: Uint8Array): void {
  const recorded = corePins(readCoreRecord(readFileSync(sourcePins), "bridge.core_digest_mismatch"));
  const packed = corePins(readCoreRecord(metadata, "bridge.core_digest_mismatch"));
  const expected = releaseIdentity(repo);
  if (recorded.coreSha256 !== packed.coreSha256) throw new Error("the artifact names a different core SHA-256 from the release tree");
  for (const key of ["core", "schemaSetDigest", "bridgeSetDigest"] as const) {
    if (recorded[key] !== expected[key] || packed[key] !== expected[key]) {
      throw new Error(`the recorded ${key} differs from the release tree`);
    }
  }
  loadVerifiedCore(bytes, packed, identityOnly);
}

export const REQUIRED_NATIVE_TARGETS = ["darwin-arm64", "linux-x64"] as const;

/** Verify that a packed npm package declaring native directory bindings ships every required
 * platform binary alongside a matching `.sha256` file. */
export function checkNativeDirectoryBindings(packageRoot: string): void {
  for (const target of REQUIRED_NATIVE_TARGETS) {
    const nodeFile = join(packageRoot, "native", `${target}.node`);
    const shaFile = `${nodeFile}.sha256`;
    if (!existsSync(nodeFile) || !existsSync(shaFile)) {
      throw new Error(`missing native directory binding native/${target}.node or native/${target}.node.sha256`);
    }
    const expected = readFileSync(shaFile, "utf8").trim();
    if (!/^[0-9a-f]{64}$/.test(expected)) {
      throw new Error(`native/${target}.node.sha256 must hold one 64-character lowercase SHA-256 hex digest`);
    }
    const actual = createHash("sha256").update(readFileSync(nodeFile)).digest("hex");
    if (actual !== expected) {
      throw new Error(`native/${target}.node SHA-256 (${actual}) does not match native/${target}.node.sha256 (${expected})`);
    }
  }
}

/** Check the actual distributable; the canonical member name and the independent package pins
 * are selected by its packaging format. Native Rust links the core and has no Wasm to hash. */
export function checkCoreArchive(repo: string, archive: string, npmPackage = join(repo, "packages/parley-vous")): void {
  const member = (name: string): Buffer => {
    const result = spawnSync("python3", [join(import.meta.dir, "core-archive-member.py"), archive, name], { maxBuffer: 64 * 1024 * 1024 });
    if (result.status !== 0) throw new Error(result.stderr?.toString().trim() || result.error?.message || `cannot read ${name}`);
    return result.stdout;
  };
  if (archive.endsWith(".crate")) {
    const packed = readCoreRecord(member("core-identity.json"), "bridge.schema_set_mismatch");
    const pinned = readCoreRecord(readFileSync(join(repo, "crates/parley-vous/core-identity.json")), "bridge.schema_set_mismatch");
    const expected = releaseIdentity(repo);
    if (Object.keys(packed).length !== 3 || Object.keys(pinned).length !== 3) throw new Error("native identity must contain three fields");
    for (const key of ["core", "schemaSetDigest", "bridgeSetDigest"] as const) {
      if (packed?.[key] !== expected[key] || pinned?.[key] !== expected[key]) throw new Error(`native package ${key} differs from the release tree`);
    }
    const manifest = Bun.TOML.parse(member("Cargo.toml").toString("utf8")) as {
      package?: { name?: unknown };
      dependencies?: Record<string, { version?: unknown; package?: unknown; path?: unknown; git?: unknown; "registry-index"?: unknown; registry?: unknown; optional?: unknown }>;
    };
    const dependency = manifest.dependencies?.["parley-vous-core"];
    if (manifest.package?.name !== "parley-vous" || dependency?.version !== `=${expected.core}` ||
        dependency.package !== undefined || dependency.path !== undefined || dependency.git !== undefined ||
        dependency.registry !== undefined || dependency["registry-index"] !== undefined || dependency.optional === true) {
      throw new Error(`the native artifact must require exactly core dependency parley-vous-core =${expected.core} from the default registry`);
    }
    return;
  }
  const wheel = archive.endsWith(".whl");
  if (!wheel && !archive.endsWith(".tgz") && !archive.endsWith(".tar.gz")) throw new Error("expected an npm tarball, PyPI wheel or Rust .crate");
  const prefix = wheel ? WHEEL_CORE : "package/core";
  const canonicalPin = join(npmPackage, "core/identity.json");
  const wheelPin = join(repo, WHEEL_HOME, WHEEL_CORE, "identity.json");
  const pinPath = wheel && !existsSync(canonicalPin) && existsSync(wheelPin) ? wheelPin : canonicalPin;
  checkCoreMembers(repo, pinPath, member(`${prefix}/identity.json`), member(`${prefix}/parley-vous.wasm`));
}
