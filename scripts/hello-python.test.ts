// Issue #219: A hello-world tool built on parley-vous (PyPI) runs and its output passes the doctor.
//
// Always checks the example's SDL, schema, manifest, Python 3.9 syntax, and argument parsing.
// When the Wasm core and Python `wasmtime` binding are available (or `PARLEY_VOUS_REQUIRE_WASM=1`
// turns a missing runtime into a failure), runs `examples/hello/python/hello.py` in a clean
// directory and verifies that its stdout, stderr, and receipt pass `scripts/doctor.ts`.
import { describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { doctor, type Summary } from "./doctor.ts";
import { PROCESS_TEST_TIMEOUT } from "./test-timeout.ts";

const REPO = realpathSync(resolve(import.meta.dir, ".."));
const EXAMPLE = join(REPO, "examples", "hello", "python");
const PY_PKG = join(REPO, "packages", "parley-vous-py");
const PY = process.env.PARLEY_VOUS_PYTHON ?? "python3";
const REQUIRE_WASM = process.env.PARLEY_VOUS_REQUIRE_WASM === "1";

const DEFAULT_CORE_DIRS = [
  process.env.PARLEY_VOUS_CORE_DIR,
  join(PY_PKG, "parley_vous", "core"),
  join(REPO, "packages", "parley-vous", "core"),
].filter((dir): dir is string => typeof dir === "string" && dir.length > 0);

const CORE_DIR = DEFAULT_CORE_DIRS.find(
  (dir) => existsSync(join(dir, "parley-vous.wasm")) && existsSync(join(dir, "identity.json")),
);
const HAS_CORE = CORE_DIR !== undefined;
const HAS_WASMTIME = spawnSync(PY, ["-c", "import wasmtime"], { stdio: "ignore" }).status === 0;
const CAN_RUN_WASM = HAS_CORE && HAS_WASMTIME;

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

describe("examples/hello/python (#219)", () => {
  test("example directory declares its SDL result message, schema, generated-types source, non-workspace manifest, and valid Python syntax", () => {
    const sdlPath = join(EXAMPLE, "schema", "hello.graphql");
    const schemaPath = join(EXAMPLE, "greeting.schema.json");
    const srcPath = join(EXAMPLE, "hello.py");
    const manifestPath = join(EXAMPLE, "pyproject.toml");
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
    expect(src).toContain("from parley_vous import");
    expect(src).toContain("from parley_vous_messages import");
    expect(src).toContain("from parley_vous_bridge import");

    const manifest = readFileSync(manifestPath, "utf8");
    expect(manifest).toContain('requires-python = ">=3.9"');
    expect(manifest).toContain('"parley-vous-py');
    expect(manifest).not.toMatch(/file:|@\s*\.\.?\/|path\s*=/);

    // Spec §2.2: a program that supplies inv documents its derivation and its scope.
    const readme = readFileSync(readmePath, "utf8");
    expect(readme).toContain("SHA-256");
    expect(readme).toContain("{ tool, v, command, resolved, inputs: [{ path, role?, sha256 }] }");
    expect(readme).toContain("no declared inputs");
    expect(readme).toContain("hello-python");
    expect(readme).toContain("before the bootstrap line");
    expect(readme).toContain("exits 3");

    const env: Record<string, string | undefined> = {
      ...process.env,
      PYTHONPATH: PY_PKG,
      PYTHONDONTWRITEBYTECODE: "1",
    };

    runChecked(PY, ["-m", "py_compile", srcPath], { cwd: EXAMPLE, env });
    runChecked(
      PY,
      [
        "-c",
        [
          "import hello",
          "assert hello.parse_target([]) == (True, 'world')",
          "assert hello.parse_target(['--name', 'parley']) == (True, 'parley')",
          "assert hello.parse_target(['--name=parley']) == (True, 'parley')",
          "assert hello.parse_target(['--nope'])[0] is False",
          "assert hello.interpret_greet(['--name', 'world'], 'greet') == {'command': 'greet', 'target': 'world'}",
        ].join("; "),
      ],
      { cwd: EXAMPLE, env },
    );
  });

  test.skipIf(!CAN_RUN_WASM && !REQUIRE_WASM)(
    "runs examples/hello/python and its output passes the doctor",
    () => {
      if (!HAS_CORE || !CORE_DIR) {
        throw new Error(
          "PARLEY_VOUS_REQUIRE_WASM=1 requires a staged parley-vous.wasm and identity.json (set PARLEY_VOUS_CORE_DIR or stage packages/parley-vous-py/parley_vous/core)",
        );
      }
      if (!HAS_WASMTIME) {
        throw new Error(
          `PARLEY_VOUS_REQUIRE_WASM=1 requires the Python wasmtime package for ${PY}`,
        );
      }

      const scratch = realpathSync(mkdtempSync(join(tmpdir(), "hello-py-")));
      try {
        const runDir = join(scratch, "run");
        const artifacts = join(scratch, "artifacts");
        mkdirSync(runDir, { recursive: true });
        mkdirSync(artifacts, { recursive: true });

        const env: Record<string, string | undefined> = {
          ...process.env,
          HOME: scratch,
          XDG_STATE_HOME: join(scratch, "state"),
          PARLEY_VOUS_HISTORY: "off",
          PARLEY_VOUS_CORE_DIR: CORE_DIR,
          PYTHONPATH: PY_PKG,
          PYTHONDONTWRITEBYTECODE: "1",
        };

        const helloEntry = join(EXAMPLE, "hello.py");

        // Run `greet --name world` and capture stdout, stderr, and receipt.
        const greetRun = runChecked(PY, [helloEntry, "greet", "--name", "world"], {
          cwd: runDir,
          env,
        });
        expect(greetRun.stderr).toBe("");

        const stdoutLines = greetRun.stdout
          .trimEnd()
          .split("\n")
          .map((line) => JSON.parse(line) as Record<string, unknown>);
        expect(stdoutLines.map((line) => line.event)).toEqual(["run", "result", "end"]);

        const bootstrap = stdoutLines[0] as { paths?: { receipt?: string }; inv?: string };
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

        // Verify with the doctor (both API and CLI).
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

        // A rejected greet must fail before the bootstrap line with exit 3 and no inv (spec §3.2).
        const rejected = spawnSync(PY, [helloEntry, "greet", "--nope"], {
          cwd: runDir,
          env,
          encoding: "utf8",
          timeout: PROCESS_TEST_TIMEOUT,
        });
        expect(rejected.status).toBe(3);
        expect(rejected.stdout).toBe("");
        const startup = JSON.parse((rejected.stderr ?? "").trimEnd().split("\n")[0] ?? "{}") as {
          event?: string;
          code?: string;
          inv?: string;
        };
        expect(startup.event).toBe("startup.failed");
        expect(startup.code).toBe("startup.arguments_invalid");
        expect(startup.inv).toBeUndefined();

        // Verify discovery (`--schema`) advertises `hello.greeting@1.0.0` and passes the doctor.
        const schemaRun = runChecked(PY, [helloEntry, "--schema"], { cwd: runDir, env });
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
      } finally {
        rmSync(scratch, { recursive: true, force: true });
      }
    },
    90_000,
  );
});
