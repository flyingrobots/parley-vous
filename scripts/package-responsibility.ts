// The package responsibility check (flyingrobots/parley-vous#314). Walk a package's production
// modules from its entry points, parse each source file with tree-sitter (web-tree-sitter WASM
// grammars), and fail when a module decides a protocol rule locally instead of delegating to
// the WebAssembly core, or falls back to a local rule when the core cannot be loaded or called.
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, extname, join, relative, resolve } from "node:path";
import { Language, type Node as SyntaxNode, Parser } from "web-tree-sitter";

export interface Finding {
  readonly file: string;
  readonly rule: string;
  readonly detail: string;
}

interface LanguageSpec {
  readonly id: string;
  readonly wasmModule: string;
  readonly functionNodeTypes: readonly string[];
  readonly classNodeTypes: readonly string[];
  readonly tryNodeType: string;
  readonly catchNodeTypes: readonly string[];
  readonly callNodeTypes: readonly string[];
  readonly newNodeTypes: readonly string[];
  readonly identifierNodeTypes: readonly string[];
  readonly bindingNodeTypes: readonly string[];
  readonly bindingNameField: string;
  readonly bindingValueField: string;
  readonly functionValueNodeTypes: readonly string[];
  readonly assignmentNodeTypes: readonly string[];
  readonly assignmentLeftField: string;
  readonly assignmentRightField: string;
  readonly wrapperNodeTypes: readonly string[];
}

// Language registry keyed by file extension. Adding C (.c, .h), C++ (.cpp, .hpp), C# (.cs),
// Go (.go), or Java (.java) later requires only a LanguageSpec entry and extension mappings.
const TS_SPEC: LanguageSpec = {
  id: "typescript",
  wasmModule: "tree-sitter-typescript/tree-sitter-typescript.wasm",
  functionNodeTypes: ["function_declaration"],
  classNodeTypes: ["class_declaration"],
  tryNodeType: "try_statement",
  catchNodeTypes: ["catch_clause"],
  callNodeTypes: ["call_expression"],
  newNodeTypes: ["new_expression"],
  identifierNodeTypes: ["identifier"],
  bindingNodeTypes: ["variable_declarator"],
  bindingNameField: "name",
  bindingValueField: "value",
  functionValueNodeTypes: ["arrow_function", "function_expression"],
  assignmentNodeTypes: ["assignment_expression", "augmented_assignment_expression"],
  assignmentLeftField: "left",
  assignmentRightField: "right",
  wrapperNodeTypes: ["await_expression", "parenthesized_expression"],
};

const TSX_SPEC: LanguageSpec = {
  ...TS_SPEC,
  id: "tsx",
  wasmModule: "tree-sitter-typescript/tree-sitter-tsx.wasm",
};

const PYTHON_SPEC: LanguageSpec = {
  id: "python",
  wasmModule: "tree-sitter-python/tree-sitter-python.wasm",
  functionNodeTypes: ["function_definition"],
  classNodeTypes: ["class_definition"],
  tryNodeType: "try_statement",
  catchNodeTypes: ["except_clause"],
  callNodeTypes: ["call"],
  newNodeTypes: [],
  identifierNodeTypes: ["identifier"],
  bindingNodeTypes: ["assignment"],
  bindingNameField: "left",
  bindingValueField: "right",
  functionValueNodeTypes: ["lambda"],
  assignmentNodeTypes: ["assignment"],
  assignmentLeftField: "left",
  assignmentRightField: "right",
  wrapperNodeTypes: ["await", "parenthesized_expression"],
};

const LANGUAGE_BY_EXT: Readonly<Record<string, LanguageSpec>> = {
  ".ts": TS_SPEC,
  ".js": TS_SPEC,
  ".mjs": TS_SPEC,
  ".tsx": TSX_SPEC,
  ".py": PYTHON_SPEC,
};

