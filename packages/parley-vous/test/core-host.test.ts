import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { chmodSync, existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, symlinkSync, unlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { appendHistorySegment, nodePorts, pathPorts, type PathEntry, type PathView } from "../src/core/node-host.ts";
import { declareTool, loadWriterBridge } from "../src/core/writer-plan.ts";
import { conductCoreWriter } from "../src/core/writer-session.ts";
import { loadReceipts, readReceiptFile } from "./helpers/authority.ts";
import { isHistoryFailure, openHistory, retainHistory } from "./helpers/history.ts";
import { defineTool, main } from "../src/write/index.ts";
import { digestTree } from "../../../scripts/lib/inv.ts";

test("the core writes each complete UTF-8 stream delivery to its selected sink", () => {
  const out: string[] = [];
  const err: string[] = [];
  const ports = nodePorts({
    cwd: "/work",
    stdout: { write: (line) => { out.push(line); } },
    stderr: { write: (line) => { err.push(line); } },
  });
  const bytes = new TextEncoder().encode("\uFEFF東京🚀\n");
  expect(ports.write("stdout", bytes)).toEqual({ ok: null });
  expect(ports.write("stderr", new TextEncoder().encode("warning\n"))).toEqual({ ok: null });
  expect(out).toEqual(["\uFEFF東京🚀\n"]);
  expect(err).toEqual(["warning\n"]);
});

test("a refused sink write is returned to the core", () => {
  const ports = nodePorts({
    cwd: "/work",
    stderr: { write() { throw new Error("closed capture"); } },
  });
  expect(ports.write("stderr", new TextEncoder().encode("error\n"))).toEqual({ err: "closed capture" });
});

for (const winner of ["directory", "file"] as const) {
  test(`receipt directory creation when another writer first creates a ${winner}`, () => {
    const cwd = mkdtempSync(join(tmpdir(), "mkdir-"));
    const target = join(cwd, "receipts");
    const ports = nodePorts({
      cwd,
      beforeMkdir(path) {
        expect(path).toBe(target);
        if (winner === "directory") mkdirSync(path);
        else writeFileSync(path, "occupied");
      },
    });
    const result = ports.createDirAll(target, "owner-only");
    if (winner === "directory") {
      expect(result).toEqual({ ok: null });
      expect(statSync(target).isDirectory()).toBe(true);
    } else {
      expect(result).toMatchObject({ err: { kind: { tag: "other" } } });
      expect(statSync(target).isFile()).toBe(true);
    }
  });
}

for (const [label, makePorts] of [["nodePorts", nodePorts], ["pathPorts", pathPorts]] as const) {
  test(`${label} refuses unnormalised paths with invalid-path before touching the filesystem`, () => {
    const cwd = mkdtempSync(join(tmpdir(), "parley-host-invalid-"));
    try {
      const target = join(cwd, "kept.txt");
      writeFileSync(target, "kept");
      const ports = makePorts({ cwd });
      const badPaths = [
        "relative/file",
        ".",
        "..",
        `${cwd}/./kept.txt`,
        `${cwd}/sub/../kept.txt`,
        `${cwd}//kept.txt`,
        `${cwd}/kept.txt/`,
        `${cwd}/`,
        `${cwd}/bad\0name`,
      ];
      const bytes = new TextEncoder().encode("x");
      for (const bad of badPaths) {
        expect(ports.read(bad)).toMatchObject({ err: { kind: { tag: "invalid-path" } } });
        expect(ports.metadata(bad)).toMatchObject({ err: { kind: { tag: "invalid-path" } } });
        expect(ports.listDir(bad)).toMatchObject({ err: { kind: { tag: "invalid-path" } } });
        expect(ports.createDirAll(bad, "owner-only")).toMatchObject({ err: { kind: { tag: "invalid-path" } } });
        expect(ports.createNew(bad, bytes, "owner-only")).toMatchObject({ err: { kind: { tag: "invalid-path" } } });
        expect(ports.append(bad, bytes, { tag: "create", access: "owner-only" })).toMatchObject({ err: { kind: { tag: "invalid-path" } } });
        expect(ports.hardLink(bad, join(cwd, "h"))).toMatchObject({ err: { kind: { tag: "invalid-path" } } });
        expect(ports.hardLink(target, bad)).toMatchObject({ err: { kind: { tag: "invalid-path" } } });
        expect(ports.removeFile(bad)).toMatchObject({ err: { kind: { tag: "invalid-path" } } });
        expect(ports.removeDirAll(bad)).toMatchObject({ err: { kind: { tag: "invalid-path" } } });
      }
      expect(readFileSync(target, "utf8")).toBe("kept");
      expect(existsSync(join(cwd, "h"))).toBe(false);
    } finally {
      rmSync(cwd, { recursive: true, force: true });
    }
  });

  test(`${label} removeDirAll refuses <dir>/link/ with invalid-path and unlinks <dir>/link without touching its target`, () => {
    const cwd = mkdtempSync(join(tmpdir(), "parley-host-rmdir-"));
    try {
      const target = join(cwd, "target");
      mkdirSync(target);
      writeFileSync(join(target, "inside.txt"), "safe");
      const link = join(cwd, "link");
      symlinkSync(target, link);
      const ports = makePorts({ cwd });

      expect(ports.removeDirAll(`${link}/`)).toMatchObject({ err: { kind: { tag: "invalid-path" } } });
      expect(lstatSync(link).isSymbolicLink()).toBe(true);
      expect(readFileSync(join(target, "inside.txt"), "utf8")).toBe("safe");

      expect(ports.removeDirAll(link)).toEqual({ ok: null });
      expect(existsSync(link)).toBe(false);
      expect(readFileSync(join(target, "inside.txt"), "utf8")).toBe("safe");
    } finally {
      rmSync(cwd, { recursive: true, force: true });
    }
  });

  test(`${label} never creates a dangling symlink's target on createNew or append`, () => {
    const cwd = mkdtempSync(join(tmpdir(), "parley-host-dangling-"));
    try {
      const target = join(cwd, "missing-target.jsonl");
      const link = join(cwd, "dangling.jsonl");
      symlinkSync(target, link);
      const ports = makePorts({ cwd });
      const bytes = new TextEncoder().encode("line\n");

      expect(ports.createNew(link, bytes, "owner-only")).toMatchObject({ err: { kind: { tag: "already-exists" } } });
      expect(existsSync(target)).toBe(false);

      expect(ports.append(link, bytes, { tag: "fail" })).toMatchObject({ err: { kind: { tag: "not-found" } } });
      expect(existsSync(target)).toBe(false);

      expect(ports.append(link, bytes, { tag: "create", access: "owner-only" })).toMatchObject({ err: { kind: { tag: "already-exists" } } });
      expect(existsSync(target)).toBe(false);
      expect(lstatSync(link).isSymbolicLink()).toBe(true);
    } finally {
      rmSync(cwd, { recursive: true, force: true });
    }
  });
}

test("history append helpers refuse a dangling symlink without creating its target", () => {
  const cwd = mkdtempSync(join(tmpdir(), "parley-host-history-dangling-"));
  try {
    const target = join(cwd, "created-through-link.jsonl");
    const link = join(cwd, "2026-12-18.jsonl");
    symlinkSync(target, link);

    expect(() => appendHistorySegment(link, "{\"event\":\"x\"}\n", false)).toThrow();
    expect(existsSync(target)).toBe(false);

    const opened = openHistory({ dir: cwd, path: link, days: 14, source: "env" });
    expect(isHistoryFailure(opened)).toBe(true);
    expect(existsSync(target)).toBe(false);
    expect(lstatSync(link).isSymbolicLink()).toBe(true);
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
});

test("pathPorts refuses FIFOs without hanging on read, readAt, append, receipt read, and sidecar load", () => {
  const cwd = mkdtempSync(join(tmpdir(), "parley-host-fifo-"));
  try {
    const fifo = join(cwd, "pipe.jsonl");
    const mk = spawnSync("mkfifo", [fifo], { encoding: "utf8" });
    expect(mk.status, mk.stderr).toBe(0);
    const ports = pathPorts({ cwd });
    expect(ports.read(fifo)).toMatchObject({ err: { kind: { tag: "other" } } });
    expect(ports.readAt(fifo, { offset: 0n, maxLen: 64 })).toMatchObject({ err: { kind: { tag: "other" } } });
    expect(ports.append(fifo, new TextEncoder().encode("x\n"), { tag: "fail" })).toMatchObject({ err: { kind: { tag: "other" } } });
    expect(loadReceipts({ cwd, env: { XDG_STATE_HOME: join(cwd, "state") }, history: [fifo] }).defects.length).toBeGreaterThan(0);

    const runId = "01M81NYC9E28S33150VJB8ZP7E";
    mkdirSync(join(cwd, runId));
    const sidecarFifo = join(cwd, runId, "2.json");
    expect(spawnSync("mkfifo", [sidecarFifo]).status).toBe(0);
    const receiptPath = join(cwd, `${runId}.jsonl`);
    writeFileSync(
      receiptPath,
      [
        JSON.stringify({
          event: "receipt.head", t: 1, seq: 1, run: runId, tool: "t", v: "0.1.0",
          argv: ["t"], resolved: {}, inputs: [],
          _schema: { id: "parley-vous.receipt.head", version: "1.0.0" },
        }),
        JSON.stringify({
          event: "sidecar", t: 2, seq: 3, run: runId, source: 2, path: `${runId}/2.json`,
          bytes: 10, sha256: "a".repeat(64),
          _schema: { id: "parley-vous.sidecar", version: "1.0.0" },
        }),
      ].join("\n") + "\n",
    );
    const loaded = readReceiptFile(receiptPath);
    expect(loaded.bundles[0]?.sidecars[0]?.state).toBe("unreadable");
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
});

test("pathPorts.createDirAll refuses an existing symlink to a world-writable directory", () => {
  const cwd = mkdtempSync(join(tmpdir(), "parley-host-dirlink-"));
  try {
    const open = join(cwd, "open");
    mkdirSync(open, { mode: 0o777 });
    chmodSync(open, 0o777);
    const link = join(cwd, "link");
    symlinkSync(open, link);
    const ports = pathPorts({ cwd });
    expect(ports.createDirAll(link, "owner-only")).toMatchObject({ err: { kind: { tag: "other" } } });
    expect(ports.createDirAll(join(link, "child"), "owner-only")).toMatchObject({ err: { kind: { tag: "other" } } });
    expect(existsSync(join(open, "child"))).toBe(false);
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
});

test("bindBridge validates negative run handles before entering Wasm without discarding the instance", () => {
  const cwd = mkdtempSync(join(tmpdir(), "parley-bridge-handle-"));
  try {
    const bridge = loadWriterBridge(pathPorts({ cwd }));
    const req = new TextEncoder().encode("{}");
    expect(() => bridge.writerOperation(-1, req)).toThrow("-1 is not a u32 run handle");
    expect(() => bridge.reserveStart(-1)).toThrow("-1 is not a u32 run handle");
    expect(() => bridge.runState(-1)).toThrow("-1 is not a u32 run handle");
    // The Wasm instance must still be usable after bad-handle calls.
    expect(bridge.identity().length).toBeGreaterThan(0);
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
});

test("conductCoreWriter preserves a host-port throw during reserveStart instead of masking it in finally", async () => {
  const cwd = mkdtempSync(join(tmpdir(), "parley-writer-trap-"));
  try {
    const env = {
      get XDG_STATE_HOME(): string {
        throw new Error("host boom during reserveStart");
      },
    };
    await expect(
      conductCoreWriter(
        {
          name: "t",
          version: "0.1.0",
          retention: { count: 5 },
          commands: { run: { intent: "run", effects: { reads: [], writes: [], network: false, idempotent: true }, emits: [] } },
        },
        { argv: ["t", "run"] },
        { cwd, env },
        async () => {},
      ),
    ).rejects.toThrow("host boom during reserveStart");
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
});

test("pathPorts.hardLink enforces checkSecurePath on existing and created paths", () => {
  if (process.platform === "win32") return;
  const cwd = mkdtempSync(join(tmpdir(), "parley-hardlink-sec-"));
  const ww = join(cwd, "world-writable");
  try {
    mkdirSync(ww);
    chmodSync(ww, 0o777);
    const src = join(cwd, "src.txt");
    writeFileSync(src, "hello");
    const ports = pathPorts({ cwd });
    const intoWw = ports.hardLink(src, join(ww, "dst.txt"));
    expect(intoWw).toMatchObject({ err: { kind: { tag: "other" } } });
    expect(existsSync(join(ww, "dst.txt"))).toBe(false);

    const wwSrc = join(ww, "src.txt");
    writeFileSync(wwSrc, "hello");
    const fromWw = ports.hardLink(wwSrc, join(cwd, "dst.txt"));
    expect(fromWw).toMatchObject({ err: { kind: { tag: "other" } } });
    expect(existsSync(join(cwd, "dst.txt"))).toBe(false);
  } finally {
    try { chmodSync(ww, 0o700); } catch { /* ignore */ }
    rmSync(cwd, { recursive: true, force: true });
  }
});

test("pathPorts.append refuses a symlink to a world-writable directory planted after the initial walk", () => {
  if (process.platform === "win32") return;
  const cwd = mkdtempSync(join(tmpdir(), "parley-append-race-link-"));
  const open = join(cwd, "open");
  try {
    mkdirSync(open);
    chmodSync(open, 0o777);
    const target = join(open, "target.jsonl");
    writeFileSync(target, "kept\n");
    const link = join(cwd, "segment.jsonl");
    const ports = pathPorts({
      cwd,
      beforeCreate(path) {
        if (!existsSync(path)) symlinkSync(target, path);
      },
    });
    const result = ports.append(link, new TextEncoder().encode("mine\n"), { tag: "create", access: "owner-only" });
    expect(result).toMatchObject({ err: { kind: { tag: "other" } } });
    expect(readFileSync(target, "utf8")).toBe("kept\n");
  } finally {
    try { chmodSync(open, 0o700); } catch { /* ignore */ }
    rmSync(cwd, { recursive: true, force: true });
  }
});

test("pathPorts.append refuses a foreign-owned file created after the initial walk in a shared sticky directory", () => {
  if (process.platform === "win32") return;
  const cwd = mkdtempSync(join(tmpdir(), "parley-append-race-uid-"));
  try {
    const me = process.getuid?.() ?? 501;
    const them = me + 1;
    const target = join(cwd, "segment.jsonl");
    let created: PathEntry | null = null;
    const pathView: PathView = {
      user: me,
      lstat(p) {
        if (p === cwd) return { uid: 0, mode: 0o1777, kind: "directory" };
        if (p === target) return created;
        return { uid: 0, mode: 0o755, kind: "directory" };
      },
      readlink() {
        return new Uint8Array();
      },
    };
    const ports = pathPorts({
      cwd,
      pathView,
      beforeCreate(p) {
        writeFileSync(p, "theirs\n");
        const st = statSync(p, { bigint: true });
        created = { uid: them, mode: 0o666, kind: "other", dev: st.dev, ino: st.ino };
      },
    });
    const result = ports.append(target, new TextEncoder().encode("mine\n"), { tag: "create", access: "owner-only" });
    expect(result).toMatchObject({ err: { kind: { tag: "other" } } });
    expect(readFileSync(target, "utf8")).toBe("theirs\n");
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
});

test("pathPorts.append refuses a reopened descriptor whose identity no longer matches the admitted object", () => {
  if (process.platform === "win32") return;
  const cwd = mkdtempSync(join(tmpdir(), "parley-append-race-ino-"));
  try {
    const me = process.getuid?.() ?? 501;
    const target = join(cwd, "segment.jsonl");
    let created: PathEntry | null = null;
    const pathView: PathView = {
      user: me,
      lstat(p) {
        if (p === cwd) return { uid: 0, mode: 0o1777, kind: "directory" };
        if (p === target) return created;
        return { uid: 0, mode: 0o755, kind: "directory" };
      },
      readlink() {
        return new Uint8Array();
      },
    };
    const ports = pathPorts({
      cwd,
      pathView,
      beforeCreate(p) {
        writeFileSync(p, "original\n");
        const st = statSync(p, { bigint: true });
        created = { uid: me, mode: 0o600, kind: "other", dev: st.dev, ino: st.ino + 1n };
      },
    });
    const result = ports.append(target, new TextEncoder().encode("mine\n"), { tag: "create", access: "owner-only" });
    expect(result).toMatchObject({ err: { kind: { tag: "other" } } });
    expect(readFileSync(target, "utf8")).toBe("original\n");
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
});

test("pathPorts.append preserves ordinary append after creation conflict when the reopened object matches", () => {
  if (process.platform === "win32") return;
  const cwd = mkdtempSync(join(tmpdir(), "parley-append-race-ok-"));
  try {
    const me = process.getuid?.() ?? 501;
    const target = join(cwd, "segment.jsonl");
    let created: PathEntry | null = null;
    const pathView: PathView = {
      user: me,
      lstat(p) {
        if (p === cwd) return { uid: 0, mode: 0o1777, kind: "directory" };
        if (p === target) return created;
        return { uid: 0, mode: 0o755, kind: "directory" };
      },
      readlink() {
        return new Uint8Array();
      },
    };
    const ports = pathPorts({
      cwd,
      pathView,
      beforeCreate(p) {
        writeFileSync(p, "first\n");
        const st = statSync(p, { bigint: true });
        created = { uid: me, mode: 0o600, kind: "other", dev: st.dev, ino: st.ino };
      },
    });
    const result = ports.append(target, new TextEncoder().encode("second\n"), { tag: "create", access: "owner-only" });
    expect(result).toEqual({ ok: null });
    expect(readFileSync(target, "utf8")).toBe("first\nsecond\n");
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
});

test("human renderer returning undefined falls back to default prose without disabling later events", async () => {
  const cwd = mkdtempSync(join(tmpdir(), "parley-human-undef-"));
  const state = mkdtempSync(join(tmpdir(), "parley-human-undef-state-"));
  const seen: string[] = [];
  const stdout: string[] = [];
  const stderr: string[] = [];
  try {
    const tool = defineTool({
      name: "h",
      version: "1.0.0",
      human(record) {
        seen.push(String(record.event));
        if (record.event === "hello") return "CUSTOM_HELLO_PROSE";
        return undefined as unknown as string | null;
      },
      commands: {
        hello: {
          intent: "hello",
          effects: { reads: [], writes: [], network: false, idempotent: true },
          secrets: [],
          emits: [{ id: "h.hello", version: "1.0.0" }],
        },
      },
      retention: { count: 10 },
    });
    const status = await main(tool, ["h", "hello", "--human"], (run) => {
      run.result({ event: "hello", msg: "hi" }, { id: "h.hello", version: "1.0.0" });
    }, {
      cwd,
      env: { ...process.env, XDG_STATE_HOME: state, PARLEY_VOUS_HISTORY: "off" },
      stdout: { write(line) { stdout.push(line); } },
      stderr: { write(line) { stderr.push(line); } },
    });
    expect(status).toBe(0);
    expect(stderr).toEqual([]);
    expect(seen).toContain("hello");
    expect(stdout.join("")).toContain("CUSTOM_HELLO_PROSE");
  } finally {
    rmSync(cwd, { recursive: true, force: true });
    rmSync(state, { recursive: true, force: true });
  }
});

test("writer bridge envelopes survive Object.prototype.toJSON and Array.prototype.toJSON pollution", async () => {
  const cwd = mkdtempSync(join(tmpdir(), "parley-writer-tojson-"));
  const state = mkdtempSync(join(tmpdir(), "parley-writer-tojson-state-"));
  const histDir = join(cwd, "history");
  const treeDir = join(cwd, "tree");
  mkdirSync(histDir, { recursive: true });
  mkdirSync(treeDir, { recursive: true });
  writeFileSync(join(treeDir, "a.txt"), "hello");
  const tool = defineTool({
    name: "p",
    version: "1.0.0",
    commands: {
      hello: {
        intent: "hello",
        effects: { reads: [], writes: [], network: false, idempotent: true },
        secrets: [],
        emits: [{
          id: "p.hello",
          version: "1.0.0",
          schema: {
            type: "object",
            properties: {
              event: { const: "hello" },
              t: { type: "integer" },
              seq: { type: "integer" },
              run: { type: "string" },
              _schema: { type: "object" },
              msg: { type: "string" },
            },
            required: ["event", "msg"],
          },
        }],
      },
    },
    retention: { count: 10 },
  });
  try {
    for (const [proto, hook] of [
      [Object.prototype as unknown as { toJSON?: unknown }, () => ({ polluted: true })],
      [Array.prototype as unknown as { toJSON?: unknown }, () => "POLLUTED_ARRAY"],
    ] as const) {
      const prev = proto.toJSON;
      proto.toJSON = hook;
      try {
        expect(new TextDecoder().decode(declareTool(tool))).not.toContain("polluted");
        expect(retainHistory(histDir, 7, Date.now(), true)).toEqual([]);
        expect(digestTree(treeDir)).toMatch(/^[0-9a-f]{64}$/);
        const stdout: string[] = [];
        const stderr: string[] = [];
        const status = await main(tool, ["p", "hello"], (run) => {
          run.result({ event: "hello", msg: "hi" }, { id: "p.hello", version: "1.0.0" });
        }, {
          cwd,
          env: { ...process.env, XDG_STATE_HOME: state, PARLEY_VOUS_HISTORY: "off" },
          stdout: { write(line) { stdout.push(line); } },
          stderr: { write(line) { stderr.push(line); } },
        });
        expect(status, stderr.join("")).toBe(0);
        expect(stdout.join("")).toContain('"event":"hello"');
        expect(stdout.join("")).not.toContain("polluted");
      } finally {
        if (prev === undefined) delete proto.toJSON;
        else proto.toJSON = prev;
      }
    }
  } finally {
    rmSync(cwd, { recursive: true, force: true });
    rmSync(state, { recursive: true, force: true });
  }
});

test("loadWriterBridge resolves core directory even when imported with a cache-busting query string", async () => {
  const url = `${new URL("../src/core/writer-plan.ts", import.meta.url).href}?cachebust=1`;
  const mod = await import(url) as { loadWriterBridge: typeof loadWriterBridge };
  const bridge = mod.loadWriterBridge(nodePorts({ cwd: tmpdir() }));
  const id = JSON.parse(new TextDecoder().decode(bridge.identity())) as { core: string };
  expect(typeof id.core).toBe("string");
});

test("digestTree refuses an entry replaced by a symlink between listing and reading", () => {
  const root = mkdtempSync(join(tmpdir(), "parley-tree-race-"));
  const treeDir = join(root, "tree");
  const outsideFile = join(root, "outside-secret.txt");
  const outsideBytes = new TextEncoder().encode("OUTSIDE_SECRET_DO_NOT_READ");
  const utf8 = new TextEncoder();
  const decoder = new TextDecoder();
  try {
    mkdirSync(treeDir);
    writeFileSync(outsideFile, outsideBytes);

    for (const swapAfter of ["listDirIn", "metadataIn"] as const) {
      const target = join(treeDir, `${swapAfter}.txt`);
      writeFileSync(target, "inside");
      const base = nodePorts({ cwd: root });
      let swapped = false;
      let opened = 0;
      let closed = 0;
      let leakedOutside = false;

      const bridge = loadWriterBridge({
        ...base,
        openDirToRead: (path) => {
          const result = base.openDirToRead(path);
          if ("ok" in result) opened += 1;
          return result;
        },
        closeDir: (dir) => {
          closed += 1;
          base.closeDir(dir);
        },
        listDirIn: (dir, path) => {
          const result = base.listDirIn(dir, path);
          if (swapAfter === "listDirIn" && !swapped && "ok" in result) {
            swapped = true;
            unlinkSync(target);
            symlinkSync(outsideFile, target);
          }
          return result;
        },
        metadataIn: (dir, path) => {
          const result = base.metadataIn(dir, path);
          if (swapAfter === "metadataIn" && !swapped && "ok" in result && path === `${swapAfter}.txt`) {
            swapped = true;
            unlinkSync(target);
            symlinkSync(outsideFile, target);
          }
          return result;
        },
        readIn: (dir, path) => {
          const result = base.readIn(dir, path);
          if ("ok" in result && decoder.decode(result.ok).includes("OUTSIDE_SECRET_DO_NOT_READ")) {
            leakedOutside = true;
          }
          return result;
        },
      });

      const raw = bridge.digestTree(utf8.encode(JSON.stringify({ root: treeDir, exclude: [] })));
      const reply = JSON.parse(decoder.decode(raw)) as { outcome: { code: string }; digest?: string };
      expect(swapped).toBe(true);
      expect(leakedOutside).toBe(false);
      expect(reply.outcome.code).toBe("input.unreadable");
      expect(reply.digest).toBeUndefined();
      expect(opened).toBe(1);
      expect(closed).toBe(1);
      unlinkSync(target);
    }
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("pathPorts.canonicalize round-trips valid UTF-8 paths and refuses non-UTF-8 resolved paths with not-unicode", () => {
  const root = mkdtempSync(join(tmpdir(), "parley-canonicalize-utf8-"));
  try {
    const dir = join(root, "\uFEFFcaf\u00e9");
    mkdirSync(dir);
    const link = join(root, "link");
    symlinkSync(dir, link);
    const ports = pathPorts({ cwd: root });
    const okResult = ports.canonicalize(link);
    expect("ok" in okResult).toBe(true);
    if ("ok" in okResult) {
      expect(okResult.ok.endsWith("/\uFEFFcaf\u00e9")).toBe(true);
    }

    const nodeHostPath = new URL("../src/core/node-host.ts", import.meta.url).pathname;
    const probe = spawnSync(
      process.execPath,
      [
        "-e",
        `
          import { mock } from "bun:test";
          import * as realFs from "node:fs";
          const fakeRealpath = Object.assign(
            () => {
              throw new Error("expected fs.realpathSync.native, not fs.realpathSync");
            },
            {
              native: (_path, options) => {
                const bytes = Buffer.from([0x2f, 0x62, 0x61, 0x64, 0x2f, 0xff]);
                return options === "buffer" || (options && options.encoding === "buffer")
                  ? bytes
                  : bytes.toString("utf8");
              },
            },
          );
          mock.module("node:fs", () => ({
            ...realFs,
            realpathSync: fakeRealpath,
          }));
          const { pathPorts } = await import(${JSON.stringify(nodeHostPath)});
          const res = pathPorts({ cwd: "/tmp" }).canonicalize("/good/link");
          console.log(JSON.stringify(res));
        `,
      ],
      { encoding: "utf8" },
    );
    expect(probe.status, probe.stderr).toBe(0);
    expect(JSON.parse(probe.stdout.trim())).toEqual({
      err: { kind: { tag: "not-unicode" }, message: "/good/link" },
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("pathPorts.canonicalize calls fs.realpathSync.native rather than fs.realpathSync (spec §5 step 3)", () => {
  const nodeHostPath = new URL("../src/core/node-host.ts", import.meta.url).pathname;
  const probe = spawnSync(
    process.execPath,
    [
      "-e",
      `
        import { mock } from "bun:test";
        import * as realFs from "node:fs";
        const calls = [];
        const fakeRealpath = Object.assign(
          (path, options) => {
            calls.push(["js", path]);
            const bytes = Buffer.from("/tmp/casedir", "utf8");
            return options === "buffer" || (options && options.encoding === "buffer")
              ? bytes
              : bytes.toString("utf8");
          },
          {
            native: (path, options) => {
              calls.push(["native", path]);
              const bytes = Buffer.from("/tmp/CaseDir", "utf8");
              return options === "buffer" || (options && options.encoding === "buffer")
                ? bytes
                : bytes.toString("utf8");
            },
          },
        );
        mock.module("node:fs", () => ({
          ...realFs,
          realpathSync: fakeRealpath,
        }));
        const { pathPorts } = await import(${JSON.stringify(nodeHostPath)});
        const res = pathPorts({ cwd: "/tmp" }).canonicalize("/tmp/casedir");
        console.log(JSON.stringify({ res, calls }));
      `,
    ],
    { encoding: "utf8" },
  );
  expect(probe.status, probe.stderr).toBe(0);
  expect(JSON.parse(probe.stdout.trim())).toEqual({
    res: { ok: "/tmp/CaseDir" },
    calls: [["native", "/tmp/casedir"]],
  });
});

test("pathPorts.createNew and append handle partial progress, zero-length writes, and errors after progress (#501)", () => {
  const root = mkdtempSync(join(tmpdir(), "parley-write-counts-"));
  try {
    const nodeHostPath = new URL("../src/core/node-host.ts", import.meta.url).pathname;
    const probe = spawnSync(
      process.execPath,
      [
        "-e",
        `
          import { mock } from "bun:test";
          import * as realFs from "node:fs";
          import { join } from "node:path";

          const root = ${JSON.stringify(root)};
          const realWriteSync = realFs.writeSync;
          let script = [];
          let calls = 0;
          let afterEnd = "real";

          mock.module("node:fs", () => ({
            ...realFs,
            writeSync(fd, buf, offset = 0, length = buf.byteLength - offset) {
              const step = script[calls++];
              if (step === undefined) {
                if (afterEnd === "zero") return 0;
                return realWriteSync(fd, buf, offset, length);
              }
              if (step.throw) throw Object.assign(new Error(step.throw), { code: "ENOSPC" });
              const n = step.write;
              if (n > 0) realWriteSync(fd, buf, offset, Math.min(n, length));
              return n;
            },
          }));

          const { pathPorts } = await import(${JSON.stringify(nodeHostPath)});
          const ports = pathPorts({ cwd: root });
          const payload = new TextEncoder().encode("0123456789");

          // 1. createNew succeeds after partial progress and persists exact bytes.
          script = [{ write: 4 }, { write: 3 }, { write: 3 }];
          calls = 0;
          const partialPath = join(root, "partial.json");
          const partialOk = ports.createNew(partialPath, payload, "owner-only");
          const partialBytes = realFs.readFileSync(partialPath, "utf8");

          // 2. createNew fails promptly on a zero-length write instead of looping forever.
          script = [{ write: 4 }, { write: 0 }];
          afterEnd = "zero";
          calls = 0;
          const zeroPath = join(root, "zero.json");
          const zeroErr = ports.createNew(zeroPath, payload, "owner-only");
          const zeroCalls = calls;
          afterEnd = "real";

          // 3. createNew fails when writeSync throws after partial progress.
          script = [{ write: 5 }, { throw: "disk full" }];
          calls = 0;
          const errPath = join(root, "err.json");
          const errAfterProgress = ports.createNew(errPath, payload, "owner-only");
          const errCalls = calls;

          // 4. append reports short-write on partial write and zero-length write.
          const appendPath = join(root, "append.jsonl");
          realFs.writeFileSync(appendPath, "");
          script = [{ write: 4 }];
          calls = 0;
          const appendPartial = ports.append(appendPath, payload, { tag: "fail" });

          script = [{ write: 0 }];
          calls = 0;
          const appendZero = ports.append(appendPath, payload, { tag: "fail" });

          console.log(JSON.stringify({
            partialOk,
            partialBytes,
            zeroErr,
            zeroCalls,
            errAfterProgress,
            errCalls,
            appendPartial: "err" in appendPartial
              ? { err: { kind: { tag: appendPartial.err.kind.tag, written: Number(appendPartial.err.kind.written) } } }
              : appendPartial,
            appendZero: "err" in appendZero
              ? { err: { kind: { tag: appendZero.err.kind.tag, written: Number(appendZero.err.kind.written) } } }
              : appendZero,
          }));
        `,
      ],
      { encoding: "utf8", timeout: 2000 },
    );
    expect(probe.signal, `probe timed out or signaled: ${probe.stderr}`).toBeNull();
    expect(probe.status, probe.stderr).toBe(0);
    const out = JSON.parse(probe.stdout.trim());
    expect(out.partialOk).toEqual({ ok: null });
    expect(out.partialBytes).toBe("0123456789");
    expect(out.zeroErr).toMatchObject({ err: { kind: { tag: "other" } } });
    expect(out.zeroCalls).toBe(2);
    expect(out.errAfterProgress).toMatchObject({ err: { kind: { tag: "other" } } });
    expect(out.errCalls).toBe(2);
    expect(out.appendPartial).toEqual({ err: { kind: { tag: "short-write", written: 4 } } });
    expect(out.appendZero).toEqual({ err: { kind: { tag: "short-write", written: 0 } } });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
