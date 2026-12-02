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
