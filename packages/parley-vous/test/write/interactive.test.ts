import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, symlinkSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import Ajv2020 from "ajv/dist/2020.js";
import { doctor } from "../../../../scripts/doctor.ts";
import resultType from "./fixtures/interactive-result.json";

const root = resolve(import.meta.dir, "../../../..");
const fixtures = join(import.meta.dir, "fixtures");
const source = join(root, "packages/parley-vous/src/write/index.ts");
const schemas = join(root, "schemas");
const scratch = join(root, ".parley-vous", "interactive-tests");
const token = "private-fixture-value";

type Mode = "success" | "failure" | "interrupt" | "headless" | "blocked" | "repeat" | "help" | "schema" | "startup" | "callback" | "default";
type Capture = {
  status: number;
  terminal: string;
  stdout: string;
  stderr: string;
  rawAtReady: boolean;
  restored: boolean;
};

function workdir() {
  mkdirSync(scratch, { recursive: true });
  return mkdtempSync(join(scratch, "case-"));
}

function capture(
  mode: Mode, redirects: string, cwd: string,
  runtime = process.execPath, entry = source, fixture = join(fixtures, "interactive.mjs"), setup?: (cwd: string) => void,
): Capture {
  if (setup) setup(cwd);
  else if (mode === "blocked") writeFileSync(join(cwd, "logs"), "existing file\n");
  else mkdirSync(join(cwd, "logs"), { mode: 0o700 });
  const child = spawnSync(process.env.PARLEY_INTERACTIVE_PYTHON ?? "python3", [
    "-B", join(fixtures, "interactive-pty.py"), mode, redirects, runtime, fixture, mode, entry,
  ], {
    cwd,
    env: {
      PATH: process.env.PATH, HOME: cwd, XDG_STATE_HOME: join(cwd, "state"),
      TMPDIR: cwd, TERM: "xterm", NO_COLOR: "1", OPENSSL_CONF: process.env.OPENSSL_CONF,
    },
    encoding: "utf8",
    timeout: 9000,
  });
  if (child.status !== 0) throw new Error(child.stderr || String(child.error ?? child.signal));
  return JSON.parse(child.stdout);
}

function lines(text: string) {
  return text.trim().split("\n").filter(Boolean).map((line) => JSON.parse(line));
}

function assertRun(c: Capture, redirects: string, status: number, interrupted = false) {
  expect(c.status, c.terminal || c.stderr).toBe(status);
  expect(c.rawAtReady).toBe(true);
  expect(c.restored).toBe(true);
  const display = c.terminal.trim().split(/\r?\n/);
  expect(display.map((line) => line.replace(/^display-ready .+$/, "display-ready"))).toEqual(
    interrupted ? ["display-ready"] : ["display-ready", "display-input k 101x39"],
  );
  const paths = JSON.parse(display[0]!.slice("display-ready ".length));
  function destination(stream: "stdout" | "stderr", redirected: boolean): string {
    if (redirected) {
      expect(paths[stream]).toBeNull();
      const marker = `caller-owned ${stream} still writable\n`;
      expect(c[stream].endsWith(marker)).toBe(true);
      return c[stream].slice(0, -marker.length);
    }
    expect(c[stream]).toBe("");
    const path = paths[stream];
    const file = lstatSync(path);
    expect(file.isFile()).toBe(true);
    expect(file.mode & 0o777).toBe(0o600);
    return readFileSync(path, "utf8");
  }
  const stdout = destination("stdout", redirects.includes("out"));
  const stderr = destination("stderr", redirects.includes("err"));
  if (paths.stdout && paths.stderr) expect(paths.stdout).not.toBe(paths.stderr);
  const out = lines(stdout);
  const err = lines(stderr);
  expect(out.map((record) => record.event)).toEqual(interrupted ? ["run", "end"] : ["run", "result", "end"]);
  expect(out[0].seq).toBe(0);
  expect(out.at(-1).status).toBe(status);
  expect(err.map((record) => record.event)).toEqual(interrupted ? ["error"] : status ? ["warning", "error"] : ["warning"]);
  const receipt = readFileSync(out[0].paths.receipt, "utf8");
  const records = lines(receipt);
  expect(records[0].event).toBe("receipt.head");
  const captureScopes = records[0].effects.bookkeeping.filter((entry: { scope: string }) => entry.scope.endsWith("/logs/"));
  expect(captureScopes).toEqual(paths.stdout || paths.stderr ? [{ op: "create", scope: join(paths.stdout ?? paths.stderr, "..") + "/" }] : []);
  expect(records.at(-1)).toEqual(out.at(-1));
  if (!interrupted) expect(records).toContainEqual(expect.objectContaining({ event: "receipt.step", decision: "rendered frame" }));
  const validate = new Ajv2020().compile(resultType.schema);
  for (const record of [...out.slice(1), ...err]) {
    expect(records).toContainEqual(expect.objectContaining(record));
    if (record.event === "result") {
      expect(validate(record)).toBe(true);
      expect(record.message).toBe("[redacted]");
      expect(validate(records.find((copy) => copy.seq === record.seq))).toBe(true);
    }
  }
  expect(stdout + stderr + receipt + c.terminal).not.toContain(token);
  expect(doctor({ stdout, stderr, receipt }, schemas).filter((line) => line.event === "doctor.violation")).toEqual([]);
}

