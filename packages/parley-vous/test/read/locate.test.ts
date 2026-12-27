// A history segment a caller names is resolved against the caller's stated working directory, not
// the process's (flyingrobots/parley-vous#246 review, `read/load.ts`): `opts.cwd` is the directory
// the whole read is made against.
import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { loadReceipts } from "../../src/read/index.ts";

const RUN = "01M81NYC9E28S33150VJB00001";
const end = `{"event":"end","t":1,"seq":4,"run":"${RUN}","status":0,"receipt":"/p","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}\n`;

test("a relative history segment is read from the stated cwd, not the process's", () => {
  const cwd = mkdtempSync(join(tmpdir(), "parley-locate-"));
  mkdirSync(join(cwd, "h"));
  writeFileSync(join(cwd, "h", "2026-12-01.jsonl"), end);
  const load = loadReceipts({ cwd, history: ["h/2026-12-01.jsonl"], env: { XDG_STATE_HOME: join(cwd, "state") }, home: cwd });
  expect(load.files.map((f) => [f.where, f.file])).toEqual([["history", join(cwd, "h", "2026-12-01.jsonl")]]);
  expect(load.bundles.map((b) => b.run)).toEqual([RUN]);
});

// The state-key vectors, `conformance/locations/state-keys.jsonl` (spec §5): a canonical root and the
// key the writer and the reader derive for it. The roots do not exist, so each is its own canonical path.
import { createHash } from "node:crypto";
import { existsSync, readFileSync, realpathSync } from "node:fs";
import { resolve } from "node:path";
import { bookkeepingFor } from "../../../../scripts/lib/location.ts";
import { stateReceiptDir } from "../helpers/locate.ts";

test("the writer and the reader derive each vector's key", () => {
  const file = resolve(import.meta.dir, "../../../../conformance/locations/state-keys.jsonl");
  const cases = readFileSync(file, "utf8").trimEnd().split("\n").map((l) => JSON.parse(l) as { name: string; root: string; key: string });
  expect(cases.length).toBeGreaterThanOrEqual(15);
  const env = { XDG_STATE_HOME: "/state" };
  for (const c of cases) {
    const want = `/state/parley-vous/${c.key}/receipts`;
    expect({ name: c.name, reader: stateReceiptDir({ cwd: c.root, env, home: "/home/u" }) }).toEqual({ name: c.name, reader: want });
    const scopes = bookkeepingFor(c.root, env, "/home/u").map((b) => b.scope);
    expect({ name: c.name, writer: scopes.includes(`${want}/`) }).toEqual({ name: c.name, writer: true });
  }
});

test("state key matches the spelling returned by the host canonicalizer (spec §5 step 3)", () => {
  const base = mkdtempSync(join(tmpdir(), "parley-case-"));
  const stored = join(base, "CaseDir");
  mkdirSync(stored);
  const alternate = join(base, "casedir");
  const env = { XDG_STATE_HOME: "/state" };
  const keyFor = (root: string) => createHash("sha256").update(root, "utf8").digest("hex").slice(0, 16);

  const storedCanonical = realpathSync(stored);
  const wantStored = `/state/parley-vous/${keyFor(storedCanonical)}/receipts`;
  expect(stateReceiptDir({ cwd: stored, env, home: "/home/u" })).toBe(wantStored);
  expect(bookkeepingFor(stored, env, "/home/u").map((b) => b.scope)).toContain(`${wantStored}/`);

  if (existsSync(alternate)) {
    const altCanonical = realpathSync(alternate);
    const wantAlt = `/state/parley-vous/${keyFor(altCanonical)}/receipts`;
    expect(stateReceiptDir({ cwd: alternate, env, home: "/home/u" })).toBe(wantAlt);
    expect(bookkeepingFor(alternate, env, "/home/u").map((b) => b.scope)).toContain(`${wantAlt}/`);
  }
});
