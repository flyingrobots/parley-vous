// The package responsibility check (flyingrobots/parley-vous#314). Walk a package's production
// modules from its entry points, parse TypeScript declarations (functions, classes, and try/catch
// blocks) with a lexical/structural parser (ignoring comments and string/template literals), and
// fail when a module decides a protocol rule locally instead of delegating to the WebAssembly
// core, or falls back to a local rule when the core cannot be loaded or called.
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";

export interface Finding {
  readonly file: string;
  readonly rule: string;
  readonly detail: string;
}

interface ParsedFunction {
  readonly name: string;
  readonly body: string;
}

interface ParsedTryCatch {
  readonly tryBody: string;
  readonly catchBody: string;
}

interface DelegatedWrapperRule {
  readonly rule: string;
  readonly fnName: string;
  readonly detail: string;
  readonly delegatesTo: readonly string[];
  readonly localMarkers?: readonly string[];
}

interface DisallowedDeclRule {
  readonly rule: string;
  readonly kind: "function" | "class";
  readonly name: string;
  readonly detail: string;
}

// Public wrapper names preserved for API stability (PV-1). Each declaration is parsed and must
// actually delegate to the WebAssembly core inside its body rather than implementing the rule.
const DELEGATED_WRAPPERS: readonly DelegatedWrapperRule[] = [
  {
    rule: "inv",
    fnName: "computeInv",
    detail: "decides the invocation identity from the question preimage (spec §2.2)",
    delegatesTo: ["computeInvPlain", "callStandaloneBridge", "bridge.computeInv"],
    localMarkers: ["createHash"],
  },
  {
    rule: "inv",
    fnName: "computeInvPlain",
    detail: "decides the invocation identity from the question preimage (spec §2.2)",
    delegatesTo: ["callStandaloneBridge", "bridge.computeInv"],
    localMarkers: ["createHash"],
  },
  {
    rule: "redaction",
    fnName: "scrubPlain",
    detail: "decides secret redaction outside the core",
    delegatesTo: ["callStandaloneBridge", "bridge.scrub"],
  },
  {
    rule: "drill-down",
    fnName: "openOne",
    detail: "decides which record a drill-down opens",
    delegatesTo: ["openOneWithCore", "bridge.openStandalone"],
  },
  {
    rule: "drill-down",
    fnName: "applyBudget",
    detail: "decides which record a drill-down opens and what a byte budget keeps",
    delegatesTo: ["applyBudgetWithCore", "bridge.openStandalone"],
  },
  {
    rule: "validation",
    fnName: "validator",
    detail: "decides schema validation outside the core",
    delegatesTo: ["validateWithCore", "bridge.validateRecord"],
  },
];

// Local protocol engine declarations that have no delegated wrapper role in a migrated package.
const DISALLOWED_DECLS: readonly DisallowedDeclRule[] = [
  { rule: "placement", kind: "function", name: "chooseLocation", detail: "decides where a receipt is written (spec §5)" },
  { rule: "placement", kind: "function", name: "bookkeepingFor", detail: "decides where a receipt or history stream is written (spec §5)" },
  { rule: "placement", kind: "function", name: "openHistory", detail: "decides where a receipt or history stream is written (spec §5)" },
  { rule: "placement", kind: "function", name: "resolveHistory", detail: "decides where a receipt or history stream is written (spec §5)" },
  { rule: "placement", kind: "function", name: "receiptLocations", detail: "decides where a receipt or history stream is written (spec §5)" },
  { rule: "digest", kind: "function", name: "digestFor", detail: "decides the read digest and its loss bound" },
  { rule: "validation", kind: "function", name: "checkRecord", detail: "decides schema validation outside the core" },
  { rule: "validation", kind: "function", name: "schemaSubsetGap", detail: "decides schema validation outside the core" },
  { rule: "redaction", kind: "function", name: "classifySecrets", detail: "decides secret redaction outside the core" },
  { rule: "redaction", kind: "function", name: "collectSecretValues", detail: "decides secret redaction outside the core" },
  { rule: "redaction", kind: "function", name: "redactArgv", detail: "decides secret redaction outside the core" },
  { rule: "lines", kind: "function", name: "splitLines", detail: "decides how receipt lines are split and held" },
  { rule: "lines", kind: "class", name: "LineBuffer", detail: "decides how receipt lines are split and held" },
];