const posixTest = process.platform === "win32" ? test.skip : test;
for (const [label, redirects] of [
  ["both streams on the terminal", "none"], ["only stdout redirected", "out"],
  ["only stderr redirected", "err"], ["both streams redirected", "out,err"],
] as const) {
  posixTest(`interactive writer: ${label}`, () => {
    assertRun(capture("success", redirects, workdir()), redirects, 0);
  }, 12000);
}

posixTest("interactive writer: handler failure restores terminal and closes owned resources", () => {
  assertRun(capture("failure", "err", workdir()), "err", 2);
}, 12000);

posixTest("interactive writer: SIGINT unwinds the active handler and restores the terminal", () => {
  assertRun(capture("interrupt", "out", workdir()), "out", 2, true);
}, 12000);

for (const mode of ["headless", "blocked"] as const) {
  posixTest(`interactive writer: ${mode} fails before starting the UI`, () => {
    const cwd = workdir();
    // Leave stdout on the terminal for the blocked path so routing must open a sink.
    const c = capture(mode, mode === "headless" ? "out,err" : "err", cwd);
    expect(c.status, c.stderr || c.terminal).toBe(3);
    expect(c.rawAtReady).toBe(false);
    expect(c.restored).toBe(true);
    expect(c.terminal + c.stdout).toBe("");
    expect(lines(c.stderr)).toEqual([expect.objectContaining({ event: "startup.failed", seq: 0 })]);
    expect(doctor({ stdout: c.stdout, stderr: c.stderr }, schemas).filter((line) => line.event === "doctor.violation")).toEqual([]);
    expect(existsSync(join(cwd, ".parley-vous"))).toBe(false);
    if (mode === "blocked") expect(readFileSync(join(cwd, "logs"), "utf8")).toBe("existing file\n");
  }, 12000);
}

posixTest("interactive writer: a capture directory symlink is refused without touching its target", () => {
  const cwd = workdir();
  const target = join(cwd, "elsewhere");
  const c = capture("blocked", "err", cwd, undefined, undefined, undefined, () => {
    mkdirSync(target);
    writeFileSync(join(target, "existing.jsonl"), "keep me\n");
    symlinkSync(target, join(cwd, "logs"));
  });
  expect(c.status).toBe(3);
  expect(c.terminal + c.stdout).toBe("");
  expect(lines(c.stderr)).toEqual([expect.objectContaining({
    event: "startup.failed", code: "startup.interactive_sink", seq: 0,
  })]);
  expect(lstatSync(join(cwd, "logs")).isSymbolicLink()).toBe(true);
  expect(readdirSync(target)).toEqual(["existing.jsonl"]);
  expect(readFileSync(join(target, "existing.jsonl"), "utf8")).toBe("keep me\n");
}, 12000);

posixTest("interactive writer: repeated sessions close terminal descriptors without waiting for keys", () => {
  const c = capture("repeat", "none", workdir());
  expect(c.status, c.terminal).toBe(0);
  expect(c.terminal.trim().split(/\r?\n/)).toEqual(Array(8).fill("display-without-key"));
  expect(c.restored).toBe(true);
}, 12000);

for (const mode of ["help", "schema", "startup", "callback"] as const) {
  posixTest(`interactive writer: capture paths are available for ${mode}`, () => {
    const c = capture(mode, "none", workdir());
    const discovery = mode === "help" || mode === "schema";
    expect(c.status, c.terminal).toBe(discovery ? 0 : 3);
    expect(c.restored).toBe(true);
    const display = c.terminal.trim();
    expect(display).toMatch(/^capture-paths [^\r\n]+$/);
    const paths = JSON.parse(display.slice("capture-paths ".length));
    const out = readFileSync(paths.stdout, "utf8");
    const err = readFileSync(paths.stderr, "utf8");
    expect(out + err).not.toContain(token);
    if (discovery) {
      const records = lines(out);
      expect(records[0].event).toBe("run");
      const receipt = readFileSync(records[0].paths.receipt, "utf8");
      expect(receipt).toContain("path notification");
      expect(receipt).toContain("capture ready");
      expect(receipt).not.toContain(token);
      if (mode === "help") expect(records.find((line) => line.event === "command").effects.bookkeeping).toContainEqual({ op: "create", scope: join(paths.stdout, "..") + "/" });
      expect(records.at(-1)).toMatchObject({ event: "end", status: 0 });
      expect(records).toContainEqual(expect.objectContaining({ event: mode === "help" ? "command" : "schema" }));
      expect(err).toBe("");
    } else {
      expect(out).toBe("");
      expect(lines(err)).toEqual([expect.objectContaining({
        event: "startup.failed", seq: 0,
        code: mode === "startup" ? "startup.arguments_invalid" : "startup.interactive_capture_callback",
      })]);
    }
  }, 12000);
}

