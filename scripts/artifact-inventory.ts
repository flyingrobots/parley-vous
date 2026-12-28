// Packed artifact file inventory verification (flyingrobots/parley-vous#683).
// Every file inside a distributable archive (npm tarball, Python wheel, or Rust crate) must be
// accounted for by an explicit entry mapping its path to one of the eight FlyingRobots Engineering
// Standard §2 inclusion reasons. Broad directory catch-alls are rejected in favor of explicit
// paths and declared platform-matrix / dist-info patterns.

import { readFileSync } from "node:fs";

export const INCLUSION_REASONS = [
  "manifest",
  "entrypoint",
  "runtime-module",
  "wasm-core",
  "native-binary",
  "type-declaration",
  "legal",
  "documentation",
] as const;

export type InclusionReason = (typeof INCLUSION_REASONS)[number];

const INCLUSION_REASON_SET: ReadonlySet<string> = new Set(INCLUSION_REASONS);

export function isInclusionReason(value: unknown): value is InclusionReason {
  return typeof value === "string" && INCLUSION_REASON_SET.has(value);
}

export interface InventoryPattern {
  readonly glob: string;
  readonly reason: InclusionReason;
}

export interface InventoryManifest {
  readonly artifact: string;
  readonly kind: "npm" | "wheel" | "crate";
  readonly exact: Readonly<Record<string, InclusionReason>>;
  readonly patterns: readonly InventoryPattern[];
  readonly required: readonly string[];
}

export interface PackedFileMetric {
  readonly path: string;
  readonly sha256: string;
  readonly bytes: number;
}

export interface InventoryEntry {
  readonly path: string;
  readonly sha256: string;
  readonly bytes: number;
  readonly reason: InclusionReason;
}

export interface InventoryResult {
  readonly artifact: string;
  readonly kind: "npm" | "wheel" | "crate";
  readonly passed: boolean;
  readonly entries: readonly InventoryEntry[];
  readonly unexpected: readonly string[];
  readonly missing: readonly string[];
  readonly unpacked_bytes: number;
}

export interface DependencyFootprint {
  readonly count: number;
  readonly dependencies: readonly { readonly name: string; readonly spec: string }[];
}

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

export function validateInventoryManifest(raw: unknown, source: string): InventoryManifest {
  if (!isPlainObject(raw)) throw new Error(`${source}: inventory manifest must be a JSON object`);
  const { artifact, kind, exact, patterns, required } = raw;
  if (typeof artifact !== "string" || artifact.length === 0) {
    throw new Error(`${source}: artifact must be a non-empty string`);
  }
  if (kind !== "npm" && kind !== "wheel" && kind !== "crate") {
    throw new Error(`${source}: kind must be "npm", "wheel", or "crate"`);
  }
  if (!isPlainObject(exact)) throw new Error(`${source}: exact must be an object mapping path to §2 reason`);
  const validatedExact: Record<string, InclusionReason> = {};
  for (const [path, reason] of Object.entries(exact)) {
    if (path.length === 0) throw new Error(`${source}: exact contains an empty path`);
    if (!isInclusionReason(reason)) {
      throw new Error(`${source}: exact[${JSON.stringify(path)}] has invalid §2 inclusion reason ${JSON.stringify(reason)}`);
    }
    validatedExact[path] = reason;
  }
  const validatedPatterns: InventoryPattern[] = [];
  if (patterns !== undefined) {
    if (!Array.isArray(patterns)) throw new Error(`${source}: patterns must be an array`);
    for (let i = 0; i < patterns.length; i++) {
      const item: unknown = patterns[i];
      if (!isPlainObject(item) || typeof item.glob !== "string" || item.glob.length === 0 || !isInclusionReason(item.reason)) {
        throw new Error(`${source}: patterns[${i}] must have non-empty glob and valid §2 inclusion reason`);
      }
      validatedPatterns.push({ glob: item.glob, reason: item.reason });
    }
  }
  const validatedRequired: string[] = [];
  if (required !== undefined) {
    if (!Array.isArray(required) || !required.every((r): r is string => typeof r === "string" && r.length > 0)) {
      throw new Error(`${source}: required must be an array of non-empty path strings`);
    }
    validatedRequired.push(...required);
  }
  return {
    artifact,
    kind,
    exact: validatedExact,
    patterns: validatedPatterns,
    required: validatedRequired,
  };
}

