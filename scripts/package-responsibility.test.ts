// A migrated package holds no protocol engine and cannot fall back to one
// (flyingrobots/parley-vous#314). The check walks production modules. A planted copy of a
// protocol rule fails. The migrated TypeScript package passes. Unmigrated packages are out of
// scope.
import { expect, test } from "bun:test";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { checkPackage } from "./package-responsibility.ts";

const ROOT = join(import.meta.dir, "..");
const FIXTURES = join(import.meta.dir, "fixtures", "package-responsibility");

test("a planted copy of the invocation rule fails the responsibility check", () => {
  const findings = checkPackage(join(FIXTURES, "planted-rule"));
  expect(findings.length).toBeGreaterThan(0);
  expect(findings.some((finding) => finding.rule === "inv")).toBe(true);
});

test("a planted fallback to a local rule after the core cannot be loaded fails the check", () => {
  const findings = checkPackage(join(FIXTURES, "planted-fallback"));
  expect(findings.length).toBeGreaterThan(0);
  expect(findings.some((finding) => finding.rule === "fallback")).toBe(true);
});

test("a wrapper named openOne that decides locally without calling the core fails the check", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(join(dir, "index.ts"), "export function openOne(id: string) { return { id, outcome: 'run_not_found' }; }\n");
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "drill-down")).toBe(true);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("variable-bound arrow functions and function expressions are inspected as wrappers", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-expr-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(
      join(dir, "index.ts"),
      [
        "export const openOne = (id: string) => ({ id, outcome: 'run_not_found' });",
        "export const computeInv = function (pre: string) { return createHash(pre); };",
        "",
      ].join("\n"),
    );
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "drill-down")).toBe(true);
    expect(findings.some((finding) => finding.rule === "inv")).toBe(true);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("local require('./...') calls are followed when walking production modules", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-req-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", main: "./index.js" }));
    writeFileSync(join(dir, "index.js"), "const helper = require('./helper');\nmodule.exports = { helper };\n");
    writeFileSync(join(dir, "helper.js"), "function chooseLocation() { return 'local'; }\nmodule.exports = { chooseLocation };\n");
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "placement" && finding.file === "helper.js")).toBe(true);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("a bridge export call inside try fails when the bridge was loaded before try and catch falls back locally", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-bridge-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(
      join(dir, "index.ts"),
      [
        "export async function run(pre: string, loadWriterBridge: () => Promise<{ computeInv(p: string): string }>) {",
        "  const bridge = await loadWriterBridge();",
        "  try {",
        "    return bridge.computeInv(pre);",
        "  } catch {",
        "    return localInv(pre);",
        "  }",
        "}",
        "",
      ].join("\n"),
    );
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "fallback")).toBe(true);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("a planted Python local function and core fallback fail the check", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-py-"));
  try {
    mkdirSync(join(dir, "src"), { recursive: true });
    writeFileSync(
      join(dir, "src", "inv.py"),
      [
        "def computeInv(pre):",
        "    return createHash(pre)",
        "",
        "def invFromCoreOrLocal(pre, load):",
        "    try:",
        "        return load().inv(pre)",
        "    except Exception:",
        "        return localInv(pre)",
        "",
      ].join("\n"),
    );
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "inv" && finding.file === "src/inv.py")).toBe(true);
    expect(findings.some((finding) => finding.rule === "fallback" && finding.file === "src/inv.py")).toBe(true);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("the migrated TypeScript package passes the responsibility check", () => {
  const findings = checkPackage(join(ROOT, "packages", "parley-vous"));
  expect(findings).toEqual([]);
});

test("the architecture page links to the responsibility check", () => {
  const page = readFileSync(join(ROOT, "docs", "ARCHITECTURE.md"), "utf8");
  expect(page).toContain("scripts/package-responsibility.ts");
});

