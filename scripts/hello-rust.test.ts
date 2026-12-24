// Issue #221: examples/hello/rust builds, reads the TypeScript hello tool's output with the
// crate's reader, and writes each accepted line back verbatim from record.raw. The test builds
// and runs it and checks that the output equals its input byte-for-byte.
import { describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import {
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  realpathSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve, sep } from "node:path";
import { liftDefaultTimeout, PROCESS_TEST_TIMEOUT } from "./test-timeout.ts";

liftDefaultTimeout();

const REPO = realpathSync(resolve(import.meta.dir, ".."));
const TYPESCRIPT = join(REPO, "examples", "hello", "typescript");
const RUST = join(REPO, "examples", "hello", "rust");
const PKG_CORE_WASM = join(REPO, "packages", "parley-vous", "core", "parley-vous.wasm");

const within = (child: string, parent: string) =>
  child === parent || child.startsWith(parent.endsWith(sep) ? parent : parent + sep);

function runChecked(
  bin: string,
  args: string[],
  opts: {
    cwd: string;
    env: Record<string, string | undefined>;
    input?: string;
    timeout?: number;
  },
): { stdout: string; stderr: string } {
  const result = spawnSync(bin, args, {
    cwd: opts.cwd,
    env: opts.env,
    input: opts.input,
    encoding: "utf8",
    timeout: opts.timeout ?? PROCESS_TEST_TIMEOUT,
  });
  if (result.status !== 0) {
    throw new Error(
      `${bin} ${args.join(" ")} exited ${String(result.status)}\nstdout:\n${result.stdout ?? ""}\nstderr:\n${result.stderr ?? ""}${result.error ? `\nerror: ${String(result.error)}` : ""}`,
    );
  }
  return { stdout: result.stdout ?? "", stderr: result.stderr ?? "" };
}

function jsonLines(text: string): unknown[] {
  return text
    .split("\n")
    .filter((line) => line.length > 0)
    .map((line) => JSON.parse(line) as unknown);
}

function packWorkspacePackage(
  workspaceName: string,
  dest: string,
  env: Record<string, string | undefined>,
): string {
  const { stdout } = runChecked(
    "npm",
    ["pack", "--ignore-scripts", "--workspace", workspaceName, "--pack-destination", dest],
    { cwd: REPO, env },
  );
  const filename = stdout.trim().split("\n").pop()?.trim();
  if (!filename) throw new Error(`npm pack for ${workspaceName} returned no filename`);
  const tarball = join(dest, filename);
  if (!existsSync(tarball)) throw new Error(`expected tarball at ${tarball}`);
  return tarball;
}

describe("examples/hello/rust (#221)", () => {
  test("builds, reads the TypeScript hello output, and writes the same JSON back", () => {
    expect(existsSync(join(RUST, "Cargo.toml")), `expected ${RUST}/Cargo.toml`).toBe(true);
    expect(existsSync(join(RUST, "src", "main.rs")), `expected ${RUST}/src/main.rs`).toBe(true);
    expect(
      existsSync(PKG_CORE_WASM),
      `staged Wasm core missing at ${PKG_CORE_WASM}; run bun scripts/pack-core.ts --npm`,
    ).toBe(true);

    const scratch = realpathSync(mkdtempSync(join(tmpdir(), "hello-rust-")));
    expect(within(scratch, REPO)).toBe(false);

    const buildEnv: Record<string, string | undefined> = {
      ...process.env,
      CARGO_TARGET_DIR: join(scratch, "target"),
    };

    const runEnv: Record<string, string | undefined> = {
      ...process.env,
      HOME: scratch,
      XDG_STATE_HOME: join(scratch, "state"),
      PARLEY_VOUS_HISTORY: "off",
      npm_config_cache: join(scratch, "npm-cache"),
      npm_config_userconfig: join(scratch, "user.npmrc"),
      npm_config_globalconfig: join(scratch, "global.npmrc"),
    };

    const tarballs = join(scratch, "tarballs");
    const consumer = join(scratch, "consumer");
    const runDir = join(scratch, "run");
    mkdirSync(tarballs, { recursive: true });
    mkdirSync(runDir, { recursive: true });

    const parleyTarball = packWorkspacePackage("parley-vous", tarballs, runEnv);
    const secretShapesTarball = packWorkspacePackage("@flyingrobots/secret-shapes", tarballs, runEnv);
    cpSync(TYPESCRIPT, consumer, { recursive: true });
    runChecked(
      "npm",
      [
        "install",
        "--ignore-scripts",
        "--no-audit",
        "--no-fund",
        "--prefer-offline",
        parleyTarball,
        secretShapesTarball,
      ],
      { cwd: consumer, env: runEnv, timeout: 60_000 },
    );
    runChecked("bun", ["run", "build"], { cwd: consumer, env: runEnv, timeout: 60_000 });
    const builtEntry = join(consumer, "dist", "hello.js");
    expect(existsSync(builtEntry), `expected ${builtEntry}`).toBe(true);
    const hello = runChecked("bun", ["run", builtEntry, "greet"], {
      cwd: runDir,
      env: runEnv,
      timeout: 60_000,
    });
    expect(hello.stdout.length).toBeGreaterThan(0);
    expect(hello.stderr).toBe("");

    runChecked(
      "cargo",
      ["build", "--manifest-path", join(RUST, "Cargo.toml"), "--locked"],
      { cwd: REPO, env: buildEnv, timeout: 180_000 },
    );
    const binary = join(scratch, "target", "debug", "hello-rust");
    expect(existsSync(binary), `expected ${binary}`).toBe(true);

    const echoed = runChecked(binary, [], {
      cwd: runDir,
      env: runEnv,
      input: hello.stdout,
      timeout: 60_000,
    });
    expect(echoed.stdout).toBe(hello.stdout);
    expect(echoed.stderr).toBe("");
    const events = jsonLines(echoed.stdout).map((row) => (row as { event?: string }).event);
    expect(events).toEqual(["run", "result", "end"]);
    expect(echoed.stdout).toContain("hello.greeting");

    for (const badInput of ['{"not":"parley"}\n', '{"event":"run"']) {
      const bad = spawnSync(binary, [], {
        cwd: runDir,
        env: runEnv,
        input: badInput,
        encoding: "utf8",
        timeout: 60_000,
      });
      expect(bad.status).toBe(1);
      expect(bad.stdout).toBe("");
      expect(bad.stderr.length).toBeGreaterThan(0);
    }
  }, 600_000);
});
