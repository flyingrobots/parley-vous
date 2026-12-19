// Issue #217: A hello-world tool built on parley-vous (npm) runs and its output passes the doctor.
//
// Builds and runs `examples/hello/typescript` in a clean consumer directory outside the workspace,
// installing `parley-vous` from its packed tarball artifact (never a workspace link), and verifies
// that its stdout, stderr and receipt pass `scripts/doctor.ts`.
import { describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  cpSync,
  existsSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  realpathSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve, sep } from "node:path";
import { doctor, type Summary } from "./doctor.ts";
import { PROCESS_TEST_TIMEOUT } from "./test-timeout.ts";

const REPO = realpathSync(resolve(import.meta.dir, ".."));
const EXAMPLE = join(REPO, "examples", "hello", "typescript");
const PKG_CORE_WASM = join(REPO, "packages", "parley-vous", "core", "parley-vous.wasm");
const PKG_CORE_IDENTITY = join(REPO, "packages", "parley-vous", "core", "identity.json");

const within = (child: string, parent: string) =>
  child === parent || child.startsWith(parent.endsWith(sep) ? parent : parent + sep);

function runChecked(
  bin: string,
  args: string[],
  opts: { cwd: string; env: Record<string, string | undefined>; timeout?: number },
): { stdout: string; stderr: string } {
  const result = spawnSync(bin, args, {
    cwd: opts.cwd,
    env: opts.env,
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

function packWorkspacePackage(workspaceName: string, dest: string, env: Record<string, string | undefined>): string {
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

describe("examples/hello/typescript (#217)", () => {
  test("example directory declares its SDL result message, schema, generated-types source and non-workspace manifest", () => {
    const sdlPath = join(EXAMPLE, "schema", "hello.graphql");
    const schemaPath = join(EXAMPLE, "src", "greeting.schema.json");
    const srcPath = join(EXAMPLE, "src", "index.ts");
    const manifestPath = join(EXAMPLE, "package.json");
    const readmePath = join(EXAMPLE, "README.md");

    for (const file of [sdlPath, schemaPath, srcPath, manifestPath, readmePath]) {
      expect(existsSync(file), `expected ${file} to exist`).toBe(true);
    }

    const sdl = readFileSync(sdlPath, "utf8");
    expect(sdl).toContain('@parley_vous_message(id: "hello.greeting", version: "1.0.0"');
    expect(sdl).toContain("greeting: String!");
    expect(sdl).toContain("target: String!");

    const schema = JSON.parse(readFileSync(schemaPath, "utf8")) as {
      properties?: Record<string, unknown>;
      required?: string[];
    };
    expect(schema.properties).toHaveProperty("greeting");
    expect(schema.properties).toHaveProperty("target");
    expect(schema.required).toEqual(expect.arrayContaining(["greeting", "target"]));

    const src = readFileSync(srcPath, "utf8");
    expect(src).toContain('from "parley-vous/write"');
    expect(src).toContain("Messages");

    const manifest = JSON.parse(readFileSync(manifestPath, "utf8")) as {
      dependencies?: Record<string, string>;
      scripts?: Record<string, string>;
    };
    const dep = manifest.dependencies?.["parley-vous"];
    expect(typeof dep).toBe("string");
    expect(dep).not.toMatch(/^(workspace:|file:|link:|\.\.?\/)/);
    expect(typeof manifest.scripts?.build).toBe("string");

    // Spec §2.2: a program that supplies inv documents its derivation and its scope.
    // The copied example carries only this page, not the package README.
    const readme = readFileSync(readmePath, "utf8");
    expect(readme).toContain("SHA-256");
    expect(readme).toContain("{ tool, v, command, resolved, inputs: [{ path, role?, sha256 }] }");
    expect(readme).toContain("no declared inputs");
    expect(readme).toContain("hello-typescript");
  });

  test(
    "builds and runs from the packed parley-vous artifact outside the workspace and passes the doctor",
    () => {
      expect(
        existsSync(PKG_CORE_WASM),
        `staged Wasm core missing at ${PKG_CORE_WASM}; run bun scripts/pack-core.ts --npm`,
      ).toBe(true);

      const scratch = realpathSync(mkdtempSync(join(tmpdir(), "hello-ts-")));
      expect(within(scratch, REPO)).toBe(false);

      const tarballs = join(scratch, "tarballs");
      const consumer = join(scratch, "consumer");
      const runDir = join(scratch, "run");
      const artifacts = join(scratch, "artifacts");
      mkdirSync(tarballs, { recursive: true });
      mkdirSync(runDir, { recursive: true });
      mkdirSync(artifacts, { recursive: true });

      const env: Record<string, string | undefined> = {
        ...process.env,
        HOME: scratch,
        XDG_STATE_HOME: join(scratch, "state"),
        PARLEY_VOUS_HISTORY: "off",
        npm_config_cache: join(scratch, "npm-cache"),
        npm_config_userconfig: join(scratch, "user.npmrc"),
        npm_config_globalconfig: join(scratch, "global.npmrc"),
      };

      const parleyTarball = packWorkspacePackage("parley-vous", tarballs, env);
      const secretShapesTarball = packWorkspacePackage("@flyingrobots/secret-shapes", tarballs, env);

      cpSync(EXAMPLE, consumer, { recursive: true });

      // Install the packed tarball artifact (never a workspace link) into the isolated consumer.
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
        { cwd: consumer, env, timeout: 60_000 },
      );

      // Verify the installed package came from the packed artifact, not a symlink or workspace copy.
      const installedPkg = join(consumer, "node_modules", "parley-vous");
      expect(existsSync(installedPkg)).toBe(true);
      expect(lstatSync(installedPkg).isSymbolicLink()).toBe(false);
      expect(within(realpathSync(installedPkg), REPO)).toBe(false);

      const lock = JSON.parse(readFileSync(join(consumer, "package-lock.json"), "utf8")) as {
        packages?: Record<string, { integrity?: string; link?: boolean }>;
      };
      const expectedIntegrity = `sha512-${createHash("sha512").update(readFileSync(parleyTarball)).digest("base64")}`;
      expect(lock.packages?.["node_modules/parley-vous"]?.link).not.toBe(true);
      expect(lock.packages?.["node_modules/parley-vous"]?.integrity).toBe(expectedIntegrity);

      // Verify the migrated Wasm core and identity pins are bundled in the installed artifact.
      const installedWasm = join(installedPkg, "core", "parley-vous.wasm");
      const installedIdentity = join(installedPkg, "core", "identity.json");
      expect(existsSync(installedWasm)).toBe(true);
      expect(existsSync(installedIdentity)).toBe(true);
      expect(readFileSync(installedIdentity, "utf8")).toBe(readFileSync(PKG_CORE_IDENTITY, "utf8"));
      const pins = JSON.parse(readFileSync(installedIdentity, "utf8")) as { coreSha256: string };
      expect(createHash("sha256").update(readFileSync(installedWasm)).digest("hex")).toBe(pins.coreSha256);

      // Build the example inside the isolated consumer directory.
      runChecked("bun", ["run", "build"], { cwd: consumer, env });
      const builtEntry = join(consumer, "dist", "hello.js");
      expect(existsSync(builtEntry)).toBe(true);

      // Run the built tool against a clean working directory and capture stdout, stderr, and receipt.
      const greetRun = runChecked("bun", ["run", builtEntry, "greet", "--name", "world"], {
        cwd: runDir,
        env,
      });
      expect(greetRun.stderr).toBe("");

      const stdoutLines = greetRun.stdout
        .trimEnd()
        .split("\n")
        .map((line) => JSON.parse(line) as Record<string, unknown>);
      expect(stdoutLines.map((line) => line.event)).toEqual(["run", "result", "end"]);

      const bootstrap = stdoutLines[0] as { paths?: { receipt?: string }; run?: string };
      const result = stdoutLines[1] as {
        greeting?: string;
        target?: string;
        _schema?: { id?: string; version?: string };
      };
      const end = stdoutLines[2] as { status?: number; redacted?: boolean };

      expect(result.greeting).toBe("hello, world");
      expect(result.target).toBe("world");
      expect(result._schema).toEqual({ id: "hello.greeting", version: "1.0.0" });
      expect(end.status).toBe(0);
      expect(end.redacted).toBe(false);

      const receiptPath = bootstrap.paths?.receipt;
      expect(typeof receiptPath).toBe("string");
      expect(existsSync(receiptPath!)).toBe(true);
      const receiptText = readFileSync(receiptPath!, "utf8");

      // Examine the captured artifacts with the doctor (both API and CLI).
      const verdicts = doctor(
        { stdout: greetRun.stdout, stderr: greetRun.stderr, receipt: receiptText },
        join(REPO, "schemas"),
      );
      const summary = verdicts.at(-1) as Summary | undefined;
      expect(summary?.event).toBe("doctor.summary");
      expect(summary?.passed).toBe(true);
      expect(summary?.violations).toBe(0);
      expect(summary?.status).toBe(0);

      const stdoutFile = join(artifacts, "stdout.jsonl");
      const stderrFile = join(artifacts, "stderr.jsonl");
      writeFileSync(stdoutFile, greetRun.stdout);
      writeFileSync(stderrFile, greetRun.stderr);

      const cliDoctor = runChecked(
        "bun",
        ["run", "scripts/doctor.ts", "--stdout", stdoutFile, "--stderr", stderrFile, "--receipt", receiptPath!],
        { cwd: REPO, env },
      );
      const cliSummary = JSON.parse(cliDoctor.stdout.trimEnd().split("\n").pop() ?? "{}") as Summary;
      expect(cliSummary.event).toBe("doctor.summary");
      expect(cliSummary.passed).toBe(true);
      expect(cliSummary.violations).toBe(0);

      // A rejected greet must not record the successful default interpretation (spec §2.2, §3.2, §5).
      const rejected = spawnSync("bun", ["run", builtEntry, "greet", "--nope"], {
        cwd: runDir,
        env,
        encoding: "utf8",
        timeout: PROCESS_TEST_TIMEOUT,
      });
      expect(rejected.status, `greet --nope exited ${String(rejected.status)}\nstdout:\n${rejected.stdout ?? ""}\nstderr:\n${rejected.stderr ?? ""}`).toBe(3);
      expect(rejected.stdout).toBe("");
      const startup = JSON.parse((rejected.stderr ?? "").trimEnd().split("\n")[0] ?? "{}") as {
        event?: string;
        code?: string;
        inv?: string;
      };
      expect(startup.event).toBe("startup.failed");
      expect(startup.code).toBe("startup.arguments_invalid");
      expect(startup.inv).toBeUndefined();
      const okHead = JSON.parse(receiptText.split("\n")[0] ?? "{}") as {
        inv?: string;
        resolved?: { target?: string };
      };
      expect(okHead.resolved?.target).toBe("world");
      expect(okHead.inv).toBe((stdoutLines[0] as { inv?: string }).inv);
      const readme = readFileSync(join(consumer, "README.md"), "utf8");
      expect(readme).toContain("before the bootstrap line");
      expect(readme).toContain("exits 3");

      // Verify discovery (`--schema`) advertises the tool's SDL-declared result message and passes the doctor.
      const schemaRun = runChecked("bun", ["run", builtEntry, "--schema"], { cwd: runDir, env });
      expect(schemaRun.stderr).toBe("");
      const schemaLines = schemaRun.stdout
        .trimEnd()
        .split("\n")
        .map((line) => JSON.parse(line) as Record<string, unknown>);
      expect(schemaLines).toContainEqual(
        expect.objectContaining({
          event: "schema",
          id: "hello.greeting",
          version: "1.0.0",
        }),
      );
      const discoveryReceipt = (schemaLines[0] as { paths?: { receipt?: string } }).paths?.receipt;
      expect(typeof discoveryReceipt).toBe("string");
      const discoverySummary = doctor(
        { stdout: schemaRun.stdout, stderr: schemaRun.stderr, receipt: readFileSync(discoveryReceipt!, "utf8") },
        join(REPO, "schemas"),
      ).at(-1) as Summary | undefined;
      expect(discoverySummary?.passed).toBe(true);
      expect(discoverySummary?.violations).toBe(0);
    },
    90_000,
  );
});