for (const mode of ["help", "callback"] as const) {
  posixTest(`interactive writer: ${mode} callback preserves redirected output`, () => {
    const c = capture(mode, "out,err", workdir());
    expect(c.status).toBe(mode === "help" ? 0 : 3);
    expect(c.terminal).toBe("");
    const report = 'capture-paths {"stdout":null,"stderr":null}';
    const out = c.stdout.trimEnd().split("\n");
    expect(out.pop()).toBe(report);
    expect((c.stdout + c.stderr)).not.toContain(token);
    if (mode === "help") {
      expect(lines(out.join("\n"))[0].event).toBe("run");
      expect(c.stderr).toBe("");
    } else {
      expect(out).toEqual([]);
      expect(lines(c.stderr)).toEqual([expect.objectContaining({ event: "startup.failed" })]);
    }
  }, 12000);
}

posixTest("ordinary main writes to inherited destinations without creating captures", () => {
  const cwd = workdir();
  const c = capture("default", "out,err", cwd);
  expect(c.status, c.stderr).toBe(0);
  expect(c.terminal + c.stderr).toBe("");
  expect(lines(c.stdout).map((record) => record.event)).toEqual(["run", "end"]);
  expect(readdirSync(join(cwd, "logs"))).toEqual([]);
}, 12000);

const artifact = process.env.PARLEY_INTERACTIVE_ARTIFACT;
// Enable explicitly with the artifact path and a Node 22 binary. The default offline install accepts dependency
// tarballs in PARLEY_INTERACTIVE_DEPENDENCIES. CI opts into registry dependency resolution.
test.skipIf(process.platform === "win32" || !artifact)("interactive writer: Node 22 runs the packed public export", () => {
  const cwd = workdir();
  const node = process.env.PARLEY_INTERACTIVE_NODE ?? "node";
  const env = {
    PATH: process.env.PATH, HOME: cwd, TMPDIR: cwd, OPENSSL_CONF: process.env.OPENSSL_CONF,
    npm_config_cache: join(cwd, "npm-cache"),
    npm_config_userconfig: join(cwd, "user.npmrc"), npm_config_globalconfig: join(cwd, "global.npmrc"),
  };
  function command(bin: string, args: string[]) {
    const child = spawnSync(bin, args, { cwd, env, encoding: "utf8", timeout: 15000 });
    if (child.status !== 0) throw new Error(`${bin} ${args.join(" ")}\n${child.stdout}${child.stderr}${child.error ?? ""}`);
    return child.stdout.trim();
  }
  expect(command(node, ["--version"])).toMatch(/^v22\./);
  writeFileSync(join(cwd, "package.json"), JSON.stringify({ name: "interactive-consumer", private: true }));
  const packed = resolve(artifact!);
  const dependencies: string[] = JSON.parse(process.env.PARLEY_INTERACTIVE_DEPENDENCIES ?? "[]");
  const offline = process.env.PARLEY_INTERACTIVE_REGISTRY !== "1";
  command("npm", ["install", ...(offline ? ["--offline"] : []), "--ignore-scripts", "--no-audit", "--no-fund", packed, ...dependencies.map((path) => resolve(path))]);
  command("npm", ["ls", "--all", "--offline"]);
  const lock = JSON.parse(readFileSync(join(cwd, "package-lock.json"), "utf8"));
  const bytes = readFileSync(packed);
  const installed = lock.packages["node_modules/parley-vous"];
  expect(installed.integrity).toBe(`sha512-${createHash("sha512").update(bytes).digest("base64")}`);
  console.log(`Packed parley-vous@${installed.version} SHA-256 ${createHash("sha256").update(bytes).digest("hex")} (${offline ? "offline local tarballs" : "registry dependencies"})`);
  for (const file of ["interactive.mjs", "interactive-result.json"]) copyFileSync(join(fixtures, file), join(cwd, file));
  const fixture = join(cwd, "interactive.mjs");
  assertRun(capture("success", "out,err", cwd, node, "parley-vous/write", fixture), "out,err", 0);
  const repeated = capture("repeat", "none", workdir(), node, "parley-vous/write", fixture);
  expect(repeated.status, repeated.terminal).toBe(0);
  expect(repeated.terminal.trim().split(/\r?\n/)).toEqual(Array(8).fill("display-without-key"));
  expect(repeated.restored).toBe(true);
}, 40000);
