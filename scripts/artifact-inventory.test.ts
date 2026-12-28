import { describe, expect, test } from "bun:test";
import { join, resolve } from "node:path";
import {
  INCLUSION_REASONS,
  dependencyFootprintOf,
  loadInventoryManifest,
  validateInventoryManifest,
  verifyArtifactInventory,
} from "./artifact-inventory.ts";

const REPO = resolve(import.meta.dir, "..");
const FAKE_SHA = "0".repeat(64);

const MANIFEST_PATHS = [
  "packages/parley-vous/artifact-inventory.json",
  "packages/parley-vous-py/artifact-inventory.json",
  "crates/parley-vous-core/artifact-inventory.json",
  "crates/parley-vous/artifact-inventory.json",
] as const;

describe("artifact-inventory manifests (flyingrobots/parley-vous#683)", () => {
  test("every checked-in manifest validates against the closed §2 reason set without broad directory globs", () => {
    for (const rel of MANIFEST_PATHS) {
      const m = loadInventoryManifest(join(REPO, rel));
      expect(m.exact && Object.keys(m.exact).length, rel).toBeGreaterThan(0);
      for (const reason of Object.values(m.exact)) {
        expect(INCLUSION_REASONS, `${rel}: ${reason}`).toContain(reason);
      }
      for (const pat of m.patterns) {
        expect(pat.glob, `${rel}: broad glob`).not.toMatch(/^(src|native)\/\*\*?$/);
      }
    }
  });

  test("rejects invalid §2 inclusion reason during validation", () => {
    expect(() =>
      validateInventoryManifest(
        { artifact: "x", kind: "npm", exact: { "a.js": "not-a-reason" }, patterns: [], required: [] },
        "inline",
      ),
    ).toThrow(/invalid §2 inclusion reason/);
  });

  test("accepts clean npm file set including native platform binaries and wasm core", () => {
    const manifest = loadInventoryManifest(join(REPO, "packages/parley-vous/artifact-inventory.json"));
    const files = [
      ...manifest.required.map((path) => ({ path, sha256: FAKE_SHA, bytes: 100 })),
      { path: "native/darwin-arm64.node", sha256: FAKE_SHA, bytes: 500 },
      { path: "native/darwin-arm64.node.sha256", sha256: FAKE_SHA, bytes: 64 },
      { path: "native/linux-x64.node", sha256: FAKE_SHA, bytes: 500 },
      { path: "native/linux-x64.node.sha256", sha256: FAKE_SHA, bytes: 64 },
    ];
    const res = verifyArtifactInventory(manifest, files);
    expect(res.passed).toBe(true);
    expect(res.unexpected).toEqual([]);
    expect(res.missing).toEqual([]);
    expect(res.entries.find((e) => e.path === "core/parley-vous.wasm")?.reason).toBe("wasm-core");
    expect(res.entries.find((e) => e.path === "native/darwin-arm64.node")?.reason).toBe("native-binary");
    expect(res.unpacked_bytes).toBe(manifest.required.length * 100 + 1128);
  });

  test("negative control: rejects injected unused file and missing core/parley-vous.wasm", () => {
    const manifest = loadInventoryManifest(join(REPO, "packages/parley-vous/artifact-inventory.json"));
    const files = [
      ...manifest.required
        .filter((p) => p !== "core/parley-vous.wasm")
        .map((path) => ({ path, sha256: FAKE_SHA, bytes: 10 })),
      { path: "src/unused-helper.ts", sha256: FAKE_SHA, bytes: 42 },
    ];
    const res = verifyArtifactInventory(manifest, files);
    expect(res.passed).toBe(false);
    expect(res.unexpected).toEqual(["src/unused-helper.ts"]);
    expect(res.missing).toEqual(["core/parley-vous.wasm"]);
  });

  test("wheel manifest matches dist-info metadata and rejects stray Python module", () => {
    const manifest = loadInventoryManifest(join(REPO, "packages/parley-vous-py/artifact-inventory.json"));
    const files = [
      ...manifest.required.map((path) => ({ path, sha256: FAKE_SHA, bytes: 10 })),
      { path: "parley_vous_py-0.3.0.dist-info/METADATA", sha256: FAKE_SHA, bytes: 20 },
      { path: "parley_vous/stray.py", sha256: FAKE_SHA, bytes: 5 },
    ];
    const res = verifyArtifactInventory(manifest, files);
    expect(res.passed).toBe(false);
    expect(res.entries.find((e) => e.path === "parley_vous_py-0.3.0.dist-info/METADATA")?.reason).toBe("manifest");
    expect(res.unexpected).toEqual(["parley_vous/stray.py"]);
  });

  test("dependencyFootprintOf summarizes npm and wheel dependencies", () => {
    expect(dependencyFootprintOf("npm", { dependencies: { ajv: "^8.17.1", "@scope/a": "1.0.0" } })).toEqual({
      count: 2,
      dependencies: [
        { name: "@scope/a", spec: "1.0.0" },
        { name: "ajv", spec: "^8.17.1" },
      ],
    });
    expect(dependencyFootprintOf("wheel", {}, { project: { dependencies: ["wasmtime>=25"] } })).toEqual({
      count: 1,
      dependencies: [{ name: "wasmtime", spec: "wasmtime>=25" }],
    });
  });
});
