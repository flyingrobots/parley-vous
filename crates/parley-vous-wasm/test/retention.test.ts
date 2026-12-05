// Retention through the module (flyingrobots/parley-vous#358): the probe's `retain` runs the core's
// `Run::retain` over the imports, on a host that holds directories open. With both capability
// queries true it deletes an older receipt of the tool, or a dry run says it would; a host that
// answers false to either query has no retention, live or dry, and the core never asks it to
// rename or remove a directory. The host is the memory host with directory handles laid over its
// paths: a fixture for the core's paths, with none of the containment a real host keeps
// (`posix_host.py` keeps it, and `test_posix_host.py` runs these cases on a real filesystem).
//
// Runs only when PARLEY_VOUS_WASM_MODULE names the built module (see boundary.test.ts).

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { MemoryHost } from "./memory-host.ts";
import { envPath, missingInput } from "./required.ts";
import { instantiate, type ByteWindow, type DirHandle, type Done, type EntryMetadata, type FsError, type Ports, type Result } from "./stub-host.ts";

const modulePath = envPath("PARLEY_VOUS_WASM_MODULE");
const RECEIPTS = "/work/.parley-vous/receipts";

const fail = (tag: "not-found" | "already-exists" | "other", message: string): { err: FsError } => ({ err: { kind: { tag }, message } });

/**
 * The memory host's ports with directory handles over its paths: `open-dir` numbers a directory
 * from 1 and every `-in` operation acts on the path beneath it. The two capability queries answer
 * as given; the operations themselves work either way, so a core that asked one anyway would act.
 */
function anchored(memory: MemoryHost, supports: { rename: boolean; removeDirAll: boolean }): { ports: Ports; names: string[] } {
  const base = memory.ports();
  const held = new Map<DirHandle, string>();
  let next = 1;
  const names: string[] = [];
  const beneath = (dir: DirHandle, relative: string): string | null => {
    const root = held.get(dir);
    if (root === undefined) return null;
    return relative === "" ? root : `${root}/${relative}`;
  };
  const at = <T>(dir: DirHandle, relative: string, act: (path: string) => Result<T, FsError>): Result<T, FsError> => {
    const path = beneath(dir, relative);
    return path === null ? fail("other", `${dir} is not an open directory handle`) : act(path);
  };
  const within = (path: string, root: string): boolean => path === root || path.startsWith(`${root}/`);
  const ports: Ports = {
    ...base,
    createsAnchored: () => true,
    openDir: (path): Result<DirHandle, FsError> => {
      const found = base.metadata(path);
      if ("err" in found) return found;
      if (found.ok.kind !== "directory") return fail("other", `${path} is not a directory`);
      const handle = next++;
      held.set(handle, path);
      return { ok: handle };
    },
    closeDir: (dir) => {
      held.delete(dir);
    },
    createNewIn: (dir, relative, bytes, access) =>
      at(dir, relative, (path) => {
        const parent = path.slice(0, path.lastIndexOf("/"));
        const made = base.createDirAll(parent, access);
        return "err" in made ? made : base.createNew(path, bytes, access);
      }),
    appendIn: (dir, relative, bytes) => at(dir, relative, (path) => base.append(path, bytes, { tag: "fail" })),
    removeIn: (dir, relative) => at(dir, relative, (path) => base.removeFile(path)),
    metadataIn: (dir, relative): Result<EntryMetadata, FsError> =>
      at(dir, relative, (path) => {
        const found = base.metadata(path);
        return "err" in found ? found : { ok: { tag: "entry", metadata: found.ok } };
      }),
    listDirIn: (dir, relative) => at(dir, relative, (path) => base.listDir(path)),
    readIn: (dir, relative) => at(dir, relative, (path) => base.read(path)),
    readAtIn: (dir, relative, window: ByteWindow) => at(dir, relative, (path) => base.readAt(path, window)),
    renameIn: (dir, from, to): Done =>
      at(dir, from, (source) => {
        const target = beneath(dir, to) ?? "";
        if (!memory.nodes.has(source)) return fail("not-found", `${source} does not exist`);
        if (memory.nodes.has(target)) return fail("already-exists", `${target} exists`);
        if (within(target, source)) return fail("other", `${target} is beneath ${source}`);
        for (const [path, node] of [...memory.nodes.entries()].filter(([path]) => within(path, source))) {
          memory.nodes.delete(path);
          memory.nodes.set(target + path.slice(source.length), node);
        }
        return { ok: null };
      }),
    removeDirAllIn: (dir, relative) =>
      at(dir, relative, (path) => {
        const node = memory.nodes.get(path);
        if (node === undefined) return fail("not-found", `${path} does not exist`);
        if (node.kind !== "directory") return fail("other", `${path} is a file`);
        return base.removeDirAll(path);
      }),
    supportsRenameIn: () => supports.rename,
    supportsRemoveDirAllIn: () => supports.removeDirAll,
  };
  const recorded = Object.fromEntries(
    Object.entries(ports).map(([name, op]) => [
      name,
      (...args: unknown[]) => {
        names.push(name);
        return (op as (...a: unknown[]) => unknown)(...args); // checked: every member of Ports is a function
      },
    ]),
  ) as unknown as Ports; // checked: every member of `ports` is copied above
  return { ports: recorded, names };
}

