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
