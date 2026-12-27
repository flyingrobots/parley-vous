#!/usr/bin/env bun
// Generates Parley-vous's JSON Schemas and its Rust, TypeScript and Python message types from the SDL
// (flyingrobots/parley-vous#119, #123, #310), and checks that what is committed is what the SDL generates.
//
//   bun run generate                       build the hermetic image, write the outputs and the manifest
//   bun run generate:check                 build it again and compare with what is committed (CI)
//   bun run generate:check -- --offline    the cheap check `bun test` runs: no Docker
//
// The SDL, spec/parley-vous.graphql, is the source (spec §4.4). The image (spec/generate/Dockerfile)
// is the only thing that turns it into files: one schema per message under schemas/, each at its own
// versioned `$id`, and the bundle under generated/. The bundle is packaging, not a schema identity
// (owner decision, flyingrobots/parley-vous#215): it has no `$id` and no version of its own, it is
// not under schemas/ and no check counts it as a message schema, and the manifest pins it to the
// set of schemas it was generated from.
//
// generated/manifest.json records what generation saw and wrote: the SDL's digest, the Dockerfile's,
// the four generator versions, each schema file's digest and the bundle's, and the digest of the
// set of schemas the bundle holds (`schemaSetDigest`, not a released snapshot), and the Rust module of
// the message types (`MESSAGES`, in the core crate, which includes it) with its digest, and the TypeScript and Python modules (`MODULES`) with theirs,
// and, under `bridge`, the bridge SDL's digest, its payload schemas, their `bridgeSetDigest` and its three modules (`BRIDGE_MODULES`). The offline check
// recomputes all of them from the working tree, so an SDL edited without regenerating, a generated file edited by hand, or a generator
// version changed in package.json without regenerating, fails `bun test`. It cannot prove the files
// are what the SDL generates: only the Docker run can, and CI runs it.
//
// Repository tooling (see AGENTS.md): JSON Lines stamped `parley-vous.tooling.generate`, not the
// protocol. Exit: 0 fresh or generated, 1 stale, 2 could not run.

import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, unlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, sep } from "node:path";
import { RETIRED_SNAPSHOTS } from "./release-check.ts";

export const OUTPUT_SCHEMA = { id: "parley-vous.tooling.generate", version: "1.0.0" } as const;
export const SDL = "spec/parley-vous.graphql";
export const DOCKERFILE = "spec/generate/Dockerfile";
export const WESLEY_TARGET_CARGO = "crates/wesley-parley-vous/Cargo.toml";
export const WESLEY_TARGET_VOCAB = "crates/wesley-parley-vous/src/vocab.rs";
export const SCHEMAS = "schemas";
export const BUNDLE = "generated/parley-vous.schema.json";
/** Where the generated Rust message types live: the core holds every rule and the types they use. */
export const MESSAGES = "crates/parley-vous-core/src/messages/generated.rs";
/** Where the image writes the same module, in its own layout. */
export const IMAGE_MESSAGES = "generated/messages.rs";
/**
 * Where the generated TypeScript and Python message types live, for the packages that use them
 * (`parley-vous` imports the TypeScript module, flyingrobots/parley-vous#120; nothing imports the
 * Python one yet, #121). The TypeScript module sits in the
 * `parley-vous` package's source, beside the code that imports it, so `bun run typecheck`
 * checks it; the Python module sits beside the Python writer's module, the package that becomes
 * `parley-vous-py`. Each is the image's own file, byte for byte.
 */
export const MESSAGES_TS = "packages/parley-vous/src/messages.generated.ts";
export const MESSAGES_PY = "packages/parley-vous-py/parley_vous_messages.py";
export const IMAGE_MESSAGES_TS = "generated/messages.ts";
export const IMAGE_MESSAGES_PY = "generated/messages.py";
/** The modules beyond the Rust one: manifest key, committed path, the image's path, what to call it. */
export const MODULES = [
  { key: "typescript", path: MESSAGES_TS, image: IMAGE_MESSAGES_TS, label: "TypeScript module" },
  { key: "python", path: MESSAGES_PY, image: IMAGE_MESSAGES_PY, label: "Python module" },
] as const;
export const CORE_DATA = "crates/parley-vous-core/schema-data";
const coreDataDirs = [CORE_DATA + "/schemas", CORE_DATA + "/generated/bridge"];
export const MANIFEST = "generated/manifest.json";
/**
 * The bridge SDL (ADR 0001, Decision 1; flyingrobots/parley-vous#330): the payloads that cross the
 * bridge between the core and a language package and are not protocol messages. It is lowered on
 * its own, and its outputs are not the protocol's: one JSON Schema per payload under
 * `generated/bridge/`, with no `$id` (a payload has no identity) and not in the bundle, and three
 * modules, each where its consumer reads it. The manifest pins them under `bridge`, with
 * `bridgeSetDigest`, the digest of the set of payload schemas, built as `schemaSetDigest` is.
 */
export const BRIDGE_SDL = "spec/parley-vous-bridge.graphql";
export const BRIDGE_SCHEMAS = "generated/bridge";
/** Where the image writes the payload schemas, in its own layout. */
export const IMAGE_BRIDGE_SCHEMAS = "bridge/schemas";
/** The bridge's modules: manifest key under `bridge`, committed path, the image's path, what to call it. */
export const BRIDGE_MODULES = [
  { key: "rust", path: "crates/parley-vous-core/src/bridge/generated.rs", image: "bridge/payloads.rs", label: "bridge Rust module" },
  { key: "typescript", path: "packages/parley-vous/src/bridge.generated.ts", image: "bridge/payloads.ts", label: "bridge TypeScript module" },
  { key: "python", path: "packages/parley-vous-py/parley_vous_bridge.py", image: "bridge/payloads.py", label: "bridge Python module" },
] as const;

export interface Problem { code: string; path: string; problem: string }
export interface Config { wesley: string; wesleyParleyVous: string; wesleyParleyVousPy: string; wesleyPython: string }
export interface DockerfileDigests { baseImageDigest: string; buildkitFrontendDigest: string }
export interface Contracts { irVersion: string; wesleyCore: string; targetVersion: string }
export interface Manifest {
  sdl: { path: string; sha256: string };
  dockerfile: { path: string; sha256: string; baseImageDigest: string; buildkitFrontendDigest: string };
  generators: Config;
  contracts: Contracts;
  schemas: Record<string, string>;
  bundle: { path: string; sha256: string; schemaSetDigest: string };
  messages: { path: string; sha256: string };
  typescript: { path: string; sha256: string };
  python: { path: string; sha256: string };
  bridge: BridgeManifest;
}
/** The bridge's part of the manifest: its SDL, its payload schemas and their set digest, its modules. */
export interface BridgeManifest {
  sdl: { path: string; sha256: string };
  schemas: Record<string, string>;
  bridgeSetDigest: string;
  rust: { path: string; sha256: string };
  typescript: { path: string; sha256: string };
  python: { path: string; sha256: string };
}
/** What generation read and wrote for the bridge, as bytes. */
export interface BridgeOutput { sdl: Buffer; schemas: Record<string, Buffer>; rust: Buffer; typescript: Buffer; python: Buffer }
/** Immutable snapshot of the host inputs consumed by one generator run. */
export interface GeneratorInputs { sdl: Buffer; bridgeSdl: Buffer; dockerfile: Buffer; generators: Config; contracts: Contracts }

const sha = (b: Buffer | string) => createHash("sha256").update(b).digest("hex");
const bytes = (root: string, p: string): Buffer | null => { try { return readFileSync(join(root, p)); } catch { return null; } };
const REGEN = "run `bun run generate` and commit what it writes";

