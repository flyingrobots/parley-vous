#!/usr/bin/env bun
/**
 * Computes PR blast-radius job flags for `.github/workflows/checks.yml`.
 *
 * Fail-safe policy:
 * - On `push` (e.g. `main`), missing base/diff, git failure, workflow changes,
 *   root manifest/lockfile changes, or any unknown path: enable ALL flags.
 * - When `git-footprint` is available on PATH, invoke it with `--no-fetch` and
 *   union any reported file paths with `git diff --name-only` so footprint can
 *   only confirm or widen the blast radius, never silently drop a changed file.
 * - Falls back cleanly to `git diff --name-only` when `git-footprint` is absent
 *   or fails.
 */

import { appendFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

export interface BlastRadius {
  rust: boolean;
  wasm: boolean;
  ts: boolean;
  python: boolean;
  spec_gen: boolean;
  native_dir: boolean;
  installed_integration: boolean;
  oldest_bun: boolean;
}

export const ALL_TRUE: Readonly<BlastRadius> = Object.freeze({
  rust: true,
  wasm: true,
  ts: true,
  python: true,
  spec_gen: true,
  native_dir: true,
  installed_integration: true,
  oldest_bun: true,
});

export const ALL_FALSE: Readonly<BlastRadius> = Object.freeze({
  rust: false,
  wasm: false,
  ts: false,
  python: false,
  spec_gen: false,
  native_dir: false,
  installed_integration: false,
  oldest_bun: false,
});

export interface BlastRadiusResult {
  flags: BlastRadius;
  source: "all-true-event" | "all-true-missing-range" | "all-true-empty-diff" | "all-true-git-error" | "footprint+git" | "git-diff";
  reason: string;
  files: string[];
}

const ROOT_FAIL_SAFE_FILES = new Set([
  "Cargo.toml",
  "Cargo.lock",
  "rust-toolchain.toml",
  "clippy.toml",
  "package.json",
  "bun.lock",
  "bunfig.toml",
  "tsconfig.json",
]);

function normalizePath(raw: string): string {
  return raw.trim().replaceAll("\\", "/").replace(/^\.\//, "");
}

const NON_CORE_TOOLING_SCRIPTS = new Set([
  "scripts/changelog-heading.ts",
  "scripts/check-examples.schema.json",
  "scripts/check-examples.test.ts",
  "scripts/check-examples.ts",
  "scripts/check-host-context-production.sh",
  "scripts/ci-blast-radius.test.ts",
  "scripts/ci-blast-radius.ts",
  "scripts/clean-consumer.schema.json",
  "scripts/clean-consumer.ts",
  "scripts/conformance.schema.json",
  "scripts/conformance.test.ts",
  "scripts/conformance.ts",
  "scripts/doctor-oracle.test.ts",
  "scripts/doctor-oracle.ts",
  "scripts/doctor.schema.json",
  "scripts/doctor.test.ts",
  "scripts/doctor.ts",
  "scripts/hello-rust.test.ts",
  "scripts/hello-typescript.test.ts",
  "scripts/identity-vectors.test.ts",
  "scripts/ignore-vectors.test.ts",
  "scripts/ignore-vectors.ts",
  "scripts/json-value.test.ts",
  "scripts/json-value.ts",
  "scripts/line-vectors.test.ts",
  "scripts/og-51-host-context.test.ts",
  "scripts/og-58.test.ts",
  "scripts/package-responsibility.test.ts",
  "scripts/package-responsibility.ts",
  "scripts/provenance-members.test.ts",
  "scripts/receipt-outputs.test.ts",
  "scripts/receipt-retention.test.ts",
  "scripts/related-work-observer-geometry.test.ts",
  "scripts/release-check.schema.json",
  "scripts/release-check.test.ts",
  "scripts/release-check.ts",
  "scripts/release-fixtures.ts",
  "scripts/release-gate.schema.json",
  "scripts/release-gate.test.ts",
  "scripts/release-gate.ts",
  "scripts/release-report.schema.json",
  "scripts/release.test.ts",
  "scripts/runner-schemas.test.ts",
  "scripts/schemas.test.ts",
  "scripts/shape-table.test.ts",
  "scripts/shape-table.ts",
  "scripts/spec-rfc0001.test.ts",
  "scripts/test-timeout.test.ts",
  "scripts/test-timeout.ts",
  "scripts/test-tmpdir.test.ts",
  "scripts/test-tmpdir.ts",
  "scripts/writer-fixtures.test.ts",
]);

function mergeFlags(target: BlastRadius, add: Partial<BlastRadius>): void {
  if (add.rust) target.rust = true;
  if (add.wasm) target.wasm = true;
  if (add.ts) target.ts = true;
  if (add.python) target.python = true;
  if (add.spec_gen) target.spec_gen = true;
  if (add.native_dir) target.native_dir = true;
  if (add.installed_integration) target.installed_integration = true;
  if (add.oldest_bun) target.oldest_bun = true;
}

function isExecutableDocContract(file: string): boolean {
  return (
    file === "docs/ARCHITECTURE.md" ||
    file.startsWith("docs/rfc/") ||
    (file.startsWith("spec/") && file.endsWith(".md"))
  );
}

function isDocFile(file: string): boolean {
  return (
    file.endsWith(".md") ||
    file.startsWith("docs/") ||
    file === "LICENSE" ||
    file === "NOTICE" ||
    file === "CHANGELOG.md" ||
    file === "GLOSSARY.md" ||
    file === "README.md" ||
    file === "RELEASE.md"
  );
}

/**
 * Classifies a single repository-relative path into its required job flags.
 * Returns `null` when the path is unknown or forces a full fail-safe run.
 */
export function classifyFile(rawPath: string): Partial<BlastRadius> | null {
  const file = normalizePath(rawPath);
  if (file.length === 0) return {};

  // Workflow / CI config and root manifests always run everything.
  if (file.startsWith(".github/") || ROOT_FAIL_SAFE_FILES.has(file)) {
    return null;
  }

  // WIT interface is shared across every language and host boundary.
  if (file.startsWith("wit/")) {
    return null;
  }

  // Spec, schemas, and generated outputs drive schema generation plus every adapter.
  if (file.startsWith("spec/") || file.startsWith("schemas/") || file.startsWith("generated/")) {
    return { ...ALL_TRUE };
  }

  // Generator crate affects generated schemas and all downstream consumers.
  if (file.startsWith("crates/wesley-parley-vous/")) {
    return { ...ALL_TRUE };
  }

  // Other Rust crates.
  if (file.startsWith("crates/parley-vous-wasm/")) {
    return { rust: true, wasm: true, ts: true, python: true, native_dir: true, installed_integration: true, oldest_bun: true };
  }
  if (file.startsWith("crates/parley-vous-node/")) {
    return { rust: true, wasm: true, ts: true, native_dir: true, installed_integration: true, oldest_bun: true };
  }
  if (file.startsWith("crates/parley-vous-core/") || file.startsWith("crates/parley-vous/")) {
    return { rust: true, wasm: true, ts: true, python: true, native_dir: true, installed_integration: true, oldest_bun: true };
  }

  // TypeScript and Python packages.
  if (file.startsWith("packages/parley-vous/")) {
    return { ts: true, wasm: true, native_dir: true, installed_integration: true, oldest_bun: true };
  }
  if (file.startsWith("packages/parley-emit-py/")) {
    return { python: true, ts: true, wasm: true, native_dir: true, installed_integration: true, oldest_bun: true };
  }

  // Shared fixtures, conformance vectors, examples, and runner.
  if (
    file.startsWith("shared/") ||
    file.startsWith("conformance/") ||
    file.startsWith("examples/") ||
    file.startsWith("runner/")
  ) {
    return { rust: true, wasm: true, ts: true, python: true, native_dir: true, installed_integration: true, oldest_bun: true };
  }

  // Specific scripts.
  if (
    file === "scripts/check-installed-integration.py" ||
    file === "scripts/check-py-packages.py"
  ) {
    return { installed_integration: true, wasm: true, python: true, native_dir: true };
  }
  if (
    file === "scripts/check-rust-packages.py" ||
    file === "scripts/check-rust-adapter.py" ||
    file === "scripts/check-native-identity.py" ||
    file === "scripts/sync-native-identity.py"
  ) {
    return { installed_integration: true, rust: true, wasm: true, native_dir: true };
  }
  if (
    file === "scripts/build-native-filesystem.mjs" ||
    /^scripts\/check-native-.*\.mjs$/.test(file) ||
    /^scripts\/check-installed-.*\.mjs$/.test(file)
  ) {
    return { native_dir: true, ts: true, wasm: true, installed_integration: true, oldest_bun: true };
  }
  if (
    /^scripts\/generate.*\.ts$/.test(file) ||
    /^scripts\/generate.*\.json$/.test(file) ||
    file === "scripts/bridge-sdl.test.ts" ||
    file === "scripts/message-sdl.test.ts"
  ) {
    return { spec_gen: true, ts: true, wasm: true, native_dir: true };
  }
  if (file === "scripts/build-py-wheel.ts" || file === "scripts/py-readme-links.test.ts") {
    return { python: true, ts: true, wasm: true, native_dir: true, installed_integration: true };
  }
  if (NON_CORE_TOOLING_SCRIPTS.has(file)) {
    return { ts: true, wasm: true, native_dir: true };
  }
  // Unknown scripts (including packing/artifact scripts such as pack-core.ts) fail safe.
  if (file.startsWith("scripts/")) {
    return null;
  }

  // Executable documentation contracts are asserted by Rust and Wasm host tests.
  if (isExecutableDocContract(file)) {
    return { rust: true, wasm: true, ts: true, native_dir: true, installed_integration: true };
  }

  // Documentation and metadata files still run `checks` (needs wasm + native_dir for staging).
  if (isDocFile(file)) {
    return { ts: true, wasm: true, native_dir: true };
  }

  // Unknown path: fail safe.
  return null;
}

/**
 * Computes conservative blast-radius flags from a list of changed paths.
 */
export function classifyFiles(files: readonly string[]): { flags: BlastRadius; reason: string } {
  const normalized = [...new Set(files.map(normalizePath).filter((f) => f.length > 0))].sort();
  if (normalized.length === 0) {
    return { flags: { ...ALL_TRUE }, reason: "empty changed file list; failing safe to all jobs" };
  }

  const flags: BlastRadius = { ...ALL_FALSE };
  for (const file of normalized) {
    const classified = classifyFile(file);
    if (classified === null) {
      return { flags: { ...ALL_TRUE }, reason: `fail-safe path matched: ${file}` };
    }
    mergeFlags(flags, classified);
  }

  // `checks`, `oldest-bun`, `directory-package`, and `packed-node-writer` depend on
  // `wasm-build` and `directory-build` artifacts whenever `ts` is enabled.
  if (flags.ts) {
    flags.wasm = true;
    flags.native_dir = true;
  }

  return { flags, reason: `classified ${normalized.length} changed file(s)` };
}

/**
 * Extracts file paths from `git-footprint <range> --no-fetch` JSONL output, if any.
 * Returns `null` when footprint output cannot be parsed.
 */
export function extractFootprintFiles(jsonl: string): string[] | null {
  const found = new Set<string>();
  let sawResult = false;

  for (const rawLine of jsonl.split(/\r?\n/)) {
    const line = rawLine.trim();
    if (!line.startsWith("{")) continue;
    let parsed: unknown;
    try {
      parsed = JSON.parse(line);
    } catch {
      continue;
    }
    if (typeof parsed !== "object" || parsed === null) continue;
    const record = parsed as Record<string, unknown>;
    if (record.event !== "result") continue;
    sawResult = true;

    // Collect explicit file paths surfaced by footprint.composition (hunk/config/markdown
    // placements) and footprint.blast_radius (exports/call_site_systems).
    const addPath = (value: unknown): void => {
      if (typeof value === "string" && value.trim().length > 0) {
        found.add(normalizePath(value));
      }
    };

    const addPathObjects = (list: unknown): void => {
      if (!Array.isArray(list)) return;
      for (const item of list) {
        if (typeof item === "string") {
          addPath(item);
        } else if (typeof item === "object" && item !== null) {
          const obj = item as Record<string, unknown>;
          addPath(obj.path);
          addPath(obj.file);
        }
      }
    };

    addPathObjects(record.files);
    addPathObjects(record.call_sites ?? record.callSites);

    for (const key of ["hunk_placements", "config_placements", "markdown_placements"]) {
      const section = record[key];
      if (typeof section === "object" && section !== null) {
        addPathObjects((section as Record<string, unknown>).files);
      }
    }

    const exportsField = record.exports;
    if (typeof exportsField === "object" && exportsField !== null) {
      const callSiteSystems = (exportsField as Record<string, unknown>).call_site_systems;
      if (typeof callSiteSystems === "object" && callSiteSystems !== null) {
        const systems = (callSiteSystems as Record<string, unknown>).systems;
        if (Array.isArray(systems)) {
          for (const sys of systems) {
            if (typeof sys === "object" && sys !== null) {
              const s = sys as Record<string, unknown>;
              addPathObjects(s.sites);
              addPathObjects(s.call_sites);
              addPathObjects(s.files);
            }
          }
        }
      }
    }
  }

  return sawResult ? [...found] : null;
}

function runFootprint(range: string, cwd: string): string[] | null {
  const binary = Bun.which("git-footprint");
  if (!binary) return null;

  const proc = spawnSync(binary, [range, "--no-fetch"], {
    cwd,
    encoding: "utf8",
    timeout: 20_000,
    maxBuffer: 16 * 1024 * 1024,
  });
  if (proc.error || proc.status !== 0 || !proc.stdout) return null;
  return extractFootprintFiles(proc.stdout);
}

function runGitDiff(range: string, cwd: string): string[] | null {
  const proc = spawnSync("git", ["diff", "--name-only", range], {
    cwd,
    encoding: "utf8",
    timeout: 15_000,
    maxBuffer: 16 * 1024 * 1024,
  });
  if (proc.error || proc.status !== 0) return null;
  return proc.stdout
    .split(/\r?\n/)
    .map(normalizePath)
    .filter((line) => line.length > 0);
}

export function computeBlastRadius(options: {
  eventName: string;
  baseRef?: string;
  headRef?: string;
  cwd?: string;
  useFootprint?: boolean;
}): BlastRadiusResult {
  const { eventName, baseRef, headRef = "HEAD", cwd = process.cwd(), useFootprint = true } = options;

  if (eventName !== "pull_request") {
    return {
      flags: { ...ALL_TRUE },
      source: "all-true-event",
      reason: `event '${eventName || "unknown"}' always runs all jobs`,
      files: [],
    };
  }

  const cleanBase = baseRef?.trim() ?? "";
  if (cleanBase.length === 0) {
    return {
      flags: { ...ALL_TRUE },
      source: "all-true-missing-range",
      reason: "missing base ref for pull_request; failing safe to all jobs",
      files: [],
    };
  }

  const qualifiedBase = cleanBase.startsWith("origin/") || /^[0-9a-f]{7,40}$/i.test(cleanBase)
    ? cleanBase
    : `origin/${cleanBase}`;
  const range = `${qualifiedBase}...${headRef}`;

  const diffFiles = runGitDiff(range, cwd);
  if (diffFiles === null) {
    return {
      flags: { ...ALL_TRUE },
      source: "all-true-git-error",
      reason: `git diff --name-only ${range} failed; failing safe to all jobs`,
      files: [],
    };
  }
  if (diffFiles.length === 0) {
    return {
      flags: { ...ALL_TRUE },
      source: "all-true-empty-diff",
      reason: `git diff --name-only ${range} returned no files; failing safe to all jobs`,
      files: [],
    };
  }

  const footprintFiles = useFootprint ? runFootprint(range, cwd) : null;
  const combined = footprintFiles ? [...new Set([...diffFiles, ...footprintFiles])].sort() : diffFiles;
  const { flags, reason } = classifyFiles(combined);

  return {
    flags,
    source: footprintFiles ? "footprint+git" : "git-diff",
    reason,
    files: combined,
  };
}

export function formatGithubOutputs(flags: BlastRadius): string {
  const keys: (keyof BlastRadius)[] = [
    "rust",
    "wasm",
    "ts",
    "python",
    "spec_gen",
    "native_dir",
    "installed_integration",
    "oldest_bun",
  ];
  return keys.map((key) => `${key}=${flags[key] ? "true" : "false"}`).join("\n") + "\n";
}

function main(): void {
  const eventName = process.env.GITHUB_EVENT_NAME ?? "";
  const baseRef = process.env.GITHUB_BASE_REF ?? process.env.PARLEY_CI_BASE_REF;
  const headRef = process.env.PARLEY_CI_HEAD_REF ?? "HEAD";
  const result = computeBlastRadius({ eventName, baseRef, headRef });

  const githubOutput = process.env.GITHUB_OUTPUT;
  if (githubOutput) {
    appendFileSync(githubOutput, formatGithubOutputs(result.flags), "utf8");
  }

  process.stdout.write(`${JSON.stringify(result, null, 2)}\n`);
}

if (import.meta.main) {
  main();
}