const CORE_CALL_MARKERS = [
  "loadBundledCore",
  "loadWriterBridge",
  "loadReaderBridge",
  "callStandaloneBridge",
  "load(",
  "WebAssembly",
];

const LOCAL_FALLBACK_MARKERS = [
  "localInv",
  "localEngine",
  "createHash",
  "new Ajv",
  "JSON.stringify",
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
    const source = readFileSync(file, "utf8");
    const masked = maskNonCode(source);
    const shown = relative(root, file);
    const functions = parseFunctions(source, masked);
    const classes = parseClassNames(masked);

    for (const decl of DISALLOWED_DECLS) {
      const hit =
        decl.kind === "function"
          ? functions.some((fn) => fn.name === decl.name)
          : classes.has(decl.name);
      if (hit) add({ file: shown, rule: decl.rule, detail: decl.detail });
    }

    for (const wrapper of DELEGATED_WRAPPERS) {
      for (const fn of functions) {
        if (fn.name !== wrapper.fnName) continue;
        const bodyCode = maskNonCode(fn.body);
        const delegates = wrapper.delegatesTo.some((target) => callsIdentifier(bodyCode, target));
        const hasLocal = (wrapper.localMarkers ?? []).some((marker) => callsIdentifier(bodyCode, marker));
        if (!delegates || hasLocal) {
          add({ file: shown, rule: wrapper.rule, detail: wrapper.detail });
        }
      }
    }

    for (const block of parseTryCatchBlocks(source, masked)) {
      const tryCode = maskNonCode(block.tryBody);
      const catchCode = maskNonCode(block.catchBody);
      const triesCore = CORE_CALL_MARKERS.some((marker) => tryCode.includes(marker));
      const fallsBackLocally = LOCAL_FALLBACK_MARKERS.some((marker) => catchCode.includes(marker));
      if (triesCore && fallsBackLocally) {
        add({
          file: shown,
          rule: "fallback",
          detail: "falls back to a local rule when the core cannot be loaded or called",
        });
      }
    }
  }
  return findings;
}

/** True when `code` (already comment/string masked) invokes `target` as a call expression. */
function callsIdentifier(code: string, target: string): boolean {
  const escaped = target.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  return new RegExp(`(?<![\\w$])${escaped}\\s*\\(`).test(code);
}

/** Replace comments, string literals, and template text with spaces, preserving offsets/newlines. */
function maskNonCode(source: string): string {
  const out = source.split("");
  const n = source.length;
  let i = 0;
  const blank = (at: number) => {
    if (out[at] !== "\n") out[at] = " ";
  };
  const skipString = (quote: string) => {
    blank(i++);
    while (i < n) {
      const ch = source[i]!;
      if (ch === "\\") {
        blank(i++);
        if (i < n) blank(i++);
        continue;
      }
      blank(i++);
      if (ch === quote) break;
    }
  };
  const skipTemplate = () => {
    blank(i++);
    while (i < n) {
      const ch = source[i]!;
      if (ch === "\\") {
        blank(i++);
        if (i < n) blank(i++);
        continue;
      }
      if (ch === "`") {
        blank(i++);
        break;
      }
      if (ch === "$" && source[i + 1] === "{") {
        blank(i++);
        blank(i++);
        let depth = 1;
        while (i < n && depth > 0) {
          const inner = source[i]!;
          if (inner === "/" && source[i + 1] === "/") {
            while (i < n && source[i] !== "\n") blank(i++);
          } else if (inner === "/" && source[i + 1] === "*") {
            blank(i++);
            blank(i++);
            while (i < n && !(source[i] === "*" && source[i + 1] === "/")) blank(i++);
            if (i < n) blank(i++);
            if (i < n) blank(i++);
          } else if (inner === "'" || inner === '"') {
            skipString(inner);
          } else if (inner === "`") {
            skipTemplate();
          } else if (inner === "{") {
            depth++;
            i++;
          } else if (inner === "}") {
            depth--;
            if (depth === 0) blank(i++);
            else i++;
          } else {
            i++;
          }
        }
        continue;
      }
      blank(i++);
    }
  };
  while (i < n) {
    const ch = source[i]!;
    if (ch === "/" && source[i + 1] === "/") {
      while (i < n && source[i] !== "\n") blank(i++);
    } else if (ch === "/" && source[i + 1] === "*") {
      blank(i++);
      blank(i++);
      while (i < n && !(source[i] === "*" && source[i + 1] === "/")) blank(i++);
      if (i < n) blank(i++);
      if (i < n) blank(i++);
    } else if (ch === "'" || ch === '"') {
      skipString(ch);
    } else if (ch === "`") {
      skipTemplate();
    } else {
      i++;
    }
  }
  return out.join("");
}

