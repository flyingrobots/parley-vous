import { expect, test } from "bun:test";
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
