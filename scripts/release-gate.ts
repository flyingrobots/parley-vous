#!/usr/bin/env bun
// The release gate (flyingrobots/parley#147): `bun run release-gate -- <package>`. It answers one
// question about one package at the current commit, before anything public exists: may this
// artifact be released as stable? It builds the artifact once (an npm tarball, or the vendorable
// Python file), runs the release-eligibility checker's `publication` phase on that file
// (scripts/release-check.ts), with the frozen-since reference set to the package's previous release
// tag, and writes a release report beside it.
//
// Two callers. The person tagging runs it on `main` and pushes the tag only after it exits 0, since
// a pushed tag cannot be taken back. Each release workflow runs it as its `gate` job, with `--tag`
// and `--out`, and every job that creates a GitHub release or stages on npm needs that job and
// releases the file it left in `--out`, compared by digest.
//
// Repository tooling (see AGENTS.md): JSON Lines, the gate's own lines stamped
// `parley-vous.tooling.release_gate` and the checker's passed through under their own stamp. `--human`
// prints prose. Exit: 0 passed, 1 refused, 2 the gate could not run.

import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join, relative, resolve } from "node:path";
import { dependencyFootprintOf, loadInventoryManifest, verifyArtifactInventory, type DependencyFootprint, type InventoryResult } from "./artifact-inventory.ts";
import { stageNpmCore } from "./pack-core.ts";
import { buildPyWheel, verifyPyWheel } from "./build-py-wheel.ts";
import { checkCoreArchive, checkNativeDirectoryBindings } from "./core-artifact.ts";
import { checkConsumer, type ConsumerCode, type ConsumerResult } from "./clean-consumer.ts";
import { whyNotReleasable } from "./changelog-heading.ts";
import { OUTPUT_SCHEMA as CHECK_SCHEMA, artifactInventory, changelogEntries, checkRelease, human as humanCheck, names, snapshotPath, type Line as CheckLine, type Refusal } from "./release-check.ts";

export const GATE_SCHEMA = { id: "parley-vous.tooling.release_gate", version: "1.0.0" } as const;
export const REPORT_SCHEMA = { id: "parley-vous.tooling.release_report", version: "1.2.0" } as const;

export type GateCode =
  | "gate.tag_mismatch" | "gate.changelog_heading_missing" | "gate.not_on_default_branch" | "gate.dirty_tree"
  | "gate.artifact_mismatch" | "gate.manifest_differs" | "gate.workspace_range"
  | "gate.inventory_unexpected" | "gate.inventory_missing"
  | ConsumerCode;

export interface GateArtifact {
  event: "gate.artifact"; package: string; version: string | null;
  /** The artifact's file name, its path, and its SHA-256; the digest is null when the file could not be read. */
  file: string; path: string; sha256: string | null;
  /** Whether this run built it (`npm pack`), or it is a file that already existed. */
  packed: boolean;
}
export interface GateFrozenSince {
  event: "gate.frozen_since";
  /** The reference released snapshots are compared with, and the commit it names; null when there is none. */
  ref: string | null; commit: string | null;
  /** `given` on the command line, `derived` from this package's release tags, or `none`. */
  how: "given" | "derived" | "none";
  note: string;
}
export interface GateRefusal { event: "gate.refusal"; package: string; code: GateCode; problem: string }
export interface GateConsumer extends Omit<ConsumerResult, "event"> { event: "gate.consumer" }
export interface GateResult {
  event: "gate.result"; package: string; version: string | null; passed: boolean;
  file: string; sha256: string | null;
  /** The schema identities that stand between this artifact and a stable release, and why. */
  blocking: { id: string; version: string; code: string }[];
  refusals: number;
  /** Where the release report was written; null without `--out`. */
  report: string | null;
}
export interface GateHelp { event: "gate.help"; usage: string; intent: string; packages: string[]; exit: Record<"0" | "1" | "2", string> }
export interface GateFailure { event: "error"; code: string; problem: string }
export type GateLine = GateArtifact | GateFrozenSince | GateRefusal | GateConsumer | GateResult | GateHelp | GateFailure | Exclude<CheckLine, { event: "error" }>;

/** What was released, for the owner who approves it. Attached to the GitHub release; never inside the artifact. */
export interface Report {
  _schema: typeof REPORT_SCHEMA;
  package: { name: string; version: string | null; directory: string };
  /** The tag the release was started by; null when the gate ran before a tag existed. */
  tag: string | null;
  source: { commit: string | null; tree: string | null; on_default_branch: boolean; clean: boolean };
  /** The latest dated heading of the root changelog at the commit: the spec release this tree is at. */
  spec_release: { version: string; date: string } | null;
  /** The commit the artifact's bundled schemas were copied from, as the artifact states it. */
  schema_source: string | null;
  /** Every schema the artifact bundles, with the digest of its released snapshot in this tree; null for a draft. */
  schemas: { id: string; version: string; declared: boolean; snapshot: string; snapshot_sha256: string | null; released_in: string | null;
    /** What the gate found comparing the bundled definition with the snapshot, as a JSON value (spec §4.5, rule (A)); null for a draft. */
    definition: "same_json_value" | "differs" | "unreadable" | null }[];
  artifact: {
    file: string; bytes: number; sha256: string;
    /** What npm prints as `shasum`, and what a lockfile and `npm stage view` record as `integrity`. */
    sha1: string; integrity: string;
    /** Compressed archive size in bytes (equals `bytes`). */
    compressed_bytes: number;
    /** Sum of uncompressed sizes of every file inside the artifact. */
    unpacked_bytes: number;
    /** Declared runtime dependency footprint from the package manifest. */
    dependency_footprint: DependencyFootprint;
    /** Each file the artifact holds, by digest and byte size; for a tarball, relative to `package/`. */
    files: { path: string; sha256: string; bytes: number }[];
    /** Per-file §2 inclusion inventory check result when `artifact-inventory.json` is present. */
    inventory: InventoryResult | null;
  } | null;
  gate: {
    phase: "publication"; passed: boolean; checker: { id: string; version: string };
    base: string; base_commit: string | null;
    frozen_since: string | null; frozen_since_commit: string | null; frozen_since_how: "given" | "derived" | "none";
    refusals: { package: string | null; code: string; problem: string; id?: string; version?: string; path?: string }[];
  };
  /** The clean-consumer result, for a package whose gate ran with `--consumer`. */
  consumer: Omit<ConsumerResult, "event"> | null;
}

export interface GateOptions {
  /** A package directory name under `packages/` (`parley-read`), or its published name. */
  package: string;
  repo?: string;
  /** Judge this file in place of building one. */
  artifact?: string;
  /** A directory to leave the artifact, `SHA256SUMS` and `release-report.json` in. */
  out?: string;
  /** The tag being released: it must be this package's tag for this version. */
  tag?: string;
  /** Override the derived frozen-since reference. */
  frozenSince?: string;
  /** Prove the packed package against its dependencies as npm serves them (scripts/clean-consumer.ts). */
  consumer?: boolean;
  /** The consumer check to run; the real one unless a test supplies another, since the real one installs from npm. */
  consumerCheck?: typeof checkConsumer;
}
export interface Gate { passed: boolean; lines: GateLine[]; report: Report }

/** The gate could not run at all: a usage error, a repository that is not one, a pack that failed. */
export class GateError extends Error {
  constructor(readonly code: string, problem: string) { super(problem); }
}

const digest = (algorithm: string, bytes: Uint8Array, encoding: "hex" | "base64" = "hex") => createHash(algorithm).update(bytes).digest(encoding);
const parse = (text: string): unknown => { try { return JSON.parse(text); } catch { return undefined; } };

interface Manifest { parleyVousCore?: unknown; name?: unknown; version?: unknown; exports?: Record<string, unknown>; dependencies?: Record<string, unknown>; peerDependencies?: Record<string, unknown>; optionalDependencies?: Record<string, unknown> }
interface Package { dir: string; path: string; name: string; version: string | null; kind: "npm" | "py" | "wheel"; manifest: Manifest; manifestText: string; /** For `py`: the file that is the package. */ file: string | null }

export interface CrateDependency {
  name: string;
  version: string | null;
  path: string | null;
}
export interface CrateInfo {
  dir: string;
  path: string;
  name: string;
  version: string | null;
  publish: boolean;
  description: string | null;
  license: string | null;
  repository: string | null;
  dependencies: CrateDependency[];
}
export interface LockstepSurface {
  kind: "npm" | "py" | "wheel" | "crate";
  dir: string;
  name: string;
  version: string | null;
  publish: boolean;
}
export interface LockstepProblem {
  code:
    | "lockstep.missing_surface"
    | "lockstep.missing_metadata"
    | "lockstep.version_mismatch"
    | "lockstep.crate_pin_mismatch"
    | "lockstep.not_publishable";
  surface: string;
  problem: string;
}
export interface LockstepResult {
  passed: boolean;
  version: string | null;
  surfaces: LockstepSurface[];
  crates: CrateInfo[];
  problems: LockstepProblem[];
}

