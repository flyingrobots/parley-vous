// Stage the verified module for a package that loads the bridge. The release gate compares
// the pins in the final artifact with the build record kept in the release tree.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { buildCorePins } from "./core-artifact.ts";

export function packCore(repo: string, input: string, directory: string): void {
  const bytes = readFileSync(input);
  const pins = buildCorePins(repo, bytes);
  mkdirSync(directory, { recursive: true });
  writeFileSync(join(directory, "parley-vous.wasm"), bytes);
  writeFileSync(join(directory, "identity.json"), JSON.stringify(pins, null, 2) + "\n");
}

if (import.meta.main) {
  const [input, destination] = process.argv.slice(2);
  try {
    if (!input || !destination || process.argv.length !== 4) throw new Error("usage: bun scripts/pack-core.ts <module.wasm> <package-core-directory>");
    packCore(resolve(import.meta.dir, ".."), input, destination);
  } catch (error) {
    console.error(JSON.stringify({ event: "error", code: "core.pack_failed", problem: error instanceof Error ? error.message : String(error),
      _schema: { id: "parley-vous.tooling.core_artifact", version: "1.0.0" } }));
    process.exitCode = 1;
  }
}
