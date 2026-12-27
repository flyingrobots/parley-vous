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

const BRIDGE_LOADER_MARKERS = [
  "loadBundledCore",
  "loadWriterBridge",
  "loadReaderBridge",
  "load",
];

const CORE_CALL_MARKERS = [
  ...BRIDGE_LOADER_MARKERS,
  "callStandaloneBridge",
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
      const { functions, classes, tryCatches } = inspectTree(tree.rootNode, lang);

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
          const callNodes = collectCallNodes(fn.body, lang);
          const calls = calleesOf(callNodes);
          const delegates = wrapper.delegatesTo.some((target) => {
            if (matchesCallee(calls, target)) return true;
            if (!target.startsWith("bridge.")) return false;
            const method = target.slice("bridge.".length);
            return callNodes.some((callNode) => {
              const calleeNode = callNode.childForFieldName("function");
              if (calleeNode === null) return false;
              const normalized = normalizeCallee(calleeNode.text);
              const dot = normalized.lastIndexOf(".");
              if (dot > 0) {
                if (normalized.slice(dot + 1) !== method) return false;
                const receiver = normalized.slice(0, dot);
                if (receiver.length === 0 || receiver.includes(".")) return false;
                return isReceiverBoundToBridge(receiver, callNode, lang, undefined, true);
              }
              if (dot === -1 && lang.identifierTypes.has(calleeNode.type)) {
                return isReceiverBoundToBridge(normalized, callNode, lang, method, true);
              }
              return false;
            });
          });
          const hasLocal = (wrapper.localMarkers ?? []).some((marker) => matchesCallee(calls, marker));
          if (!delegates || hasLocal) {
            add({ file: shown, rule: wrapper.rule, detail: wrapper.detail });
          }
        }
      }

      for (const block of tryCatches) {
        const trySignals = collectSignals(block.tryBody, lang);
        const catchSignals = collectSignals(block.catchBody, lang);
        const callsPreloadedBridge = trySignals.callNodes.some((callNode) => {
          const calleeNode = callNode.childForFieldName("function");
          if (calleeNode === null) return false;
          const receiver = normalizeCallee(calleeNode.text).split(".")[0];
          if (receiver === undefined || receiver.length === 0) return false;
          return isReceiverBoundToBridge(receiver, callNode, lang);
        });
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

interface TreeDeclarations {
  readonly functions: ParsedFunctionNode[];
  readonly classes: Set<string>;
  readonly tryCatches: ParsedTryCatchNode[];
}

function inspectTree(root: SyntaxNode, lang: LoadedLanguage): TreeDeclarations {
  const functions: ParsedFunctionNode[] = [];
  const classes = new Set<string>();
  const tryCatches: ParsedTryCatchNode[] = [];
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
      }
    } else if (lang.assignmentTypes.has(node.type)) {
      const leftNode = node.childForFieldName(lang.spec.assignmentLeftField);
      const rightNode = node.childForFieldName(lang.spec.assignmentRightField);
      if (leftNode !== null && rightNode !== null && lang.identifierTypes.has(leftNode.type)) {
        const unwrapped = unwrapExpression(rightNode, lang);
        if (lang.functionValueTypes.has(unwrapped.type)) {
          const bodyNode = unwrapped.childForFieldName("body");
          if (bodyNode !== null) {
            functions.push({ name: leftNode.text, body: bodyNode });
          }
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

  return { functions, classes, tryCatches };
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

function isBridgeLoaderCall(node: SyntaxNode, lang: LoadedLanguage): boolean {
  if (!lang.callTypes.has(node.type)) return false;
  const callee = node.childForFieldName("function");
  if (callee === null) return false;
  const normalized = normalizeCallee(callee.text);
  return BRIDGE_LOADER_MARKERS.some((marker) => normalized === marker || normalized.endsWith(`.${marker}`));
}

const FUNCTION_SCOPE_TYPES = new Set([
  "function_declaration",
  "function_expression",
  "arrow_function",
  "method_definition",
  "generator_function_declaration",
  "generator_function",
  "function_definition",
  "lambda",
]);

const BLOCK_SCOPE_TYPES = new Set([
  "program",
  "statement_block",
  "module",
  "block",
]);

const VARIABLE_DECL_TYPES = new Set([
  "lexical_declaration",
  "variable_declaration",
]);

const NESTED_SCOPE_BARRIER_TYPES = new Set([
  ...FUNCTION_SCOPE_TYPES,
  "class_declaration",
  "class",
  "class_definition",
]);

const CONDITIONAL_FLOW_TYPES = new Set([
  "if_statement",
  "else_clause",
  "switch_statement",
  "switch_case",
  "switch_default",
  "for_statement",
  "for_in_statement",
  "while_statement",
  "do_statement",
  "try_statement",
  "catch_clause",
  "except_clause",
  "conditional_expression",
  "binary_expression",
  "elif_clause",
  "match_statement",
  "case_clause",
]);

function extractBindingNames(pattern: SyntaxNode | null, lang: LoadedLanguage): string[] {
  if (pattern === null) return [];
  if (lang.identifierTypes.has(pattern.type) || pattern.type === "shorthand_property_identifier_pattern") {
    return [pattern.text];
  }
  switch (pattern.type) {
    case "pair_pattern":
      return extractBindingNames(pattern.childForFieldName("value"), lang);
    case "object_assignment_pattern":
    case "assignment_pattern":
    case "default_parameter":
    case "typed_default_parameter":
      return extractBindingNames(pattern.childForFieldName("left") ?? pattern.childForFieldName("name"), lang);
    case "required_parameter":
    case "optional_parameter":
      return extractBindingNames(pattern.childForFieldName("pattern"), lang);
    case "typed_parameter":
      return extractBindingNames(pattern.namedChild(0), lang);
    case "object_pattern":
    case "array_pattern":
    case "tuple_pattern":
    case "pattern_list":
    case "formal_parameters":
    case "parameters":
    case "rest_pattern":
    case "list_splat_pattern":
    case "dictionary_splat_pattern": {
      const names: string[] = [];
      for (let i = 0; i < pattern.namedChildCount; i++) {
        names.push(...extractBindingNames(pattern.namedChild(i), lang));
      }
      return names;
    }
    default:
      return [];
  }
}

function matchesDestructuredProperty(
  pattern: SyntaxNode | null,
  localName: string,
  propertyName: string,
  lang: LoadedLanguage,
): boolean {
  if (pattern === null) return false;
  const unwrapped = unwrapExpression(pattern, lang);
  if (unwrapped.type !== "object_pattern") return false;
  for (let i = 0; i < unwrapped.namedChildCount; i++) {
    const child = unwrapped.namedChild(i);
    if (child === null) continue;
    if (child.type === "shorthand_property_identifier_pattern") {
      if (child.text === localName && child.text === propertyName) return true;
    } else if (child.type === "object_assignment_pattern") {
      const left = child.childForFieldName("left");
      if (left?.type === "shorthand_property_identifier_pattern" && left.text === localName && left.text === propertyName) {
        return true;
      }
    } else if (child.type === "pair_pattern") {
      const keyNode = child.childForFieldName("key");
      const key = keyNode?.type === "string" ? stripQuotes(keyNode.text) : keyNode?.text;
      if (key !== propertyName) continue;
      if (extractBindingNames(child.childForFieldName("value"), lang).includes(localName)) {
        return true;
      }
    }
  }
  return false;
}

function loopDeclaresBinding(node: SyntaxNode, receiverName: string, lang: LoadedLanguage): boolean {
  if (node.type === "for_statement") {
    const init = node.childForFieldName("initializer");
    if (init?.type === "lexical_declaration") {
      for (let i = 0; i < init.namedChildCount; i++) {
        const decl = init.namedChild(i);
        if (decl !== null && lang.bindingTypes.has(decl.type)) {
          if (extractBindingNames(decl.childForFieldName(lang.spec.bindingNameField), lang).includes(receiverName)) {
            return true;
          }
        }
      }
    }
    return false;
  }
  if (node.type === "for_in_statement") {
    const kind = node.childForFieldName("kind")?.text;
    const left = node.childForFieldName("left");
    if (kind === "const" || kind === "let") {
      return extractBindingNames(left, lang).includes(receiverName);
    }
    if (left?.type === "lexical_declaration") {
      for (let i = 0; i < left.namedChildCount; i++) {
        const decl = left.namedChild(i);
        if (decl !== null && lang.bindingTypes.has(decl.type)) {
          if (extractBindingNames(decl.childForFieldName(lang.spec.bindingNameField), lang).includes(receiverName)) {
            return true;
          }
        }
      }
    }
    return false;
  }
  return false;
}

function blockShadowsBinding(node: SyntaxNode, receiverName: string, lang: LoadedLanguage): boolean {
  if (lang.catchTypes.has(node.type)) {
    const param = node.childForFieldName("parameter");
    if (extractBindingNames(param, lang).includes(receiverName)) return true;
    for (let i = 0; i < node.namedChildCount; i++) {
      const child = node.namedChild(i);
      if (child?.type === "as_pattern" && extractBindingNames(child.childForFieldName("alias"), lang).includes(receiverName)) {
        return true;
      }
    }
    return false;
  }
  if (node.type === "for_statement" || node.type === "for_in_statement") {
    return loopDeclaresBinding(node, receiverName, lang);
  }
  if (!BLOCK_SCOPE_TYPES.has(node.type)) return false;
  for (let i = 0; i < node.namedChildCount; i++) {
    const stmt = node.namedChild(i);
    if (stmt === null) continue;
    if (stmt.type === "lexical_declaration") {
      for (let j = 0; j < stmt.namedChildCount; j++) {
        const decl = stmt.namedChild(j);
        if (decl !== null && lang.bindingTypes.has(decl.type)) {
          if (extractBindingNames(decl.childForFieldName(lang.spec.bindingNameField), lang).includes(receiverName)) {
            return true;
          }
        }
      }
    } else if (lang.functionTypes.has(stmt.type) || lang.classTypes.has(stmt.type)) {
      const nameNode = stmt.childForFieldName("name");
      if (nameNode !== null && nameNode.text === receiverName) return true;
    }
  }
  return false;
}

function isReceiverBoundToBridge(
  receiverName: string,
  callNode: SyntaxNode,
  lang: LoadedLanguage,
  expectedMethod?: string,
  requireUnconditional = false,
): boolean {
  let scope: SyntaxNode | null = callNode.parent;
  let crossedFunctionScope = false;
  while (scope !== null) {
    if (FUNCTION_SCOPE_TYPES.has(scope.type)) {
      const params = scope.childForFieldName("parameters") ?? scope.childForFieldName("parameter");
      if (extractBindingNames(params, lang).includes(receiverName)) return false;
      const fnName = scope.childForFieldName("name");
      if (fnName !== null && fnName.text === receiverName && scope.type === "function_expression") {
        return false;
      }
      crossedFunctionScope = true;
    } else if (lang.catchTypes.has(scope.type)) {
      const param = scope.childForFieldName("parameter");
      if (extractBindingNames(param, lang).includes(receiverName)) return false;
      for (let i = 0; i < scope.namedChildCount; i++) {
        const child = scope.namedChild(i);
        if (child?.type === "as_pattern") {
          if (extractBindingNames(child.childForFieldName("alias"), lang).includes(receiverName)) return false;
        }
      }
    } else if (scope.type === "for_statement" || scope.type === "for_in_statement") {
      if (loopDeclaresBinding(scope, receiverName, lang)) return false;
    } else if (BLOCK_SCOPE_TYPES.has(scope.type)) {
      const beforeIndex = crossedFunctionScope ? Number.POSITIVE_INFINITY : callNode.startIndex;
      const verdict = resolveBindingInBlock(scope, receiverName, beforeIndex, lang, expectedMethod, requireUnconditional);
      if (verdict !== undefined) return verdict;
    }
    scope = scope.parent;
  }
  return false;
}

function isFunctionOrProgramBlock(block: SyntaxNode): boolean {
  return block.type === "program" || (block.parent !== null && FUNCTION_SCOPE_TYPES.has(block.parent.type));
}

function resolveBindingInBlock(
  block: SyntaxNode,
  receiverName: string,
  beforeIndex: number,
  lang: LoadedLanguage,
  expectedMethod?: string,
  requireUnconditional = false,
): boolean | undefined {
  let verdict: boolean | undefined;
  const inFunctionScope = isFunctionOrProgramBlock(block);
  for (let i = 0; i < block.namedChildCount; i++) {
    let stmt = block.namedChild(i);
    if (stmt === null) continue;
    if (stmt.startIndex >= beforeIndex) break;
    if (stmt.type === "export_statement") {
      stmt = stmt.childForFieldName("declaration");
      if (stmt === null) continue;
    }

    if (VARIABLE_DECL_TYPES.has(stmt.type)) {
      for (let j = 0; j < stmt.namedChildCount; j++) {
        const declarator = stmt.namedChild(j);
        if (declarator === null || !lang.bindingTypes.has(declarator.type)) continue;
        if (declarator.endIndex > beforeIndex) continue;
        const nameNode = declarator.childForFieldName(lang.spec.bindingNameField);
        if (!extractBindingNames(nameNode, lang).includes(receiverName)) continue;
        const valueNode = declarator.childForFieldName(lang.spec.bindingValueField);
        const isLoader = valueNode !== null && isBridgeLoaderCall(unwrapExpression(valueNode, lang), lang);
        verdict =
          expectedMethod === undefined
            ? isLoader
            : isLoader && matchesDestructuredProperty(nameNode, receiverName, expectedMethod, lang);
      }
    } else if (lang.functionTypes.has(stmt.type) || lang.classTypes.has(stmt.type)) {
      const nameNode = stmt.childForFieldName("name");
      if (nameNode !== null && nameNode.text === receiverName) verdict = false;
    } else if (stmt.type === "expression_statement") {
      const expr = stmt.namedChild(0);
      if (expr !== null && lang.assignmentTypes.has(expr.type) && expr.endIndex <= beforeIndex) {
        const leftNode = expr.childForFieldName(lang.spec.assignmentLeftField);
        if (extractBindingNames(leftNode, lang).includes(receiverName)) {
          const rightNode = expr.childForFieldName(lang.spec.assignmentRightField);
          const isLoader = rightNode !== null && isBridgeLoaderCall(unwrapExpression(rightNode, lang), lang);
          verdict =
            expectedMethod === undefined
              ? isLoader
              : isLoader && matchesDestructuredProperty(leftNode, receiverName, expectedMethod, lang);
        }
      }
    } else if (stmt.endIndex <= beforeIndex) {
      const nestedReassignment = findLatestReassignment(
        stmt,
        receiverName,
        beforeIndex,
        lang,
        expectedMethod,
        inFunctionScope,
        false,
        requireUnconditional,
        !requireUnconditional && verdict === true,
      );
      if (nestedReassignment !== undefined) verdict = nestedReassignment;
    }
  }
  return verdict;
}

function findLatestReassignment(
  root: SyntaxNode,
  receiverName: string,
  beforeIndex: number,
  lang: LoadedLanguage,
  expectedMethod: string | undefined,
  inFunctionScope: boolean,
  inConditional: boolean,
  requireUnconditional: boolean,
  preserveCoreOnConditional = false,
): boolean | undefined {
  if (NESTED_SCOPE_BARRIER_TYPES.has(root.type)) return undefined;
  if (blockShadowsBinding(root, receiverName, lang)) return undefined;
  if (inFunctionScope && root.type === "variable_declaration" && root.endIndex <= beforeIndex) {
    let varVerdict: boolean | undefined;
    for (let i = 0; i < root.namedChildCount; i++) {
      const declarator = root.namedChild(i);
      if (declarator === null || !lang.bindingTypes.has(declarator.type)) continue;
      if (declarator.endIndex > beforeIndex) continue;
      const nameNode = declarator.childForFieldName(lang.spec.bindingNameField);
      if (!extractBindingNames(nameNode, lang).includes(receiverName)) continue;
      const valueNode = declarator.childForFieldName(lang.spec.bindingValueField);
      if (valueNode === null) continue;
      if (requireUnconditional && inConditional) {
        varVerdict = false;
        continue;
      }
      const isLoader = isBridgeLoaderCall(unwrapExpression(valueNode, lang), lang);
      const declVerdict =
        expectedMethod === undefined
          ? isLoader
          : isLoader && matchesDestructuredProperty(nameNode, receiverName, expectedMethod, lang);
      if (preserveCoreOnConditional && inConditional && !declVerdict) continue;
      varVerdict = declVerdict;
    }
    if (varVerdict !== undefined) return varVerdict;
  }
  const nextConditional = inConditional || CONDITIONAL_FLOW_TYPES.has(root.type);
  let verdict: boolean | undefined;
  if (
    inFunctionScope &&
    root.type === "for_in_statement" &&
    root.childForFieldName("kind")?.text === "var" &&
    root.endIndex <= beforeIndex &&
    extractBindingNames(root.childForFieldName("left"), lang).includes(receiverName)
  ) {
    if (!(preserveCoreOnConditional && nextConditional)) {
      verdict = false;
    }
  }
  if (lang.assignmentTypes.has(root.type) && root.endIndex <= beforeIndex) {
    const leftNode = root.childForFieldName(lang.spec.assignmentLeftField);
    if (extractBindingNames(leftNode, lang).includes(receiverName)) {
      if (requireUnconditional && inConditional) return false;
      const rightNode = root.childForFieldName(lang.spec.assignmentRightField);
      const isLoader = rightNode !== null && isBridgeLoaderCall(unwrapExpression(rightNode, lang), lang);
      return expectedMethod === undefined
        ? isLoader
        : isLoader && matchesDestructuredProperty(leftNode, receiverName, expectedMethod, lang);
    }
  }
  for (let i = 0; i < root.namedChildCount; i++) {
    const child = root.namedChild(i);
    if (child === null) continue;
    const childConditional =
      root.type === lang.spec.tryNodeType && child.type === "finally_clause"
        ? inConditional
        : nextConditional;
    const nested = findLatestReassignment(
      child,
      receiverName,
      beforeIndex,
      lang,
      expectedMethod,
      inFunctionScope,
      childConditional,
      requireUnconditional,
      preserveCoreOnConditional,
    );
    if (nested !== undefined) verdict = nested;
  }
  return verdict;
}

interface NodeSignals {
  readonly calls: Set<string>;
  readonly callNodes: SyntaxNode[];
  readonly constructors: Set<string>;
  readonly identifiers: Set<string>;
}

function collectCallNodes(root: SyntaxNode, lang: LoadedLanguage): SyntaxNode[] {
  const callNodes: SyntaxNode[] = [];
  const stack: SyntaxNode[] = [root];
  while (stack.length > 0) {
    const node = stack.pop()!;
    if (lang.callTypes.has(node.type)) {
      callNodes.push(node);
    }
    for (let i = node.namedChildCount - 1; i >= 0; i--) {
      const child = node.namedChild(i);
      if (child !== null) stack.push(child);
    }
  }
  return callNodes;
}

function calleesOf(callNodes: readonly SyntaxNode[]): Set<string> {
  const calls = new Set<string>();
  for (const node of callNodes) {
    const callee = node.childForFieldName("function");
    if (callee !== null) calls.add(normalizeCallee(callee.text));
  }
  return calls;
}

function collectSignals(root: SyntaxNode, lang: LoadedLanguage): NodeSignals {
  const calls = new Set<string>();
  const callNodes: SyntaxNode[] = [];
  const constructors = new Set<string>();
  const identifiers = new Set<string>();
  const stack: SyntaxNode[] = [root];
  while (stack.length > 0) {
    const node = stack.pop()!;
    if (lang.callTypes.has(node.type)) {
      callNodes.push(node);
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
  return { calls, callNodes, constructors, identifiers };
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
    for (const specifier of importsOf(source, file)) {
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

function stripQuotes(text: string): string | undefined {
  if (text.length >= 2 && ((text.startsWith('"') && text.endsWith('"')) || (text.startsWith("'") && text.endsWith("'")))) {
    return text.slice(1, -1);
  }
  return undefined;
}

function importsOf(source: string, file: string): string[] {
  const lang = languageForFile(file);
  if (lang === undefined) return [];
  parser.setLanguage(lang.language);
  const tree = parser.parse(source);
  if (tree === null) return [];
  const found: string[] = [];
  try {
    const stack: SyntaxNode[] = [tree.rootNode];
    while (stack.length > 0) {
      const node = stack.pop()!;
      if (node.type === "import_statement" || node.type === "export_statement") {
        const sourceNode = node.childForFieldName("source");
        const specifier = sourceNode?.type === "string" ? stripQuotes(sourceNode.text) : undefined;
        if (specifier !== undefined && specifier.startsWith(".")) found.push(specifier);
      } else if (node.type === "call_expression") {
        const callee = node.childForFieldName("function");
        if (callee !== null && (callee.text === "require" || callee.text === "import")) {
          const args = node.childForFieldName("arguments");
          const firstArg = args?.namedChild(0);
          const specifier = firstArg?.type === "string" ? stripQuotes(firstArg.text) : undefined;
          if (specifier !== undefined && specifier.startsWith(".")) found.push(specifier);
        }
      } else if (node.type === "import_from_statement") {
        const mod = node.childForFieldName("module_name");
        if (mod?.type === "relative_import" && mod.text.startsWith(".")) {
          found.push(mod.text);
        }
      }
      for (let i = node.namedChildCount - 1; i >= 0; i--) {
        const child = node.namedChild(i);
        if (child !== null) stack.push(child);
      }
    }
  } finally {
    tree.delete();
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
