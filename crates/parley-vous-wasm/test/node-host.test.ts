// A host that cannot hold a directory open, on a real filesystem, through the module
// (flyingrobots/parley-vous#309): `node-host.ts` over Bun's `node:fs`, which has no `openat`. It
// answers `creates-anchored` and retention's two capability queries with false and refuses every
// directory-handle operation, and the core takes its documented fallback: the receipt is created by
// path and holds no directory, a declared tree has no digest, and a run has no retention. The host's own secure-path rule, which the core relies on for a
// receipt created by path, refuses a directory others can write, and the core relocates.
//
// Runs only when PARLEY_VOUS_WASM_MODULE names the built module (see boundary.test.ts).

import { afterEach, describe, expect, test } from "bun:test";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, rmSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { nodePorts, pathPorts } from "../../../packages/parley-vous/src/core/node-host.ts";
import { envPath, missingInput } from "./required.ts";
import { instantiate, type Ports } from "./stub-host.ts";

test("the writer host reads the supplied clock afresh and falls back on invalid readings", () => {
  const readings = [42, -1, NaN, 0.5, 2 ** 48, 43];
  const ports = nodePorts({ cwd: ".", now: () => {
    const value = readings.shift();
    if (value === undefined) throw new Error("clock unavailable");
    return value;
  } });
  expect(ports.wall()).toBe(42n);
  const start = BigInt(Date.now());
  for (let i = 0; i < 4; i++) {
    const fallback = ports.wall();
    expect(fallback >= start && fallback <= BigInt(Date.now())).toBe(true);
  }
  expect(ports.wall()).toBe(43n);
  const fallback = ports.wall();
  expect(fallback >= start && fallback <= BigInt(Date.now())).toBe(true);
});

const modulePath = envPath("PARLEY_VOUS_WASM_MODULE");
const utf8 = new TextEncoder();

/** A directory of this test's own, this user's with no group or other write, canonical. */
function scratch(): string {
  const dir = realpathSync(mkdtempSync(join(realpathSync(tmpdir()), "pv-309-")));
  chmodSync(dir, 0o700);
  made.push(dir);
  return dir;
}
const made: string[] = [];
afterEach(() => {
  for (const dir of made.splice(0)) {
    chmodSync(dir, 0o700);
    rmSync(dir, { recursive: true, force: true });
  }
});

/** `ports`, recording the name of every operation the module calls. */
function recording(ports: Ports): { ports: Ports; names: string[] } {
  const names: string[] = [];
  const wrapped = Object.fromEntries(
    Object.entries(ports).map(([name, op]) => [
      name,
      (...args: unknown[]) => {
        names.push(name);
        return (op as (...a: unknown[]) => unknown)(...args); // checked: every member of Ports is a function
      },
    ]),
  ) as unknown as Ports; // checked: every member of `ports` is copied above
  return { ports: wrapped, names };
}

const OTHER = (message: string) => ({ err: { kind: { tag: "other" as const }, message } });