interface LoadedLanguage {
  readonly spec: LanguageSpec;
  readonly language: Language;
  readonly functionTypes: ReadonlySet<string>;
  readonly classTypes: ReadonlySet<string>;
  readonly catchTypes: ReadonlySet<string>;
  readonly callTypes: ReadonlySet<string>;
  readonly newTypes: ReadonlySet<string>;
  readonly identifierTypes: ReadonlySet<string>;
  readonly bindingTypes: ReadonlySet<string>;
  readonly functionValueTypes: ReadonlySet<string>;
  readonly assignmentTypes: ReadonlySet<string>;
  readonly wrapperTypes: ReadonlySet<string>;
}

const require = createRequire(import.meta.url);
await Parser.init();

const loadedById = new Map<string, LoadedLanguage>();
for (const spec of new Set(Object.values(LANGUAGE_BY_EXT))) {
  const language = await Language.load(require.resolve(spec.wasmModule));
  loadedById.set(spec.id, {
    spec,
    language,
    functionTypes: new Set(spec.functionNodeTypes),
    classTypes: new Set(spec.classNodeTypes),
    catchTypes: new Set(spec.catchNodeTypes),
    callTypes: new Set(spec.callNodeTypes),
    newTypes: new Set(spec.newNodeTypes),
    identifierTypes: new Set(spec.identifierNodeTypes),
    bindingTypes: new Set(spec.bindingNodeTypes),
    functionValueTypes: new Set(spec.functionValueNodeTypes),
    assignmentTypes: new Set(spec.assignmentNodeTypes),
    wrapperTypes: new Set(spec.wrapperNodeTypes),
  });
}

const parser = new Parser();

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
    rule: "redaction",
    fnName: "classifySecrets",
    detail: "decides secret redaction outside the core",
    delegatesTo: ["callRedactSecrets", "callStandaloneBridge", "bridge.redactSecrets"],
  },
  {
    rule: "redaction",
    fnName: "collectSecretValues",
    detail: "decides secret redaction outside the core",
    delegatesTo: ["callRedactSecrets", "callStandaloneBridge", "bridge.redactSecrets"],
  },
  {
    rule: "redaction",
    fnName: "redactArgv",
    detail: "decides secret redaction outside the core",
    delegatesTo: ["callRedactSecrets", "callStandaloneBridge", "bridge.redactSecrets"],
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
  { rule: "lines", kind: "function", name: "splitLines", detail: "decides how receipt lines are split and held" },
  { rule: "lines", kind: "class", name: "LineBuffer", detail: "decides how receipt lines are split and held" },
];

const CORE_CALL_MARKERS = [
  "loadBundledCore",
  "loadWriterBridge",
  "loadReaderBridge",
  "callStandaloneBridge",
  "load",
];

const CORE_IDENTIFIER_MARKERS = ["WebAssembly"];

const LOCAL_FALLBACK_CALL_MARKERS = [
  "localInv",
  "localEngine",
  "createHash",
  "JSON.stringify",
];

const LOCAL_FALLBACK_NEW_MARKERS = ["Ajv"];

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
    const lang = languageForFile(file);
    if (lang === undefined) continue;
    const source = readFileSync(file, "utf8");
    const shown = relative(root, file);
    parser.setLanguage(lang.language);
    const tree = parser.parse(source);
    if (tree === null) continue;
    try {
      const { functions, classes, tryCatches, bridgeBindings } = inspectTree(tree.rootNode, lang);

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
          const calls = collectCalls(fn.body, lang);
          const delegates = wrapper.delegatesTo.some((target) => matchesCallee(calls, target));
          const hasLocal = (wrapper.localMarkers ?? []).some((marker) => matchesCallee(calls, marker));
          if (!delegates || hasLocal) {
            add({ file: shown, rule: wrapper.rule, detail: wrapper.detail });
          }
        }
      }

      for (const block of tryCatches) {
        const trySignals = collectSignals(block.tryBody, lang);
        const catchSignals = collectSignals(block.catchBody, lang);
        const callsPreloadedBridge = bridgeBindings.some(
          (binding) =>
            binding.endIndex <= block.tryBody.startIndex &&
            hasReceiverCall(trySignals.calls, binding.name),
        );
        const triesCore =
          CORE_CALL_MARKERS.some((marker) => matchesCallee(trySignals.calls, marker)) ||
          CORE_IDENTIFIER_MARKERS.some((marker) => trySignals.identifiers.has(marker)) ||
          callsPreloadedBridge;
        const fallsBackLocally =
          LOCAL_FALLBACK_CALL_MARKERS.some((marker) => matchesCallee(catchSignals.calls, marker)) ||
          LOCAL_FALLBACK_NEW_MARKERS.some((marker) => matchesCallee(catchSignals.constructors, marker));
        if (triesCore && fallsBackLocally) {
          add({
            file: shown,
            rule: "fallback",
            detail: "falls back to a local rule when the core cannot be loaded or called",
          });
        }
      }
    } finally {
      tree.delete();
    }
  }
  return findings;
}

