// The binding is optional during development. The release matrix requires every target.
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";

function load() {
  const target = process.platform + "-" + process.arch;
  const identity = new Map([
    ["darwin-arm64", "directories-1:macos:aarch64"],
    ["linux-x64", "directories-1:linux:x86_64"],
  ]).get(target);
  if (!identity || Number(process.versions.napi ?? 0) < 6) return undefined;
  const path = fileURLToPath(new URL("../native/" + target + ".node", import.meta.url));
  try {
    const digest = readFileSync(path + ".sha256", "utf8").trim();
    if (createHash("sha256").update(readFileSync(path)).digest("hex") !== digest) return undefined;
    const binding = createRequire(import.meta.url)(path);
    if (binding.identity() === identity) return binding.Directories;
  } catch {
    // An absent or incompatible module cannot grant directory capabilities.
  }
}

function result(value) {
  if (value?.failure) {
    const kind = { tag: value.failure };
    if (value.failure === "short-write") kind.written = value.written;
    return { err: { kind, message: value.message } };
  }
  return { ok: value ?? null };
}

const Session = load();

export function directories() {
  if (!Session) return undefined;
  const fs = new Session();
  return {
    createsAnchored: () => fs.createsAnchored(),
    supportsRenameIn: () => fs.supportsRenameIn(),
    supportsRemoveDirAllIn: () => fs.supportsRemoveDirAllIn(),
    openDir: (path) => result(fs.open(path, true)),
    openDirToRead: (path) => result(fs.open(path, false)),
    closeDir: (dir) => fs.closeDir(dir),
    listDirIn: (dir, path) => result(fs.listDirIn(dir, path)),
    metadataIn(dir, path) {
      const entry = fs.metadataIn(dir, path);
      if (entry.failure) return result(entry);
      return result(entry.kind === "link"
        ? { tag: "link", modified: entry.modified }
        : { tag: "entry", metadata: entry });
    },
    readIn: (dir, path) => result(fs.readIn(dir, path)),
    readAtIn: (dir, path, window) => result(fs.readAtIn(dir, path, window.offset, window.maxLen)),
    createNewIn: (dir, path, bytes, access) => result(fs.createNewIn(dir, path, bytes, access === "owner-only")),
    appendIn: (dir, path, bytes) => result(fs.appendIn(dir, path, bytes)),
    renameIn: (dir, from, to) => result(fs.renameIn(dir, from, to)),
    removeIn: (dir, path) => result(fs.removeIn(dir, path)),
    removeDirAllIn: (dir, path) => result(fs.removeDirAllIn(dir, path)),
  };
}
