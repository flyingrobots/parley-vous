// Verify every declared export condition (".", "./write" on Bun & Node, "./read" on Bun),
// external strict `tsc --noEmit`, and missing-asset negative controls from a packed tarball
// installed into an empty consumer directory with devDependencies omitted.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  existsSync,
  mkdtempSync,
  readFileSync,
  realpathSync,
  renameSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const tarballArg = process.argv[2];
if (!tarballArg) {
  console.error("usage: node scripts/check-installed-exports.mjs <parley-vous-*.tgz>");
  process.exit(2);
}

const tarball = resolve(tarballArg);
assert.ok(existsSync(tarball), `tarball not found: ${tarball}`);

const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const nodeBin = process.env.PARLEY_EXPORTS_NODE ?? "node";
const bunBin = process.env.PARLEY_EXPORTS_BUN ?? "bun";
const localTsc = join(repoRoot, "node_modules", ".bin", "tsc");
const tscBin = process.env.PARLEY_EXPORTS_TSC ?? (existsSync(localTsc) ? localTsc : "tsc");
const offline = process.env.PARLEY_EXPORTS_OFFLINE === "1";
const extraDeps = JSON.parse(process.env.PARLEY_EXPORTS_DEPS ?? "[]").map((p) => resolve(p));

const defaultTypeRoots = [
  join(repoRoot, "node_modules", "@types"),
  join(repoRoot, "node_modules"),
].filter((p) => existsSync(p));
const typeRoots = process.env.PARLEY_EXPORTS_TYPE_ROOTS
  ? JSON.parse(process.env.PARLEY_EXPORTS_TYPE_ROOTS)
  : defaultTypeRoots;
const typesList = process.env.PARLEY_EXPORTS_TYPES
  ? process.env.PARLEY_EXPORTS_TYPES.split(",").map((s) => s.trim()).filter(Boolean)
  : ["bun-types"];

function run(bin, args, cwd, env = process.env) {
  return spawnSync(bin, args, {
    cwd,
    env,
    encoding: "utf8",
    timeout: 60_000,
  });
}

function mustRun(bin, args, cwd, env = process.env) {
  const result = run(bin, args, cwd, env);
  if (result.error) throw result.error;
  if (result.status !== 0) {
    throw new Error(
      `${bin} ${args.join(" ")} exited ${result.status}\nstdout:\n${result.stdout}\nstderr:\n${result.stderr}`,
    );
  }
  return result;
}

