// A history segment a caller names is resolved against the caller's stated working directory, not
// the process's (flyingrobots/parley-vous#246 review, `read/load.ts`): `opts.cwd` is the directory
// the whole read is made against.
import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { loadReceipts } from "../helpers/authority.ts";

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
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { resolve } from "node:path";
import { bookkeepingFor } from "../../../../scripts/lib/location.ts";
import { pathPorts } from "../../src/core/node-host.ts";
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
  try {
    const stored = join(base, "CaseDir");
    mkdirSync(stored);
    const alternate = join(base, "casedir");
    const env = { XDG_STATE_HOME: "/state" };
    const keyFor = (root: string) => createHash("sha256").update(root, "utf8").digest("hex").slice(0, 16);

    const storedCanonical = realpathSync.native(stored);
    const wantStored = `/state/parley-vous/${keyFor(storedCanonical)}/receipts`;
    expect(pathPorts({ cwd: stored }).canonicalize(stored)).toEqual({ ok: storedCanonical });
    expect(stateReceiptDir({ cwd: stored, env, home: "/home/u" })).toBe(wantStored);
    expect(bookkeepingFor(stored, env, "/home/u").map((b) => b.scope)).toContain(`${wantStored}/`);

    if (existsSync(alternate)) {
      const altCanonical = realpathSync.native(alternate);
      if (process.platform === "darwin") {
        expect(altCanonical).toBe(storedCanonical);
        expect(altCanonical.endsWith("/CaseDir")).toBe(true);
      }
      const wantAlt = `/state/parley-vous/${keyFor(altCanonical)}/receipts`;
      expect(pathPorts({ cwd: alternate }).canonicalize(alternate)).toEqual({ ok: altCanonical });
      expect(stateReceiptDir({ cwd: alternate, env, home: "/home/u" })).toBe(wantAlt);
      expect(bookkeepingFor(alternate, env, "/home/u").map((b) => b.scope)).toContain(`${wantAlt}/`);
    }
  } finally {
    rmSync(base, { recursive: true, force: true });
  }
});