export const LOCKSTEP_CRATES = ["parley-vous-core", "parley-vous", "wesley-parley-vous"] as const;
export const LOCKSTEP_PACKAGES = ["parley-vous", "parley-vous-py"] as const;

interface CargoManifest {
  workspace?: { package?: { version?: unknown; license?: unknown; repository?: unknown } };
  package?: {
    name?: unknown;
    version?: unknown;
    publish?: unknown;
    description?: unknown;
    license?: unknown;
    repository?: unknown;
  };
  dependencies?: Record<string, unknown>;
}

const resolveWorkspaceString = (val: unknown, wsVal: unknown): string | null => {
  if (typeof val === "string" && val.length > 0) return val;
  if (val && typeof val === "object" && (val as { workspace?: unknown }).workspace === true) {
    return typeof wsVal === "string" && wsVal.length > 0 ? wsVal : null;
  }
  return null;
};

/** Scan `crates/` for Cargo package metadata, publish flags, and internal path dependencies. */
export function cratesOf(repo: string): CrateInfo[] {
  const root = join(repo, "crates");
  if (!existsSync(root)) return [];
  const wsCargoPath = join(repo, "Cargo.toml");
  const wsPackage = existsSync(wsCargoPath)
    ? ((Bun.TOML.parse(readFileSync(wsCargoPath, "utf8")) as CargoManifest).workspace?.package ?? {})
    : {};
  return readdirSync(root)
    .sort()
    .filter((d) => existsSync(join(root, d, "Cargo.toml")))
    .map((d) => {
      const path = join(root, d);
      const manifest = Bun.TOML.parse(readFileSync(join(path, "Cargo.toml"), "utf8")) as CargoManifest;
      const pkg = manifest.package ?? {};
      const deps: CrateDependency[] = Object.entries(manifest.dependencies ?? {}).flatMap(([depName, spec]) => {
        if (!spec || typeof spec !== "object") return [];
        const s = spec as { path?: unknown; version?: unknown };
        if (typeof s.path !== "string") return [];
        return [{ name: depName, version: typeof s.version === "string" ? s.version : null, path: s.path }];
      });
      const publish = pkg.publish === undefined ? true : pkg.publish === true;
      return {
        dir: d,
        path,
        name: typeof pkg.name === "string" ? pkg.name : d,
        version: resolveWorkspaceString(pkg.version, wsPackage.version),
        publish,
        description: typeof pkg.description === "string" && pkg.description.length > 0 ? pkg.description : null,
        license: resolveWorkspaceString(pkg.license, wsPackage.license),
        repository: resolveWorkspaceString(pkg.repository, wsPackage.repository),
        dependencies: deps,
      };
    });
}

/**
 * Verify lockstep metadata and version alignment across `packages/` and `crates/`.
 * By default checks `LOCKSTEP_PACKAGES` and `LOCKSTEP_CRATES`; `publish = false` is reported as a
 * problem only when `requirePublishable` is true so pre-release dry runs remain non-destructive.
 */
export function checkLockstep(
  repo: string,
  options: { expectedVersion?: string; requirePublishable?: boolean; packages?: readonly string[]; crates?: readonly string[] } = {},
): LockstepResult {
  const pkgDirs = options.packages ?? LOCKSTEP_PACKAGES;
  const crateDirs = options.crates ?? LOCKSTEP_CRATES;
  const allPackages = packagesOf(repo);
  const allCrates = cratesOf(repo);
  const pkgByDir = new Map(allPackages.map((p) => [p.dir, p]));
  const crateByName = new Map(allCrates.map((c) => [c.name, c]));
  const crateByDir = new Map(allCrates.map((c) => [c.dir, c]));

  const surfaces: LockstepSurface[] = [];
  const problems: LockstepProblem[] = [];

  for (const dir of pkgDirs) {
    const pkg = pkgByDir.get(dir);
    if (!pkg) {
      problems.push({ code: "lockstep.missing_surface", surface: `packages/${dir}`, problem: `missing package directory packages/${dir}` });
      continue;
    }
    surfaces.push({ kind: pkg.kind, dir: pkg.dir, name: pkg.name, version: pkg.version, publish: true });
    if (!pkg.version) {
      problems.push({ code: "lockstep.missing_metadata", surface: `packages/${dir}`, problem: `packages/${dir} has no version` });
    }
  }

  for (const dir of crateDirs) {
    const crate = crateByDir.get(dir);
    if (!crate) {
      problems.push({ code: "lockstep.missing_surface", surface: `crates/${dir}`, problem: `missing crate directory crates/${dir}` });
      continue;
    }
    surfaces.push({ kind: "crate", dir: crate.dir, name: crate.name, version: crate.version, publish: crate.publish });
    const missing: string[] = [];
    if (!crate.version) missing.push("version");
    if (!crate.description) missing.push("description");
    if (!crate.license) missing.push("license");
    if (!crate.repository) missing.push("repository");
    if (missing.length > 0) {
      problems.push({
        code: "lockstep.missing_metadata",
        surface: `crates/${dir}`,
        problem: `crates/${dir}/Cargo.toml is missing required metadata: ${missing.join(", ")}`,
      });
    }
    if (options.requirePublishable && !crate.publish) {
      problems.push({
        code: "lockstep.not_publishable",
        surface: `crates/${dir}`,
        problem: `crates/${dir}/Cargo.toml has publish = false`,
      });
    }
    for (const dep of crate.dependencies) {
      const target = crateByName.get(dep.name);
      if (!target || !dep.version) continue;
      if (dep.version.startsWith("=")) {
        const pinned = dep.version.slice(1);
        if (target.version && pinned !== target.version) {
          problems.push({
            code: "lockstep.crate_pin_mismatch",
            surface: `crates/${dir}`,
            problem: `crates/${dir} pins ${dep.name} = ${dep.version}, but crates/${target.dir} is at ${target.version}`,
          });
        }
      }
    }
  }

  const versions = new Set(surfaces.map((s) => s.version).filter((v): v is string => v !== null));
  const targetVersion = options.expectedVersion ?? (versions.size === 1 ? [...versions][0]! : null);
  if (options.expectedVersion !== undefined) {
    for (const s of surfaces) {
      if (s.version !== options.expectedVersion) {
        problems.push({
          code: "lockstep.version_mismatch",
          surface: `${s.kind === "crate" ? "crates" : "packages"}/${s.dir}`,
          problem: `${s.kind === "crate" ? "crates" : "packages"}/${s.dir} is at ${s.version ?? "missing"}, expected ${options.expectedVersion}`,
        });
      }
    }
  } else if (versions.size > 1) {
    const summary = surfaces.map((s) => `${s.kind === "crate" ? "crates" : "packages"}/${s.dir}=${s.version ?? "missing"}`).join(", ");
    problems.push({
      code: "lockstep.version_mismatch",
      surface: "lockstep",
      problem: `lockstep surfaces disagree on version: ${summary}`,
    });
  }

  return { passed: problems.length === 0, version: targetVersion, surfaces, crates: allCrates, problems };
}

export function packagesOf(repo: string): Package[] {
  const root = join(repo, "packages");
  if (!existsSync(root)) return [];
  return readdirSync(root).sort().filter((d) => existsSync(join(root, d, "package.json"))).map((d) => {
    const path = join(root, d), manifestText = readFileSync(join(path, "package.json"), "utf8"), manifest = (parse(manifestText) ?? {}) as Manifest;
    const npm = existsSync(join(path, "src/schemas.ts"));
    const wheel = !npm && existsSync(join(path, "pyproject.toml"));
    if (wheel) {
      const pyproj = Bun.TOML.parse(readFileSync(join(path, "pyproject.toml"), "utf8")) as { project?: { name?: unknown; version?: unknown } };
      const name = typeof pyproj.project?.name === "string" ? pyproj.project.name : (typeof manifest.name === "string" ? manifest.name : d);
      const version = typeof pyproj.project?.version === "string" ? pyproj.project.version : (typeof manifest.version === "string" ? manifest.version : null);
      return { dir: d, path, name, version, kind: "wheel" as const, manifest, manifestText, file: null };
    }
    const py = npm ? [] : readdirSync(path).filter((f) => f.endsWith(".py")).sort();
    return { dir: d, path, name: typeof manifest.name === "string" ? manifest.name : d, version: typeof manifest.version === "string" ? manifest.version : null, kind: npm ? "npm" as const : "py" as const, manifest, manifestText, file: py.length === 1 ? py[0]! : null };
  });
}