test("bridge bindings are resolved within their lexical scope and respect shadowing", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-scope-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(
      join(dir, "index.ts"),
      [
        "export function first(loadWriterBridge: () => { read(): string }) {",
        "  const bridge = loadWriterBridge();",
        "  return bridge.read();",
        "}",
        "export function read(bridge: { read(): string }) {",
        "  try {",
        "    return bridge.read();",
        "  } catch (e) {",
        "    return JSON.stringify(e);",
        "  }",
        "}",
        "export function unrelated() {",
        "  const bridge = { read: () => 'ok' };",
        "  try {",
        "    return bridge.read();",
        "  } catch (e) {",
        "    return JSON.stringify(e);",
        "  }",
        "}",
        "",
      ].join("\n"),
    );
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "fallback")).toBe(false);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("destructured bridge exports (shorthand and aliased) are tracked for fallback detection", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-destructure-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(
      join(dir, "index.ts"),
      [
        "export async function shorthand(pre: string, loadWriterBridge: () => Promise<{ computeInv(p: string): string }>) {",
        "  const { computeInv } = await loadWriterBridge();",
        "  try {",
        "    return computeInv(pre);",
        "  } catch {",
        "    return JSON.stringify({});",
        "  }",
        "}",
        "",
      ].join("\n"),
    );
    expect(checkPackage(dir).some((finding) => finding.rule === "fallback")).toBe(true);

    writeFileSync(
      join(dir, "index.ts"),
      [
        "export async function aliased(pre: string, loadWriterBridge: () => Promise<{ computeInv(p: string): string }>) {",
        "  const { computeInv: local } = await loadWriterBridge();",
        "  try {",
        "    return local(pre);",
        "  } catch {",
        "    return JSON.stringify({});",
        "  }",
        "}",
        "",
      ].join("\n"),
    );
    expect(checkPackage(dir).some((finding) => finding.rule === "fallback")).toBe(true);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("delegated wrappers accept calls through aliased bridge bindings", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-alias-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(
      join(dir, "index.ts"),
      [
        "declare function loadWriterBridge(ports: unknown): { openStandalone(req: Uint8Array): Uint8Array };",
        "declare const ports: unknown;",
        "const reader = loadWriterBridge(ports);",
        "export const openOne = (request: Uint8Array) => reader.openStandalone(request);",
        "",
      ].join("\n"),
    );
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "drill-down")).toBe(false);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("non-core reassignment invalidates bridge provenance before try", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-reassign-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(
      join(dir, "index.ts"),
      [
        "export function run(loadWriterBridge: () => { serialize(): string }, localFormatter: { serialize(): string }) {",
        "  let bridge = loadWriterBridge();",
        "  bridge = localFormatter;",
        "  try {",
        "    return bridge.serialize();",
        "  } catch {",
        "    return JSON.stringify({});",
        "  }",
        "}",
        "",
      ].join("\n"),
    );
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "fallback")).toBe(false);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("function values assigned to existing variables are inspected", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-assign-fn-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(
      join(dir, "index.ts"),
      [
        "let computeInv: any;",
        "computeInv = function (pre: string) { return createHash(pre); };",
        "let chooseLocation: any;",
        "chooseLocation = function () { return 'local'; };",
        "export { computeInv, chooseLocation };",
        "",
      ].join("\n"),
    );
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "inv")).toBe(true);
    expect(findings.some((finding) => finding.rule === "placement")).toBe(true);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("callStandaloneBridge result bytes are not treated as a bridge receiver", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-bytes-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(
      join(dir, "index.ts"),
      [
        "declare function callStandaloneBridge(ports: unknown): Uint8Array;",
        "declare function formatByte(acc: string, b: number): string;",
        "export function run(ports: unknown) {",
        "  const bytes = callStandaloneBridge(ports);",
        "  try {",
        "    return bytes.reduce(formatByte, '');",
        "  } catch {",
        "    return JSON.stringify([...bytes]);",
        "  }",
        "}",
        "",
      ].join("\n"),
    );
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "fallback")).toBe(false);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("commented-out and template-string require calls are ignored when walking production modules", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-req-comment-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", main: "./index.js" }));
    writeFileSync(
      join(dir, "index.js"),
      [
        "// require('./unused')",
        "const note = `require('./unused')`;",
        "module.exports = { note };",
        "",
      ].join("\n"),
    );
    writeFileSync(join(dir, "unused.js"), "function chooseLocation() { return 'local'; }\nmodule.exports = { chooseLocation };\n");
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.file === "unused.js")).toBe(false);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("captured bridge bindings initialized after an arrow declaration are resolved", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-forward-capture-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(
      join(dir, "index.ts"),
      [
        "declare function loadWriterBridge(): { openStandalone(req: Uint8Array): Uint8Array };",
        "export const openOne = (request: Uint8Array) => reader.openStandalone(request);",
        "const reader = loadWriterBridge();",
        "",
      ].join("\n"),
    );
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "drill-down")).toBe(false);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("assignments to shadowed block-local bindings do not update outer provenance", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-shadow-block-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(
      join(dir, "index.ts"),
      [
        "export function run(loadWriterBridge: () => { render(): string }, localFormatter: { render(): string }) {",
        "  let formatter = localFormatter;",
        "  {",
        "    let formatter;",
        "    formatter = loadWriterBridge();",
        "  }",
        "  try {",
        "    return formatter.render();",
        "  } catch (e) {",
        "    return JSON.stringify(e);",
        "  }",
        "}",
        "",
      ].join("\n"),
    );
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "fallback")).toBe(false);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("delegated wrappers accept calls through destructured bridge exports", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-destructured-delegate-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(
      join(dir, "index.ts"),
      [
        "declare function loadWriterBridge(): { openStandalone(req: Uint8Array): Uint8Array };",
        "const { openStandalone } = loadWriterBridge();",
        "export const openOne = (request: Uint8Array) => openStandalone(request);",
        "",
      ].join("\n"),
    );
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "drill-down")).toBe(false);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("loop-local lexical bindings shadow outer bridge bindings", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-loop-shadow-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(
      join(dir, "index.ts"),
      [
        "declare function loadWriterBridge(): { render(): string };",
        "declare const localReaders: { render(): string }[];",
        "export function runForOf() {",
        "  const reader = loadWriterBridge();",
        "  for (const reader of localReaders) {",
        "    try {",
        "      reader.render();",
        "    } catch (e) {",
        "      JSON.stringify(e);",
        "    }",
        "  }",
        "}",
        "export function runForInit() {",
        "  const reader = loadWriterBridge();",
        "  for (let reader = localReaders[0]; reader; ) {",
        "    try {",
        "      reader.render();",
        "    } catch (e) {",
        "      JSON.stringify(e);",
        "    }",
        "    break;",
        "  }",
        "}",
        "",
      ].join("\n"),
    );
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "fallback")).toBe(false);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("delegated wrappers reject nested receivers rooted at a bridge binding", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-nested-receiver-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(
      join(dir, "index.ts"),
      [
        "declare function loadWriterBridge(): { local: { openStandalone(req: Uint8Array): Uint8Array } };",
        "declare function localEngine(req: Uint8Array): Uint8Array;",
        "const reader = loadWriterBridge();",
        "reader.local = { openStandalone: (request) => localEngine(request) };",
        "export function openOne(request: Uint8Array) {",
        "  return reader.local.openStandalone(request);",
        "}",
        "",
      ].join("\n"),
    );
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "drill-down")).toBe(true);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("delegated wrappers reject conditional bridge provenance", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-cond-prov-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(
      join(dir, "index.ts"),
      [
        "declare function loadWriterBridge(): { openStandalone(req: Uint8Array): Uint8Array };",
        "declare const localReader: { openStandalone(req: Uint8Array): Uint8Array };",
        "declare const useCore: boolean;",
        "let reader = localReader;",
        "if (useCore) reader = loadWriterBridge();",
        "export function openOne(request: Uint8Array) {",
        "  return reader.openStandalone(request);",
        "}",
        "",
      ].join("\n"),
    );
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "drill-down")).toBe(true);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("delegated wrappers reject conditional non-core reassignment of a bridge binding", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-cond-override-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(
      join(dir, "index.ts"),
      [
        "declare function loadWriterBridge(): { openStandalone(req: Uint8Array): Uint8Array };",
        "declare const localReader: { openStandalone(req: Uint8Array): Uint8Array };",
        "declare const useLocal: boolean;",
        "let reader = loadWriterBridge();",
        "if (useLocal) reader = localReader;",
        "export function openOne(request: Uint8Array) {",
        "  return reader.openStandalone(request);",
        "}",
        "",
      ].join("\n"),
    );
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "drill-down")).toBe(true);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("nested function-scoped var declarations shadow outer bridge bindings", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-var-hoist-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(
      join(dir, "index.ts"),
      [
        "declare function loadWriterBridge(): { render(): string };",
        "declare const localFormatter: { render(): string };",
        "const reader = loadWriterBridge();",
        "export function run() {",
        "  if (true) {",
        "    var reader = localFormatter;",
        "  }",
        "  try {",
        "    reader.render();",
        "  } catch (e) {",
        "    JSON.stringify(e);",
        "  }",
        "}",
        "",
      ].join("\n"),
    );
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "fallback")).toBe(false);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("uninitialized var redeclaration preserves bridge provenance", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-var-uninit-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(
      join(dir, "index.ts"),
      [
        "declare function loadWriterBridge(): { render(): string };",
        "export function run() {",
        "  var reader = loadWriterBridge();",
        "  {",
        "    var reader;",
        "  }",
        "  try {",
        "    reader.render();",
        "  } catch (e) {",
        "    JSON.stringify(e);",
        "  }",
        "}",
        "",
      ].join("\n"),
    );
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "fallback")).toBe(true);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("conditional nested var non-core write retains possible core provenance for fallback detection", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-var-cond-fallback-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(
      join(dir, "index.ts"),
      [
        "declare function loadWriterBridge(): { render(): string };",
        "declare const localFormatter: { render(): string };",
        "declare const useLocal: boolean;",
        "export function run() {",
        "  var reader = loadWriterBridge();",
        "  if (useLocal) {",
        "    var reader = localFormatter;",
        "  }",
        "  try {",
        "    reader.render();",
        "  } catch (e) {",
        "    JSON.stringify(e);",
        "  }",
        "}",
        "",
      ].join("\n"),
    );
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "fallback")).toBe(true);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("for...of var loop binding still inspects body writes for bridge provenance", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-var-forof-body-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(
      join(dir, "index.ts"),
      [
        "declare function loadWriterBridge(): { render(): string };",
        "declare const readers: Array<{ render(): string }>;",
        "export function run() {",
        "  var reader;",
        "  for (var reader of readers) {",
        "    reader = loadWriterBridge();",
        "  }",
        "  try {",
        "    reader.render();",
        "  } catch (e) {",
        "    JSON.stringify(e);",
        "  }",
        "}",
        "",
      ].join("\n"),
    );
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "fallback")).toBe(true);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("delegated wrappers preserve unconditional bridge provenance in finally blocks", () => {
  const dir = mkdtempSync(join(tmpdir(), "pv-resp-finally-bridge-"));
  try {
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "fake", exports: { ".": "./index.ts" } }));
    writeFileSync(
      join(dir, "index.ts"),
      [
        "declare function initialize(): void;",
        "declare function loadWriterBridge(): { openStandalone(req: Uint8Array): Uint8Array };",
        "let reader: { openStandalone(req: Uint8Array): Uint8Array };",
        "try {",
        "  initialize();",
        "} finally {",
        "  reader = loadWriterBridge();",
        "}",
        "export function openOne(request: Uint8Array) {",
        "  return reader.openStandalone(request);",
        "}",
        "",
      ].join("\n"),
    );
    const findings = checkPackage(dir);
    expect(findings.some((finding) => finding.rule === "drill-down")).toBe(false);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
