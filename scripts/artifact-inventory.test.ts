import { afterAll, describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import {
  INCLUSION_REASONS,
  dependencyFootprintOf,
  loadInventoryManifest,
  validateInventoryManifest,
  verifyArtifactInventory,
} from "./artifact-inventory.ts";
import {
  REQUIRED_CORE_MEMBERS,
  buildPyWheel,
  verifyPyWheel,
} from "./build-py-wheel.ts";

const REPO = resolve(import.meta.dir, "..");
const FAKE_SHA = "0".repeat(64);
const scratch = mkdtempSync(join(tmpdir(), "parley-artifact-inventory-test-"));
afterAll(() => rmSync(scratch, { recursive: true, force: true }));

function cargoPackageList(pkg: string): string[] {
  const res = spawnSync(
    "cargo",
    ["package", "--list", "--locked", "--offline", "--allow-dirty", "-p", pkg],
    { cwd: REPO, encoding: "utf8" },
  );
  if (res.status !== 0) {
    throw new Error(
      `cargo package --list failed for ${pkg} (status ${String(res.status)}): ${(res.stderr || res.stdout || res.error?.message || "").trim()}`,
    );
  }
  return res.stdout
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line.length > 0);
}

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

  // Oracle: packages/parley-vous-py/pyproject.toml (`name = "parley-vous"`) and scripts/build-py-wheel.ts.
  // Bisect-safe RED (#803): fails on unfixed packages/parley-vous-py/artifact-inventory.json.
  test.failing("real built Python wheel passes packages/parley-vous-py/artifact-inventory.json with zero unexpected or missing files", () => {
    const manifest = loadInventoryManifest(join(REPO, "packages/parley-vous-py/artifact-inventory.json"));
    const outDir = mkdtempSync(join(scratch, "wheel-"));
    const wheelPath = buildPyWheel(REPO, outDir, { allowMissingCore: true });
    const verified = verifyPyWheel(wheelPath, { requireCore: false });
    expect(verified.name).toBe("parley-vous");
    const distInfoPrefix = `parley_vous-${verified.version}.dist-info/`;
    const distInfoMembers = verified.members.filter((m) => m.startsWith(distInfoPrefix));
    expect(distInfoMembers.length).toBeGreaterThanOrEqual(5);
    expect(distInfoMembers).toContain(`${distInfoPrefix}METADATA`);
    expect(distInfoMembers).toContain(`${distInfoPrefix}RECORD`);
    expect(distInfoMembers).toContain(`${distInfoPrefix}WHEEL`);
    expect(distInfoMembers).toContain(`${distInfoPrefix}licenses/LICENSE`);
    expect(distInfoMembers).toContain(`${distInfoPrefix}licenses/NOTICE`);

    const memberSet = new Set(verified.members);
    const files = [
      ...verified.members.map((path) => ({ path, sha256: FAKE_SHA, bytes: 100 })),
      ...REQUIRED_CORE_MEMBERS.filter((path) => !memberSet.has(path)).map((path) => ({
        path,
        sha256: FAKE_SHA,
        bytes: 200,
      })),
    ];
    const res = verifyArtifactInventory(manifest, files);
    expect(res.unexpected).toEqual([]);
    expect(res.missing).toEqual([]);
    expect(res.passed).toBe(true);
    expect(res.entries.find((e) => e.path === `${distInfoPrefix}METADATA`)?.reason).toBe("manifest");
    expect(res.entries.find((e) => e.path === `${distInfoPrefix}licenses/LICENSE`)?.reason).toBe("legal");
    expect(res.entries.find((e) => e.path === "parley_vous/core/parley-vous.wasm")?.reason).toBe("wasm-core");
    expect(res.entries.find((e) => e.path === "parley_vous_messages.pyi")?.reason).toBe("type-declaration");
  }, 30_000);

  // Oracle: PR #773 renamed the PyPI distribution from parley-vous-py to parley-vous; legacy dist-info must be rejected.
  // Bisect-safe RED (#803): fails on unfixed packages/parley-vous-py/artifact-inventory.json.
  test.failing("wheel manifest rejects legacy parley_vous_py-*.dist-info metadata paths", () => {
    const manifest = loadInventoryManifest(join(REPO, "packages/parley-vous-py/artifact-inventory.json"));
    const files = [
      ...manifest.required.map((path) => ({ path, sha256: FAKE_SHA, bytes: 10 })),
      { path: "parley_vous_py-0.4.0.dist-info/METADATA", sha256: FAKE_SHA, bytes: 20 },
      { path: "parley_vous_py-0.4.0.dist-info/licenses/LICENSE", sha256: FAKE_SHA, bytes: 20 },
    ];
    const res = verifyArtifactInventory(manifest, files);
    expect(res.passed).toBe(false);
    expect(res.unexpected).toEqual([
      "parley_vous_py-0.4.0.dist-info/METADATA",
      "parley_vous_py-0.4.0.dist-info/licenses/LICENSE",
    ]);
  });

  // Oracle: real `cargo package --list --locked` output for parley-vous-core (including schema-data/** and all src/**).
  // Bisect-safe RED (#803): fails on unfixed crates/parley-vous-core/artifact-inventory.json.
  test.failing("parley-vous-core crate manifest matches cargo package --list --locked with zero unexpected or missing files", () => {
    const manifest = loadInventoryManifest(join(REPO, "crates/parley-vous-core/artifact-inventory.json"));
    const listed = cargoPackageList("parley-vous-core");
    expect(listed.length).toBeGreaterThan(200);
    expect(listed).toContain("schema-data/generated/manifest.json");
    expect(listed).not.toContain("artifact-inventory.json");

    const files = listed.map((path) => ({ path, sha256: FAKE_SHA, bytes: 100 }));
    const res = verifyArtifactInventory(manifest, files);
    expect(res.unexpected).toEqual([]);
    expect(res.missing).toEqual([]);
    expect(res.passed).toBe(true);

    const listedSet = new Set(listed);
    // `.cargo_vcs_info.json` is omitted by Cargo when the worktree is dirty, so allow it in `exact`.
    const staleExact = Object.keys(manifest.exact).filter(
      (path) => path !== ".cargo_vcs_info.json" && !listedSet.has(path),
    );
    expect(staleExact).toEqual([]);
  }, 30_000);

  // Oracle: real `cargo package --list --locked` output for parley-vous (including examples/ and tests/ if packed).
  // Bisect-safe RED (#803): fails on unfixed crates/parley-vous/artifact-inventory.json.
  test.failing("parley-vous crate manifest matches cargo package --list --locked with zero unexpected or missing files", () => {
    const manifest = loadInventoryManifest(join(REPO, "crates/parley-vous/artifact-inventory.json"));
    const listed = cargoPackageList("parley-vous");
    expect(listed.length).toBeGreaterThan(20);
    expect(listed).toContain("core-identity.json");
    expect(listed).not.toContain("artifact-inventory.json");

    const files = listed.map((path) => ({ path, sha256: FAKE_SHA, bytes: 100 }));
    const res = verifyArtifactInventory(manifest, files);
    expect(res.unexpected).toEqual([]);
    expect(res.missing).toEqual([]);
    expect(res.passed).toBe(true);

    const listedSet = new Set(listed);
    const staleExact = Object.keys(manifest.exact).filter(
      (path) => path !== ".cargo_vcs_info.json" && !listedSet.has(path),
    );
    expect(staleExact).toEqual([]);
  }, 30_000);
});
