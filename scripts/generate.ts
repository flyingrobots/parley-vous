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
// the message types (`MESSAGES`, in the core crate, which includes it) with its digest, and the TypeScript and Python modules (`MODULES`) with theirs. The offline check
// recomputes all of them from the working tree, so an SDL edited without regenerating, a generated file edited by hand, or a generator
// version changed in package.json without regenerating, fails `bun test`. It cannot prove the files
// are what the SDL generates: only the Docker run can, and CI runs it.
//
// Repository tooling (see AGENTS.md): JSON Lines stamped `parley-vous.tooling.generate`, not the
// protocol. Exit: 0 fresh or generated, 1 stale, 2 could not run.

import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, unlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

export const OUTPUT_SCHEMA = { id: "parley-vous.tooling.generate", version: "1.0.0" } as const;
export const SDL = "spec/parley-vous.graphql";
export const DOCKERFILE = "spec/generate/Dockerfile";
export const SCHEMAS = "schemas";
export const BUNDLE = "generated/parley-vous.schema.json";
/** Where the generated Rust message types live: the core holds every rule and the types they use. */
export const MESSAGES = "crates/parley-vous-core/src/messages/generated.rs";
/** Where the image writes the same module, in its own layout. */
export const IMAGE_MESSAGES = "generated/messages.rs";
/**
 * Where the generated TypeScript and Python message types live, for the packages that will use them
 * (flyingrobots/parley-vous#120, #121; nothing imports them yet). The TypeScript module sits in the
 * `parley-vous` package's source, beside the code that will import it, so `bun run typecheck`
 * checks it; the Python module sits beside the Python writer's module, the package that becomes
 * `parley-vous-py`. Each is the image's own file, byte for byte.
 */
export const MESSAGES_TS = "packages/parley-vous/src/messages.generated.ts";
export const MESSAGES_PY = "packages/parley-emit-py/parley_vous_messages.py";
export const IMAGE_MESSAGES_TS = "generated/messages.ts";
export const IMAGE_MESSAGES_PY = "generated/messages.py";
/** The modules beyond the Rust one: manifest key, committed path, the image's path, what to call it. */
export const MODULES = [
  { key: "typescript", path: MESSAGES_TS, image: IMAGE_MESSAGES_TS, label: "TypeScript module" },
  { key: "python", path: MESSAGES_PY, image: IMAGE_MESSAGES_PY, label: "Python module" },
] as const;
export const MANIFEST = "generated/manifest.json";

export interface Problem { code: string; path: string; problem: string }
export interface Config { wesley: string; wesleyParleyVous: string; wesleyParleyVousPy: string; wesleyPython: string }
export interface Manifest {
  sdl: { path: string; sha256: string };
  dockerfile: { path: string; sha256: string };
  generators: Config;
  schemas: Record<string, string>;
  bundle: { path: string; sha256: string; schemaSetDigest: string };
  messages: { path: string; sha256: string };
  typescript: { path: string; sha256: string };
  python: { path: string; sha256: string };
}

const sha = (b: Buffer | string) => createHash("sha256").update(b).digest("hex");
const bytes = (root: string, p: string): Buffer | null => { try { return readFileSync(join(root, p)); } catch { return null; } };
const REGEN = "run `bun run generate` and commit what it writes";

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

/** The top-level message schema files of a tree, as `schemas/<name>`; `released/` is not generated. */
function schemaNames(dir: string): string[] {
  if (!existsSync(dir)) return [];
  return readdirSync(dir, { withFileTypes: true }).filter((e) => e.isFile() && e.name.endsWith(".schema.json")).map((e) => `${SCHEMAS}/${e.name}`).sort();
}

/**
 * The digest of the set of schemas the bundle was generated from: each schema file's path and
 * digest, sorted. It is not a released snapshot (schemas/released/, spec §4.6): the schemas it covers
 * are drafts.
 */
export function schemaSetDigest(schemas: Record<string, string>): string {
  return sha(Object.keys(schemas).sort().map((k) => `${k} ${schemas[k]}\n`).join(""));
}