const git = (repo: string, ...args: string[]) => {
  const r = spawnSync("git", ["-C", repo, ...args], { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
  return { ok: r.status === 0, out: (r.stdout ?? "").trim() };
};

/**
 * The previous release of a package, from its tags: the highest `<dir>-vX.Y.Z` or lockstep
 * `vX.Y.Z` tag below the version being released that is an ancestor of HEAD. Versions are compared
 * as numbers, and a tag off this history, a pre-release tag or another package's tag is not a
 * candidate. When both `<dir>-vX.Y.Z` and `vX.Y.Z` exist at the same version, `vX.Y.Z` wins.
 */
export function previousReleaseTag(repo: string, dir: string, version: string | null): string | null {
  const num = (v: string) => /^(\d+)\.(\d+)\.(\d+)$/.exec(v)?.slice(1).map(Number) ?? null;
  const cmp = (a: number[], b: number[]) => (a[0]! - b[0]!) || (a[1]! - b[1]!) || (a[2]! - b[2]!);
  const current = version === null ? null : num(version);
  if (!current) return null;
  const merged = git(repo, "tag", "--list", `${dir}-v*`, "v*", "--merged", "HEAD");
  if (!merged.ok) return null;
  let best: { tag: string; v: number[]; lockstep: boolean } | null = null;
  for (const tag of merged.out.split("\n").filter(Boolean)) {
    const isLockstep = tag.startsWith("v");
    const v = isLockstep ? num(tag.slice(1)) : tag.startsWith(`${dir}-v`) ? num(tag.slice(dir.length + 2)) : null;
    if (!v || cmp(v, current) >= 0) continue;
    if (!best || cmp(v, best.v) > 0 || (cmp(v, best.v) === 0 && isLockstep && !best.lockstep)) {
      best = { tag, v, lockstep: isLockstep };
    }
  }
  return best?.tag ?? null;
}

/** Every regular file under a directory, relative to it, sorted. */
function filesUnder(root: string, at = ""): string[] {
  return readdirSync(join(root, at)).sort().flatMap((n) => (statSync(join(root, at, n)).isDirectory() ? filesUnder(root, join(at, n)) : [join(at, n)]));
}

export function runGate(o: GateOptions): Gate {
  const repo = resolve(o.repo ?? ".");
  if (!existsSync(repo) || !git(repo, "rev-parse", "--git-dir").ok) throw new GateError("release_gate.not_a_repository", `${repo} is not a git repository; the gate reads a package, its history and its tags from one`);
  const all = packagesOf(repo);
  const pkg = all.find((p) => p.dir === o.package || p.name === o.package);
  if (!pkg) throw new GateError("release_gate.usage", `no package ${JSON.stringify(o.package)} under ${join(repo, "packages")}; the packages are ${all.map((p) => p.dir).join(", ") || "none"}`);
  if (pkg.kind === "py" && !pkg.file) throw new GateError("release_gate.usage", `packages/${pkg.dir} holds neither src/schemas.ts nor exactly one .py file, so the gate does not know what its artifact is`);
  const local = new Set(all.map((p) => p.name));
  const proved = Object.keys(pkg.manifest.dependencies ?? {}).filter((d) => local.has(d));
  if (o.consumer && (pkg.kind !== "npm" || proved.length === 0)) throw new GateError("release_gate.usage", `--consumer proves a package against the packages here it depends on, as npm serves them; ${pkg.name} depends on none`);

  const lines: GateLine[] = [];
  const own: GateRefusal[] = [];
  const refuse = (code: GateCode, problem: string) => { own.push({ event: "gate.refusal", package: pkg.name, code, problem }); };

  // ---- the commit: what a tag would name -------------------------------------------------------
  const head = git(repo, "rev-parse", "--verify", "--quiet", "HEAD^{commit}"), tree = git(repo, "rev-parse", "--verify", "--quiet", "HEAD^{tree}");
  // Porcelain lines are "XY path"; the helper trims, so each line is cut at its own status field.
  const dirty = git(repo, "status", "--porcelain").out.split("\n").filter(Boolean).map((l) => l.replace(/^\s*\S+\s+/, ""));
  if (dirty.length > 0) refuse("gate.dirty_tree", `the working tree differs from HEAD in ${dirty.length} path(s) (${dirty.slice(0, 5).join(", ")}${dirty.length > 5 ? ", …" : ""}): a tag names a commit, so the artifact must be built from one`);
  const onMain = head.ok && git(repo, "rev-parse", "--verify", "--quiet", "origin/main^{commit}").ok && git(repo, "merge-base", "--is-ancestor", "HEAD", "origin/main").ok;
  if (!onMain) refuse("gate.not_on_default_branch", `HEAD (${head.out || "no commit"}) is not on origin/main: a release is tagged on the default branch, after the pull request that prepared it has merged`);
  const changelog = (() => { try { return readFileSync(join(pkg.path, "CHANGELOG.md"), "utf8"); } catch { return ""; } })();
  const headingWhy = pkg.version === null ? "the manifest has no version" : whyNotReleasable(changelog, pkg.version);
  if (headingWhy !== null) refuse("gate.changelog_heading_missing", `packages/${pkg.dir}/CHANGELOG.md: ${headingWhy}`);
  const validTags = pkg.version === null ? [] : [`v${pkg.version}`, `${pkg.dir}-v${pkg.version}`];
  if (o.tag !== undefined && !validTags.includes(o.tag))
    refuse("gate.tag_mismatch", `the tag ${JSON.stringify(o.tag)} is not v${pkg.version ?? "?"} or ${pkg.dir}-v${pkg.version ?? "?"}, the tag of the version packages/${pkg.dir} is at`);

  // ---- the artifact: built once ----------------------------------------------------------------
  const out = o.out === undefined ? null : resolve(o.out);
  if (out) mkdirSync(out, { recursive: true });
  const scratch = mkdtempSync(join(tmpdir(), "parley-release-gate-"));
  try {
    let path: string, packed = false;
    if (o.artifact !== undefined) path = resolve(o.artifact);
    else if (pkg.kind === "wheel") {
      const dest = out ?? join(scratch, "wheel");
      mkdirSync(dest, { recursive: true });
      try {
        path = buildPyWheel(repo, dest);
        packed = true;
      } catch (error) {
        throw new GateError("release_gate.pack_failed", `wheel build in packages/${pkg.dir} failed: ${error instanceof Error ? error.message : String(error)}`);
      }
    } else if (pkg.kind === "py") {
      path = join(pkg.path, pkg.file!);
      if (out) { copyFileSync(path, join(out, pkg.file!)); path = join(out, pkg.file!); }
    } else {
      const dest = out ?? join(scratch, "pack");
      mkdirSync(dest, { recursive: true });
      // Build the Node writer before inspecting the tarball; keep npm lifecycle scripts disabled.
      const writerExport = pkg.manifest.exports?.["./write"];
      if (pkg.name === "parley-vous" && typeof writerExport === "object" && writerExport !== null &&
          "node" in writerExport && writerExport.node === "./dist/write.js") {
        const build = spawnSync(process.execPath, ["build", "./src/write/index.ts", "--target=node", "--format=esm", "--outfile=dist/write.js"], { cwd: pkg.path, encoding: "utf8" });
        if (build.status !== 0) throw new GateError("release_gate.pack_failed", `writer build in packages/${pkg.dir} failed: ${(build.stderr || build.error?.message || String(build.status)).trim()}`);
      }
      if (pkg.name === "parley-vous" && pkg.manifest.parleyVousCore === "core") {
        try { stageNpmCore(repo); }
        catch (error) { refuse("gate.artifact_mismatch", `cannot stage the pinned npm core: ${error instanceof Error ? error.message : String(error)}`); }
      }
      const before = new Set(readdirSync(dest));
      const r = spawnSync("npm", ["pack", "--ignore-scripts", "--pack-destination", dest], { cwd: pkg.path, encoding: "utf8" });
      const made = readdirSync(dest).filter((f) => f.endsWith(".tgz") && !before.has(f));
      if (r.status !== 0 || made.length !== 1) throw new GateError("release_gate.pack_failed", `npm pack in packages/${pkg.dir} ${r.status === 0 ? `left ${made.length} new tarballs in ${dest}, and one was expected (an earlier tarball of this version is already there?)` : `exited ${String(r.status)}: ${(r.stderr || r.error?.message || "").trim().split("\n").slice(-4).join(" | ")}`}`);
      path = join(dest, made[0]!);
      packed = true;
    }
    const bytes = (() => { try { return readFileSync(path); } catch { return null; } })();
    const sha256 = bytes ? digest("sha256", bytes) : null;
    const inventory = artifactInventory(path);
    lines.push({ event: "gate.artifact", package: pkg.name, version: inventory.version ?? pkg.version, file: basename(path), path, sha256, packed });

    const expected = pkg.kind === "py" ? pkg.file! : pkg.name;
    const files: { path: string; sha256: string; bytes: number }[] = [];
    if (bytes && (inventory.name !== expected || inventory.version !== pkg.version)) {
      refuse("gate.artifact_mismatch", `${basename(path)} is ${inventory.name}@${inventory.version ?? "?"}, and the package being released is ${expected}@${pkg.version ?? "?"}`);
    } else if (bytes && pkg.kind === "py") files.push({ path: basename(path), sha256: sha256!, bytes: bytes.length });
    else if (bytes && pkg.kind === "wheel") {
      try {
        verifyPyWheel(path, { requireCore: true });
      } catch (error) {
        refuse("gate.artifact_mismatch", `${basename(path)} failed wheel verification: ${error instanceof Error ? error.message : String(error)}`);
      }
      const wheelDir = join(scratch, "wheel-unpacked");
      mkdirSync(wheelDir, { recursive: true });
      if (spawnSync("python3", ["-I", "-m", "zipfile", "-e", path, wheelDir]).status === 0) {
        for (const f of filesUnder(wheelDir)) {
          const data = readFileSync(join(wheelDir, f));
          files.push({ path: f, sha256: digest("sha256", data), bytes: data.length });
        }
      }
      try {
        checkCoreArchive(repo, path);
      } catch (error) {
        refuse("gate.artifact_mismatch", `${basename(path)} failed its bundled core check: ${error instanceof Error ? error.message : String(error)}`);
      }
    }
    else if (bytes && spawnSync("tar", ["-xzf", path, "-C", scratch]).status === 0 && existsSync(join(scratch, "package/package.json"))) {
      const root = join(scratch, "package");
      for (const f of filesUnder(root)) {
        const data = readFileSync(join(root, f));
        files.push({ path: f, sha256: digest("sha256", data), bytes: data.length });
      }
      // npm rewrites or removes manifest fields it considers invalid when it packs, and publishes a
      // `workspace:` range verbatim. The published manifest must be the repository's.
      const packedManifest = parse(readFileSync(join(root, "package.json"), "utf8")) as Manifest | undefined;
      if (JSON.stringify(packedManifest) !== JSON.stringify(pkg.manifest)) refuse("gate.manifest_differs", `the package.json inside ${basename(path)} is not packages/${pkg.dir}/package.json as a JSON value: what would be published is not the manifest in the repository`);
      const coreDir = join(root, "core");
      if (pkg.manifest.parleyVousCore !== undefined || existsSync(join(coreDir, "parley-vous.wasm")) || existsSync(join(coreDir, "identity.json"))) {
        try {
          if (pkg.manifest.parleyVousCore !== "core") throw new Error("the package must declare its core directory in parleyVousCore");
          checkCoreArchive(repo, path, pkg.path);
        } catch (error) {
          refuse("gate.artifact_mismatch", `${basename(path)} failed its bundled core check: ${error instanceof Error ? error.message : String(error)}`);
        }
      }
      if (existsSync(join(root, "native/directories.mjs"))) {
        try {
          checkNativeDirectoryBindings(root);
        } catch (error) {
          refuse("gate.artifact_mismatch", `${basename(path)} failed its native directory binding check: ${error instanceof Error ? error.message : String(error)}`);
        }
      }
      for (const map of ["dependencies", "peerDependencies", "optionalDependencies"] as const)
        for (const [dep, range] of Object.entries(packedManifest?.[map] ?? {})) if (String(range).startsWith("workspace:")) refuse("gate.workspace_range", `${basename(path)} declares ${dep}@${String(range)} in ${map}; npm publishes a workspace: range verbatim, and no installer outside this repository can resolve it`);
    }

    // ---- packed file inventory verification (flyingrobots/parley-vous#683) ----------------------
    const unpackedBytes = files.reduce((sum, f) => sum + f.bytes, 0);
    const pyprojectData = pkg.kind === "wheel" && existsSync(join(pkg.path, "pyproject.toml"))
      ? (Bun.TOML.parse(readFileSync(join(pkg.path, "pyproject.toml"), "utf8")) as { project?: { dependencies?: unknown } })
      : undefined;
    const dependencyFootprint = dependencyFootprintOf(pkg.kind, pkg.manifest, pyprojectData);
    const inventoryManifestPath = join(pkg.path, "artifact-inventory.json");
    let inventoryResult: InventoryResult | null = null;
    if (bytes && files.length > 0 && existsSync(inventoryManifestPath)) {
      try {
        const invManifest = loadInventoryManifest(inventoryManifestPath);
        inventoryResult = verifyArtifactInventory(invManifest, files);
        if (inventoryResult.unexpected.length > 0) {
          refuse("gate.inventory_unexpected", `${basename(path)} contains ${inventoryResult.unexpected.length} file(s) not declared in packages/${pkg.dir}/artifact-inventory.json: ${inventoryResult.unexpected.slice(0, 10).join(", ")}${inventoryResult.unexpected.length > 10 ? ", …" : ""}`);
        }
        if (inventoryResult.missing.length > 0) {
          refuse("gate.inventory_missing", `${basename(path)} is missing ${inventoryResult.missing.length} required file(s) declared in packages/${pkg.dir}/artifact-inventory.json: ${inventoryResult.missing.slice(0, 10).join(", ")}${inventoryResult.missing.length > 10 ? ", …" : ""}`);
        }
      } catch (error) {
        refuse("gate.artifact_mismatch", `cannot verify inventory for ${basename(path)}: ${error instanceof Error ? error.message : String(error)}`);
      }
    }

    // ---- the reference released snapshots are compared with ---------------------------------------
    const derived = o.frozenSince === undefined ? previousReleaseTag(repo, pkg.dir, pkg.version) : null;
    const frozenSince = o.frozenSince ?? derived;
    const how = o.frozenSince !== undefined ? "given" as const : derived ? "derived" as const : "none" as const;
    const frozenCommit = frozenSince && !frozenSince.startsWith("-") ? git(repo, "rev-parse", "--verify", "--quiet", `${frozenSince}^{commit}`) : null;
    lines.push({
      event: "gate.frozen_since", ref: frozenSince, commit: frozenCommit?.ok ? frozenCommit.out : null, how,
      note: how === "given" ? "named with --frozen-since"
        : how === "derived" ? `the highest ${pkg.dir}-vX.Y.Z or vX.Y.Z tag below ${pkg.version ?? "?"} that is an ancestor of HEAD`
        : `no ${pkg.dir}-vX.Y.Z or vX.Y.Z tag below ${pkg.version ?? "?"} is an ancestor of HEAD, so released snapshots are compared with the baseline alone`,
    });

    // ---- the check ----------------------------------------------------------------------------
    const checked = checkRelease({ phase: "publication", repo, artifacts: [path], ...(frozenSince === null ? {} : { frozenSince }) });
    for (const l of checked) if (l.event !== "error") lines.push(l);
    const baseline = checked.find((l) => l.event === "release.baseline");
    const judged = checked.find((l) => l.event === "release.package");
    const summary = checked.find((l) => l.event === "release.summary");
    const refusals = checked.filter((l): l is Refusal => l.event === "release.refusal");
    const judgedName = judged?.event === "release.package" ? judged.package : null;

    // ---- the clean consumer: only for an artifact that is otherwise releasable --------------------
    let consumer: Omit<ConsumerResult, "event"> | null = null;
    if (o.consumer && own.length === 0 && summary?.event === "release.summary" && summary.passed) {
      const { event: _event, ...result } = (o.consumerCheck ?? checkConsumer)({ tarball: path, dependency: proved[0]!, workspace: repo });
      consumer = result;
      lines.push({ event: "gate.consumer", ...result });
      for (const r of result.refusals) refuse(r.code, r.problem);
    }
    for (const r of own) lines.push(r);

    const passed = own.length === 0 && summary?.event === "release.summary" && summary.passed;
    const treeChangelog = (() => { try { return changelogEntries(readFileSync(join(repo, "CHANGELOG.md"), "utf8")); } catch { return changelogEntries(""); } })();
    const declared = new Set(inventory.declared.map((p) => `${p.id}@${p.version}`));
    const report: Report = {
      _schema: REPORT_SCHEMA,
      package: { name: pkg.name, version: pkg.version, directory: relative(repo, pkg.path) },
      tag: o.tag ?? null,
      source: { commit: head.ok ? head.out : null, tree: tree.ok ? tree.out : null, on_default_branch: onMain, clean: dirty.length === 0 },
      spec_release: treeChangelog.releases[0] ? { version: treeChangelog.releases[0].version, date: treeChangelog.releases[0].date } : null,
      schema_source: inventory.pin,
      schemas: inventory.bundled.map((p) => {
        const snapshot = snapshotPath(p.id, p.version);
        const held = (() => { try { return readFileSync(join(repo, snapshot)); } catch { return null; } })();
        const naming = treeChangelog.releases.filter((r) => names(r.entry, p.id, p.version));
        // What the checker found comparing the bundled definition with the snapshot, as a JSON value:
        // the digest above is the snapshot file's, and under rule (A) the bundled bytes may differ.
        const codes = new Set(refusals.filter((r) => (r.package === judgedName && r.id === p.id && r.version === p.version) || (r.package === null && r.path === snapshot)).map((r) => r.code));
        const definition = codes.has("definition.unreadable") ? "unreadable" as const
          : codes.has("definition.differs") ? "differs" as const
          : codes.has("schema.unreleased") || codes.has("release.not_accepted") || !held ? null // no released snapshot was compared
          : "same_json_value" as const;
        return { id: p.id, version: p.version, declared: declared.has(`${p.id}@${p.version}`), snapshot, snapshot_sha256: held ? digest("sha256", held) : null, released_in: naming[naming.length - 1]?.version ?? null, definition };
      }),
      artifact: bytes && sha256 ? { file: basename(path), bytes: bytes.length, sha256, sha1: digest("sha1", bytes), integrity: `sha512-${digest("sha512", bytes, "base64")}`, compressed_bytes: bytes.length, unpacked_bytes: unpackedBytes, dependency_footprint: dependencyFootprint, files, inventory: inventoryResult } : null,
      gate: {
        phase: "publication", passed, checker: { ...CHECK_SCHEMA },
        base: baseline?.event === "release.baseline" ? baseline.base : "", base_commit: baseline?.event === "release.baseline" ? baseline.commit : null,
        frozen_since: frozenSince, frozen_since_commit: frozenCommit?.ok ? frozenCommit.out : null, frozen_since_how: how,
        refusals: [
          ...refusals.map((r) => ({ package: r.package, code: r.code, problem: r.problem, ...(r.id ? { id: r.id } : {}), ...(r.version ? { version: r.version } : {}), ...(r.path ? { path: r.path } : {}) })),
          ...own.map((r) => ({ package: r.package, code: r.code, problem: r.problem })),
        ],
      },
      consumer,
    };
    let reportPath: string | null = null;
    if (out) {
      reportPath = join(out, "release-report.json");
      writeFileSync(reportPath, JSON.stringify(report, null, 2) + "\n");
      // `sha256sum -c` reads this; it names the artifact alone, since the report describes it.
      const artifactDir = resolve(path, "..");
      const sameOutDir = artifactDir === out
        || (existsSync(artifactDir) && existsSync(out) && realpathSync(artifactDir) === realpathSync(out));
      if (sha256 && sameOutDir) writeFileSync(join(out, "SHA256SUMS"), `${sha256}  ${basename(path)}\n`);
    }
    lines.push({
      event: "gate.result", package: pkg.name, version: pkg.version, passed, file: basename(path), sha256,
      blocking: judged?.event === "release.package" ? judged.blocking : [], refusals: refusals.length + own.length, report: reportPath,
    });
    return { passed, lines, report };
  } finally { rmSync(scratch, { recursive: true, force: true }); }
}

export function stampGate(l: GateLine) { return { ...l, _schema: l.event.startsWith("release.") ? CHECK_SCHEMA : GATE_SCHEMA }; }

export function humanGate(l: GateLine): string {
  switch (l.event) {
    case "gate.artifact": return `ARTIFACT  ${l.package} ${l.version ?? "-"}  ${l.path}  sha256 ${l.sha256 ?? "unreadable"}${l.packed ? "  (packed by this run)" : ""}`;
    case "gate.frozen_since": return `FROZEN    ${l.ref ?? "no reference"}${l.commit ? ` = ${l.commit}` : ""}  (${l.note})`;
    case "gate.refusal": return `REFUSED   ${l.package}  ${l.code}  ${l.problem}`;
    case "gate.consumer": return `CONSUMER  ${l.passed ? "ok" : "REFUSED"}  ${l.dependency ? `${l.dependency.name} ${l.dependency.version ?? "-"} ${l.dependency.integrity ?? ""}` : "no dependency resolved"}  in ${l.dir}`;
    case "gate.result": return `${l.passed ? "PASS" : "FAIL"}  release gate: ${l.package} ${l.version ?? "-"}  ${l.file}  sha256 ${l.sha256 ?? "-"}; ${l.refusals} refusal(s)${l.blocking.length ? `; blocked by ${[...new Set(l.blocking.map((b) => `${b.id}@${b.version} (${b.code})`))].join(", ")}` : ""}${l.report ? `; report ${l.report}` : ""}`;
    case "gate.help": return `${l.usage}\n  ${l.intent}\n  packages: ${l.packages.join(", ")}`;
    case "error": return `ERROR  ${l.code}: ${l.problem}`;
    default: return humanCheck(l);
  }
}

const USAGE = "release-gate -- <package> [--tag TAG] [--out DIR] [--artifact FILE] [--frozen-since REF] [--consumer] [--repo DIR] [--human]; release-gate -- verify-core <packed-file>; release-gate -- check-lockstep [--version X.Y.Z] [--require-publishable] [--repo DIR] [--human]; release-gate -- check-inventory <archive> --manifest <file> [--human]; release-gate -- check-evidence --report <file> --commit <sha> [--artifact NAME=SHA256 ...] [--cell CELL ...] [--human]";
const help = (repo: string): GateHelp => ({
  event: "gate.help",
  usage: USAGE,
  intent: "Say whether one package may be released as stable at this commit: build its artifact once, run the publication phase of release-check on that file against the package's previous release tag, and write a release report. Run it before pushing a release tag; push the tag only after it exits 0",
  packages: (() => { try { return packagesOf(repo).map((p) => p.dir); } catch { return []; } })(),
  exit: { "0": "passed: the artifact may be released", "1": "refused", "2": "the gate could not run" },
});

function parseArgs(argv: string[]): { help: boolean; prose: boolean; repo: string; options: GateOptions | null } {
  let pkg: string | undefined, repo: string | undefined, artifact: string | undefined, out: string | undefined, tag: string | undefined, frozenSince: string | undefined, consumer = false, wantsHelp = false, prose = false;
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i] ?? "";
    const value = () => { const v = argv[++i]; if (v === undefined) throw new GateError("release_gate.usage", `${a} needs a value; usage: ${USAGE}`); return v; };
    if (a === "--") continue;
    else if (a === "--human" || a === "--humanize") prose = true;
    else if (a === "--help" || a === "-h") wantsHelp = true;
    else if (a === "--repo") repo = value();
    else if (a === "--artifact") artifact = value();
    else if (a === "--out") out = value();
    else if (a === "--tag") tag = value();
    else if (a === "--frozen-since") frozenSince = value();
    else if (a === "--consumer") consumer = true;
    else if (a.startsWith("-")) throw new GateError("release_gate.usage", `unrecognised argument ${JSON.stringify(a)}; usage: ${USAGE}`);
    else if (pkg !== undefined) throw new GateError("release_gate.usage", `one package at a time: both ${JSON.stringify(pkg)} and ${JSON.stringify(a)} were named; usage: ${USAGE}`);
    else pkg = a;
  }
  if (wantsHelp) return { help: true, prose, repo: repo ?? ".", options: null };
  if (pkg === undefined) throw new GateError("release_gate.usage", `name the package to release; usage: ${USAGE}`);
  return { help: false, prose, repo: repo ?? ".", options: { package: pkg, ...(repo === undefined ? {} : { repo }), ...(artifact === undefined ? {} : { artifact }), ...(out === undefined ? {} : { out }), ...(tag === undefined ? {} : { tag }), ...(frozenSince === undefined ? {} : { frozenSince }), consumer } };
}

