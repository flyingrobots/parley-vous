// Stage the verified module for a package that loads the bridge. The release gate compares
// the pins in the final artifact with the build record kept in the release tree.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { checkCoreMembers, buildCorePins } from "./core-artifact.ts";

export function packCore(repo: string, input: string, directory: string): void {
  const bytes = readFileSync(input);
  const pins = buildCorePins(repo, bytes);
  mkdirSync(directory, { recursive: true });
  writeFileSync(join(directory, "parley-vous.wasm"), bytes);
  writeFileSync(join(directory, "identity.json"), JSON.stringify(pins, null, 2) + "\n");
}

// A caller may supply the exact Wasm produced by the release build. From a source
// checkout, Cargo reports the artifact path even when it uses a custom target directory.
export function wasmModule(repo: string): string {
  const supplied = process.env.PARLEY_VOUS_WASM_MODULE;
  if (supplied) return resolve(supplied);
  const output = execFileSync("cargo", [
    "build", "--locked", "-p", "parley-vous-wasm", "--target", "wasm32-unknown-unknown",
    "--profile", "wasm", "--message-format=json-render-diagnostics",
  ], { cwd: repo, encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] });
  for (const line of output.trimEnd().split("\n")) {
    const message = JSON.parse(line);
    if (message.reason === "compiler-artifact" && message.target?.name === "parley_vous_wasm") {
      const wasm = message.filenames.find((path: string) => path.endsWith(".wasm"));
      if (wasm) return wasm;
    }
  }
  throw new Error("Cargo completed without producing the parley-vous Wasm module.");
}

/** Pack only bytes that match the independently recorded release pin. */
export function stageNpmCore(repo: string): void {
  const directory = join(repo, "packages/parley-vous/core");
  const pins = join(directory, "identity.json");
  const destination = join(directory, "parley-vous.wasm");
  const staged = !process.env.PARLEY_VOUS_WASM_MODULE && existsSync(destination);
  const bytes = readFileSync(staged ? destination : wasmModule(repo));
  checkCoreMembers(repo, pins, readFileSync(pins), bytes);
  if (!staged) writeFileSync(destination, bytes);
}

/** Stage and verify the Python wheel's bundled Wasm module and identity.json. */
export function stagePythonCore(repo: string, destination = join(repo, "packages/parley-emit-py/parley_vous/core"), input?: string): void {
  const source = input ? resolve(input) : wasmModule(repo);
  packCore(repo, source, destination);
}

if (import.meta.main) {
  const [input, destination] = process.argv.slice(2);
  try {
    const repo = resolve(import.meta.dir, "..");
    if (input === "--npm" && process.argv.length === 3) {
      stageNpmCore(repo);
    } else {
      if (!input || !destination || process.argv.length !== 4) throw new Error("usage: bun scripts/pack-core.ts --npm | <module.wasm> <package-core-directory>");
      packCore(repo, input, destination);
    }
  } catch (error) {
    console.error(JSON.stringify({ event: "error", code: "core.pack_failed", problem: error instanceof Error ? error.message : String(error),
      _schema: { id: "parley-vous.tooling.core_artifact", version: "1.0.0" } }));
    process.exitCode = 1;
  }
}
