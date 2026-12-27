# Hello-world Python tool (`examples/hello/python`)

This page runs the minimal Python 3.9+ hello-world tool built on `parley_vous` (the thin Python adapter over the Rust/WebAssembly core) and checks the captured streams with the repository doctor. The tool declares one result message in Wesley SDL (`schema/hello.graphql`) and uses the generated TypedDicts in `parley_vous_messages` and `parley_vous_bridge`.

## Files

- `schema/hello.graphql`: Wesley SDL declaring `hello.greeting@1.0.0`.
- `greeting.schema.json`: JSON Schema 2020-12 contract matching `schema/hello.graphql`, advertised by `--schema` and checked by the writer.
- `hello.py`: minimal `greet` command emitting one `hello.greeting@1.0.0` result.
- `pyproject.toml`: declares `parley-vous-py` as a normal package dependency (no local path link) and requires Python 3.9 or later.

## Run

Install the `parley-vous-py` wheel built by `bun scripts/build-py-wheel.ts --out <dir>` (or run from a checkout with `PYTHONPATH=packages/parley-emit-py` and `PARLEY_VOUS_CORE_DIR` pointing at a directory containing the pinned `parley-vous.wasm` and `identity.json`), then run:

```sh
python3 hello.py greet --name world \
  > stdout.jsonl \
  2> stderr.jsonl
```

A successful `greet --name world` writes three stdout lines and an empty stderr: a `run` bootstrap, one `hello.greeting` result whose `greeting` is `hello, world` and whose `target` is `world`, and an `end` with status `0`.

`greet` arguments are checked before the bootstrap line, unless `--help` or `--schema` is present. Without a discovery flag, an unrecognised argument or `--name` with no target writes one `startup.failed` line on stderr, writes nothing on stdout, leaves no receipt, and exits 3.

## Invocation identity

This tool supplies `inv` on every receipt it writes via the Parley-vous core. Spec [§2.2](../../../spec/parley-vous-v0.3.md) requires that a program supplying `inv` documents its derivation and scope.

`inv` is SHA-256, in lowercase hex, over the canonical JSON of one preimage:

```text
{ tool, v, command, resolved, inputs: [{ path, role?, sha256 }] }
```

The scope is `hello-python` version `0.1.0`. The tool has no declared inputs, so `inputs` is `[]` and `inv` covers the tool, version, command, and `resolved` only.

## Check the captured run

```sh
bun run scripts/doctor.ts \
  --stdout stdout.jsonl \
  --stderr stderr.jsonl \
  --receipt "$RECEIPT"
```

`scripts/hello-python.test.ts` checks the example manifest and syntax on every run, and runs `hello.py` under Python with `wasmtime` and verifies its `stdout`, `stderr`, and receipt with `scripts/doctor.ts` whenever the Wasm core and `wasmtime` are available (or fails if `PARLEY_VOUS_REQUIRE_WASM=1`).