/** Extract the pinned BuildKit frontend and base image digests from the Dockerfile. */
export function extractDockerfileDigests(dockerfile: Buffer): DockerfileDigests {
  const lines = dockerfile.toString("utf8").split(/\r?\n/);
  const syntax = lines[0]?.match(/^# syntax=docker\/dockerfile:[0-9.]+@(sha256:[0-9a-f]{64})$/);
  if (!syntax) throw new Error(`${DOCKERFILE}: first line must pin a BuildKit frontend digest`);
  const stages = new Set<string>();
  const baseDigests = new Set<string>();
  for (const line of lines) {
    const m = line.match(/^FROM\s+(?:--platform=\S+\s+)?(\S+)(?:\s+AS\s+(\S+))?/i);
    if (!m) continue;
    const from = m[1]!;
    const alias = m[2]?.toLowerCase();
    if (from.toLowerCase() !== "scratch" && !stages.has(from.toLowerCase())) {
      const digest = from.match(/@(sha256:[0-9a-f]{64})$/);
      if (!digest) throw new Error(`${DOCKERFILE}: base image ${from} is not pinned by digest`);
      baseDigests.add(digest[1]!);
    }
    if (alias) stages.add(alias);
  }
  if (baseDigests.size !== 1) {
    throw new Error(`${DOCKERFILE}: expected exactly one pinned base image digest, found ${baseDigests.size}`);
  }
  return {
    baseImageDigest: [...baseDigests][0]!,
    buildkitFrontendDigest: syntax[1]!,
  };
}

/** Read Wesley IR and target invocation contract versions from generator crate metadata. */
export function readContracts(root: string): Contracts {
  const vocab = bytes(root, WESLEY_TARGET_VOCAB);
  if (!vocab) throw new Error(`${WESLEY_TARGET_VOCAB} is gone`);
  const irMatch = vocab.toString("utf8").match(/^pub const IR_VERSION: &str = "(\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?)";/m);
  if (!irMatch) throw new Error(`${WESLEY_TARGET_VOCAB}: missing IR_VERSION constant`);
  const cargo = bytes(root, WESLEY_TARGET_CARGO);
  if (!cargo) throw new Error(`${WESLEY_TARGET_CARGO} is gone`);
  const cargoText = cargo.toString("utf8");
  const pkgStart = cargoText.indexOf("[package]");
  if (pkgStart === -1) throw new Error(`${WESLEY_TARGET_CARGO}: missing [package] section`);
  const afterPkg = cargoText.slice(pkgStart + "[package]".length);
  const nextSec = afterPkg.search(/^\[/m);
  const pkgSection = nextSec === -1 ? afterPkg : afterPkg.slice(0, nextSec);
  const targetMatch = pkgSection.match(/^version\s*=\s*"(\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?)"/m);
  if (!targetMatch) throw new Error(`${WESLEY_TARGET_CARGO}: missing [package] version`);
  const coreMatch = cargoText.match(/^wesley-core\s*=\s*\{[^}]*version\s*=\s*"=(\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?)"/m);
  if (!coreMatch) throw new Error(`${WESLEY_TARGET_CARGO}: missing exact wesley-core dependency version`);
  return {
    irVersion: irMatch[1]!,
    wesleyCore: coreMatch[1]!,
    targetVersion: targetMatch[1]!,
  };
}

/** Read the SDL, bridge SDL, Dockerfile, generator config and contract versions once so build and manifest share the same bytes. */
export function readGeneratorInputs(root: string): GeneratorInputs {
  const sdl = bytes(root, SDL);
  if (!sdl) throw new Error(`the SDL ${SDL} is gone`);
  const bridgeSdl = bytes(root, BRIDGE_SDL);
  if (!bridgeSdl) throw new Error(`the bridge SDL ${BRIDGE_SDL} is gone`);
  const dockerfile = bytes(root, DOCKERFILE);
  if (!dockerfile) throw new Error(`the Dockerfile ${DOCKERFILE} is gone`);
  return { sdl, bridgeSdl, dockerfile, generators: readConfig(root), contracts: readContracts(root) };
}

/** Write an immutable snapshot of the generator inputs to a temporary directory for Docker to consume. */
export function stageGeneratorInputs(inputs: GeneratorInputs): { specDir: string; dockerfilePath: string } {
  const dir = mkdtempSync(join(tmpdir(), "parley-generate-inputs-"));
  const specDir = join(dir, "spec");
  mkdirSync(specDir, { recursive: true });
  writeFileSync(join(specDir, "parley-vous.graphql"), inputs.sdl);
  writeFileSync(join(specDir, "parley-vous-bridge.graphql"), inputs.bridgeSdl);
  const dockerfilePath = join(dir, "Dockerfile");
  writeFileSync(dockerfilePath, inputs.dockerfile);
  return { specDir, dockerfilePath };
}

/** Report any host provenance input that changed compared with the snapshot consumed by the generator. */
export function checkInputDrift(root: string, inputs: GeneratorInputs): Problem[] {
  const out: Problem[] = [];
  const sdl = bytes(root, SDL);
  if (!sdl || sha(sdl) !== sha(inputs.sdl)) {
    out.push({ code: "sdl.changed", path: SDL, problem: "the SDL changed while the generator was running; rerun `bun run generate`" });
  }
  const bridgeSdl = bytes(root, BRIDGE_SDL);
  if (!bridgeSdl || sha(bridgeSdl) !== sha(inputs.bridgeSdl)) {
    out.push({ code: "bridge.sdl.changed", path: BRIDGE_SDL, problem: "the bridge SDL changed while the generator was running; rerun `bun run generate`" });
  }
  const df = bytes(root, DOCKERFILE);
  if (!df || sha(df) !== sha(inputs.dockerfile)) {
    out.push({ code: "dockerfile.changed", path: DOCKERFILE, problem: "the Dockerfile changed while the generator was running; rerun `bun run generate`" });
  }
  let cfg: Config | null = null;
  try { cfg = readConfig(root); } catch { /* reported below */ }
  for (const k of ["wesley", "wesleyParleyVous", "wesleyParleyVousPy", "wesleyPython"] as const) {
    if (!cfg || cfg[k] !== inputs.generators[k]) {
      out.push({ code: "generator.changed", path: "package.json", problem: `config.${k} changed while the generator was running; rerun \`bun run generate\`` });
    }
  }
  let contracts: Contracts | null = null;
  try { contracts = readContracts(root); } catch { /* reported below */ }
  for (const k of ["irVersion", "wesleyCore", "targetVersion"] as const) {
    if (!contracts || contracts[k] !== inputs.contracts[k]) {
      out.push({ code: "contracts.changed", path: k === "irVersion" ? WESLEY_TARGET_VOCAB : WESLEY_TARGET_CARGO, problem: `contracts.${k} changed while the generator was running; rerun \`bun run generate\`` });
    }
  }
  return out;
}

export function readConfig(root: string): Config {
  const c = JSON.parse(readFileSync(join(root, "package.json"), "utf8")).config ?? {};
  for (const k of ["wesley", "wesleyParleyVous"] as const) {
    if (typeof c[k] !== "string" || !/^\d+\.\d+\.\d+(-[0-9A-Za-z.]+)?$/.test(c[k])) throw new Error(`package.json config.${k} must be one exact version, not ${JSON.stringify(c[k])}`);
  }
  // The Python renderers are PyPI packages, whose versions are PEP 440: `0.1.0a2`, not `0.1.0-alpha.2`.
  for (const k of ["wesleyParleyVousPy", "wesleyPython"] as const) {
    if (typeof c[k] !== "string" || !/^\d+\.\d+\.\d+((a|b|rc)\d+)?$/.test(c[k])) throw new Error(`package.json config.${k} must be one exact PyPI version, not ${JSON.stringify(c[k])}`);
  }
  return { wesley: c.wesley, wesleyParleyVous: c.wesleyParleyVous, wesleyParleyVousPy: c.wesleyParleyVousPy, wesleyPython: c.wesleyPython };
}

/** The top-level schema files of a directory, as `<prefix>/<name>`; a subdirectory (`released/`) is not generated. */
function schemaNames(dir: string, prefix: string = SCHEMAS): string[] {
  if (!existsSync(dir)) return [];
  return readdirSync(dir, { withFileTypes: true }).filter((e) => e.isFile() && e.name.endsWith(".schema.json")).map((e) => `${prefix}/${e.name}`).sort();
}

/**
 * The digest of the set of schemas the bundle was generated from: each schema file's path and
 * digest, sorted. It is not a released snapshot (schemas/released/, spec §4.6): the schemas it covers
 * are drafts.
 */
export function schemaSetDigest(schemas: Record<string, string>): string {
  return sha(Object.keys(schemas).sort().map((k) => `${k} ${schemas[k]}\n`).join(""));
}

export function buildManifest(args: { sdl: Buffer; dockerfile: Buffer; generators: Config; contracts: Contracts; schemas: Record<string, Buffer>; bundle: Buffer; messages: Buffer; typescript: Buffer; python: Buffer; bridge: BridgeOutput }): Manifest {
  const digests = (files: Record<string, Buffer>) => {
    const out: Record<string, string> = {};
    for (const k of Object.keys(files).sort()) out[k] = sha(files[k]!);
    return out;
  };
  const dockerfileDigests = extractDockerfileDigests(args.dockerfile);
  const schemas = digests(args.schemas);
  const payloads = digests(args.bridge.schemas);
  const [rust, typescript, python] = BRIDGE_MODULES;
  return {
    sdl: { path: SDL, sha256: sha(args.sdl) },
    dockerfile: { path: DOCKERFILE, sha256: sha(args.dockerfile), ...dockerfileDigests },
    generators: args.generators,
    contracts: args.contracts,
    schemas,
    bundle: { path: BUNDLE, sha256: sha(args.bundle), schemaSetDigest: schemaSetDigest(schemas) },
    messages: { path: MESSAGES, sha256: sha(args.messages) },
    typescript: { path: MESSAGES_TS, sha256: sha(args.typescript) },
    python: { path: MESSAGES_PY, sha256: sha(args.python) },
    bridge: {
      sdl: { path: BRIDGE_SDL, sha256: sha(args.bridge.sdl) },
      schemas: payloads,
      bridgeSetDigest: schemaSetDigest(payloads),
      rust: { path: rust.path, sha256: sha(args.bridge.rust) },
      typescript: { path: typescript.path, sha256: sha(args.bridge.typescript) },
      python: { path: python.path, sha256: sha(args.bridge.python) },
    },
  };
}
export const manifestText = (m: Manifest) => JSON.stringify(m, null, 2) + "\n";

/** The cheap check: the working tree against the manifest the last generation wrote. No Docker. */
export function checkFresh(root: string): Problem[] {
  const out: Problem[] = [];
  const mt = bytes(root, MANIFEST);
  let m: Manifest;
  try { m = JSON.parse(mt!.toString("utf8")); if (!m?.schemas || !m.bundle || !m.sdl || !m.messages || !m.typescript || !m.python || !m.bridge?.schemas || !m.bridge.sdl || BRIDGE_MODULES.some((mod) => !m.bridge[mod.key])) throw new Error("incomplete"); }
  catch { return [{ code: "manifest.unreadable", path: MANIFEST, problem: `no readable manifest; ${REGEN}` }]; }

  const sdl = bytes(root, SDL);
  if (!sdl || sha(sdl) !== m.sdl.sha256) out.push({ code: "sdl.stale", path: SDL, problem: `the SDL is not the one the generated files were made from; ${REGEN}` });
  const df = bytes(root, DOCKERFILE);
  if (!df || sha(df) !== m.dockerfile?.sha256) out.push({ code: "dockerfile.stale", path: DOCKERFILE, problem: `the pipeline is not the one that made the generated files; ${REGEN}` });
  if (df) {
    try {
      const want = extractDockerfileDigests(df);
      if (m.dockerfile?.baseImageDigest !== want.baseImageDigest || m.dockerfile?.buildkitFrontendDigest !== want.buildkitFrontendDigest) {
        out.push({ code: "dockerfile.digest.stale", path: MANIFEST, problem: `the manifest's pinned Dockerfile digests do not match ${DOCKERFILE}; ${REGEN}` });
      }
    } catch (e) {
      out.push({ code: "dockerfile.digest.invalid", path: DOCKERFILE, problem: `${e instanceof Error ? e.message : String(e)}; ${REGEN}` });
    }
  }
  const cfg = readConfig(root);
  for (const k of ["wesley", "wesleyParleyVous", "wesleyParleyVousPy", "wesleyPython"] as const) {
    if (m.generators?.[k] !== cfg[k]) out.push({ code: "generator.stale", path: "package.json", problem: `config.${k} is ${cfg[k]} but the files were generated with ${m.generators?.[k]}; ${REGEN}` });
  }
  let contracts: Contracts | null = null;
  try { contracts = readContracts(root); } catch (e) {
    out.push({ code: "contracts.stale", path: MANIFEST, problem: `${e instanceof Error ? e.message : String(e)}; ${REGEN}` });
  }
  if (contracts) {
    for (const k of ["irVersion", "wesleyCore", "targetVersion"] as const) {
      if (m.contracts?.[k] !== contracts[k]) {
        out.push({ code: "contracts.stale", path: MANIFEST, problem: `contracts.${k} is ${contracts[k]} but the manifest records ${m.contracts?.[k]}; ${REGEN}` });
      }
    }
  }

  const dirRefused = dirRefusal(root, PROTOCOL_ENTRY);
  if (dirRefused) out.push(dirRefused);
  const present = new Set(dirRefused ? [] : schemaNames(join(root, SCHEMAS)));
  for (const [p, digest] of Object.entries(m.schemas)) {
    const refused = entryRefusal(root, p, PROTOCOL_ENTRY);
    if (refused) { out.push(refused); continue; }
    const b = bytes(root, p);
    if (!b) out.push({ code: "schema.missing", path: p, problem: `the manifest records it and it is gone; ${REGEN}` });
    else if (sha(b) !== digest) out.push({ code: "schema.stale", path: p, problem: `it is not what was generated (edited by hand, or the SDL regenerated it differently); ${REGEN}` });
  }
  for (const p of present) if (!(p in m.schemas)) out.push({ code: "schema.unrecorded", path: p, problem: `a schema file the manifest does not record; ${REGEN}, or remove it` });

  const b = bytes(root, BUNDLE);
  if (!b) out.push({ code: "bundle.missing", path: BUNDLE, problem: `the bundle is gone; ${REGEN}` });
  else {
    if (sha(b) !== m.bundle.sha256) out.push({ code: "bundle.stale", path: BUNDLE, problem: `the bundle is not what was generated; ${REGEN}` });
    try {
      const j = JSON.parse(b.toString("utf8"));
      if ("$id" in j) out.push({ code: "bundle.root_id", path: BUNDLE, problem: "the bundle carries a root $id; it is packaging, and its only identities are the versioned $ids of its messages" });
    } catch { out.push({ code: "bundle.unreadable", path: BUNDLE, problem: "the bundle is not JSON" }); }
  }
  const rs = bytes(root, MESSAGES);
  if (!rs) out.push({ code: "messages.missing", path: MESSAGES, problem: `the generated Rust module is gone; ${REGEN}` });
  else if (sha(rs) !== m.messages.sha256) out.push({ code: "messages.stale", path: MESSAGES, problem: `the Rust module is not what was generated (edited by hand, or the SDL regenerated it differently); ${REGEN}` });
  for (const mod of MODULES) {
    const f = bytes(root, mod.path);
    if (!f) out.push({ code: `${mod.key}.missing`, path: mod.path, problem: `the generated ${mod.label} is gone; ${REGEN}` });
    else if (sha(f) !== m[mod.key].sha256) out.push({ code: `${mod.key}.stale`, path: mod.path, problem: `the ${mod.label} is not what was generated (edited by hand, or the SDL regenerated it differently); ${REGEN}` });
    if (m[mod.key].path !== mod.path) out.push({ code: `${mod.key}.path`, path: MANIFEST, problem: `the manifest places the ${mod.label} at ${m[mod.key].path}, not ${mod.path}` });
  }
  if (m.messages.path !== MESSAGES) out.push({ code: "messages.path", path: MANIFEST, problem: `the manifest places the Rust module at ${m.messages.path}, not ${MESSAGES}` });
  if (m.bundle?.schemaSetDigest !== schemaSetDigest(m.schemas)) out.push({ code: "bundle.schema_set", path: MANIFEST, problem: "the manifest's schemaSetDigest is not the digest of the schemas it records" });
  out.push(...checkBridgeFresh(root, m.bridge));
  return out;
}

/** Verify the in-crate packaging copies after checking their canonical inputs. */
function checkPackagedInputs(root: string): Problem[] {
  const problems = checkFresh(root);
  if (problems.length) return problems;
  const paths = [MANIFEST, ...schemaNames(join(root, SCHEMAS)), ...schemaNames(join(root, BRIDGE_SCHEMAS), BRIDGE_SCHEMAS)];
  for (const path of paths) {
    const dest = CORE_DATA + "/" + path;
    if (linkedPath(root, dest) || !bytes(root, dest)?.equals(readFileSync(join(root, path)))) {
      problems.push({ code: "core_data.stale", path: dest, problem: `the Cargo archive needs an exact copy of ${path}; ${REGEN}` });
    }
  }
  for (const dir of coreDataDirs) {
    if (linkedPath(root, dir)) continue;
    for (const path of schemaNames(join(root, dir), dir)) {
      if (!paths.includes(path.slice(CORE_DATA.length + 1))) problems.push({ code: "core_data.unrecorded", path, problem: `no generated schema corresponds to this copy; ${REGEN}` });
    }
  }
  return problems;
}

/** Whether `name` is a GraphQL name, as a payload's type name is: decided by plain code, no pattern. */
function isTypeName(name: string): boolean {
  if (name === "") return false;
  for (let i = 0; i < name.length; i++) {
    const c = name.charCodeAt(i);
    const letter = (c >= 65 && c <= 90) || (c >= 97 && c <= 122) || c === 95;
    const digit = c >= 48 && c <= 57;
    if (!letter && !(digit && i > 0)) return false;
  }
  return true;
}

/**
 * Whether `id` is a plain message id, as the stem of `schemas/<id>.schema.json` is: one or more
 * `.`-separated segments, each of one or more ASCII letters, digits, `-` or `_`. Decided by plain
 * code, no pattern. No empty segment, so `..` and a leading or trailing `.` are not ids.
 */
function isMessageId(id: string): boolean {
  return id.split(".").every((seg) => seg !== "" && [...seg].every((ch) => {
    const c = ch.charCodeAt(0);
    return (c >= 65 && c <= 90) || (c >= 97 && c <= 122) || (c >= 48 && c <= 57) || c === 45 || c === 95;
  }));
}

/** Where a manifest section's schema entries live, how their stem is spelled, and how a refusal is named. */
interface EntryRule { dir: string; isStem: (stem: string) => boolean; stem: string; code: string; what: string }
const PROTOCOL_ENTRY: EntryRule = { dir: SCHEMAS, isStem: isMessageId, stem: "<id>", code: "schema", what: "protocol schema" };
const BRIDGE_ENTRY: EntryRule = { dir: BRIDGE_SCHEMAS, isStem: isTypeName, stem: "<Type>", code: "bridge.schema", what: "payload schema" };

/**
 * Why a manifest's schema entry must not be read, or null. The manifest is input: an entry is read
 * only when it is a plain `<stem>.schema.json` directly under the rule's directory (no `..`, no
 * absolute path, no subdirectory) and, looked at with lstat from the checkout root without
 * following a link, a regular file inside the checkout. So the check never reads outside the
 * checkout, and never opens a FIFO or a device, which could block it. A missing file is not
 * refused here: it is `<code>.missing`.
 */
function entryRefusal(root: string, p: string, rule: EntryRule): Problem | null {
  const prefix = `${rule.dir}/`;
  const suffix = ".schema.json";
  const name = p.startsWith(prefix) ? p.slice(prefix.length) : "";
  if (!name.endsWith(suffix) || name.includes("/") || name.includes("\\") || !rule.isStem(name.slice(0, -suffix.length))) {
    return { code: `${rule.code}.path`, path: p, problem: `the manifest records a ${rule.what} that is not a ${rule.stem}.schema.json directly under ${rule.dir}; it is not read; ${REGEN}` };
  }
  const notRegular = (why: string): Problem => ({ code: `${rule.code}.not_regular`, path: p, problem: `${why}; a ${rule.what} is a regular file inside the checkout, and it is not read; ${REGEN}` });
  const link = linkedPath(root, p);
  if (link) return notRegular(`${link} is a symbolic link or leaves the checkout`);
  let st;
  try { st = lstatSync(join(root, p)); } catch { return null; }
  return st.isFile() ? null : notRegular("it is not a regular file");
}

/**
 * Why a rule's directory must not be listed, or null. It is listed only when, looked at with lstat
 * from the checkout root without following a link, it and every ancestor are real directories
 * inside the checkout. So the names in a directory outside the checkout never reach a diagnostic,
 * and a file in its place is refused by name rather than thrown on. An absent directory is not
 * refused here: it holds nothing, and each entry the manifest records is `<code>.missing`.
 */
function dirRefusal(root: string, rule: EntryRule): Problem | null {
  const refuse = (why: string): Problem => ({ code: `${rule.code}.dir`, path: rule.dir, problem: `${why}; the ${rule.what}s live in a directory inside the checkout, and it is not listed; ${REGEN}` });
  const link = linkedPath(root, rule.dir);
  if (link) return refuse(`${link} is a symbolic link or leaves the checkout`);
  let st;
  try { st = lstatSync(join(root, rule.dir)); } catch { return null; }
  return st.isDirectory() ? null : refuse("it is not a directory");
}

/** The cheap check of the bridge's files against the manifest's `bridge` section. */
function checkBridgeFresh(root: string, b: BridgeManifest): Problem[] {
  const out: Problem[] = [];
  const sdl = bytes(root, BRIDGE_SDL);
  if (!sdl || sha(sdl) !== b.sdl.sha256) out.push({ code: "bridge.sdl.stale", path: BRIDGE_SDL, problem: `the bridge SDL is not the one the payload files were made from; ${REGEN}` });
  if (b.sdl.path !== BRIDGE_SDL) out.push({ code: "bridge.sdl.path", path: MANIFEST, problem: `the manifest places the bridge SDL at ${b.sdl.path}, not ${BRIDGE_SDL}` });
  for (const [p, digest] of Object.entries(b.schemas)) {
    const refused = entryRefusal(root, p, BRIDGE_ENTRY);
    if (refused) { out.push(refused); continue; }
    const f = bytes(root, p);
    if (!f) { out.push({ code: "bridge.schema.missing", path: p, problem: `the manifest records it and it is gone; ${REGEN}` }); continue; }
    if (sha(f) !== digest) out.push({ code: "bridge.schema.stale", path: p, problem: `it is not what was generated (edited by hand, or the bridge SDL regenerated it differently); ${REGEN}` });
    try {
      if ("$id" in JSON.parse(f.toString("utf8"))) out.push({ code: "bridge.schema.id", path: p, problem: "a payload schema carries an $id; a payload has no identity, and is known by the operation that takes it (ADR 0001)" });
    } catch { out.push({ code: "bridge.schema.unreadable", path: p, problem: "the payload schema is not JSON" }); }
  }
  const dirRefused = dirRefusal(root, BRIDGE_ENTRY);
  if (dirRefused) out.push(dirRefused);
  else for (const p of schemaNames(join(root, BRIDGE_SCHEMAS), BRIDGE_SCHEMAS)) if (!(p in b.schemas)) out.push({ code: "bridge.schema.unrecorded", path: p, problem: `a payload schema the manifest does not record; ${REGEN}, or remove it` });
  if (b.bridgeSetDigest !== schemaSetDigest(b.schemas)) out.push({ code: "bridge.set_digest", path: MANIFEST, problem: "the manifest's bridgeSetDigest is not the digest of the payload schemas it records" });
  for (const mod of BRIDGE_MODULES) {
    const f = bytes(root, mod.path);
    if (!f) out.push({ code: `bridge.${mod.key}.missing`, path: mod.path, problem: `the generated ${mod.label} is gone; ${REGEN}` });
    else if (sha(f) !== b[mod.key].sha256) out.push({ code: `bridge.${mod.key}.stale`, path: mod.path, problem: `the ${mod.label} is not what was generated (edited by hand, or the bridge SDL regenerated it differently); ${REGEN}` });
    if (b[mod.key].path !== mod.path) out.push({ code: `bridge.${mod.key}.path`, path: MANIFEST, problem: `the manifest places the ${mod.label} at ${b[mod.key].path}, not ${mod.path}` });
  }
  return out;
}

/** The bridge's output of an image run: payload schemas by their committed path, and each module, or null. */
interface BridgeMade { schemas: Record<string, Buffer>; rust: Buffer | null; typescript: Buffer | null; python: Buffer | null }

/** What an image run wrote (`schemas/`, the bundle, the modules and the bridge's files under `outDir`), read. */
function readOutput(outDir: string): { schemas: Record<string, Buffer>; bundle: Buffer | null; messages: Buffer | null; typescript: Buffer | null; python: Buffer | null; bridge: BridgeMade } {
  const schemas: Record<string, Buffer> = {};
  for (const p of schemaNames(join(outDir, SCHEMAS))) schemas[p] = readFileSync(join(outDir, p));
  const payloads: Record<string, Buffer> = {};
  for (const p of schemaNames(join(outDir, IMAGE_BRIDGE_SCHEMAS), IMAGE_BRIDGE_SCHEMAS)) payloads[`${BRIDGE_SCHEMAS}/${p.slice(IMAGE_BRIDGE_SCHEMAS.length + 1)}`] = readFileSync(join(outDir, p));
  const [rust, typescript, python] = BRIDGE_MODULES;
  const bridge = { schemas: payloads, rust: bytes(outDir, rust.image), typescript: bytes(outDir, typescript.image), python: bytes(outDir, python.image) };
  return { schemas, bundle: bytes(outDir, BUNDLE), messages: bytes(outDir, IMAGE_MESSAGES), typescript: bytes(outDir, IMAGE_MESSAGES_TS), python: bytes(outDir, IMAGE_MESSAGES_PY), bridge };
}

/** The bridge's output as `buildManifest` takes it, or why it is incomplete. */
function bridgeOutput(root: string, made: BridgeMade, bridgeSdl?: Buffer): BridgeOutput | string {
  if (Object.keys(made.schemas).length === 0) return "the image wrote no bridge payload schema";
  for (const mod of BRIDGE_MODULES) if (!made[mod.key]) return `the image wrote no ${mod.label}`;
  const sdl = bridgeSdl ?? bytes(root, BRIDGE_SDL);
  if (!sdl) return `the bridge SDL ${BRIDGE_SDL} is gone`;
  return { sdl, schemas: made.schemas, rust: made.rust!, typescript: made.typescript!, python: made.python! };
}

/**
 * The Docker check: what the image wrote against what is committed, byte for byte. The checkout's
 * `schemas/` and `generated/bridge` are listed only when `dirRefusal` passes them, and each schema
 * is read from the checkout only when `entryRefusal` passes it, as the offline check does
 * (flyingrobots/parley-vous#347): no name or byte from outside the checkout reaches a diagnostic.
 */
export function compareOutput(root: string, outDir: string, inputs?: GeneratorInputs): Problem[] {
  const out: Problem[] = [];
  const made = readOutput(outDir);
  const schemasRefused = dirRefusal(root, PROTOCOL_ENTRY);
  if (schemasRefused) out.push(schemasRefused);
  const committed = new Set(schemasRefused ? [] : schemaNames(join(root, SCHEMAS)));
  for (const [p, b] of Object.entries(made.schemas)) {
    const refused = entryRefusal(root, p, PROTOCOL_ENTRY);
    if (refused) { out.push(refused); continue; }
    const have = bytes(root, p);
    if (!have) out.push({ code: "output.unrecorded", path: p, problem: `the SDL generates it and it is not committed; ${REGEN}` });
    else if (!have.equals(b)) out.push({ code: "output.differs", path: p, problem: `the committed file differs from what the SDL generates; ${REGEN}` });
  }
  for (const p of committed) if (!(p in made.schemas)) out.push({ code: "output.missing", path: p, problem: `committed, but the SDL no longer generates it; ${REGEN}` });
  if (!made.bundle) out.push({ code: "output.missing", path: BUNDLE, problem: "the image wrote no bundle" });
  else {
    const have = bytes(root, BUNDLE);
    if (!have) out.push({ code: "output.unrecorded", path: BUNDLE, problem: `the bundle is not committed; ${REGEN}` });
    else if (!have.equals(made.bundle)) out.push({ code: "output.differs", path: BUNDLE, problem: `the committed bundle differs from what the SDL generates; ${REGEN}` });
  }
  if (!made.messages) out.push({ code: "output.missing", path: MESSAGES, problem: "the image wrote no Rust module" });
  else {
    const have = bytes(root, MESSAGES);
    if (!have) out.push({ code: "output.unrecorded", path: MESSAGES, problem: `the Rust module is not committed; ${REGEN}` });
    else if (!have.equals(made.messages)) out.push({ code: "output.differs", path: MESSAGES, problem: `the committed Rust module differs from what the SDL generates; ${REGEN}` });
  }
  for (const mod of MODULES) {
    const f = made[mod.key];
    if (!f) out.push({ code: "output.missing", path: mod.path, problem: `the image wrote no ${mod.label}` });
    else {
      const have = bytes(root, mod.path);
      if (!have) out.push({ code: "output.unrecorded", path: mod.path, problem: `the ${mod.label} is not committed; ${REGEN}` });
      else if (!have.equals(f)) out.push({ code: "output.differs", path: mod.path, problem: `the committed ${mod.label} differs from what the SDL generates; ${REGEN}` });
    }
  }
  const payloadsRefused = dirRefusal(root, BRIDGE_ENTRY);
  if (payloadsRefused) out.push(payloadsRefused);
  const committedPayloads = new Set(payloadsRefused ? [] : schemaNames(join(root, BRIDGE_SCHEMAS), BRIDGE_SCHEMAS));
  for (const [p, b] of Object.entries(made.bridge.schemas)) {
    const refused = entryRefusal(root, p, BRIDGE_ENTRY);
    if (refused) { out.push(refused); continue; }
    const have = bytes(root, p);
    if (!have) out.push({ code: "output.unrecorded", path: p, problem: `the bridge SDL generates it and it is not committed; ${REGEN}` });
    else if (!have.equals(b)) out.push({ code: "output.differs", path: p, problem: `the committed payload schema differs from what the bridge SDL generates; ${REGEN}` });
  }
  for (const p of committedPayloads) if (!(p in made.bridge.schemas)) out.push({ code: "output.missing", path: p, problem: `committed, but the bridge SDL no longer generates it; ${REGEN}` });
  for (const mod of BRIDGE_MODULES) {
    const f = made.bridge[mod.key];
    if (!f) out.push({ code: "output.missing", path: mod.path, problem: `the image wrote no ${mod.label}` });
    else {
      const have = bytes(root, mod.path);
      if (!have) out.push({ code: "output.unrecorded", path: mod.path, problem: `the ${mod.label} is not committed; ${REGEN}` });
      else if (!have.equals(f)) out.push({ code: "output.differs", path: mod.path, problem: `the committed ${mod.label} differs from what the bridge SDL generates; ${REGEN}` });
    }
  }
  if (out.length === 0) {
    const bridge = bridgeOutput(root, made.bridge, inputs?.bridgeSdl);
    if (typeof bridge === "string") return [{ code: "output.missing", path: BRIDGE_SDL, problem: bridge }];
    const want = manifestText(buildManifest({
      sdl: inputs?.sdl ?? bytes(root, SDL)!,
      dockerfile: inputs?.dockerfile ?? bytes(root, DOCKERFILE)!,
      generators: inputs?.generators ?? readConfig(root),
      contracts: inputs?.contracts ?? readContracts(root),
      schemas: made.schemas, bundle: made.bundle!, messages: made.messages!, typescript: made.typescript!, python: made.python!, bridge,
    }));
    if (bytes(root, MANIFEST)?.toString("utf8") !== want) out.push({ code: "manifest.differs", path: MANIFEST, problem: `the manifest is not the one these outputs, this SDL and these versions give; ${REGEN}` });
  }
  return out;
}

/**
 * The first path, from the checkout root down, that is a symbolic link: each component of `rel` is
 * looked at with lstat, which does not follow a link, so a link at any ancestor (`schemas` itself,
 * `schemas/released`, an id's directory) is found and not only one at the last component. A
 * component that does not exist ends the walk (nothing below it can be a link). A path whose real
 * location is outside the checkout, with no link named, is reported by its own name too.
 */
export function linkedPath(root: string, rel: string): string | null {
  const parts = rel.split("/");
  for (let i = 1; i <= parts.length; i++) {
    const path = parts.slice(0, i).join("/");
    try {
      if (lstatSync(join(root, path)).isSymbolicLink()) return path;
    } catch {
      return null;
    }
  }
  try {
    const inside = realpathSync(root);
    const real = realpathSync(join(root, rel));
    if (real !== inside && !real.startsWith(inside + sep)) return rel;
  } catch { /* absent: nothing to escape through */ }
  return null;
}

/**
 * Why generating must not write, or null: a symbolic link among what it writes through
 * (`generate.output_symlink`), or a `schemas` directory that cannot be listed
 * (`generate.output_unreadable`). The paths are the directories it writes into and every file it
 * writes or removes, each looked at with lstat from the checkout root, the fixed ones before
 * `schemas` is read (a link to a regular file would make the read throw): the bundle, the Rust
 * module, the manifest, every schema file already in `schemas/` (a link there is not listed as a
 * file, yet writing its name would write its target) and the schema paths the caller says it is
 * about to write. A listing that fails for any reason but the directory being absent or not a
 * directory is a refusal and never an empty listing.
 */
export function outputRefusal(root: string, writing: string[] = []): { code: string; error: string } | null {
  const link = (path: string) => {
    const l = linkedPath(root, path);
    return l ? { code: "generate.output_symlink", error: `${l} is a symbolic link; generating would write through it, outside the checkout's own files` } : null;
  };
  // Every directory it creates or writes into, and every file it writes: the module destinations
  // under packages/ included, and the directories above them, which the walk from the root covers.
  const paths = [...coreDataDirs, CORE_DATA + "/" + MANIFEST, SCHEMAS, "generated", BRIDGE_SCHEMAS, dirname(MESSAGES), ...MODULES.map((m) => dirname(m.path)), ...BRIDGE_MODULES.map((m) => dirname(m.path)), BUNDLE, MESSAGES, ...MODULES.map((m) => m.path), ...BRIDGE_MODULES.map((m) => m.path), MANIFEST];
  for (const path of paths) {
    const r = link(path);
    if (r) return r;
  }
  // Every destination has the type writing needs, before anything is written: a directory it
  // writes into, and each directory above it, is a directory or absent; a file it writes is a
  // regular file or absent. Otherwise a later write would fail after earlier outputs were replaced,
  // leaving the manifest describing the previous generation (Codex round 1 on #335, finding 2).
  // Only ENOENT is absence. ENOTDIR means a component above is not a directory, which the walk
  // over each directory's components refuses first, since every file's parent is among them. Any
  // other error (EACCES on a directory with no search permission, for one) is a refusal: generating
  // cannot tell what is there, and would fail part-way (Codex round 2 on #335, finding 1).
  const kind = (path: string): "file" | "directory" | "other" | null | { unreadable: string } => {
    try {
      const st = lstatSync(join(root, path));
      // A symbolic link is the link checks' to refuse, by name, as generate.output_symlink.
      if (st.isSymbolicLink()) return null;
      return st.isFile() ? "file" : st.isDirectory() ? "directory" : "other";
    } catch (e) {
      const code = (e as NodeJS.ErrnoException).code;
      return code === "ENOENT" || code === "ENOTDIR" ? null : { unreadable: code ?? String(e) };
    }
  };
  const unreadable = (path: string, why: string) => ({ code: "generate.output_unreadable", error: `${path} cannot be examined (${why}); generating cannot tell what it would overwrite` });
  const dirs = [...coreDataDirs, SCHEMAS, "generated", BRIDGE_SCHEMAS, dirname(MESSAGES), ...MODULES.map((m) => dirname(m.path)), ...BRIDGE_MODULES.map((m) => dirname(m.path))];
  for (const dir of dirs) {
    const parts = dir.split("/");
    for (let i = 1; i <= parts.length; i++) {
      const at = parts.slice(0, i).join("/");
      const k = kind(at);
      if (k !== null && typeof k === "object") return unreadable(at, k.unreadable);
      if (k !== null && k !== "directory") return { code: "generate.output_not_directory", error: `${at} is not a directory; generating writes into it, so it would fail part-way, after replacing other outputs` };
    }
  }
  const files = [CORE_DATA + "/" + MANIFEST, BUNDLE, MESSAGES, ...MODULES.map((m) => m.path), ...BRIDGE_MODULES.map((m) => m.path), MANIFEST, ...writing];
  for (const file of files) {
    const k = kind(file);
    if (k !== null && typeof k === "object") return unreadable(file, k.unreadable);
    if (k !== null && k !== "file") return { code: "generate.output_not_file", error: `${file} is not a regular file; generating writes it, so it would fail part-way, after replacing other outputs` };
  }
  const present: string[] = [];
  for (const dir of [SCHEMAS, BRIDGE_SCHEMAS, ...coreDataDirs]) {
    try {
      present.push(...readdirSync(join(root, dir)).filter((n) => n.endsWith(".schema.json")).map((n) => `${dir}/${n}`));
    } catch (e) {
      const code = (e as NodeJS.ErrnoException).code;
      if (code !== "ENOENT" && code !== "ENOTDIR") {
        return { code: "generate.output_unreadable", error: `${dir} cannot be listed (${code ?? String(e)}); generating cannot tell what it would overwrite` };
      }
    }
  }
  for (const path of [...present, ...writing]) {
    const r = link(path);
    if (r) return r;
  }
  return null;
}

/** A refusal with its stable code, thrown where the caller reports it as the error line it names. */
export class OutputRefused extends Error {
  constructor(readonly code: string, message: string) { super(message); }
}

/** Write an image run's outputs and the manifest into `root`; stale top-level schema files go. */
export function writeOutput(root: string, outDir: string, inputs?: GeneratorInputs): { schemas: number } {
  const made = readOutput(outDir);
  if (!made.bundle || Object.keys(made.schemas).length === 0) throw new Error("the image wrote no schemas or no bundle");
  if (!made.messages) throw new Error("the image wrote no Rust module");
  const paths = [...Object.keys(made.schemas), ...Object.keys(made.bridge.schemas)];
  const refused = outputRefusal(root, [...paths, ...paths.map((p) => CORE_DATA + "/" + p)]);
  if (refused) throw new OutputRefused(refused.code, refused.error);
  for (const mod of MODULES) if (!made[mod.key]) throw new Error(`the image wrote no ${mod.label}`);
  const bridge = bridgeOutput(root, made.bridge, inputs?.bridgeSdl);
  if (typeof bridge === "string") throw new Error(bridge);
  mkdirSync(join(root, SCHEMAS), { recursive: true });
  mkdirSync(dirname(join(root, MESSAGES)), { recursive: true });
  mkdirSync(join(root, "generated"), { recursive: true });
  for (const p of schemaNames(join(root, SCHEMAS))) if (!(p in made.schemas)) unlinkSync(join(root, p));
  for (const [p, b] of Object.entries(made.schemas)) writeFileSync(join(root, p), b);
  writeFileSync(join(root, BUNDLE), made.bundle);
  writeFileSync(join(root, MESSAGES), made.messages);
  for (const mod of MODULES) {
    mkdirSync(dirname(join(root, mod.path)), { recursive: true });
    writeFileSync(join(root, mod.path), made[mod.key]!);
  }
  mkdirSync(join(root, BRIDGE_SCHEMAS), { recursive: true });
  for (const p of schemaNames(join(root, BRIDGE_SCHEMAS), BRIDGE_SCHEMAS)) if (!(p in bridge.schemas)) unlinkSync(join(root, p));
  for (const [p, b] of Object.entries(bridge.schemas)) writeFileSync(join(root, p), b);
  for (const mod of BRIDGE_MODULES) {
    mkdirSync(dirname(join(root, mod.path)), { recursive: true });
    writeFileSync(join(root, mod.path), bridge[mod.key]);
  }
  writeFileSync(join(root, MANIFEST), manifestText(buildManifest({
    sdl: inputs?.sdl ?? bytes(root, SDL)!,
    dockerfile: inputs?.dockerfile ?? bytes(root, DOCKERFILE)!,
    generators: inputs?.generators ?? readConfig(root),
    contracts: inputs?.contracts ?? readContracts(root),
    schemas: made.schemas, bundle: made.bundle, messages: made.messages, typescript: made.typescript!, python: made.python!, bridge,
  })));
  // Cargo consumers build outside the checkout. Keep the image's bytes inside their archive.
  for (const dir of coreDataDirs) {
    mkdirSync(join(root, dir), { recursive: true });
    for (const path of schemaNames(join(root, dir), dir)) {
      if (!paths.includes(path.slice(CORE_DATA.length + 1))) unlinkSync(join(root, path));
    }
  }
  for (const path of [...paths, MANIFEST]) {
    writeFileSync(join(root, CORE_DATA, path), readFileSync(join(root, path)));
  }
  return { schemas: Object.keys(made.schemas).length };
}

/**
 * Refuse an SDL text that defines one type name twice: Wesley 0.3.0-alpha.4 merges the two
 * definitions without a word (flyingrobots/wesley#845), so the generator would render a message
 * the SDL does not state. Checked before the image is built; an `extend type` is not a second definition.
 */
export function assertUniqueTypes(sdl: string, path: string): void {
  const seen = new Set<string>();
  for (const m of sdl.matchAll(/^(?:type|interface|enum|union|scalar|input)\s+(\w+)/gm)) {
    if (seen.has(m[1]!)) throw new Error(`${path}: type ${m[1]} is defined twice; Wesley would merge the definitions silently`);
    seen.add(m[1]!);
  }
}

/** The `docker build` arguments: the four generator versions are the build args the Dockerfile installs from. */
export function dockerBuildArgs(cfg: Config, dest: string, released?: string, staged?: { specDir: string; dockerfilePath: string }): string[] {
  return [
    "build", "--progress=plain", "-f", staged?.dockerfilePath ?? DOCKERFILE, "--build-context", "repo=.", "--build-context", `spec=${staged?.specDir ?? "spec"}`,
    ...(released === undefined ? [] : ["--build-context", `released=${released}`]),
    "--build-arg", `WESLEY=${cfg.wesley}`, "--build-arg", `WESLEY_PARLEY_VOUS=${cfg.wesleyParleyVous}`,
    "--build-arg", `WESLEY_PARLEY_VOUS_PY=${cfg.wesleyParleyVousPy}`, "--build-arg", `WESLEY_PYTHON=${cfg.wesleyPython}`,
    "--no-cache-filter", "generate", "--target", "out", "--output", `type=local,dest=${dest}`, "spec/generate",
  ];
}

/** A named refusal to build: why the released snapshots cannot be trusted, before any image runs. */
export interface Refusal { error: string; code: string }

/** What the history the release checker's baseline holds says of `schemas/released/`. */
export interface Baseline { resolved: boolean; snapshots: string[]; why?: string; show?: (path: string) => Buffer | null }

/** A path of the form `schemas/released/<id>/<version>.schema.json`, decided without a pattern. */
function isSnapshotPath(p: string): boolean {
  const parts = p.split("/");
  return parts.length === 4 && parts[0] === "schemas" && parts[1] === "released" && parts[2] !== "" && parts[3]!.endsWith(".schema.json");
}

/** The snapshots the working tree holds. */
export function treeSnapshots(root: string): string[] {
  const dir = join(root, SCHEMAS, "released");
  if (!existsSync(dir)) return [];
  return readdirSync(dir, { withFileTypes: true }).filter((e) => e.isDirectory())
    .flatMap((e) => readdirSync(join(dir, e.name)).map((f) => `${SCHEMAS}/released/${e.name}/${f}`)).filter(isSnapshotPath).sort();
}

/**
 * The snapshots released at the baseline the release checker uses by default
 * (scripts/release-check.ts): the merge base of HEAD and origin/main. A tree that is not a git
 * repository, a shallow one, or one with no origin/main has no baseline, and the caller must not
 * read that as "nothing was released".
 */
export function gitBaseline(root: string, spawn: typeof spawnSync = spawnSync): Baseline {
  const git = (...args: string[]) => spawn("git", ["-C", root, ...args], { encoding: "utf8", maxBuffer: 1 << 26 });
  const inside = git("rev-parse", "--git-dir");
  if (inside.status !== 0) return { resolved: false, snapshots: [], why: "the tree is not a git repository" };
  if (String(git("rev-parse", "--is-shallow-repository").stdout).trim() === "true") return { resolved: false, snapshots: [], why: "the clone is shallow, so the baseline has no merge base" };
  const base = git("merge-base", "HEAD", "origin/main");
  if (base.status !== 0) return { resolved: false, snapshots: [], why: "there is no merge base of HEAD and origin/main" };
  const listed = git("ls-tree", "-r", "--name-only", "-z", String(base.stdout).trim(), "--", `${SCHEMAS}/released`);
  if (listed.status !== 0) return { resolved: false, snapshots: [], why: "the baseline's snapshots could not be listed" };
  const commit = String(base.stdout).trim();
  const show = (path: string): Buffer | null => {
    const r = spawn("git", ["-C", root, "show", `${commit}:${path}`], { maxBuffer: 1 << 26 });
    return r.status === 0 ? Buffer.from(r.stdout) : null;
  };
  return { resolved: true, snapshots: String(listed.stdout).split("\0").filter(isSnapshotPath).sort(), show };
}

/**
 * The directory of released snapshots the image checks the schemas against: the BASELINE's, never
 * the candidate's. Released history is what the release checker's baseline holds (the merge base of
 * HEAD and origin/main, scripts/release-check.ts), copied out of git into a temporary directory. A
 * snapshot a candidate adds is not history: it is judged by the release checker's own rules
 * (`schema.unreleased`, `release.heading_missing`, `snapshot.modified`, ...) and the image never
 * treats it as released, so a change cannot pass by shipping its own matching snapshot.
 *
 * The tree must hold the baseline's snapshots unchanged (but for the old `parley.*` snapshots the
 * owner retired): one missing, folder or file, is `generate.released_missing`, and one with other
 * bytes `generate.released_modified`. A baseline that cannot be resolved is
 * `generate.released_baseline_unresolved`: there is nothing to say that no release exists, so it
 * never becomes an empty baseline. The directory is empty only when the baseline holds no snapshot.
 * `schemas/released/` is never created.
 */
export function releasedContext(root: string, baseline: (root: string) => Baseline = gitBaseline): { dir: string } | Refusal {
  const base = baseline(root);
  if (!base.resolved) {
    return { code: "generate.released_baseline_unresolved", error: `the baseline cannot show which versions were released (${base.why ?? "unresolved"}); fetch the full history with origin/main` };
  }
  const history = base.snapshots.filter((p) => !RETIRED_SNAPSHOTS.has(p));
  // A link could make a frozen snapshot read as anything: none of schemas, schemas/released, an id's
  // directory or a snapshot file may be one, nor may the real location leave the checkout. Every
  // component is looked at from the root with lstat, so a link above the released tree counts, and
  // `schemas` is looked at even when the baseline holds no snapshot (generating writes into it).
  const links = [SCHEMAS, join(SCHEMAS, "released"), ...history.flatMap((p) => { const parts = p.split("/"); return [parts.slice(0, 3).join("/"), p]; })]
    .map((p) => linkedPath(root, p)).filter((p): p is string => p !== null);
  if (links.length > 0) {
    return { code: "generate.released_symlink", error: `${[...new Set(links)].slice(0, 3).join(", ")} is a symbolic link; released snapshots are regular files in regular directories inside the checkout, since a link would let a frozen version read as anything` };
  }
  const have = new Set(treeSnapshots(root));
  const gone = history.filter((p) => !have.has(p));
  if (gone.length > 0) {
    return { code: "generate.released_missing", error: `the baseline holds ${gone.length} released snapshot(s) the tree lacks (${gone.slice(0, 3).join(", ")}${gone.length > 3 ? ", ..." : ""}); a released version is immutable (spec §4.5), so history that went missing is not an empty baseline` };
  }
  const dir = mkdtempSync(join(tmpdir(), "parley-generate-released-"));
  for (const p of history) {
    const was = base.show?.(p) ?? null;
    if (!was) return { code: "generate.released_baseline_unresolved", error: `the baseline's ${p} could not be read` };
    if (!was.equals(readFileSync(join(root, p)))) {
      return { code: "generate.released_modified", error: `${p} is a released snapshot whose bytes differ from the baseline's; a released version is immutable (spec §4.5)` };
    }
    const parts = p.split("/");
    mkdirSync(join(dir, parts[2]!), { recursive: true });
    writeFileSync(join(dir, parts[2]!, parts[3]!), was);
  }
  return { dir };
}

/** Build the image and export what it generated into a new directory under the system temp directory. */
export function runImage(root: string, spawn: typeof spawnSync = spawnSync, baseline: (root: string) => Baseline = gitBaseline): { dir: string; inputs: GeneratorInputs } | { error: string; code?: string } {
  const info = spawn("docker", ["info", "--format", "{{.ServerVersion}}"], { encoding: "utf8" });
  if (info.error || info.status !== 0) return { error: "Docker is not available (`docker info` failed); the pipeline runs in an image" };
  const inputs = readGeneratorInputs(root);
  assertUniqueTypes(inputs.sdl.toString("utf8"), SDL);
  assertUniqueTypes(inputs.bridgeSdl.toString("utf8"), BRIDGE_SDL);
  const released = releasedContext(root, baseline);
  if ("error" in released) return released;
  const staged = stageGeneratorInputs(inputs);
  const dir = mkdtempSync(join(tmpdir(), "parley-generate-image-"));
  const p = spawn("docker", dockerBuildArgs(inputs.generators, dir, released.dir, staged), { cwd: root, stdio: ["ignore", "ignore", "inherit"] });
  if (p.status !== 0) return { error: `docker build failed (exit ${p.status}); its log is above` };
  return { dir, inputs };
}

type Line = Record<string, unknown> & { event: string };
export const stamp = (v: Line) => ({ ...v, _schema: OUTPUT_SCHEMA });

export interface Deps {
  root: string;
  /** Builds the image and returns where its output is and the immutable inputs it consumed; injected so a test needs no Docker. */
  image: (root: string) => { dir: string; inputs?: GeneratorInputs } | { error: string; code?: string };
  out: (line: ReturnType<typeof stamp>) => void;
}

/**
 * `--check --offline` is the digest check alone, and only when `--offline` is given. `--check`
 * runs the image and compares its output byte for byte with what is committed. With neither, the
 * image runs and its output is written. Exit: 0 fresh or generated, 1 stale, 2 could not run.
 */
export function run(argv: string[], deps: Deps): number {
  const args = new Set(argv);
  const write = (v: Line) => deps.out(stamp(v));
  const check = args.has("--check");
  const offline = args.has("--offline");
  const root = deps.root;
  const fail = (code: string, problem: string) => { write({ event: "error", code, problem }); return 2; };
  try {
    if (offline && !check) return fail("generate.crashed", "--offline is a way to --check; generating needs the image");
    if (check && offline) {
      const problems = checkPackagedInputs(root);
      write({ event: "generate.result", mode: "check", docker: false, ok: problems.length === 0, problems });
      return problems.length === 0 ? 0 : 1;
    }
    if (!check) {
      const refused = outputRefusal(root);
      if (refused) return fail(refused.code, refused.error);
    }
    const inputsBefore = (() => {
      try { return readGeneratorInputs(root); } catch { return undefined; }
    })();
    const ran = deps.image(root);
    if ("error" in ran) return fail(ran.code ?? "generate.docker_failed", ran.error);
    const consumed = ran.inputs ?? inputsBefore;
    if (consumed) {
      const drifted = checkInputDrift(root, consumed);
      if (drifted.length > 0) {
        return fail("generate.input_changed", drifted.map((p) => `${p.path}: ${p.problem}`).join("; "));
      }
    }
    if (check) {
      const problems = [...compareOutput(root, ran.dir, consumed), ...checkPackagedInputs(root)];
      write({ event: "generate.result", mode: "check", docker: true, ok: problems.length === 0, problems });
      return problems.length === 0 ? 0 : 1;
    }
    const { schemas } = writeOutput(root, ran.dir, consumed);
    const problems = checkPackagedInputs(root);
    write({ event: "generate.result", mode: "generate", docker: true, ok: problems.length === 0, problems, schemas });
    return problems.length === 0 ? 0 : 1;
  } catch (e) {
    return e instanceof OutputRefused ? fail(e.code, e.message) : fail("generate.crashed", e instanceof Error ? e.message : String(e));
  }
}

if (import.meta.main) process.exit(run(process.argv.slice(2), { root: process.cwd(), image: runImage, out: (l) => process.stdout.write(JSON.stringify(l) + "\n") }));
