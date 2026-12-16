// Exercise unavailable artifacts without modifying the installation under test.
import assert from "node:assert/strict";
import { copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const source = resolve(process.argv[2] ?? "packages/parley-vous", "native");
const target = process.platform + "-" + process.arch + ".node";
for (const state of ["missing", "wrong-digest"]) {
  const root = mkdtempSync(resolve(tmpdir(), "parley-loading-"));
  try {
    const loader = resolve(root, "native", "directories.mjs");
    mkdirSync(resolve(root, "native"));
    copyFileSync(resolve(source, "directories.mjs"), loader);
    if (state === "wrong-digest") {
      copyFileSync(resolve(source, target), resolve(root, "native", target));
      writeFileSync(resolve(root, "native", target + ".sha256"), "0".repeat(64));
    }
    const { directories } = await import(pathToFileURL(loader).href);
    assert.equal(directories(), undefined, state);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}