export function loadInventoryManifest(path: string): InventoryManifest {
  let raw: unknown;
  try {
    raw = JSON.parse(readFileSync(path, "utf8"));
  } catch (error) {
    throw new Error(`cannot read inventory manifest ${path}: ${error instanceof Error ? error.message : String(error)}`);
  }
  return validateInventoryManifest(raw, path);
}

/** Convert a simple glob (`*` = non-slash, `**` = any, `?` = single non-slash) to an anchored RegExp. */
export function globToRegExp(glob: string): RegExp {
  let source = "^";
  for (let i = 0; i < glob.length; i++) {
    const ch = glob[i]!;
    if (ch === "*") {
      if (glob[i + 1] === "*") {
        source += ".*";
        i++;
      } else {
        source += "[^/]*";
      }
    } else if (ch === "?") {
      source += "[^/]";
    } else if (/[.+^${}()|[\]\\]/.test(ch)) {
      source += `\\${ch}`;
    } else {
      source += ch;
    }
  }
  source += "$";
  return new RegExp(source);
}

/** Verify every packed file against an explicit inventory manifest and required-file list. */
export function verifyArtifactInventory(
  manifest: InventoryManifest,
  files: readonly PackedFileMetric[],
): InventoryResult {
  const compiled = manifest.patterns.map((p) => ({ regex: globToRegExp(p.glob), reason: p.reason }));
  const present = new Set<string>();
  const entries: InventoryEntry[] = [];
  const unexpected: string[] = [];
  let unpackedBytes = 0;

  for (const file of [...files].sort((a, b) => a.path.localeCompare(b.path))) {
    present.add(file.path);
    unpackedBytes += file.bytes;
    let reason: InclusionReason | undefined = Object.prototype.hasOwnProperty.call(manifest.exact, file.path)
      ? manifest.exact[file.path]
      : undefined;
    if (reason === undefined) {
      for (const pat of compiled) {
        if (pat.regex.test(file.path)) {
          reason = pat.reason;
          break;
        }
      }
    }
    if (reason === undefined) {
      unexpected.push(file.path);
    } else {
      entries.push({ path: file.path, sha256: file.sha256, bytes: file.bytes, reason });
    }
  }

  const missing = manifest.required.filter((req) => !present.has(req)).sort((a, b) => a.localeCompare(b));
  return {
    artifact: manifest.artifact,
    kind: manifest.kind,
    passed: unexpected.length === 0 && missing.length === 0,
    entries,
    unexpected,
    missing,
    unpacked_bytes: unpackedBytes,
  };
}

/** Compute the declared runtime dependency footprint from a package manifest. */
export function dependencyFootprintOf(
  kind: "npm" | "py" | "wheel",
  packageManifest: { dependencies?: Readonly<Record<string, unknown>> },
  pyproject?: { project?: { dependencies?: unknown } },
): DependencyFootprint {
  if (kind === "npm") {
    const deps = Object.entries(packageManifest.dependencies ?? {})
      .map(([name, spec]) => ({ name, spec: String(spec) }))
      .sort((a, b) => a.name.localeCompare(b.name));
    return { count: deps.length, dependencies: deps };
  }
  if (kind === "wheel" && Array.isArray(pyproject?.project?.dependencies)) {
    const deps = pyproject.project.dependencies
      .filter((d): d is string => typeof d === "string" && d.length > 0)
      .map((spec) => {
        const name = spec.split(/[\s<>=!~;\[@]/, 1)[0] ?? spec;
        return { name, spec };
      })
      .sort((a, b) => a.name.localeCompare(b.name));
    return { count: deps.length, dependencies: deps };
  }
  return { count: 0, dependencies: [] };
}