interface ParsedFunctionNode {
  readonly name: string;
  readonly body: SyntaxNode;
}

interface ParsedTryCatchNode {
  readonly tryBody: SyntaxNode;
  readonly catchBody: SyntaxNode;
}

interface ParsedBridgeBinding {
  readonly name: string;
  readonly endIndex: number;
}

interface TreeDeclarations {
  readonly functions: ParsedFunctionNode[];
  readonly classes: Set<string>;
  readonly tryCatches: ParsedTryCatchNode[];
  readonly bridgeBindings: ParsedBridgeBinding[];
}

function inspectTree(root: SyntaxNode, lang: LoadedLanguage): TreeDeclarations {
  const functions: ParsedFunctionNode[] = [];
  const classes = new Set<string>();
  const tryCatches: ParsedTryCatchNode[] = [];
  const bridgeBindings: ParsedBridgeBinding[] = [];
  const stack: SyntaxNode[] = [root];

  while (stack.length > 0) {
    const node = stack.pop()!;
    if (lang.functionTypes.has(node.type)) {
      const nameNode = node.childForFieldName("name");
      const bodyNode = node.childForFieldName("body");
      if (nameNode !== null && bodyNode !== null) {
        functions.push({ name: nameNode.text, body: bodyNode });
      }
    } else if (lang.bindingTypes.has(node.type)) {
      const nameNode = node.childForFieldName(lang.spec.bindingNameField);
      const valueNode = node.childForFieldName(lang.spec.bindingValueField);
      if (nameNode !== null && valueNode !== null && lang.identifierTypes.has(nameNode.type)) {
        const unwrapped = unwrapExpression(valueNode, lang);
        if (lang.functionValueTypes.has(unwrapped.type)) {
          const bodyNode = unwrapped.childForFieldName("body");
          if (bodyNode !== null) {
            functions.push({ name: nameNode.text, body: bodyNode });
          }
        }
        if (isCoreCall(unwrapped, lang)) {
          bridgeBindings.push({ name: nameNode.text, endIndex: node.endIndex });
        }
      }
    } else if (lang.assignmentTypes.has(node.type)) {
      const leftNode = node.childForFieldName(lang.spec.assignmentLeftField);
      const rightNode = node.childForFieldName(lang.spec.assignmentRightField);
      if (leftNode !== null && rightNode !== null && lang.identifierTypes.has(leftNode.type)) {
        const unwrapped = unwrapExpression(rightNode, lang);
        if (isCoreCall(unwrapped, lang)) {
          bridgeBindings.push({ name: leftNode.text, endIndex: node.endIndex });
        }
      }
    } else if (lang.classTypes.has(node.type)) {
      const nameNode = node.childForFieldName("name");
      if (nameNode !== null) classes.add(nameNode.text);
    } else if (node.type === lang.spec.tryNodeType) {
      const tryBody = node.childForFieldName("body");
      if (tryBody !== null) {
        const handlerField = node.childForFieldName("handler");
        const handlers =
          handlerField !== null
            ? [handlerField]
            : node.namedChildren.filter((child) => lang.catchTypes.has(child.type));
        for (const handler of handlers) {
          const catchBody = handler.childForFieldName("body") ?? handler.lastNamedChild;
          if (catchBody !== null) tryCatches.push({ tryBody, catchBody });
        }
      }
    }

    for (let i = node.namedChildCount - 1; i >= 0; i--) {
      const child = node.namedChild(i);
      if (child !== null) stack.push(child);
    }
  }

  return { functions, classes, tryCatches, bridgeBindings };
}

