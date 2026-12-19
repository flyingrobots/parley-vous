// The package responsibility check (flyingrobots/parley-vous#314). Walk a package's production
// modules from its entry points and fail when one decides a protocol rule, or falls back to a
// local rule when the core cannot be loaded. Comments are not decisions. Generated types, the
// copied schemas, the loader and the host ports are allowed responsibilities and are not rules.
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";

export interface Finding {
  readonly file: string;
  readonly rule: string;
  readonly detail: string;
}

interface Rule {
  readonly rule: string;
  readonly detail: string;
  readonly matches: (source: string) => boolean;
}

const RULES: readonly Rule[] = [
  {
    rule: "inv",
    detail: "decides the invocation identity from the question preimage (spec §2.2)",
    matches: (source) =>
      source.includes("resolved") &&
      source.includes("command") &&
      source.includes("inputs") &&
      (source.includes("sha256") || source.includes("createHash")) &&
      /canonical|JSON\.stringify/.test(source),
  },
  {
    rule: "validation",
    detail: "decides schema validation outside the core",
    matches: (source) => source.includes("new Ajv") || source.includes("SUPPORTED"),
  },
  {
    rule: "redaction",
    detail: "decides secret redaction outside the core",
    matches: (source) => source.includes("[redacted]") && /function\s+(scrub|replaceSecrets|redactArgv)\b/.test(source),
  },
  {
    rule: "placement",
    detail: "decides where a receipt is written (spec §5)",
    matches: (source) => source.includes(".parley-vous") && /function\s+chooseLocation\b/.test(source),
  },
  {
    rule: "digest",
    detail: "decides the read digest and its loss bound",
    matches: (source) => /function\s+digestFor\b/.test(source) && source.includes("loss"),
  },
  {
    rule: "drill-down",
    detail: "decides which record a drill-down opens",
    matches: (source) => /function\s+openOne\b/.test(source) && source.includes("run_not_found"),
  },
  {
    rule: "validation",
    detail: "decides schema validation outside the core",
    matches: (source) => /function\s+(validator|checkRecord|schemaSubsetGap)\b/.test(source),
  },
  {
    rule: "redaction",
    detail: "decides secret redaction outside the core",
    matches: (source) => /function\s+(classifySecrets|collectSecretValues|redactArgv|scrubPlain)\b/.test(source),
  },
  {
    rule: "placement",
    detail: "decides where a receipt or history stream is written (spec §5)",
    matches: (source) => /function\s+(bookkeepingFor|openHistory|resolveHistory|receiptLocations)\b/.test(source),
  },
  {
    rule: "inv",
    detail: "decides the invocation identity from the question preimage (spec §2.2)",
    matches: (source) => /function\s+(computeInv|computeInvPlain)\b/.test(source),
  },
  {
    rule: "digest",
    detail: "decides the read digest and its loss bound",
    matches: (source) => /function\s+digestFor\b/.test(source),
  },
  {
    rule: "drill-down",
    detail: "decides which record a drill-down opens and what a byte budget keeps",
    matches: (source) => /function\s+(openOne|applyBudget)\b/.test(source),
  },
  {
    rule: "lines",
    detail: "decides how receipt lines are split and held",
    matches: (source) => /function\s+splitLines\b/.test(source) || /class\s+LineBuffer\b/.test(source),
  },
];

/** Walk one package directory and report protocol logic outside the allowed responsibilities. */
export function checkPackage(packageRoot: string): Finding[] {
  const root = resolve(packageRoot);
  const findings: Finding[] = [];
  const seen = new Set<string>();
  const add = (finding: Finding): void => {
    const key = `${finding.file}\0${finding.rule}`;
    if (seen.has(key)) return;
    seen.add(key);
    findings.push(finding);
  };
  for (const file of productionModules(root)) {
    const source = stripComments(readFileSync(file, "utf8"));
    const shown = relative(root, file);
    for (const rule of RULES) {
      if (rule.matches(source)) add({ file: shown, rule: rule.rule, detail: rule.detail });
    }
    if (fallsBack(source)) {
      add({
        file: shown,
        rule: "fallback",
        detail: "falls back to a local rule when the core cannot be loaded or called",
      });
    }
  }
  return findings;
}

function fallsBack(source: string): boolean {
  if (!source.includes("catch")) return false;
  const loadsCore = source.includes("loadBundledCore") || source.includes("load(") || source.includes("WebAssembly");
  const decidesLocally = RULES.some((rule) => rule.matches(source)) || /localInv|localEngine/.test(source);
  return loadsCore && decidesLocally;
}

function productionModules(packageRoot: string): string[] {
  const entries = entryPoints(packageRoot);
  const seen = new Set<string>();
  const pending = [...entries];
  while (pending.length > 0) {
    const file = pending.pop();
    if (file === undefined || seen.has(file) || !file.startsWith(packageRoot)) continue;
    if (!existsSync(file) || !statSync(file).isFile()) continue;
    seen.add(file);
    const source = readFileSync(file, "utf8");
    for (const specifier of importsOf(source)) {
      const next = resolveImport(file, specifier);
      if (next !== undefined) pending.push(next);
    }
  }
  return [...seen].sort();
}

function entryPoints(packageRoot: string): string[] {
  const manifestPath = join(packageRoot, "package.json");
  if (!existsSync(manifestPath)) return sourceFiles(join(packageRoot, "src"));
  const manifest = JSON.parse(readFileSync(manifestPath, "utf8")) as { exports?: unknown; main?: unknown };
  const found = new Set<string>();
  collectExportPaths(manifest.exports, packageRoot, found);
  if (typeof manifest.main === "string") found.add(resolve(packageRoot, manifest.main));
  if (found.size === 0) return sourceFiles(join(packageRoot, "src"));
  return [...found];
}

function collectExportPaths(value: unknown, packageRoot: string, found: Set<string>): void {
  if (typeof value === "string") {
    if (value.endsWith(".ts") || value.endsWith(".js")) found.add(resolve(packageRoot, value));
    return;
  }
  if (value !== null && typeof value === "object") {
    for (const child of Object.values(value)) collectExportPaths(child, packageRoot, found);
  }
}

function sourceFiles(directory: string): string[] {
  if (!existsSync(directory)) return [];
  const found: string[] = [];
  for (const name of readdirSync(directory)) {
    const path = join(directory, name);
    if (statSync(path).isDirectory()) found.push(...sourceFiles(path));
    else if (path.endsWith(".ts") || path.endsWith(".js")) found.push(path);
  }
  return found;
}

function importsOf(source: string): string[] {
  const found: string[] = [];
  const pattern = /(?:from|import)\s*\(?\s*["'](\.[^"']+)["']/g;
  for (const match of source.matchAll(pattern)) {
    const specifier = match[1];
    if (specifier !== undefined) found.push(specifier);
  }
  return found;
}

function resolveImport(fromFile: string, specifier: string): string | undefined {
  const base = resolve(dirname(fromFile), specifier);
  for (const candidate of [base, `${base}.ts`, `${base}.js`, join(base, "index.ts")]) {
    if (existsSync(candidate) && statSync(candidate).isFile()) return candidate;
  }
  return undefined;
}

function stripComments(source: string): string {
  return source.replace(/\/\*[\s\S]*?\*\//g, " ").replace(/(^|[^:])\/\/.*$/gm, "$1");
}
