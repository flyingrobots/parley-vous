import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdtempSync, symlinkSync, utimesSync, writeFileSync, readdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { digestTree } from "../../../../scripts/lib/inv.ts";
import { retainHistory } from "../../src/write/history.ts";
import { bookkeepingFor } from "../../../../scripts/lib/location.ts";

test("standalone tree digest refuses to follow a link to a file", () => {
  const root = mkdtempSync(join(tmpdir(), "parley-tree-"));
  const file = join(root, "data");
  writeFileSync(file, "bytes");
  const content = createHash("sha256").update("bytes").digest("hex");
  const expected = createHash("sha256").update(`data\0${content}\n`).digest("hex");
  expect(digestTree(root)).toBe(expected);
  symlinkSync(file, join(root, "link"));
  expect(digestTree(root, ["link"])).toBe(expected);
  expect(() => digestTree(root)).toThrow("input.unreadable");
});

test("standalone history retention spares yesterday and recently modified segments", () => {
  const root = mkdtempSync(join(tmpdir(), "parley-history-"));
  const names = ["2026-01-01.jsonl", "2026-01-02.jsonl", "2026-01-03.jsonl", "2026-01-04.jsonl"] as const;
  for (const name of names) writeFileSync(join(root, name), "");
  const old = new Date("2026-01-01T00:00:00Z");
  const now = new Date("2026-01-04T12:00:00Z");
  for (const name of names) {
    const modified = name === names[1] || name === names[3] ? now : old;
    utimesSync(join(root, name), modified, modified);
  }
  expect(retainHistory(root, 1, now.getTime(), true)).toEqual([names[0]]);
  expect(readdirSync(root).sort()).toEqual([...names]);
  expect(retainHistory(root, 1, now.getTime())).toEqual([names[0]]);
  expect(readdirSync(root).sort()).toEqual(names.slice(1));
  expect(() => retainHistory(root, 1, -1)).toThrow(RangeError);
});

test("bookkeepingFor includes the append scope for the repository receipt directory", () => {
  const root = mkdtempSync(join(tmpdir(), "parley-bookkeeping-"));
  const entries = bookkeepingFor(root, { XDG_STATE_HOME: join(root, "state") });
  expect(entries).toContainEqual({
    op: "append",
    scope: `${root}/.parley-vous/receipts/`,
  });
});