const consumerDir = mkdtempSync(join(realpathSync(tmpdir()), "parley-exports-"));
try {
  // 1. Empty consumer manifest with no devDependencies.
  writeFileSync(
    join(consumerDir, "package.json"),
    JSON.stringify({ name: "parley-exports-consumer", private: true, type: "module" }, null, 2) + "\n",
  );

  const installEnv = {
    ...process.env,
    HOME: consumerDir,
    TMPDIR: consumerDir,
    npm_config_cache: join(consumerDir, "npm-cache"),
    npm_config_userconfig: join(consumerDir, "user.npmrc"),
    npm_config_globalconfig: join(consumerDir, "global.npmrc"),
  };
  mustRun(
    "npm",
    [
      "install",
      "--omit=dev",
      ...(offline ? ["--offline"] : []),
      "--ignore-scripts",
      "--no-audit",
      "--no-fund",
      tarball,
      ...extraDeps,
    ],
    consumerDir,
    installEnv,
  );

  const consumerPkg = JSON.parse(readFileSync(join(consumerDir, "package.json"), "utf8"));
  assert.equal(consumerPkg.devDependencies, undefined, "consumer must not have devDependencies");

  const installedRoot = join(consumerDir, "node_modules", "parley-vous");
  const installedPkg = JSON.parse(readFileSync(join(installedRoot, "package.json"), "utf8"));
  assert.equal(installedPkg.sideEffects, false, "parley-vous package.json must declare sideEffects: false");

  // 2. Node consumer check for "./write" (resolves to ./dist/write.js).
  const nodeCheck = join(consumerDir, "check-node-write.mjs");
  writeFileSync(
    nodeCheck,
    `import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { defineTool, main } from "parley-vous/write";

const tool = defineTool({
  name: "exports-node",
  version: "1",
  retention: { count: 10 },
  commands: {
    go: {
      intent: "Verify node ./write export",
      effects: { reads: [], writes: [], network: false, idempotent: true },
      emits: [],
    },
  },
});

const cwd = mkdtempSync(join(tmpdir(), "parley-exports-node-"));
try {
  const lines = [];
  const status = await main(tool, ["exports-node", "go"], () => {}, {
    cwd,
    env: {},
    history: null,
    stdout: { write: (line) => lines.push(JSON.parse(line)) },
    stderr: { write: (line) => { throw new Error(line); } },
  });
  assert.equal(status, 0);
  const receipt = readFileSync(lines[0].paths.receipt, "utf8")
    .trim()
    .split("\\n")
    .map((line) => JSON.parse(line));
  assert.ok(receipt.some((r) => r.event === "receipt.head"));
  assert.ok(receipt.some((r) => r.event === "end" && r.status === 0));
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
`,
  );
  mustRun(nodeBin, [nodeCheck], consumerDir);

  // 3. Bun consumer check for ".", "./write", and "./read".
  const bunCheck = join(consumerDir, "check-bun-exports.ts");
  writeFileSync(
    bunCheck,
    `import assert from "node:assert/strict";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as root from "parley-vous";
import * as write from "parley-vous/write";
import * as read from "parley-vous/read";

assert.equal(root.SCHEMAS, write.SCHEMAS);
assert.equal(root.SCHEMAS, read.SCHEMAS);
assert.equal(root.defineTool, write.defineTool);
assert.equal(root.loadReceipts, read.loadReceipts);

const tool = write.defineTool({
  name: "exports-bun",
  version: "1",
  retention: { count: 10 },
  commands: {
    go: {
      intent: "Verify bun ., ./write, and ./read exports",
      effects: { reads: [], writes: [], network: false, idempotent: true },
      emits: [],
    },
  },
});

const cwd = mkdtempSync(join(tmpdir(), "parley-exports-bun-"));
try {
  const lines: Record<string, unknown>[] = [];
  const status = await root.main(tool, ["exports-bun", "go"], () => {}, {
    cwd,
    env: {},
    history: null,
    stdout: { write: (line) => lines.push(JSON.parse(line)) },
    stderr: { write: (line) => { throw new Error(line); } },
  });
  assert.equal(status, 0);

  const loaded = read.loadReceipts({
    cwd,
    env: {},
    authority: {
      selection: { kind: "named", id: "local-user", version: "1.0.0" },
      host: { kind: "established", allowBuiltinDiscovery: true },
      sources: { builtinDiscovery: true },
    },
  });
  assert.equal(loaded.bundles.length, 1);
  assert.equal(loaded.defects.length, 0);
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
`,
  );
  mustRun(bunBin, [bunCheck], consumerDir);

  // 4. External strict `tsc --noEmit` across ".", "./write", and "./read".
  const tscCheck = join(consumerDir, "check-types.ts");
  writeFileSync(
    tscCheck,
    `import { defineTool, main, loadReceipts, type Messages } from "parley-vous";
import { defineTool as defineWriteTool, main as mainWrite, type ToolSpec } from "parley-vous/write";
import { loadReceipts as loadRead, queryReceipts, type View } from "parley-vous/read";

export const _check: [
  typeof defineTool,
  typeof main,
  typeof loadReceipts,
  typeof defineWriteTool,
  typeof mainWrite,
  typeof loadRead,
  typeof queryReceipts,
] = [defineTool, main, loadReceipts, defineWriteTool, mainWrite, loadRead, queryReceipts];
export type _Types = [Messages.Line, ToolSpec, View];
`,
  );
  const tsconfigPath = join(consumerDir, "tsconfig.json");
  writeFileSync(
    tsconfigPath,
    JSON.stringify(
      {
        compilerOptions: {
          target: "ES2022",
          module: "ESNext",
          moduleResolution: "bundler",
          allowImportingTsExtensions: true,
          noEmit: true,
          strict: true,
          skipLibCheck: true,
          ...(typeRoots.length > 0 ? { typeRoots } : {}),
          ...(typesList.length > 0 ? { types: typesList } : {}),
        },
        include: ["check-types.ts"],
      },
      null,
      2,
    ) + "\n",
  );
  mustRun(tscBin, ["-p", tsconfigPath], consumerDir);

  // 5. Negative control 1: removing core/parley-vous.wasm must fail execution on Node and Bun.
  const wasmPath = join(installedRoot, "core", "parley-vous.wasm");
  const wasmBackup = join(consumerDir, "parley-vous.wasm.bak");
  assert.ok(existsSync(wasmPath), "installed package must contain core/parley-vous.wasm");
  renameSync(wasmPath, wasmBackup);
  try {
    const nodeMissing = run(nodeBin, [nodeCheck], consumerDir);
    assert.notEqual(nodeMissing.status, 0, "Node check must fail when core/parley-vous.wasm is missing");
    assert.match(
      `${nodeMissing.stdout}\n${nodeMissing.stderr}`,
      /parley-vous\.wasm|bundled module is missing|core_digest_mismatch/,
      "Node failure must name the missing bundled module",
    );

    const bunMissing = run(bunBin, [bunCheck], consumerDir);
    assert.notEqual(bunMissing.status, 0, "Bun check must fail when core/parley-vous.wasm is missing");
    assert.match(
      `${bunMissing.stdout}\n${bunMissing.stderr}`,
      /parley-vous\.wasm|bundled module is missing|core_digest_mismatch/,
      "Bun failure must name the missing bundled module",
    );
  } finally {
    renameSync(wasmBackup, wasmPath);
  }

  // 6. Negative control 2: removing a transitively referenced declaration must fail tsc --noEmit.
  const declPath = join(installedRoot, "src", "messages.generated.ts");
  const declBackup = join(consumerDir, "messages.generated.ts.bak");
  assert.ok(existsSync(declPath), "installed package must contain src/messages.generated.ts");
  renameSync(declPath, declBackup);
  try {
    const tscMissing = run(tscBin, ["-p", tsconfigPath], consumerDir);
    assert.notEqual(tscMissing.status, 0, "tsc --noEmit must fail when src/messages.generated.ts is missing");
    assert.match(
      `${tscMissing.stdout}\n${tscMissing.stderr}`,
      /messages\.generated\.ts/,
      "tsc failure must name the missing declaration",
    );
  } finally {
    renameSync(declBackup, declPath);
  }

  console.log(
    JSON.stringify({
      ok: true,
      tarball,
      sideEffects: installedPkg.sideEffects,
      exportsChecked: [".", "./write (bun, node)", "./read (bun)"],
      typecheck: "passed",
      negativeControls: ["missing core/parley-vous.wasm (node, bun)", "missing src/messages.generated.ts (tsc)"],
    }),
  );
} finally {
  rmSync(consumerDir, { recursive: true, force: true });
}