if (modulePath === undefined) {
  missingInput("PARLEY_VOUS_WASM_MODULE", "the node:fs host through the module");
} else {
  const module = new WebAssembly.Module(readFileSync(modulePath));
  const probeOver = (ports: Ports) => instantiate(module, ports).probe;

  test("the native session exposes both retention capabilities and tree reads through Wasm", () => {
    const tree = scratch();
    writeFileSync(join(tree, "input"), "content");
    const probe = probeOver(nodePorts({ cwd: tree }));
    expect(probe.createsAnchored()).toBe(true);
    expect(probe.supportsRenameIn()).toBe(true);
    expect(probe.supportsRemoveDirAllIn()).toBe(true);
    expect(probe.digestTree(tree)).toHaveProperty("ok");
  });

  describe("a host that cannot hold a directory open", () => {
    test("answers creates-anchored with false through the module", () => {
      expect(probeOver(pathPorts({ cwd: scratch() })).createsAnchored()).toBe(false);
    });

    test("answers both of retention's capability queries with false through the module", () => {
      const probe = probeOver(pathPorts({ cwd: scratch() }));
      expect([probe.supportsRenameIn(), probe.supportsRemoveDirAllIn()]).toEqual([false, false]);
    });

    test.each([[false], [true]])("a run that declares deletion retains nothing, dry run %p, and is never asked to rename", (dryRun) => {
      const work = scratch();
      const host = recording(pathPorts({ cwd: work, home: join(work, "home") }));
      const probe = probeOver(host.ports);
      expect(probe.retain("tool", 100n, false)).toEqual({ ok: "NotPerformed(NoHeldDirectory)" });
      expect(probe.retain("tool", 1n, dryRun)).toEqual({ ok: "NotPerformed(NoHeldDirectory)" });
      expect(readdirSync(join(work, ".parley-vous", "receipts")).filter((name) => name.endsWith(".jsonl"))).toHaveLength(2);
      expect(host.names.filter((name) => name.endsWith("In"))).toEqual([]);
    });

    test("refuses open-dir and open-dir-to-read with other", () => {
      const dir = scratch();
      const probe = probeOver(pathPorts({ cwd: dir }));
      expect(probe.openDir(dir)).toEqual(OTHER("this host cannot hold a directory open"));
      expect(probe.openDirToRead(dir)).toEqual(OTHER("this host cannot hold a directory open to read"));
    });

    test("refuses every -in operation with other and writes nothing", () => {
      const dir = scratch();
      const probe = probeOver(pathPorts({ cwd: dir }));
      expect([
        probe.createNewIn(1, "x", utf8.encode("x"), "default"),
        probe.appendIn(1, "x", utf8.encode("x")),
        probe.removeIn(1, "x"),
        probe.metadataIn(1, "x"),
        probe.listDirIn(1, ""),
        probe.readIn(1, "x"),
        probe.readAtIn(1, "x", { offset: 0n, maxLen: 1 }),
        probe.renameIn(1, "x", "y"),
        probe.removeDirAllIn(1, "x"),
      ].map((result) => ("err" in result ? result.err.kind.tag : "ok"))).toEqual(Array(9).fill("other"));
      expect(existsSync(join(dir, "x"))).toBe(false);
    });

    test("place-receipt creates the receipt by path, empty, and holds no directory", () => {
      const work = scratch();
      const host = recording(pathPorts({ cwd: work, home: join(work, "home") }));
      const placed = probeOver(host.ports).placeReceipt("01KBX300000000000000000309");
      const receipt = join(work, ".parley-vous", "receipts", "01KBX300000000000000000309.jsonl");
      expect(placed).toEqual({ ok: { path: receipt, anchored: false } });
      expect(statSync(receipt).size).toBe(0);
      expect(host.names).toContain("createNew");
      expect(host.names.filter((name) => name === "openDir" || name.endsWith("In"))).toEqual([]);
    });

    test("list-dir keeps a name that starts with U+FEFF as it is", () => {
      const dir = scratch();
      writeFileSync(join(dir, "\uFEFFa"), "");
      expect(probeOver(pathPorts({ cwd: dir })).listDir(dir)).toEqual({ ok: ["\uFEFFa"] });
    });

    test("a declared tree has no digest: digest-tree returns the host's refusal", () => {
      const tree = scratch();
      writeFileSync(join(tree, "a"), "a");
      expect(probeOver(pathPorts({ cwd: tree })).digestTree(tree)).toEqual(OTHER("this host cannot hold a directory open to read"));
    });
  });

  describe("the secure-path rule a host that creates by path applies", () => {
    test("create-new in a directory others can write is refused with other, and nothing is created", () => {
      const dir = scratch();
      const shared = join(dir, "shared");
      mkdirSync(shared);
      chmodSync(shared, 0o777);
      const probe = probeOver(nodePorts({ cwd: dir }));
      const result = probe.createNew(join(shared, "f"), utf8.encode("x"), "default");
      expect("err" in result && result.err.kind.tag).toBe("other");
      expect(existsSync(join(shared, "f"))).toBe(false);
    });

    test("append in a directory others can write is refused with other, and nothing is created", () => {
      const dir = scratch();
      const shared = join(dir, "shared");
      mkdirSync(shared);
      chmodSync(shared, 0o777);
      const probe = probeOver(nodePorts({ cwd: dir }));
      const result = probe.append(join(shared, "h"), utf8.encode("x"), { tag: "create", access: "owner-only" });
      expect("err" in result && result.err.kind.tag).toBe("other");
      expect(existsSync(join(shared, "h"))).toBe(false);
    });

    test("create-new and append in this user's own directory succeed", () => {
      const dir = scratch();
      const probe = probeOver(nodePorts({ cwd: dir }));
      expect(probe.createNew(join(dir, "f"), utf8.encode("x"), "owner-only")).toEqual({ ok: null });
      expect(probe.append(join(dir, "f"), utf8.encode("y"), { tag: "fail" })).toEqual({ ok: null });
      expect(readFileSync(join(dir, "f"), "utf8")).toBe("xy");
      expect(statSync(join(dir, "f")).mode & 0o777).toBe(0o600);
    });

    test.each([
      { tag: "fail" as const },
      { tag: "create" as const, access: "default" as const },
    ])("append through a final link $tag to a file in a directory others can write is refused, and the file is unchanged", (ifAbsent) => {
      const dir = scratch();
      const shared = join(dir, "shared");
      mkdirSync(shared);
      writeFileSync(join(shared, "target"), "kept");
      chmodSync(shared, 0o777);
      symlinkSync(join(shared, "target"), join(dir, "link"));
      const result = probeOver(nodePorts({ cwd: dir })).append(join(dir, "link"), utf8.encode("x"), ifAbsent);
      expect("err" in result && result.err.kind.tag).toBe("other");
      expect(readFileSync(join(shared, "target"), "utf8")).toBe("kept");
    });

    test.each([
      { tag: "fail" as const },
      { tag: "create" as const, access: "default" as const },
    ])("append through a final link $tag to a file in this user's own directory appends to it", (ifAbsent) => {
      const dir = scratch();
      mkdirSync(join(dir, "mine"));
      writeFileSync(join(dir, "mine", "target"), "a");
      symlinkSync(join(dir, "mine", "target"), join(dir, "link"));
      expect(probeOver(nodePorts({ cwd: dir })).append(join(dir, "link"), utf8.encode("b"), ifAbsent)).toEqual({ ok: null });
      expect(readFileSync(join(dir, "mine", "target"), "utf8")).toBe("ab");
    });

    test("a link whose target is not UTF-8 is refused, not checked under another name", () => {
      const dir = scratch();
      // The target's bytes are what the system follows; read as text they would name U+FFFD.
      symlinkSync(Buffer.from([0x73, 0xff]), join(dir, "link"));
      const probe = probeOver(nodePorts({ cwd: dir }));
      for (const result of [
        probe.createNew(join(dir, "link", "f"), utf8.encode("x"), "default"),
        probe.append(join(dir, "link"), utf8.encode("x"), { tag: "fail" }),
      ]) {
        expect(result).toEqual({ err: { kind: { tag: "other" }, message: `${join(dir, "link")} leads to a target that is not UTF-8` } });
      }
    });

    test("append create starts again, once, when the file another writer made is removed before it is opened", () => {
      const dir = scratch();
      const segment = join(dir, "h");
      writeFileSync(segment, "theirs");
      let removals = 0;
      const ports = nodePorts({
        cwd: dir,
        beforeReopen: (path) => {
          if (removals++ === 0) rmSync(path);
        },
      });
      expect(probeOver(ports).append(segment, utf8.encode("mine"), { tag: "create", access: "owner-only" })).toEqual({ ok: null });
      expect(readFileSync(segment, "utf8")).toBe("mine");
      expect(removals).toBe(1);
    });

    test("append create stops with other after two attempts when the file vanishes each time", () => {
      const dir = scratch();
      const segment = join(dir, "h");
      // Another writer makes the file before each create and removes it before each reopen. A
      // retry past the second attempt would make a third file; the guard fails it, not hangs it.
      let created = 0;
      let removed = 0;
      const ports = nodePorts({
        cwd: dir,
        beforeCreate: (path) => {
          if (++created > 2) throw new Error("a third attempt");
          writeFileSync(path, "theirs");
        },
        beforeReopen: (path) => {
          removed++;
          rmSync(path);
        },
      });
      const result = probeOver(ports).append(segment, utf8.encode("mine"), { tag: "create", access: "owner-only" });
      expect("err" in result && result.err.kind.tag).toBe("other");
      expect([created, removed]).toEqual([2, 2]);
      expect(existsSync(segment)).toBe(false);
    });

    test.each([[pathPorts, false], [nodePorts, true]] as const)("place-receipt relocates from a shared writable directory with %p", (ports, anchored) => {
      const root = scratch();
      const work = join(root, "work");
      const state = join(root, "state");
      mkdirSync(work);
      chmodSync(work, 0o777);
      const placed = probeOver(ports({ cwd: work, env: { XDG_STATE_HOME: state } })).placeReceipt("01KBX300000000000000000309");
      expect("ok" in placed && placed.ok.anchored).toBe(anchored);
      const path = "ok" in placed ? placed.ok.path : "";
      expect(path.startsWith(`${state}/`)).toBe(true);
      expect(statSync(path).size).toBe(0);
      expect(existsSync(join(work, ".parley-vous", "receipts", "01KBX300000000000000000309.jsonl"))).toBe(false);
    });
  });
}
