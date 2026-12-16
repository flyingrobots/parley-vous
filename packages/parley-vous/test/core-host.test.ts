import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { nodePorts } from "../src/core/node-host.ts";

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
