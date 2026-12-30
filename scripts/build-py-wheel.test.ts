import { afterAll, describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { buildPyWheel, resolveSourceDateEpoch } from "./build-py-wheel.ts";

const REPO = resolve(import.meta.dir, "..");
const scratch = mkdtempSync(join(tmpdir(), "parley-py-wheel-test-"));
afterAll(() => rmSync(scratch, { recursive: true, force: true }));

const sha256 = (path: string) => createHash("sha256").update(readFileSync(path)).digest("hex");

describe("deterministic Python wheel build (R-1 / P-5)", () => {
  test("two builds separated by >=2s on the same commit produce identical wheel SHA-256 digests and normalized ZIP timestamps", async () => {
    const uvCheck = spawnSync("uv", ["--version"], { encoding: "utf8" });
    if (uvCheck.status !== 0) {
      throw new Error(`uv is required for wheel determinism test: ${uvCheck.stderr || uvCheck.error?.message || uvCheck.status}`);
    }

    const expectedEpoch = resolveSourceDateEpoch(REPO);
    const out1 = join(scratch, "t1");
    const out2 = join(scratch, "t2");

    const w1 = buildPyWheel(REPO, out1, { allowMissingCore: true });
    await Bun.sleep(2100);
    const w2 = buildPyWheel(REPO, out2, { allowMissingCore: true });

    expect(sha256(w1)).toBe(sha256(w2));

    const inspect = spawnSync(
      "python3",
      [
        "-I",
        "-c",
        "import json, sys, time, zipfile\nwith zipfile.ZipFile(sys.argv[1]) as z:\n  print(json.dumps(sorted(set(i.date_time for i in z.infolist()))))\n",
        w1,
      ],
      { encoding: "utf8" },
    );
    expect(inspect.status, inspect.stderr).toBe(0);
    const d = new Date(expectedEpoch * 1000);
    const expectedTuple = [
      d.getUTCFullYear(),
      d.getUTCMonth() + 1,
      d.getUTCDate(),
      d.getUTCHours(),
      d.getUTCMinutes(),
      d.getUTCSeconds() - (d.getUTCSeconds() % 2),
    ];
    const observed = JSON.parse(inspect.stdout.trim()) as number[][];
    expect(observed).toEqual([expectedTuple]);

    // Verify cross-umask determinism and normalized Unix permissions (B-F-1):
    // a build under umask 0002 must produce the exact same wheel SHA-256 as umask 0022.
    const outUmask = join(scratch, "t-umask-0002");
    const umaskRun = spawnSync(
      "bash",
      [
        "-c",
        `umask 0002 && bun "${join(REPO, "scripts/build-py-wheel.ts")}" --out "${outUmask}" --allow-missing-core`,
      ],
      {
        cwd: REPO,
        env: { ...process.env, SOURCE_DATE_EPOCH: String(expectedEpoch) },
        encoding: "utf8",
      },
    );
    expect(umaskRun.status, umaskRun.stderr).toBe(0);
    const umaskWheel = join(outUmask, w1.split("/").pop()!);
    expect(sha256(umaskWheel)).toBe(sha256(w1));

    const permsInspect = spawnSync(
      "python3",
      [
        "-I",
        "-c",
        "import json, sys, zipfile\nwith zipfile.ZipFile(sys.argv[1]) as z:\n  print(json.dumps([[i.filename, i.create_system, oct(i.external_attr >> 16)] for i in z.infolist()]))\n",
        w1,
      ],
      { encoding: "utf8" },
    );
    expect(permsInspect.status, permsInspect.stderr).toBe(0);
    const entries = JSON.parse(permsInspect.stdout.trim()) as [string, number, string][];
    for (const [name, createSystem, mode] of entries) {
      expect(createSystem, name).toBe(3);
      expect(["0o100644", "0o100755", "0o40755"], `${name} mode ${mode}`).toContain(mode);
    }
  }, 30_000);
});
