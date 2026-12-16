// Stage the local target only. A release requires both CI artifacts.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const target = process.platform + "-" + process.arch;
const suffix = new Map([["darwin-arm64", "dylib"], ["linux-x64", "so"]]).get(target);
if (!suffix) throw new Error("No filesystem build for " + target);
const root = new URL("../", import.meta.url);
const cwd = fileURLToPath(root);
execFileSync("cargo", ["build", "--locked", "--release", "-p", "parley-vous-node", "--target-dir", "target"], { cwd, stdio: "inherit" });
const file = new URL("packages/parley-vous/native/" + target + ".node", root);
const bytes = readFileSync(new URL("target/release/libparley_vous_node." + suffix, root));
writeFileSync(file, bytes);
writeFileSync(new URL(file.href + ".sha256"), createHash("sha256").update(bytes).digest("hex") + "\n");