export function buildManifest(args: { sdl: Buffer; dockerfile: Buffer; generators: Config; schemas: Record<string, Buffer>; bundle: Buffer; messages: Buffer; typescript: Buffer; python: Buffer }): Manifest {
  const schemas: Record<string, string> = {};
  for (const k of Object.keys(args.schemas).sort()) schemas[k] = sha(args.schemas[k]!);
  return {
    sdl: { path: SDL, sha256: sha(args.sdl) },
    dockerfile: { path: DOCKERFILE, sha256: sha(args.dockerfile) },
    generators: args.generators,
    schemas,
    bundle: { path: BUNDLE, sha256: sha(args.bundle), schemaSetDigest: schemaSetDigest(schemas) },
    messages: { path: MESSAGES, sha256: sha(args.messages) },
    typescript: { path: MESSAGES_TS, sha256: sha(args.typescript) },
    python: { path: MESSAGES_PY, sha256: sha(args.python) },
  };
}
export const manifestText = (m: Manifest) => JSON.stringify(m, null, 2) + "\n";

/** The cheap check: the working tree against the manifest the last generation wrote. No Docker. */
export function checkFresh(root: string): Problem[] {
  const out: Problem[] = [];
  const mt = bytes(root, MANIFEST);
  let m: Manifest;
  try { m = JSON.parse(mt!.toString("utf8")); if (!m?.schemas || !m.bundle || !m.sdl || !m.messages || !m.typescript || !m.python) throw new Error("incomplete"); }
  catch { return [{ code: "manifest.unreadable", path: MANIFEST, problem: `no readable manifest; ${REGEN}` }]; }

  const sdl = bytes(root, SDL);
  if (!sdl || sha(sdl) !== m.sdl.sha256) out.push({ code: "sdl.stale", path: SDL, problem: `the SDL is not the one the generated files were made from; ${REGEN}` });
  const df = bytes(root, DOCKERFILE);
  if (!df || sha(df) !== m.dockerfile?.sha256) out.push({ code: "dockerfile.stale", path: DOCKERFILE, problem: `the pipeline is not the one that made the generated files; ${REGEN}` });
  const cfg = readConfig(root);
  for (const k of ["wesley", "wesleyParleyVous", "wesleyParleyVousPy", "wesleyPython"] as const) {
    if (m.generators?.[k] !== cfg[k]) out.push({ code: "generator.stale", path: "package.json", problem: `config.${k} is ${cfg[k]} but the files were generated with ${m.generators?.[k]}; ${REGEN}` });
  }

  const present = new Set(schemaNames(join(root, SCHEMAS)));
  for (const [p, digest] of Object.entries(m.schemas)) {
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
  return out;
}

/** What an image run wrote (`schemas/`, the bundle and the Rust module under `outDir`), read. */
function readOutput(outDir: string): { schemas: Record<string, Buffer>; bundle: Buffer | null; messages: Buffer | null; typescript: Buffer | null; python: Buffer | null } {
  const schemas: Record<string, Buffer> = {};
  for (const p of schemaNames(join(outDir, SCHEMAS))) schemas[p] = readFileSync(join(outDir, p));
  return { schemas, bundle: bytes(outDir, BUNDLE), messages: bytes(outDir, IMAGE_MESSAGES), typescript: bytes(outDir, IMAGE_MESSAGES_TS), python: bytes(outDir, IMAGE_MESSAGES_PY) };
}

/** The Docker check: what the image wrote against what is committed, byte for byte. */
export function compareOutput(root: string, outDir: string): Problem[] {
  const out: Problem[] = [];
  const made = readOutput(outDir);
  const committed = new Set(schemaNames(join(root, SCHEMAS)));
  for (const [p, b] of Object.entries(made.schemas)) {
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
  if (out.length === 0) {
    const want = manifestText(buildManifest({ sdl: bytes(root, SDL)!, dockerfile: bytes(root, DOCKERFILE)!, generators: readConfig(root), schemas: made.schemas, bundle: made.bundle!, messages: made.messages!, typescript: made.typescript!, python: made.python! }));
    if (bytes(root, MANIFEST)?.toString("utf8") !== want) out.push({ code: "manifest.differs", path: MANIFEST, problem: `the manifest is not the one these outputs, this SDL and these versions give; ${REGEN}` });
  }
  return out;
}

/** Write an image run's outputs and the manifest into `root`; stale top-level schema files go. */
export function writeOutput(root: string, outDir: string): { schemas: number } {
  const made = readOutput(outDir);
  if (!made.bundle || Object.keys(made.schemas).length === 0) throw new Error("the image wrote no schemas or no bundle");
  if (!made.messages) throw new Error("the image wrote no Rust module");
  for (const mod of MODULES) if (!made[mod.key]) throw new Error(`the image wrote no ${mod.label}`);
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
  writeFileSync(join(root, MANIFEST), manifestText(buildManifest({ sdl: bytes(root, SDL)!, dockerfile: bytes(root, DOCKERFILE)!, generators: readConfig(root), schemas: made.schemas, bundle: made.bundle, messages: made.messages, typescript: made.typescript!, python: made.python! })));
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
export function dockerBuildArgs(cfg: Config, dest: string): string[] {
  return [
    "build", "--progress=plain", "-f", DOCKERFILE, "--build-context", "spec=spec",
    "--build-arg", `WESLEY=${cfg.wesley}`, "--build-arg", `WESLEY_PARLEY_VOUS=${cfg.wesleyParleyVous}`,
    "--build-arg", `WESLEY_PARLEY_VOUS_PY=${cfg.wesleyParleyVousPy}`, "--build-arg", `WESLEY_PYTHON=${cfg.wesleyPython}`,
    "--target", "out", "--output", `type=local,dest=${dest}`, "spec/generate",
  ];
}

/** Build the image and export what it generated into a new directory under the system temp directory. */
export function runImage(root: string, spawn: typeof spawnSync = spawnSync): { dir: string } | { error: string } {
  const info = spawn("docker", ["info", "--format", "{{.ServerVersion}}"], { encoding: "utf8" });
  if (info.error || info.status !== 0) return { error: "Docker is not available (`docker info` failed); the pipeline runs in an image" };
  assertUniqueTypes(readFileSync(join(root, SDL), "utf8"), SDL);
  const cfg = readConfig(root);
  const dir = mkdtempSync(join(tmpdir(), "parley-generate-image-"));
  const p = spawn("docker", dockerBuildArgs(cfg, dir), { cwd: root, stdio: ["ignore", "ignore", "inherit"] });
  if (p.status !== 0) return { error: `docker build failed (exit ${p.status}); its log is above` };
  return { dir };
}

type Line = Record<string, unknown> & { event: string };
export const stamp = (v: Line) => ({ ...v, _schema: OUTPUT_SCHEMA });

export interface Deps {
  root: string;
  /** Builds the image and returns where its output is; injected so a test needs no Docker. */
  image: (root: string) => { dir: string } | { error: string };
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
      const problems = checkFresh(root);
      write({ event: "generate.result", mode: "check", docker: false, ok: problems.length === 0, problems });
      return problems.length === 0 ? 0 : 1;
    }
    const ran = deps.image(root);
    if ("error" in ran) return fail("generate.docker_failed", ran.error);
    if (check) {
      const problems = [...compareOutput(root, ran.dir), ...checkFresh(root)];
      write({ event: "generate.result", mode: "check", docker: true, ok: problems.length === 0, problems });
      return problems.length === 0 ? 0 : 1;
    }
    const { schemas } = writeOutput(root, ran.dir);
    const problems = checkFresh(root);
    write({ event: "generate.result", mode: "generate", docker: true, ok: problems.length === 0, problems, schemas });
    return problems.length === 0 ? 0 : 1;
  } catch (e) {
    return fail("generate.crashed", e instanceof Error ? e.message : String(e));
  }
}

if (import.meta.main) process.exit(run(process.argv.slice(2), { root: process.cwd(), image: runImage, out: (l) => process.stdout.write(JSON.stringify(l) + "\n") }));