/** Match balanced `{ ... }` starting at `openBrace` inside `masked`. Returns index of closing `}`. */
function matchBrace(masked: string, openBrace: number): number {
  let depth = 0;
  for (let i = openBrace; i < masked.length; i++) {
    const ch = masked[i];
    if (ch === "{") depth++;
    else if (ch === "}") {
      depth--;
      if (depth === 0) return i;
    }
  }
  return -1;
}

/** Match balanced `( ... )` starting at `openParen` inside `masked`. Returns index of closing `)`. */
function matchParen(masked: string, openParen: number): number {
  let depth = 0;
  for (let i = openParen; i < masked.length; i++) {
    const ch = masked[i];
    if (ch === "(") depth++;
    else if (ch === ")") {
      depth--;
      if (depth === 0) return i;
    }
  }
  return -1;
}

/** Parse every `function <name>(...)[ : ReturnType ] { <body> }` declaration from `source`. */
function parseFunctions(source: string, masked: string): ParsedFunction[] {
  const found: ParsedFunction[] = [];
  const decl = /\bfunction\s+([A-Za-z_$][\w$]*)\s*(?:<[^>{]*>)?\s*\(/g;
  for (const match of masked.matchAll(decl)) {
    const name = match[1];
    if (name === undefined || match.index === undefined) continue;
    const openParen = masked.indexOf("(", match.index);
    const closeParen = matchParen(masked, openParen);
    if (closeParen === -1) continue;
    // Scan past optional return type annotation to the opening `{` of the body.
    let brace = closeParen + 1;
    let typeDepth = 0;
    while (brace < masked.length) {
      const ch = masked[brace]!;
      if (ch === "(" || ch === "<" || ch === "[") typeDepth++;
      else if (ch === ")" || ch === ">" || ch === "]") typeDepth = Math.max(0, typeDepth - 1);
      else if (ch === ";" && typeDepth === 0) {
        brace = -1;
        break;
      } else if (ch === "{" && typeDepth === 0) {
        // Distinguish an object return type `{ ... }` from the function body `{ ... }`:
        // the body follows either `)` directly, `=>`, or a return type ending before `{`.
        const before = masked.slice(closeParen + 1, brace).trim();
        if (before === "" || !before.endsWith(":")) break;
        const closeType = matchBrace(masked, brace);
        if (closeType === -1) {
          brace = -1;
          break;
        }
        brace = closeType + 1;
        continue;
      }
      brace++;
    }
    if (brace < 0 || brace >= masked.length) continue;
    const closeBrace = matchBrace(masked, brace);
    if (closeBrace === -1) continue;
    found.push({ name, body: source.slice(brace + 1, closeBrace) });
  }
  return found;
}

/** Parse every `class <name>` declaration name from `masked`. */
function parseClassNames(masked: string): Set<string> {
  const names = new Set<string>();
  for (const match of masked.matchAll(/\bclass\s+([A-Za-z_$][\w$]*)\b/g)) {
    if (match[1] !== undefined) names.add(match[1]);
  }
  return names;
}

/** Parse every `try { ... } catch (...) { ... }` block pair from `source`. */
function parseTryCatchBlocks(source: string, masked: string): ParsedTryCatch[] {
  const blocks: ParsedTryCatch[] = [];
  for (const match of masked.matchAll(/\btry\s*\{/g)) {
    if (match.index === undefined) continue;
    const tryOpen = masked.indexOf("{", match.index);
    const tryClose = matchBrace(masked, tryOpen);
    if (tryClose === -1) continue;
    const rest = masked.slice(tryClose + 1);
    const catchMatch = /^\s*catch(?:\s*\([^)]*\))?\s*\{/.exec(rest);
    if (!catchMatch) continue;
    const catchOpen = tryClose + 1 + catchMatch[0].length - 1;
    const catchClose = matchBrace(masked, catchOpen);
    if (catchClose === -1) continue;
    blocks.push({
      tryBody: source.slice(tryOpen + 1, tryClose),
      catchBody: source.slice(catchOpen + 1, catchClose),
    });
  }
  return blocks;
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
