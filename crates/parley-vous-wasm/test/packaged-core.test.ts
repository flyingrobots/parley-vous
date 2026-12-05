// Exercise the Linux CI build as a consumer would: stage it, pack with npm, verify the archive
// against the release tree, then load the extracted tarball with the real Bun host.
import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { loadBundledCore } from "../../../packages/parley-vous/src/core-loader.ts";
import { checkCoreArchive } from "../../../scripts/core-artifact.ts";
import { packCore } from "../../../scripts/pack-core.ts";
import { MemoryHost } from "./memory-host.ts";
import { envPath, missingInput } from "./required.ts";
import { instantiate } from "./stub-host.ts";

const modulePath = envPath("PARLEY_VOUS_WASM_MODULE");
if (modulePath === undefined) {
  missingInput("PARLEY_VOUS_WASM_MODULE", "the packaged bridge identity");
} else {
  test("the packed module and both generated schema sets are independently pinned", () => {
    const dir = mkdtempSync(join(tmpdir(), "pv-core-packed-"));
    try {
      const repo = resolve(import.meta.dir, "../../..");
      const pkg = join(dir, "packages/parley-vous");
      const staged = join(pkg, "core");
      packCore(repo, modulePath, staged);
      for (const path of ["generated/manifest.json", "crates/parley-vous-core/Cargo.toml"]) {
        mkdirSync(join(dir, path, ".."), { recursive: true });
        cpSync(join(repo, path), join(dir, path));
      }
      writeFileSync(join(pkg, "package.json"), JSON.stringify({ name: "identity-fixture", version: "0.0.1", files: ["core"] }));
      const pack = spawnSync("npm", ["pack", "--ignore-scripts", "--pack-destination", dir], { cwd: pkg, encoding: "utf8" });
      expect(pack.status).toBe(0);
      const archive = join(dir, "identity-fixture-0.0.1.tgz");
      checkCoreArchive(dir, archive);
      expect(spawnSync("tar", ["-xzf", archive, "-C", dir]).status).toBe(0);
      const coreDir = join(dir, "package/core");
      const pins = JSON.parse(readFileSync(join(coreDir, "identity.json"), "utf8"));
      const url = pathToFileURL(coreDir + "/");
      const host = (module: WebAssembly.Module) => instantiate(module, new MemoryHost().ports()).bridge;
      const good = loadBundledCore(url, host);
      const rawIdentity = JSON.parse(new TextDecoder().decode(good.identity()));
      expect(rawIdentity.schemaSetDigest).toBe(pins.schemaSetDigest);
      expect(rawIdentity.bridgeSetDigest).toBe(pins.bridgeSetDigest);
      // Re-pack the modified directory so the gate is presented with another tarball each
      // time. The source metadata in the repository stays untouched.
      const refuseArchive = () => {
        expect(spawnSync("tar", ["-czf", archive, "-C", dir, "package"]).status).toBe(0);
        expect(() => checkCoreArchive(dir, archive)).toThrow();
      };
      const pythonDir = join(dir, "packages/parley-emit-py/parley_vous/core");
      mkdirSync(pythonDir, { recursive: true });
      cpSync(join(staged, "identity.json"), join(pythonDir, "identity.json"));
      const wheel = join(dir, "parley_vous-0.0.1-py3-none-any.whl");
      const packWheel = () => {
        const script = `
from pathlib import Path
from sys import argv
from zipfile import ZipFile
with ZipFile(argv[1], "w") as wheel:
    for member in Path(argv[2]).iterdir():
        wheel.write(member, "parley_vous/core/" + member.name)
`;
        expect(spawnSync("python3", ["-c", script, wheel, coreDir]).status).toBe(0);
      };
      packWheel();
      const wheelGate = () => spawnSync(process.execPath, [join(repo, "scripts/release-gate.ts"), "verify-core", wheel], { cwd: dir, encoding: "utf8" });
      const proved = wheelGate();
      expect(proved.status).toBe(0);
      expect(JSON.parse(proved.stdout)).toMatchObject({ event: "core.checked" });
      writeFileSync(join(coreDir, "identity.json"), "null");
      packWheel();
      const refused = wheelGate();
      expect(refused.status).toBe(1);
      expect(JSON.parse(refused.stdout)).toMatchObject({ event: "error", code: "gate.artifact_mismatch" });
      const nativeSource = join(dir, "crates/parley-vous");
      mkdirSync(nativeSource, { recursive: true });
      writeFileSync(join(nativeSource, "core-identity.json"), JSON.stringify(rawIdentity));
      const native = join(dir, "parley-vous-0.0.1");
      mkdirSync(native);
      cpSync(join(nativeSource, "core-identity.json"), join(native, "core-identity.json"));
      const crate = native + ".crate";
      const packCrate = () => expect(spawnSync("tar", ["-czf", crate, "-C", dir, "parley-vous-0.0.1"]).status).toBe(0);
      packCrate();
      checkCoreArchive(dir, crate);
      writeFileSync(join(native, "core-identity.json"), JSON.stringify({ ...rawIdentity, schemaSetDigest: "a".repeat(64) }));
      packCrate();
      expect(() => checkCoreArchive(dir, crate)).toThrow();
      const wrong = "a".repeat(64);
      for (const entry of [
        { ...pins, coreSha256: wrong }, { ...pins, schemaSetDigest: wrong },
        { ...pins, bridgeSetDigest: wrong }, { ...pins, core: "0.0.2" }, {},
      ]) {
        writeFileSync(join(coreDir, "identity.json"), JSON.stringify(entry));
        refuseArchive();
      }
      writeFileSync(join(coreDir, "identity.json"), JSON.stringify(pins));
      writeFileSync(join(coreDir, "parley-vous.wasm"), Uint8Array.of(0, 97, 115, 109, 1, 0, 0, 0));
      refuseArchive();
      expect(() => loadBundledCore(url, host)).toThrow(expect.objectContaining({ code: "bridge.core_digest_mismatch" }));
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  }, 30_000);
}

if (modulePath !== undefined) {
  test("the npm package prepack stages the verified module and exposes the packed writer", () => {
    const repo = resolve(import.meta.dir, "../../..");
    const dir = mkdtempSync(join(tmpdir(), "pv-real-npm-package-"));
    try {
      const pkg = join(dir, "packages/parley-vous");
      for (const path of ["packages/parley-vous/src", "packages/parley-vous/package.json", "packages/parley-vous/core/identity.json", "scripts",
        "generated/manifest.json", "crates/parley-vous-core/Cargo.toml"]) {
        mkdirSync(join(dir, path, ".."), { recursive: true });
        cpSync(join(repo, path), join(dir, path), { recursive: true });
      }
      symlinkSync(join(repo, "node_modules"), join(dir, "node_modules"), "dir");
      if (existsSync(join(repo, "packages/parley-vous/node_modules")))
        symlinkSync(join(repo, "packages/parley-vous/node_modules"), join(pkg, "node_modules"), "dir");
      const result = spawnSync("npm", ["pack", "--pack-destination", dir], {
        cwd: pkg, encoding: "utf8", env: { ...process.env, PARLEY_VOUS_WASM_MODULE: modulePath },
      });
      expect(result.status, result.stderr).toBe(0);
      const metadata = JSON.parse(readFileSync(join(pkg, "package.json"), "utf8"));
      const archive = join(dir, `parley-vous-${metadata.version}.tgz`);
      checkCoreArchive(dir, archive);
      expect(metadata.parleyVousCore).toBe("core");
      const listing = spawnSync("tar", ["-tzf", archive], { encoding: "utf8" });
      expect(listing.stdout.split("\n")).toContain("package/dist/write.js");
      expect(spawnSync("tar", ["-xzf", archive, "-C", dir]).status).toBe(0);
      const installed = join(dir, "package/src/core/writer-session.ts");
      const consumer = join(dir, "consumer.ts");
      writeFileSync(consumer, `
        import assert from "node:assert/strict";
        import { readFileSync } from "node:fs";
        import { conductCoreWriter } from "./package/src/core/writer-session.ts";
        const declaration = { tool: "demo", version: "1", commands: [{ name: "go", intent: "run",
          effects: { reads: [], writes: [], network: false, idempotent: true }, secrets: [], emits: [] }] };
        const stdout = [], stderr = [], rendered = [];
        const options = { cwd: process.cwd(), env: {}, stdout: { write: s => stdout.push(s) }, stderr: { write: s => stderr.push(s) } };
        const status = await conductCoreWriter(declaration, { argv: ["go"], inputs: [{path:"-",role:"stdin"}] }, options, async run => {
          console.log("captured", { bad: Infinity });
          run.input("-", "late bytes");
          await Promise.resolve();
          throw new Error("handler broke");
        });
        assert.equal(status, 2);
        const out = stdout.join("").trim().split("\\n").map(s => JSON.parse(s));
        assert.equal(out.filter(line => line.event === "bootstrap").length, 1);
        assert.equal(out.filter(line => line.event === "end").length, 1);
        const receipt = readFileSync(out[0].receipt, "utf8").trim().split("\\n").map(s => JSON.parse(s));
        assert(receipt.some(r => r.detail?.text === 'captured {"bad":null}'));
        assert(receipt.some(r => r.detail?.stack?.includes("handler broke")));
        assert(receipt.some(r => r.inputs?.some(i => i.sha256)));
        assert.equal(stderr.join("").includes("uncaught.exception"), true);
        assert.equal(stderr.join("").includes('"stack"'), false);
        const human = await conductCoreWriter(declaration, { argv:["go", "--human"] }, options,
          run => { run.warning({code:"tool.warning",problem:"visible"}); },
          { human: line => { rendered.push(line.event); return "rendered"; } });
        assert.equal(human, 0);
        assert(rendered.includes("warning"));
        assert(stdout.join("").includes("rendered") || stderr.join("").includes("rendered"));
      `);
      expect(existsSync(installed)).toBe(true);
      const session = spawnSync(process.execPath, [consumer], { cwd: dir, encoding: "utf8" });
      expect(session.status, session.stderr).toBe(0);
      const pinsPath = join(pkg, "core/identity.json");
      const wrong = { ...JSON.parse(readFileSync(pinsPath, "utf8")), coreSha256: "0".repeat(64) };
      writeFileSync(pinsPath, JSON.stringify(wrong));
      const mismatch = spawnSync(process.execPath, [join(dir, "scripts/pack-core.ts"), "--npm"], {
        cwd: pkg, encoding: "utf8", env: { ...process.env, PARLEY_VOUS_WASM_MODULE: modulePath },
      });
      expect(mismatch.status).toBe(1);
      expect(JSON.parse(readFileSync(pinsPath, "utf8"))).toEqual(wrong);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  }, 45_000);
}