function unwrapExpression(node: SyntaxNode, lang: LoadedLanguage): SyntaxNode {
  let current = node;
  while (lang.wrapperTypes.has(current.type)) {
    const inner = current.namedChild(0);
    if (inner === null) break;
    current = inner;
  }
  return current;
}

function isCoreCall(node: SyntaxNode, lang: LoadedLanguage): boolean {
  if (!lang.callTypes.has(node.type)) return false;
  const callee = node.childForFieldName("function");
  if (callee === null) return false;
  const normalized = normalizeCallee(callee.text);
  return CORE_CALL_MARKERS.some((marker) => normalized === marker || normalized.endsWith(`.${marker}`));
}

interface NodeSignals {
  readonly calls: Set<string>;
  readonly constructors: Set<string>;
  readonly identifiers: Set<string>;
}

function collectCalls(root: SyntaxNode, lang: LoadedLanguage): Set<string> {
  const calls = new Set<string>();
  const stack: SyntaxNode[] = [root];
  while (stack.length > 0) {
    const node = stack.pop()!;
    if (lang.callTypes.has(node.type)) {
      const callee = node.childForFieldName("function");
      if (callee !== null) calls.add(normalizeCallee(callee.text));
    }
    for (let i = node.namedChildCount - 1; i >= 0; i--) {
      const child = node.namedChild(i);
      if (child !== null) stack.push(child);
    }
  }
  return calls;
}

function collectSignals(root: SyntaxNode, lang: LoadedLanguage): NodeSignals {
  const calls = new Set<string>();
  const constructors = new Set<string>();
  const identifiers = new Set<string>();
  const stack: SyntaxNode[] = [root];
  while (stack.length > 0) {
    const node = stack.pop()!;
    if (lang.callTypes.has(node.type)) {
      const callee = node.childForFieldName("function");
      if (callee !== null) calls.add(normalizeCallee(callee.text));
    } else if (lang.newTypes.has(node.type)) {
      const ctor = node.childForFieldName("constructor");
      if (ctor !== null) constructors.add(normalizeCallee(ctor.text));
    } else if (lang.identifierTypes.has(node.type)) {
      identifiers.add(node.text);
    }
    for (let i = node.namedChildCount - 1; i >= 0; i--) {
      const child = node.namedChild(i);
      if (child !== null) stack.push(child);
    }
  }
  return { calls, constructors, identifiers };
}

function normalizeCallee(text: string): string {
  return text.replace(/\s+/g, "");
}

function matchesCallee(callees: ReadonlySet<string>, target: string): boolean {
  for (const callee of callees) {
    if (callee === target || callee.endsWith(`.${target}`)) return true;
  }
  return false;
}

function hasReceiverCall(callees: ReadonlySet<string>, bindingName: string): boolean {
  for (const callee of callees) {
    if (callee === bindingName || callee.startsWith(`${bindingName}.`)) return true;
  }
  return false;
}

function languageForFile(file: string): LoadedLanguage | undefined {
  const spec = LANGUAGE_BY_EXT[extname(file)];
  if (spec === undefined) return undefined;
  return loadedById.get(spec.id);
}

function isSupportedSource(file: string): boolean {
  return extname(file) in LANGUAGE_BY_EXT;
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
    if (isSupportedSource(value)) found.add(resolve(packageRoot, value));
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
    else if (isSupportedSource(path)) found.push(path);
  }
  return found;
}

function importsOf(source: string): string[] {
  const found: string[] = [];
  const pattern = /(?:from|import|require)\s*\(?\s*["'](\.[^"']+)["']/g;
  for (const match of source.matchAll(pattern)) {
    const specifier = match[1];
    if (specifier !== undefined) found.push(specifier);
  }
  return found;
}

function resolveImport(fromFile: string, specifier: string): string | undefined {
  const base = resolve(dirname(fromFile), specifier);
  for (const candidate of [base, `${base}.ts`, `${base}.tsx`, `${base}.js`, `${base}.mjs`, `${base}.py`, join(base, "index.ts")]) {
    if (existsSync(candidate) && statSync(candidate).isFile()) return candidate;
  }
  return undefined;
}
