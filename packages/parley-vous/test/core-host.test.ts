import { expect, test } from "bun:test";
import { existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { appendHistorySegment, nodePorts, pathPorts } from "../src/core/node-host.ts";
import { isHistoryFailure, openHistory } from "../src/write/history.ts";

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