export const INCLUSION_REASONS = [
  "public_api",
  "runtime_dependency",
  "runtime_asset",
  "package_metadata",
  "legal_notice",
  "documentation",
  "type_definition",
  "build_provenance",
] as const;
export type InclusionReason = (typeof INCLUSION_REASONS)[number];

export interface ArtifactInventoryEntry {
  pattern: string;
  reason: InclusionReason;
  required?: boolean;
  note?: string;
}

export interface ArtifactInventoryManifest {
  artifact: string;
  format: "npm-tgz" | "python-wheel" | "cargo-crate";
  standard?: string;
  entries: ArtifactInventoryEntry[];
}

export interface InventoryFileRecord {
  path: string;
  bytes: number;
  sha256: string;
  reason: InclusionReason;
  pattern: string;
}

export interface InventoryProblem {
  code:
    | "inventory.invalid_manifest"
    | "inventory.unreadable_archive"
    | "inventory.unexpected_file"
    | "inventory.missing_required";
  path?: string;
  pattern?: string;
  problem: string;
}

export interface ArtifactInventoryResult {
  passed: boolean;
  artifact: string | null;
  archive: string;
  archiveSha256: string | null;
  compressedBytes: number | null;
  unpackedBytes: number;
  files: InventoryFileRecord[];
  unexpected: string[];
  missing: string[];
  problems: InventoryProblem[];
}

