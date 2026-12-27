import { describe, expect, test } from "bun:test";
import {
  ALL_TRUE,
  classifyFile,
  classifyFiles,
  computeBlastRadius,
  extractFootprintFiles,
  formatGithubOutputs,
} from "./ci-blast-radius.ts";

describe("ci-blast-radius", () => {
  test("push event always enables all flags", () => {
    const result = computeBlastRadius({ eventName: "push", baseRef: "main" });
    expect(result.flags).toEqual(ALL_TRUE);
    expect(result.source).toBe("all-true-event");
  });

  test("missing base ref on pull_request fails safe to all flags", () => {
    const result = computeBlastRadius({ eventName: "pull_request", baseRef: "" });
    expect(result.flags).toEqual(ALL_TRUE);
    expect(result.source).toBe("all-true-missing-range");
  });

  test("bad git range fails safe to all flags", () => {
    const result = computeBlastRadius({
      eventName: "pull_request",
      baseRef: "nonexistent-ref-for-blast-radius-test",
      headRef: "HEAD",
      useFootprint: false,
    });
    expect(result.flags).toEqual(ALL_TRUE);
    expect(result.source).toBe("all-true-git-error");
  });

  test("workflow changes fail safe to all flags", () => {
    expect(classifyFile(".github/workflows/checks.yml")).toBeNull();
    const { flags } = classifyFiles([".github/workflows/checks.yml"]);
    expect(flags).toEqual(ALL_TRUE);
  });

  test("root manifest and lockfile changes fail safe to all flags", () => {
    for (const file of ["Cargo.toml", "Cargo.lock", "package.json", "bun.lock", "rust-toolchain.toml"]) {
      expect(classifyFile(file), file).toBeNull();
      expect(classifyFiles([file]).flags, file).toEqual(ALL_TRUE);
    }
  });

  test("unknown path fails safe to all flags", () => {
    expect(classifyFile("mystery/new-system.xyz")).toBeNull();
    const { flags } = classifyFiles(["docs/README.md", "mystery/new-system.xyz"]);
    expect(flags).toEqual(ALL_TRUE);
  });

  test("empty file list fails safe to all flags", () => {
    expect(classifyFiles([]).flags).toEqual(ALL_TRUE);
  });

  test("non-generator TypeScript script skips cargo, spec_gen, oldest_bun, and installed_integration", () => {
    for (const path of [
      "scripts/doctor.ts",
      "scripts/ci-blast-radius.ts",
      "scripts/ci-blast-radius.test.ts",
      "scripts/package-responsibility.ts",
      "scripts/package-responsibility.test.ts",
      "scripts/receipt-retention.test.ts",
    ]) {
      const { flags } = classifyFiles([path]);
      expect(flags, path).toEqual({
        rust: false,
        wasm: true,
        ts: true,
        python: false,
        spec_gen: false,
        native_dir: true,
        installed_integration: false,
        oldest_bun: false,
      });
    }
  });

  test("unknown scripts and core-packing scripts fail safe to all flags", () => {
    for (const path of [
      "scripts/unknown-new-tool.ts",
      "scripts/pack-core.ts",
      "scripts/core-artifact.ts",
    ]) {
      expect(classifyFile(path), path).toBeNull();
      expect(classifyFiles([path]).flags, path).toEqual(ALL_TRUE);
    }
  });

  test("check-installed-integration.py runs wasm and installed_integration without full cargo, spec_gen, or oldest_bun", () => {
    const { flags } = classifyFiles(["scripts/check-installed-integration.py"]);
    expect(flags).toEqual({
      rust: false,
      wasm: true,
      ts: false,
      python: true,
      spec_gen: false,
      native_dir: true,
      installed_integration: true,
      oldest_bun: false,
    });
  });

  test("spec, schemas, generated, and wesley-parley-vous enable spec_gen", () => {
    for (const path of [
      "spec/parley-vous.graphql",
      "schemas/parley-vous.end.schema.json",
      "generated/manifest.json",
      "crates/wesley-parley-vous/src/lib.rs",
    ]) {
      const { flags } = classifyFiles([path]);
      expect(flags.spec_gen, path).toBe(true);
      expect(flags.rust, path).toBe(true);
      expect(flags.wasm, path).toBe(true);
    }
  });

  test("executable doc contracts trigger cargo and wasm-host-tests", () => {
    for (const path of ["docs/ARCHITECTURE.md", "docs/rfc/0001-example.md"]) {
      const { flags } = classifyFiles([path]);
      expect(flags, path).toEqual({
        rust: true,
        wasm: true,
        ts: true,
        python: false,
        spec_gen: false,
        native_dir: true,
        installed_integration: true,
        oldest_bun: false,
      });
    }
    const specDoc = classifyFiles(["spec/parley-vous-v0.3.md"]).flags;
    expect(specDoc.rust).toBe(true);
    expect(specDoc.wasm).toBe(true);
    expect(specDoc.installed_integration).toBe(true);
  });

  test("docs-only changes skip cargo, spec_gen, oldest_bun, and installed_integration while keeping checks artifacts", () => {
    const { flags } = classifyFiles(["README.md", "docs/notes.md"]);
    expect(flags).toEqual({
      rust: false,
      wasm: true,
      ts: true,
      python: false,
      spec_gen: false,
      native_dir: true,
      installed_integration: false,
      oldest_bun: false,
    });
  });

  test("package changes enable oldest_bun", () => {
    for (const path of [
      "packages/parley-vous/src/index.ts",
      "crates/parley-vous-core/src/lib.rs",
    ]) {
      const { flags } = classifyFiles([path]);
      expect(flags.oldest_bun, path).toBe(true);
    }
  });

  test("extractFootprintFiles pulls file paths from footprint 0.8.x composition and blast_radius JSONL", () => {
    expect(extractFootprintFiles("not json\n")).toBeNull();
    const jsonl = [
      JSON.stringify({ event: "run", seq: 0 }),
      JSON.stringify({
        event: "result",
        hunk_placements: { files: [{ path: "scripts/doctor.ts" }] },
        config_placements: { files: [{ path: "generated/manifest.json" }] },
        markdown_placements: { files: [{ path: "docs/ARCHITECTURE.md" }] },
      }),
      JSON.stringify({
        event: "result",
        exports: {
          call_site_systems: {
            systems: [{ name: "packages", sites: [{ file: "packages/parley-vous/src/index.ts" }] }],
          },
        },
      }),
    ].join("\n");
    expect(extractFootprintFiles(jsonl)?.sort()).toEqual([
      "docs/ARCHITECTURE.md",
      "generated/manifest.json",
      "packages/parley-vous/src/index.ts",
      "scripts/doctor.ts",
    ]);
  });

  test("formatGithubOutputs writes all eight boolean outputs", () => {
    const out = formatGithubOutputs({
      rust: false,
      wasm: true,
      ts: true,
      python: false,
      spec_gen: false,
      native_dir: true,
      installed_integration: false,
      oldest_bun: false,
    });
    expect(out).toBe(
      [
        "rust=false",
        "wasm=true",
        "ts=true",
        "python=false",
        "spec_gen=false",
        "native_dir=true",
        "installed_integration=false",
        "oldest_bun=false",
      ].join("\n") + "\n",
    );
  });
});
