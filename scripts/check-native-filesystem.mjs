// Run with both Node and Bun against the installed package.
import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, readFileSync, realpathSync, renameSync, rmSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = resolve(process.argv[2] ?? "packages/parley-vous");
const { directories } = await import(pathToFileURL(resolve(root, "native/directories.mjs")).href);
const host = directories();
assert.ok(host, "the installed filesystem binding must load");
assert.ok(host.createsAnchored() && host.supportsRenameIn() && host.supportsRemoveDirAllIn());

function ok(result) {
  assert.ok("ok" in result, result.err?.message);
  return result.ok;
}

const base = mkdtempSync(resolve(realpathSync(tmpdir()), "parley-held-"));
const path = resolve(base, "root");
const original = resolve(base, "original");
const bytes = Uint8Array.of(0, 128, 255);
try {
  mkdirSync(path, { mode: 0o700 });
  writeFileSync(resolve(path, "input"), bytes);
  const tree = ok(host.openDirToRead(path));
  const store = ok(host.openDir(path));
  try {
    renameSync(path, original);
    mkdirSync(path);
    writeFileSync(resolve(path, "input"), "replacement");
    assert.deepEqual(ok(host.listDirIn(tree, "")), ["input"]);
    assert.deepEqual([...ok(host.readIn(tree, "input"))], [...bytes]);
    assert.deepEqual([...ok(host.readAtIn(tree, "input", { offset: 1n, maxLen: 1 }))], [128]);
    assert.deepEqual(ok(host.metadataIn(tree, "input")), {
      tag: "entry", metadata: { kind: "file", len: 3n, modified: statSync(resolve(original, "input"), { bigint: true }).mtimeNs },
    });
    assert.ok(host.createNewIn(tree, "new", bytes, "default").err);
    assert.ok(host.removeIn(tree, "input").err);
    assert.ok(host.appendIn(tree, "input", bytes).err);
    assert.ok(host.renameIn(tree, "input", "lost").err);
    assert.ok(host.removeDirAllIn(tree, "input").err);
    assert.equal(host.readIn(store, "../input").err.kind.tag, "invalid-path");
    assert.equal(host.readIn(store, "missing").err.kind.tag, "not-found");
    ok(host.createNewIn(store, "bundle/log", bytes, "owner-only"));
    assert.equal(host.createNewIn(store, "bundle/log", bytes, "default").err.kind.tag, "already-exists");
    ok(host.appendIn(store, "bundle/log", bytes));
    assert.ok(host.renameIn(store, "bundle/log", "input").err);
    assert.deepEqual([...ok(host.readIn(tree, "input"))], [...bytes]);
    ok(host.renameIn(store, "bundle/log", "bundle/moved"));
    assert.deepEqual([...ok(host.readIn(tree, "bundle/moved"))], [...bytes, ...bytes]);
    symlinkSync(path, resolve(original, "bundle/link"));
    assert.equal(ok(host.metadataIn(store, "bundle/link")).tag, "link");
    assert.ok(host.readIn(store, "bundle/link/input").err);
    assert.ok(host.removeIn(store, "bundle/link/input").err);
    ok(host.removeIn(store, "bundle/moved"));
    ok(host.removeDirAllIn(store, "bundle"));
    assert.equal(readFileSync(resolve(path, "input"), "utf8"), "replacement");
    assert.deepEqual(ok(host.listDirIn(tree, "")), ["input"]);
  } finally {
    host.closeDir(tree);
    host.closeDir(store);
  }
  assert.ok(host.readIn(tree, "input").err);
  assert.ok(host.removeIn(store, "input").err);
} finally {
  rmSync(base, { recursive: true, force: true });
}