const VALID_INCLUSION_REASONS = new Set<string>(INCLUSION_REASONS);
const VALID_MANIFEST_FORMATS = new Set<string>(["npm-tgz", "python-wheel", "cargo-crate"]);

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function globToRegExp(pattern: string): RegExp {
  let out = "^";
  for (let i = 0; i < pattern.length; i++) {
    const ch = pattern[i]!;
    if (ch === "*") {
      if (pattern[i + 1] === "*") {
        if (pattern[i + 2] === "/") {
          out += "(?:.*/)?";
          i += 2;
        } else {
          out += ".*";
          i += 1;
        }
      } else {
        out += "[^/]*";
      }
    } else if (ch === "?") {
      out += "[^/]";
    } else {
      out += ch.replace(/[.+^${}()|[\]\\]/g, "\\$&");
    }
  }
  return new RegExp(out + "$");
}

function parseInventoryManifest(raw: unknown): { manifest: ArtifactInventoryManifest | null; error: string | null } {
  if (!isRecord(raw)) return { manifest: null, error: "manifest must be a JSON object" };
  if (typeof raw.artifact !== "string" || raw.artifact.length === 0) {
    return { manifest: null, error: "manifest.artifact must be a non-empty string" };
  }
  if (typeof raw.format !== "string" || !VALID_MANIFEST_FORMATS.has(raw.format)) {
    return { manifest: null, error: `manifest.format must be one of: ${[...VALID_MANIFEST_FORMATS].join(", ")}` };
  }
  if (!Array.isArray(raw.entries) || raw.entries.length === 0) {
    return { manifest: null, error: "manifest.entries must be a non-empty array" };
  }
  const entries: ArtifactInventoryEntry[] = [];
  for (let i = 0; i < raw.entries.length; i++) {
    const e = raw.entries[i];
    if (!isRecord(e)) return { manifest: null, error: `manifest.entries[${i}] must be an object` };
    if (typeof e.pattern !== "string" || e.pattern.length === 0) {
      return { manifest: null, error: `manifest.entries[${i}].pattern must be a non-empty string` };
    }
    if (typeof e.reason !== "string" || !VALID_INCLUSION_REASONS.has(e.reason)) {
      return { manifest: null, error: `manifest.entries[${i}].reason must be one of: ${INCLUSION_REASONS.join(", ")}` };
    }
    if (e.required !== undefined && typeof e.required !== "boolean") {
      return { manifest: null, error: `manifest.entries[${i}].required must be a boolean` };
    }
    if (e.note !== undefined && typeof e.note !== "string") {
      return { manifest: null, error: `manifest.entries[${i}].note must be a string` };
    }
    entries.push({
      pattern: e.pattern,
      reason: e.reason as InclusionReason,
      ...(e.required === undefined ? {} : { required: e.required }),
      ...(e.note === undefined ? {} : { note: e.note }),
    });
  }
  return {
    manifest: {
      artifact: raw.artifact,
      format: raw.format as ArtifactInventoryManifest["format"],
      ...(typeof raw.standard === "string" ? { standard: raw.standard } : {}),
      entries,
    },
    error: null,
  };
}

