# Hello-world Rust round-trip (`examples/hello/rust`)

This program reads the TypeScript hello tool's standard output with the `parley-vous` crate's reader and writes each accepted line back unchanged.

The crate's writer starts a new run. A new run would carry a new run id, time and sequence, so the written lines would not be the input. The round-trip therefore writes the text the reader accepted.

## Build and run

From the repository root, after the TypeScript hello tool has written its lines:

```sh
cargo build --manifest-path examples/hello/rust/Cargo.toml --locked
examples/hello/rust/target/debug/hello-rust < hello.jsonl
```

`scripts/hello-rust.test.ts` builds the example, runs the packed TypeScript hello tool, feeds that output to this program, and checks that the output equals the input as JSON.