/** The receipts in the receipt directory, by file name. */
function receipts(memory: MemoryHost): string[] {
  return memory
    .files()
    .map(([path]) => path)
    .filter((path) => path.startsWith(`${RECEIPTS}/`) && path.endsWith(".jsonl"))
    .map((path) => path.slice(RECEIPTS.length + 1));
}

if (modulePath === undefined) {
  missingInput("PARLEY_VOUS_WASM_MODULE", "retention through the module");
} else {
  const module = new WebAssembly.Module(readFileSync(modulePath));

  /** A host holding one ended receipt of `tool`, from a first run that kept everything. The
   * core checks both capabilities before it counts, so a host without one says so even here. */
  const withOneReceipt = (supports: { rename: boolean; removeDirAll: boolean }) => {
    const memory = new MemoryHost();
    const host = anchored(memory, supports);
    const probe = instantiate(module, host.ports).probe;
    const seeded = supports.rename && supports.removeDirAll ? "WithinCount { counted: 1 }" : "NotPerformed(Unsupported)";
    expect(probe.retain("tool", 100n, false)).toEqual({ ok: seeded });
    const [first, ...rest] = receipts(memory);
    if (first === undefined || rest.length > 0) throw new Error("the first run left other than one receipt");
    host.names.splice(0);
    return { memory, host, probe, first };
  };

  describe("a host that supports both", () => {
    test("a live run deletes the older receipt, moving it aside first", () => {
      const { memory, host, probe, first } = withOneReceipt({ rename: true, removeDirAll: true });
      const outcome = probe.retain("tool", 1n, false);
      expect("ok" in outcome && outcome.ok).toStartWith("Deleted {");
      const after = receipts(memory);
      expect(after).toHaveLength(1);
      expect(after).not.toContain(first);
      expect(host.names).toContain("renameIn");
      expect(host.names).toContain("readAtIn");
    });

    test("a dry run says it would delete it and leaves it", () => {
      const { memory, host, probe, first } = withOneReceipt({ rename: true, removeDirAll: true });
      const outcome = probe.retain("tool", 1n, true);
      expect("ok" in outcome && outcome.ok).toStartWith("WouldDelete {");
      expect(receipts(memory)).toContain(first);
      expect(receipts(memory)).toHaveLength(2);
      expect(host.names.filter((name) => name === "renameIn" || name === "removeDirAllIn")).toEqual([]);
    });
  });

  describe("a host that answers false to either capability query has no retention", () => {
    test.each([
      ["no rename", { rename: false, removeDirAll: true }, false],
      ["no rename", { rename: false, removeDirAll: true }, true],
      ["no contained removal", { rename: true, removeDirAll: false }, false],
      ["no contained removal", { rename: true, removeDirAll: false }, true],
    ])("%s, dry run %p: nothing is performed and nothing moves", (_, supports, dryRun) => {
      const { memory, host, probe, first } = withOneReceipt(supports);
      expect(probe.retain("tool", 1n, dryRun)).toEqual({ ok: "NotPerformed(Unsupported)" });
      expect(receipts(memory)).toContain(first);
      expect(receipts(memory)).toHaveLength(2);
      expect(host.names.filter((name) => ["renameIn", "removeDirAllIn", "readAtIn"].includes(name))).toEqual([]);
      expect(memory.files().map(([path]) => path).filter((path) => path.includes(".retention"))).toEqual([]);
    });
  });
}