/**
 * Unpack a `.tgz`, `.whl`, or `.crate` archive and verify every entry against an explicit
 * per-artifact file inventory manifest mapped to FlyingRobots Engineering Standard §2 inclusion
 * reasons. Fails closed on any unexpected file, missing required pattern, unreadable archive, or
 * invalid manifest.
 */
export function checkArtifactInventory(archivePath: string, manifestPath: string): ArtifactInventoryResult {
  const archive = resolve(archivePath);
  const manifestFile = resolve(manifestPath);
  const fail = (
    artifact: string | null,
    archiveSha256: string | null,
    compressedBytes: number | null,
    code: InventoryProblem["code"],
    problem: string,
  ): ArtifactInventoryResult => ({
    passed: false,
    artifact,
    archive,
    archiveSha256,
    compressedBytes,
    unpackedBytes: 0,
    files: [],
    unexpected: [],
    missing: [],
    problems: [{ code, problem }],
  });

  if (!existsSync(manifestFile)) {
    return fail(null, null, null, "inventory.invalid_manifest", `inventory manifest not found: ${manifestFile}`);
  }
  const rawManifest = parse(readFileSync(manifestFile, "utf8"));
  const { manifest, error: manifestError } = parseInventoryManifest(rawManifest);
  if (!manifest) {
    return fail(null, null, null, "inventory.invalid_manifest", manifestError ?? "invalid inventory manifest");
  }

  if (!existsSync(archive)) {
    return fail(manifest.artifact, null, null, "inventory.unreadable_archive", `archive not found: ${archive}`);
  }
  const archiveBytes = readFileSync(archive);
  const archiveSha256 = digest("sha256", archiveBytes);
  const compressedBytes = archiveBytes.length;

  const scratch = mkdtempSync(join(tmpdir(), "parley-inventory-"));
  try {
    let root: string;
    if (archive.endsWith(".whl") || manifest.format === "python-wheel") {
      const unpacked = spawnSync("python3", ["-I", "-m", "zipfile", "-e", archive, scratch], { encoding: "utf8" });
      if (unpacked.status !== 0) {
        return fail(manifest.artifact, archiveSha256, compressedBytes, "inventory.unreadable_archive", `could not unpack wheel ${basename(archive)}: ${(unpacked.stderr || "").trim()}`);
      }
      root = scratch;
    } else if (archive.endsWith(".tgz") || archive.endsWith(".crate")) {
      const unpacked = spawnSync("tar", ["-xzf", archive, "-C", scratch], { encoding: "utf8" });
      if (unpacked.status !== 0) {
        return fail(manifest.artifact, archiveSha256, compressedBytes, "inventory.unreadable_archive", `could not unpack archive ${basename(archive)}: ${(unpacked.stderr || "").trim()}`);
      }
      if (archive.endsWith(".tgz")) {
        if (!existsSync(join(scratch, "package"))) {
          return fail(manifest.artifact, archiveSha256, compressedBytes, "inventory.unreadable_archive", `npm tarball ${basename(archive)} has no top-level package/ directory`);
        }
        root = join(scratch, "package");
      } else {
        const tops = readdirSync(scratch).filter((d) => statSync(join(scratch, d)).isDirectory());
        if (tops.length !== 1) {
          return fail(manifest.artifact, archiveSha256, compressedBytes, "inventory.unreadable_archive", `crate archive ${basename(archive)} must contain exactly one top-level directory, found ${tops.length}`);
        }
        root = join(scratch, tops[0]!);
      }
    } else {
      return fail(manifest.artifact, archiveSha256, compressedBytes, "inventory.unreadable_archive", `unsupported archive format: ${basename(archive)} (expected .tgz, .whl, or .crate)`);
    }

    const compiled = manifest.entries.map((entry) => ({ entry, re: globToRegExp(entry.pattern) }));
    const matchedPatterns = new Set<string>();
    const files: InventoryFileRecord[] = [];
    const unexpected: string[] = [];
    const problems: InventoryProblem[] = [];
    let unpackedBytes = 0;

    for (const rel of filesUnder(root)) {
      const normalized = rel.replace(/\\/g, "/");
      const fileBytes = readFileSync(join(root, rel));
      unpackedBytes += fileBytes.length;
      const match = compiled.find(({ re }) => re.test(normalized));
      if (!match) {
        unexpected.push(normalized);
        problems.push({
          code: "inventory.unexpected_file",
          path: normalized,
          problem: `unexpected packed file not listed in ${manifest.artifact} inventory: ${normalized}`,
        });
      } else {
        matchedPatterns.add(match.entry.pattern);
        files.push({
          path: normalized,
          bytes: fileBytes.length,
          sha256: digest("sha256", fileBytes),
          reason: match.entry.reason,
          pattern: match.entry.pattern,
        });
      }
    }

    const missing: string[] = [];
    for (const { entry, re } of compiled) {
      if (!entry.required) continue;
      if (!matchedPatterns.has(entry.pattern) && !files.some((f) => re.test(f.path))) {
        missing.push(entry.pattern);
        problems.push({
          code: "inventory.missing_required",
          pattern: entry.pattern,
          problem: `required packed file missing from ${basename(archive)}: ${entry.pattern}`,
        });
      }
    }

    return {
      passed: problems.length === 0,
      artifact: manifest.artifact,
      archive,
      archiveSha256,
      compressedBytes,
      unpackedBytes,
      files,
      unexpected,
      missing,
      problems,
    };
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}

export const FINDING_STATES = [
  "open",
  "disposition_proposed",
  "scope_reduction_approved",
  "verified_closed",
  "scope_reduction_verified",
] as const;
export type FindingState = (typeof FINDING_STATES)[number];

export interface EvidenceCell {
  id: string;
  result: "pass" | "fail" | "skip" | string;
}

export interface EvidenceCommand {
  command: string;
  exitStatus: number;
}

export interface EvidenceFinding {
  id: string;
  state: FindingState;
  approved?: boolean;
  approvedBy?: string;
  verified?: boolean;
  verifiedBy?: string;
  verifiedCommit?: string;
  verifiedAt?: string;
  evidence?: string;
  summary?: string;
}

export interface ReleaseEvidenceReport {
  commit: string;
  artifacts: Record<string, string>;
  cells: EvidenceCell[];
  commands: EvidenceCommand[];
  findings: EvidenceFinding[];
}

export interface EvidenceProblem {
  code:
    | "evidence.missing"
    | "evidence.invalid"
    | "evidence.commit_mismatch"
    | "evidence.artifact_digest_mismatch"
    | "evidence.missing_cell"
    | "evidence.missing_commands"
    | "evidence.unverified_finding";
  subject?: string;
  problem: string;
}

export interface ReleaseEvidenceResult {
  passed: boolean;
  reportPath: string;
  commit: string | null;
  checkedArtifacts: number;
  checkedCells: number;
  checkedCommands: number;
  checkedFindings: number;
  problems: EvidenceProblem[];
}

const VALID_FINDING_STATES = new Set<string>(FINDING_STATES);
const HEX_64 = /^[0-9a-f]{64}$/;
const nonEmptyString = (v: unknown): v is string => typeof v === "string" && v.trim().length > 0;

/**
 * Verify a release evidence report against a candidate commit, expected artifact SHA-256 digests,
 * applicable matrix cells, and material review finding states (RFC 0001 / decision P3).
 * Only `verified_closed` (verified) and `scope_reduction_verified` (approved and verified) pass.
 */
export function checkReleaseEvidenceReport(options: {
  reportPath: string;
  expectedCommit: string;
  expectedArtifacts: Record<string, string>;
  applicableCells: readonly string[];
}): ReleaseEvidenceResult {
  const reportPath = resolve(options.reportPath);
  const fail = (code: EvidenceProblem["code"], problem: string, subject?: string): ReleaseEvidenceResult => ({
    passed: false,
    reportPath,
    commit: null,
    checkedArtifacts: 0,
    checkedCells: 0,
    checkedCommands: 0,
    checkedFindings: 0,
    problems: [{ code, ...(subject === undefined ? {} : { subject }), problem }],
  });

  if (!existsSync(reportPath)) {
    return fail("evidence.missing", `release evidence report not found: ${reportPath}`);
  }
  const raw = parse(readFileSync(reportPath, "utf8"));
  if (!isRecord(raw)) {
    return fail("evidence.invalid", `release evidence report is not a valid JSON object: ${reportPath}`);
  }
  if (typeof raw.commit !== "string" || raw.commit.length === 0) {
    return fail("evidence.invalid", "evidence report must declare a non-empty string `commit`");
  }
  if (!isRecord(raw.artifacts)) {
    return fail("evidence.invalid", "evidence report must declare an `artifacts` map of name -> sha256");
  }
  if (!Array.isArray(raw.cells)) {
    return fail("evidence.invalid", "evidence report must declare a `cells` array");
  }
  if (!Array.isArray(raw.findings)) {
    return fail("evidence.invalid", "evidence report must declare a `findings` array");
  }

  const problems: EvidenceProblem[] = [];

  // 1. Commit binding
  if (raw.commit !== options.expectedCommit) {
    problems.push({
      code: "evidence.commit_mismatch",
      subject: raw.commit,
      problem: `evidence report is bound to commit ${raw.commit}, expected ${options.expectedCommit}`,
    });
  }

  // 2. Artifact digest bindings
  const expectedEntries = Object.entries(options.expectedArtifacts);
  for (const [name, expectedSha] of expectedEntries) {
    const actualSha = raw.artifacts[name];
    if (typeof actualSha !== "string" || !HEX_64.test(actualSha) || actualSha !== expectedSha) {
      problems.push({
        code: "evidence.artifact_digest_mismatch",
        subject: name,
        problem: typeof actualSha === "string"
          ? `artifact ${name} digest in evidence report (${actualSha}) does not match expected (${expectedSha})`
          : `artifact ${name} is missing from evidence report artifacts`,
      });
    }
  }

  // 3. Applicable matrix cells
  const cellMap = new Map<string, string>();
  for (let i = 0; i < raw.cells.length; i++) {
    const c = raw.cells[i];
    if (!isRecord(c) || typeof c.id !== "string" || typeof c.result !== "string") {
      problems.push({
        code: "evidence.invalid",
        subject: `cells[${i}]`,
        problem: `evidence report cells[${i}] must have string id and result`,
      });
      continue;
    }
    if (cellMap.has(c.id)) {
      problems.push({
        code: "evidence.invalid",
        subject: c.id,
        problem: `duplicate cell id ${JSON.stringify(c.id)} in evidence report`,
      });
      continue;
    }
    cellMap.set(c.id, c.result);
  }
  for (const cellId of options.applicableCells) {
    const res = cellMap.get(cellId);
    if (res === undefined) {
      problems.push({
        code: "evidence.missing_cell",
        subject: cellId,
        problem: `applicable cell ${cellId} is missing from evidence report`,
      });
    } else if (res !== "pass") {
      problems.push({
        code: "evidence.missing_cell",
        subject: cellId,
        problem: `applicable cell ${cellId} did not pass (result: ${res})`,
      });
    }
  }

  // 4. Recorded gate-command exit statuses
  let checkedCommands = 0;
  if (!Array.isArray(raw.commands) || raw.commands.length === 0) {
    problems.push({
      code: "evidence.missing_commands",
      problem: "evidence report must declare a non-empty `commands` array with recorded exitStatus",
    });
  } else {
    checkedCommands = raw.commands.length;
    for (let i = 0; i < raw.commands.length; i++) {
      const cmd = raw.commands[i];
      if (!isRecord(cmd) || !nonEmptyString(cmd.command) || typeof cmd.exitStatus !== "number" || !Number.isInteger(cmd.exitStatus)) {
        problems.push({
          code: "evidence.invalid",
          subject: `commands[${i}]`,
          problem: `evidence report commands[${i}] must have non-empty string command and integer exitStatus`,
        });
        continue;
      }
      if (cmd.exitStatus !== 0) {
        problems.push({
          code: "evidence.missing_commands",
          subject: cmd.command,
          problem: `recorded gate command ${JSON.stringify(cmd.command)} exited with non-zero status ${cmd.exitStatus}`,
        });
      }
    }
  }

  // 5. Material findings (P3)
  for (let i = 0; i < raw.findings.length; i++) {
    const f = raw.findings[i];
    if (!isRecord(f) || typeof f.id !== "string" || typeof f.state !== "string") {
      problems.push({
        code: "evidence.invalid",
        subject: `findings[${i}]`,
        problem: `evidence report findings[${i}] must have string id and state`,
      });
      continue;
    }
    if (!VALID_FINDING_STATES.has(f.state)) {
      problems.push({
        code: "evidence.unverified_finding",
        subject: f.id,
        problem: `finding ${f.id} has unknown state ${JSON.stringify(f.state)}`,
      });
      continue;
    }
    const state = f.state as FindingState;
    switch (state) {
      case "open":
      case "disposition_proposed":
      case "scope_reduction_approved":
        problems.push({
          code: "evidence.unverified_finding",
          subject: f.id,
          problem: `finding ${f.id} is in blocking state ${state}`,
        });
        break;
      case "verified_closed": {
        const missing: string[] = [];
        if (f.verified !== true) missing.push("verified: true");
        if (!nonEmptyString(f.verifiedBy)) missing.push("verifiedBy");
        if (!nonEmptyString(f.evidence)) missing.push("evidence");
        if (!nonEmptyString(f.verifiedCommit) && !nonEmptyString(f.verifiedAt)) {
          missing.push("verifiedCommit or verifiedAt");
        }
        if (missing.length > 0) {
          problems.push({
            code: "evidence.unverified_finding",
            subject: f.id,
            problem: `finding ${f.id} is marked verified_closed without ${missing.join(", ")}`,
          });
        }
        break;
      }
      case "scope_reduction_verified": {
        const missing: string[] = [];
        if (f.approved !== true) missing.push("approved: true");
        if (f.verified !== true) missing.push("verified: true");
        if (!nonEmptyString(f.approvedBy)) missing.push("approvedBy");
        if (!nonEmptyString(f.verifiedBy)) missing.push("verifiedBy");
        if (!nonEmptyString(f.evidence)) missing.push("evidence");
        if (missing.length > 0) {
          problems.push({
            code: "evidence.unverified_finding",
            subject: f.id,
            problem: `finding ${f.id} is marked scope_reduction_verified without ${missing.join(", ")}`,
          });
        }
        break;
      }
      default: {
        const exhaustive: never = state;
        throw new Error(`unhandled finding state: ${String(exhaustive)}`);
      }
    }
  }

  return {
    passed: problems.length === 0,
    reportPath,
    commit: raw.commit,
    checkedArtifacts: expectedEntries.length,
    checkedCells: options.applicableCells.length,
    checkedCommands,
    checkedFindings: raw.findings.length,
    problems,
  };
}

if (import.meta.main) {
  const argv = process.argv.slice(2);
  const subcommand = argv[0] === "--" ? argv.slice(1) : argv;
  // This subcommand verifies only the identity of a migrated distribution. The publication gate
  // below also checks the release/tag, schema ledger, manifest, package contents and consumers.
  if (subcommand[0] === "verify-core") {
    const [, archive, ...extra] = subcommand;
    const stamp = { id: "parley-vous.tooling.core_artifact", version: "1.0.0" };
    if (!archive || extra.length > 0) {
      console.error(JSON.stringify({ event: "error", code: "release_gate.usage", problem: "usage: release-gate verify-core <packed-file>", _schema: stamp }));
      process.exit(2);
    }
    try {
      checkCoreArchive(process.cwd(), resolve(archive));
      console.log(JSON.stringify({ event: "core.checked", file: basename(archive), _schema: stamp }));
      process.exit(0);
    } catch (error) {
      console.log(JSON.stringify({ event: "error", code: "gate.artifact_mismatch", problem: error instanceof Error ? error.message : String(error), _schema: stamp }));
      process.exit(1);
    }
  }
  if (subcommand[0] === "check-lockstep") {
    let repo = ".", expectedVersion: string | undefined, requirePublishable = false;
    const proseLock = subcommand.includes("--human") || subcommand.includes("--humanize");
    for (let i = 1; i < subcommand.length; i++) {
      const a = subcommand[i] ?? "";
      if (a === "--human" || a === "--humanize") continue;
      else if (a === "--require-publishable") requirePublishable = true;
      else if (a === "--repo" && subcommand[i + 1] !== undefined) repo = subcommand[++i]!;
      else if (a === "--version" && subcommand[i + 1] !== undefined) expectedVersion = subcommand[++i]!;
      else {
        console.error(JSON.stringify({ event: "error", code: "release_gate.usage", problem: `unrecognised argument ${JSON.stringify(a)}; usage: ${USAGE}`, _schema: GATE_SCHEMA }));
        process.exit(2);
      }
    }
    const res = checkLockstep(resolve(repo), {
      ...(expectedVersion === undefined ? {} : { expectedVersion }),
      requirePublishable,
    });
    if (proseLock) {
      console.log(`${res.passed ? "PASS" : "FAIL"}  lockstep (${res.version ?? "unaligned"}) across ${res.surfaces.length} surfaces`);
      for (const p of res.problems) console.log(`  - [${p.code}] ${p.surface}: ${p.problem}`);
    } else {
      console.log(JSON.stringify({ event: "lockstep.result", ...res, _schema: GATE_SCHEMA }));
    }
    process.exit(res.passed ? 0 : 1);
  }
  if (subcommand[0] === "check-inventory") {
    let archive: string | undefined, manifest: string | undefined;
    const proseInv = subcommand.includes("--human") || subcommand.includes("--humanize");
    for (let i = 1; i < subcommand.length; i++) {
      const a = subcommand[i] ?? "";
      if (a === "--human" || a === "--humanize") continue;
      else if (a === "--manifest" && subcommand[i + 1] !== undefined) manifest = subcommand[++i]!;
      else if (a.startsWith("-")) {
        console.error(JSON.stringify({ event: "error", code: "release_gate.usage", problem: `unrecognised argument ${JSON.stringify(a)}; usage: ${USAGE}`, _schema: GATE_SCHEMA }));
        process.exit(2);
      } else if (archive === undefined) {
        archive = a;
      } else {
        console.error(JSON.stringify({ event: "error", code: "release_gate.usage", problem: `unexpected argument ${JSON.stringify(a)}; usage: ${USAGE}`, _schema: GATE_SCHEMA }));
        process.exit(2);
      }
    }
    if (!archive || !manifest) {
      console.error(JSON.stringify({ event: "error", code: "release_gate.usage", problem: "usage: release-gate check-inventory <archive> --manifest <file> [--human]", _schema: GATE_SCHEMA }));
      process.exit(2);
    }
    const res = checkArtifactInventory(archive, manifest);
    if (proseInv) {
      console.log(`${res.passed ? "PASS" : "FAIL"}  inventory ${res.artifact ?? "?"} (${res.files.length} files, ${res.compressedBytes ?? 0} compressed / ${res.unpackedBytes} unpacked bytes)`);
      for (const p of res.problems) console.log(`  - [${p.code}] ${p.problem}`);
    } else {
      console.log(JSON.stringify({ event: "inventory.result", ...res, _schema: GATE_SCHEMA }));
    }
    process.exit(res.passed ? 0 : 1);
  }
  if (subcommand[0] === "check-evidence") {
    let reportPath: string | undefined, expectedCommit: string | undefined;
    const expectedArtifacts: Record<string, string> = {};
    const applicableCells: string[] = [];
    const proseEv = subcommand.includes("--human") || subcommand.includes("--humanize");
    for (let i = 1; i < subcommand.length; i++) {
      const a = subcommand[i] ?? "";
      if (a === "--human" || a === "--humanize") continue;
      else if (a === "--report" && subcommand[i + 1] !== undefined) reportPath = subcommand[++i]!;
      else if (a === "--commit" && subcommand[i + 1] !== undefined) expectedCommit = subcommand[++i]!;
      else if (a === "--artifact" && subcommand[i + 1] !== undefined) {
        const pair = subcommand[++i]!;
        const eq = pair.indexOf("=");
        if (eq <= 0 || eq === pair.length - 1) {
          console.error(JSON.stringify({ event: "error", code: "release_gate.usage", problem: `--artifact expects NAME=SHA256, got ${JSON.stringify(pair)}`, _schema: GATE_SCHEMA }));
          process.exit(2);
        }
        expectedArtifacts[pair.slice(0, eq)] = pair.slice(eq + 1);
      } else if (a === "--cell" && subcommand[i + 1] !== undefined) {
        applicableCells.push(subcommand[++i]!);
      } else {
        console.error(JSON.stringify({ event: "error", code: "release_gate.usage", problem: `unrecognised argument ${JSON.stringify(a)}; usage: ${USAGE}`, _schema: GATE_SCHEMA }));
        process.exit(2);
      }
    }
    if (!reportPath || !expectedCommit) {
      console.error(JSON.stringify({ event: "error", code: "release_gate.usage", problem: "usage: release-gate check-evidence --report <file> --commit <sha> [--artifact NAME=SHA256 ...] [--cell CELL ...] [--human]", _schema: GATE_SCHEMA }));
      process.exit(2);
    }
    const res = checkReleaseEvidenceReport({ reportPath, expectedCommit, expectedArtifacts, applicableCells });
    if (proseEv) {
      console.log(`${res.passed ? "PASS" : "FAIL"}  evidence ${res.reportPath} (${res.checkedArtifacts} artifacts, ${res.checkedCells} cells, ${res.checkedCommands} commands, ${res.checkedFindings} findings)`);
      for (const p of res.problems) console.log(`  - [${p.code}] ${p.problem}`);
    } else {
      console.log(JSON.stringify({ event: "evidence.result", ...res, _schema: GATE_SCHEMA }));
    }
    process.exit(res.passed ? 0 : 1);
  }
  let prose = argv.includes("--human") || argv.includes("--humanize");
  const write = (l: GateLine, s: NodeJS.WriteStream) => s.write((prose ? humanGate(l) : JSON.stringify(stampGate(l))) + "\n");
  try {
    const parsed = parseArgs(argv);
    prose = parsed.prose;
    if (!parsed.options) { write(help(resolve(parsed.repo)), process.stdout); process.exit(0); }
    const gate = runGate(parsed.options);
    for (const l of gate.lines) write(l, process.stdout);
    process.exit(gate.passed ? 0 : 1);
  } catch (e) {
    write({ event: "error", code: e instanceof GateError ? e.code : "release_gate.crashed", problem: (e as Error).message }, process.stderr);
    process.exit(2);
  }
}
