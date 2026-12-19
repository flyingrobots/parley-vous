# Hello-world TypeScript tool (`examples/hello/typescript`)

A minimal CLI tool built on the migrated `parley-vous` npm package (thin over the WebAssembly core)
that declares one result message in Wesley SDL (`schema/hello.graphql`) and uses the generated
`Messages` types exported by `parley-vous/write`.

## Files

- `schema/hello.graphql`: Wesley SDL declaring `hello.greeting@1.0.0`.
- `src/greeting.schema.json`: JSON Schema 2020-12 contract matching `schema/hello.graphql`,
  advertised by `--schema` and checked by the writer.
- `src/index.ts`: minimal `greet` command emitting one `hello.greeting@1.0.0` result.
- `package.json`: depends on `parley-vous` as a normal package dependency (no workspace link).

## Build and run

Install the packed `parley-vous` artifact outside the repository workspace, then build and run:

```sh
bun run build
bun run dist/hello.js greet --name world
```

Check the captured `stdout`, `stderr`, and receipt with the repository doctor:

```sh
bun run scripts/doctor.ts --stdout stdout.jsonl --stderr stderr.jsonl --receipt <receipt-path>
```

`scripts/hello-typescript.test.ts` automates this end-to-end in `bun test`, installing
`parley-vous` from its packed tarball outside the workspace and checking both `greet` and
`--schema` output with the doctor.