test("bookkeepingFor and stateReceiptDir call fs.realpathSync.native rather than fs.realpathSync (spec §5 step 3)", () => {
  const locationPath = resolve(import.meta.dir, "../../../../scripts/lib/location.ts");
  const locateHelperPath = resolve(import.meta.dir, "../helpers/locate.ts");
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
            const bytes = Buffer.from("/work/casedir", "utf8");
            return options === "buffer" || (options && options.encoding === "buffer")
              ? bytes
              : bytes.toString("utf8");
          },
          {
            native: (path, options) => {
              calls.push(["native", path]);
              const bytes = Buffer.from("/work/CaseDir", "utf8");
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
        const { bookkeepingFor } = await import(${JSON.stringify(locationPath)});
        const { stateReceiptDir } = await import(${JSON.stringify(locateHelperPath)});
        const env = { XDG_STATE_HOME: "/state" };
        const scopes = bookkeepingFor("/work/casedir", env, "/home/u").map((b) => b.scope);
        const readerDir = stateReceiptDir({ cwd: "/work/casedir", env, home: "/home/u" });
        console.log(JSON.stringify({ scopes, readerDir, calls }));
      `,
    ],
    { encoding: "utf8" },
  );
  expect(probe.status, probe.stderr).toBe(0);
  const wantKey = createHash("sha256").update("/work/CaseDir", "utf8").digest("hex").slice(0, 16);
  const wantDir = `/state/parley-vous/${wantKey}/receipts`;
  const parsed = JSON.parse(probe.stdout.trim()) as { scopes: string[]; readerDir: string; calls: [string, string][] };
  expect(parsed.scopes).toContain(`${wantDir}/`);
  expect(parsed.readerDir).toBe(wantDir);
  expect(parsed.calls).toEqual([
    ["native", "/work/casedir"],
    ["native", "/work/casedir"],
  ]);
});

test("bookkeepingFor and stateReceiptDir retain the original root when realpathSync.native resolves non-UTF-8 bytes", () => {
  const locationPath = resolve(import.meta.dir, "../../../../scripts/lib/location.ts");
  const locateHelperPath = resolve(import.meta.dir, "../helpers/locate.ts");
  const probe = spawnSync(
    process.execPath,
    [
      "-e",
      `
        import { mock } from "bun:test";
        import * as realFs from "node:fs";
        const raw = Buffer.from([0x2f, 0xff]);
        const fakeRealpath = Object.assign(
          () => {
            throw new Error("expected fs.realpathSync.native, not fs.realpathSync");
          },
          {
            native: (_path, options) => (
              options === "buffer" || (options && options.encoding === "buffer")
                ? raw
                : raw.toString("utf8")
            ),
          },
        );
        mock.module("node:fs", () => ({
          ...realFs,
          realpathSync: fakeRealpath,
        }));
        const { bookkeepingFor } = await import(${JSON.stringify(locationPath)});
        const { stateReceiptDir } = await import(${JSON.stringify(locateHelperPath)});
        const env = { XDG_STATE_HOME: "/state" };
        const scopes = bookkeepingFor("/work/link", env, "/home/u").map((b) => b.scope);
        const readerDir = stateReceiptDir({ cwd: "/work/link", env, home: "/home/u" });
        console.log(JSON.stringify({ scopes, readerDir }));
      `,
    ],
    { encoding: "utf8" },
  );
  expect(probe.status, probe.stderr).toBe(0);
  const wantKey = createHash("sha256").update("/work/link", "utf8").digest("hex").slice(0, 16);
  const wantDir = `/state/parley-vous/${wantKey}/receipts`;
  const replacementKey = createHash("sha256").update("/\uFFFD", "utf8").digest("hex").slice(0, 16);
  const parsed = JSON.parse(probe.stdout.trim()) as { scopes: string[]; readerDir: string };
  expect(parsed.scopes).toContain(`${wantDir}/`);
  expect(parsed.readerDir).toBe(wantDir);
  expect(parsed.readerDir).not.toContain(replacementKey);
});

test("under Node, pathPorts.canonicalize and location helpers return stored APFS directory case (spec §5 step 3)", async () => {
  const nodeCheck = spawnSync("node", ["--version"], { encoding: "utf8" });
  expect(nodeCheck.status, nodeCheck.stderr).toBe(0);

  const scratch = mkdtempSync(join(tmpdir(), "parley-node-case-"));
  try {
    const outDir = join(scratch, "bundle");
    const build = await Bun.build({
      entrypoints: [
        resolve(import.meta.dir, "../../src/core/node-host.ts"),
        resolve(import.meta.dir, "../../../../scripts/lib/location.ts"),
        resolve(import.meta.dir, "../helpers/locate.ts"),
      ],
      outdir: outDir,
      target: "node",
      format: "esm",
      splitting: false,
    });
    expect(build.success, build.logs.map((l) => l.message).join("\n")).toBe(true);
    const outputFor = (suffix: string): string => {
      const hit = build.outputs.find((o) => o.path.endsWith(suffix));
      if (!hit) throw new Error(`missing build output ending with ${suffix}`);
      return hit.path;
    };
    const nodeHostJs = outputFor("/node-host.js");
    const locationJs = outputFor("/location.js");
    const locateHelperJs = outputFor("/locate.js");

    const stored = join(scratch, "CaseDir");
    mkdirSync(stored);
    const alternate = join(scratch, "casedir");
    const storedCanonical = realpathSync.native(stored);
    const keyFor = (root: string) => createHash("sha256").update(root, "utf8").digest("hex").slice(0, 16);

    const runner = spawnSync(
      "node",
      [
        "--input-type=module",
        "-e",
        `
          import { existsSync, realpathSync } from "node:fs";
          import { pathPorts } from ${JSON.stringify(nodeHostJs)};
          import { bookkeepingFor } from ${JSON.stringify(locationJs)};
          import { stateReceiptDir } from ${JSON.stringify(locateHelperJs)};

          const stored = ${JSON.stringify(stored)};
          const alternate = ${JSON.stringify(alternate)};
          const env = { XDG_STATE_HOME: "/state" };
          const storedCanon = pathPorts({ cwd: stored }).canonicalize(stored);
          const storedScopes = bookkeepingFor(stored, env, "/home/u").map((b) => b.scope);
          const storedReader = stateReceiptDir({ cwd: stored, env, home: "/home/u" });
          const altExists = existsSync(alternate);
          const altNative = altExists ? realpathSync.native(alternate) : null;
          const altCanon = altExists ? pathPorts({ cwd: alternate }).canonicalize(alternate) : null;
          const altScopes = altExists ? bookkeepingFor(alternate, env, "/home/u").map((b) => b.scope) : null;
          const altReader = altExists ? stateReceiptDir({ cwd: alternate, env, home: "/home/u" }) : null;
          console.log(JSON.stringify({ storedCanon, storedScopes, storedReader, altExists, altNative, altCanon, altScopes, altReader }));
        `,
      ],
      { encoding: "utf8" },
    );
    expect(runner.status, runner.stderr).toBe(0);
    const got = JSON.parse(runner.stdout.trim()) as {
      storedCanon: { ok?: string; err?: unknown };
      storedScopes: string[];
      storedReader: string;
      altExists: boolean;
      altNative: string | null;
      altCanon: { ok?: string; err?: unknown } | null;
      altScopes: string[] | null;
      altReader: string | null;
    };

    const wantStored = `/state/parley-vous/${keyFor(storedCanonical)}/receipts`;
    expect(got.storedCanon).toEqual({ ok: storedCanonical });
    expect(got.storedScopes).toContain(`${wantStored}/`);
    expect(got.storedReader).toBe(wantStored);

    if (got.altExists) {
      expect(got.altNative).not.toBeNull();
      const altExpected = got.altNative!;
      if (process.platform === "darwin") {
        expect(altExpected).toBe(storedCanonical);
        expect(altExpected.endsWith("/CaseDir")).toBe(true);
      }
      const wantAlt = `/state/parley-vous/${keyFor(altExpected)}/receipts`;
      expect(got.altCanon).toEqual({ ok: altExpected });
      expect(got.altScopes).toContain(`${wantAlt}/`);
      expect(got.altReader).toBe(wantAlt);
    }
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
});
