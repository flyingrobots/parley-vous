# Hello-world TypeScript tool (`examples/hello/typescript`)

This page builds the hello-world tool from a packed `parley-vous` tarball, runs it outside the repository workspace, and checks the captured streams with the repository doctor. The tool declares one result message in Wesley SDL (`schema/hello.graphql`) and uses the generated `Messages` types exported by `parley-vous/write`.

## Files

- `schema/hello.graphql`: Wesley SDL declaring `hello.greeting@1.0.0`.
- `src/greeting.schema.json`: JSON Schema 2020-12 contract matching `schema/hello.graphql`, advertised by `--schema` and checked by the writer.
- `src/index.ts`: minimal `greet` command emitting one `hello.greeting@1.0.0` result.
- `package.json`: depends on `parley-vous` as a normal package dependency (no workspace link).

## Pack, install, build, and run

`parley-vous@0.1.0` and `@flyingrobots/secret-shapes@0.1.0` are not on npm. Installing the copied example with `npm install` and no tarball fails with a registry 404 until those versions are published. Pack both workspace packages from a checkout whose dependencies are installed, then install those tarballs in a consumer directory outside the repository.

Start in the checkout, after `bun install`. The package embeds the WebAssembly core whose SHA-256 is `coreSha256` in `packages/parley-vous/core/identity.json`. A local rebuild is not that module: independent macOS and Linux compilations can produce different bytes, and packing refuses a module that does not match the pin. Download the `parley-vous-core-wasm` artifact from the checks run for the checkout commit, extract `parley_vous_wasm.wasm`, and stage it before packing. [Architecture](../../../docs/ARCHITECTURE.md) records the same rule.

Set `WASM` to the extracted module. Listing 1 stages that module and packs both packages into a consumer tree outside the checkout. After the module is staged, `npm pack` of `parley-vous` runs that package's `prepack` script, which reuses the staged core and builds the Node writer. The printed tarball names include each package version.

```sh
REPO=$(git rev-parse --show-toplevel)
WASM=/path/to/parley_vous_wasm.wasm
CONSUMER="${TMPDIR:-/tmp}/parley-hello-typescript"
TARBALLS="$CONSUMER/tarballs"
mkdir -p "$TARBALLS" "$CONSUMER/tool" "$CONSUMER/run" "$CONSUMER/artifacts"
cd "$REPO"
PARLEY_VOUS_WASM_MODULE="$WASM" bun scripts/pack-core.ts --npm
npm pack --workspace parley-vous --pack-destination "$TARBALLS"
npm pack --workspace @flyingrobots/secret-shapes --pack-destination "$TARBALLS"
```

_Listing 1. Stage the pinned core, then pack the unpublished workspace packages from the repository root._

Listing 2 copies the example into the consumer directory and installs the two tarballs there. The install must name both tarballs: `parley-vous` depends on `@flyingrobots/secret-shapes`, which is also unpublished.

```sh
cp -R "$REPO/examples/hello/typescript/." "$CONSUMER/tool/"
cd "$CONSUMER/tool"
npm install --ignore-scripts --no-audit --no-fund \
  "$TARBALLS/parley-vous-0.1.0.tgz" \
  "$TARBALLS/flyingrobots-secret-shapes-0.1.0.tgz"
bun run build
```

_Listing 2. Install the packed artifacts outside the workspace, then build `dist/hello.js`._

Listing 3 runs the built tool and keeps stdout and stderr. The first stdout line is the bootstrap record. Its `paths.receipt` field is the receipt file the doctor must read. The run id in that path changes on every run.

```sh
cd "$CONSUMER/run"
bun run "$CONSUMER/tool/dist/hello.js" greet --name world \
  > "$CONSUMER/artifacts/stdout.jsonl" \
  2> "$CONSUMER/artifacts/stderr.jsonl"
RECEIPT=$(bun -e 'const line = (await Bun.stdin.text()).split("\n")[0]; process.stdout.write(JSON.parse(line).paths.receipt)') \
  < "$CONSUMER/artifacts/stdout.jsonl"
```

_Listing 3. Run `greet` and read the receipt path from the bootstrap line._

A successful `greet --name world` writes three stdout lines and an empty stderr: a `run` bootstrap, one `hello.greeting` result whose `greeting` is `hello, world` and whose `target` is `world`, and an `end` with status `0`. The receipt path is an absolute path under the run's receipt directory.

The tool checks `greet` arguments before the bootstrap line, unless the call is discovery. `--help` and `--schema` are read first: `greet --nope --help` and `greet --nope --schema` each exit 0 and write a receipt, and the unrecognised argument is not checked. Without a discovery flag, an unrecognised argument, or `--name` with no target, writes one `startup.failed` line on stderr, writes nothing on stdout, leaves no receipt, and exits 3. The resolved interpretation records the target after the default `world` is applied, so a rejected call does not share the successful greet's `inv`.

## Invocation identity

This tool supplies `inv` on every receipt it writes, so this page documents the derivation and the scope. Spec [§2.2](../../../spec/parley-vous-v0.3.md) requires that of a program that supplies `inv`. The derivation is the one `parley-vous` documents in [its package README](../../../packages/parley-vous/README.md). This example does not define another one.

`inv` is SHA-256, in lowercase hex, over the canonical JSON of one preimage. Canonical JSON here means keys sorted, no whitespace, and UTF-8. Listing 4 is that preimage.

```text
{ tool, v, command, resolved, inputs: [{ path, role?, sha256 }] }
```

_Listing 4. The preimage `parley-vous` hashes to produce this tool's `inv`._

The scope is this tool, `hello-typescript` version `0.1.0`. The tool has no declared inputs, so `inputs` is `[]` and `inv` covers the tool, the version, the command, and `resolved` only. It identifies the question, not the state of any file. The run id, the receipt path, the working directory, the session, and the clock are not in the preimage. A successful `greet`, with `--name world` or with the default target, resolves to `{"command":"greet","target":"world"}`. The compact preimage is `{"command":"greet","inputs":[],"resolved":{"command":"greet","target":"world"},"tool":"hello-typescript","v":"0.1.0"}`, and `inv` is `b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b`. A `--help` run resolves to `{"command":"greet","discovery":"help"}` and has `inv` `a902fd00143f7f973a542c9751bb256699e89f8417d5a1e5cbf4af65fffa1aca`. A `--schema` run resolves to `{"command":"greet","discovery":"schema"}` and has `inv` `3a5f4c7d51c921d36c6c26eb433aa9b8fb93761a2055143b93ffba268bbcb354`. A rejected `greet` writes no receipt and omits `inv`. A reader can recompute each identity from the tool name, the version, the command, and the resolved interpretation on that run's receipt.

## Check the captured run

Listing 5 runs the repository doctor from the checkout root. The last line is the summary. A conforming run prints `"passed":true`, `"violations":0`, and `"status":0`. The `run` value changes on every execution.

```sh
cd "$REPO"
bun run scripts/doctor.ts \
  --stdout "$CONSUMER/artifacts/stdout.jsonl" \
  --stderr "$CONSUMER/artifacts/stderr.jsonl" \
  --receipt "$RECEIPT"
```

_Listing 5. Ask the repository doctor whether the captured stdout, stderr, and receipt conform._

`scripts/hello-typescript.test.ts` automates the install, build, run, and doctor path in `bun test`, after the checkout has already staged the pinned core. It packs both packages, installs them outside the workspace, builds, runs `greet`, runs `greet --nope`, runs `--schema`, and checks the successful `greet` and the `--schema` run with the doctor.
