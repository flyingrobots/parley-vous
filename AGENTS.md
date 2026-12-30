# Working agreement

General rules live in `~/.agents/AGENTS.md`. This records what is specific to `parley`.

## What this repository is

A **specification first**, libraries second. The spec in `spec/` is the product; any reader or
writer we ship is a conforming implementation of it, not the definition of it.

## The three versions, kept apart

- **The spec version** (`spec/parley-vous-vX.Y.md`) moves when the protocol changes.
- **Each message schema version** (`schemas/*.schema.json`) moves when that message changes.
- **The package version** moves when the code changes.

None of them are the same number. Coupling any two forces false breaking changes and hides real
ones. This is the rule the spec asks of conforming programs, so this repository must hold to it
first.

## What conforms and what does not

The writer and reader libraries are conforming implementations of the spec. The
repository's own tooling under `scripts/` is not: the example checker, the doctor and the
release-eligibility checker emit JSON
Lines with a `parley-vous.tooling.*` schema so they are parseable, but they carry no run identity and
make no claim to the protocol. The doctor will be rebuilt on the writer library when it exists.

## Checks

`bun test` runs the TypeScript and Python suites, including the example checker (`bun run
check`). See [docs/workflows/check-examples](docs/workflows/check-examples/README.md) for how to
label an example that is deliberately incomplete.

`bun test` does not run the Rust workspace, and it skips the WebAssembly boundary's suites
unless `PARLEY_VOUS_WASM_MODULE` names a built module and `PARLEY_VOUS_WIT_JSON` the WIT as JSON.
With `PARLEY_VOUS_REQUIRE_WASM=1`, which the `cargo` job sets, a missing or empty variable fails
the suites instead (`CI=true` is not the switch: the `checks` job's `bun test` has no module).
The `cargo` CI job runs all of it: `cargo fmt`, clippy (on the host and on
`wasm32-unknown-unknown`), `cargo test`, the module build, the `wasm-tools` checks, the Bun
boundary suites, and the Python ones on 3.9 under wasmtime. Locally, with the pinned toolchain
and `wasm-tools`:

```sh
cargo build -p parley-vous-wasm --target wasm32-unknown-unknown --profile wasm
wasm-tools component wit wit/ --json > "${TMPDIR:-/tmp}/parley-vous.wit.json"
export PARLEY_VOUS_WASM_MODULE=$PWD/target/wasm32-unknown-unknown/wasm/parley_vous_wasm.wasm
export PARLEY_VOUS_WIT_JSON="${TMPDIR:-/tmp}/parley-vous.wit.json"
bun test crates/parley-vous-wasm/test
python3 -m unittest discover -s crates/parley-vous-wasm/test -p 'test_*.py'   # needs wasmtime
```

## Generated schemas

The SDL, `spec/parley-vous.graphql`, is the source of every message shape. `bun run generate`
(needs Docker) builds `spec/generate/Dockerfile` and writes `schemas/*.schema.json`, the bundle
`generated/parley-vous.schema.json`, the message types in Rust
(`crates/parley-vous-core/src/messages/generated.rs`), TypeScript
(`packages/parley-vous/src/messages.generated.ts`) and Python
(`packages/parley-vous-py/parley_vous_messages.py`), and `generated/manifest.json`; commit them with the SDL change,
never edit them by hand, and then, in this order, commit them, run `bun run sync-schemas` in each
package, and commit that (a package's pin names the commit it was synced at, which must hold the
schemas it copied). Any SDL edit, a comment included, needs a regeneration. The bundle is
packaging, not a schema: no `$id`, no version, not under `schemas/`, pinned by the manifest's
`schemaSetDigest` to the set of schemas it was generated from. Where the checks run: `bun test` runs
the cheap check against the manifest, with no Docker, and cannot show the files are what the SDL
generates; `bun run generate:check` regenerates in the image and compares byte for byte; the same image runs
`wesley-parley-vous versions` against the released snapshots of the release checker's baseline (never
the candidate's own), so a message version that breaks spec §4.5 fails `bun run generate` and
`generate:check` too, and the Docker-free `bun test` tier alone does not certify the version policy
(`bun run generate:versions-cases` shows each rejection by the generator's own verdict). It runs in CI's
`generate` job, in the lockstep release workflow (`release-lockstep.yml`) and its dry runs, and by hand. The pinned generators are `config.wesley`, `config.wesleyParleyVous`, `config.wesleyParleyVousPy`
and `config.wesleyPython` in `package.json`. See [Message SDL](docs/topics/message-sdl/README.md).

The bridge's payloads (ADR 0001) are not protocol, so they have an SDL of their own,
`spec/parley-vous-bridge.graphql`, which the same image lowers separately into
`generated/bridge/*.schema.json` (no `$id`, not in the bundle), `crates/parley-vous-core/src/bridge/generated.rs`,
`packages/parley-vous/src/bridge.generated.ts` and `packages/parley-vous-py/parley_vous_bridge.py`, pinned
under the manifest's `bridge` with `bridgeSetDigest`. The same rules hold: never edit them by
hand, regenerate on any edit, commit with the SDL. An embedded protocol message is a
`ProtocolMessage`, a JSON object carried as it is; never give a payload a stricter type for one.

## The libraries

`packages/` holds the conforming implementations as Bun workspace packages: `packages/parley-vous` is the
TypeScript writer (`parley-vous/write`, `src/write/`) and reader (`parley-vous/read`, `src/read/`) in one
npm package, and `packages/parley-vous-py` is the Python adapter (`parley_vous`, PyPI distribution
`parley-vous`, workspace package `@flyingrobots/parley-emit-py`), a thin writer and reader over the
Rust/WebAssembly core with generated `TypedDict` modules (`parley_vous_messages.py`, `parley_vous_bridge.py`).
They are consumers of the spec and the schemas: `bun run sync-schemas` in `packages/parley-vous` copies
the schemas into its one bundle, `src/schemas.ts`, pinned by commit and digest (and a test fails when the
copy is stale), while `packages/parley-vous-py` bundles the verified WebAssembly core
(`parley_vous/core/{parley-vous.wasm,identity.json}`) via `scripts/build-py-wheel.ts`. The gate for
the whole repository is `bun test`, `bun run check` and `bun run typecheck`. `bun run typecheck` also type-checks `scripts/` and every package's `test/`
through the root `tsconfig.json`, under the same strict options as the packages.

## Release eligibility

A stable Parley distribution MUST NOT embed, advertise, or emit a repository-owned protocol schema
identity unless that exact `(id, version)` has been released and resolves to its frozen
definition. Release checks MUST inspect the distributable artifact, and publication MUST be bound
to the checked candidate. `scripts/release-check.ts` decides it, in three phases, against a
baseline the candidate did not choose; `bun test` runs its `development` phase, which reports
which packages a draft schema blocks without failing on the draft. The rule, the phases and the
two-commit procedure for releasing schema versions are in
[docs/workflows/release-spec](docs/workflows/release-spec/README.md). A release is merged with a
merge commit, never squashed: the package copies are pinned to the schema release's commit id.
`bun run release-gate -- <package>` asks the `publication` question of one package's artifact at
the current commit; a release tag is pushed only after it exits 0, and `.github/workflows/release-lockstep.yml`
runs the lockstep `gate` plus per-package `release-gate` checks before anything public is created.

## Hard don'ts

- Do not let the libraries define the protocol. If an implementation cannot do what the spec says,
  change the spec deliberately and version it, or fix the implementation.
- Do not add a field to a message without versioning its schema, unless that schema version is
  still a draft under `Unreleased` in the changelog (spec §4.5), in which case record the change
  in that entry.
- Do not claim a section is settled that has not been tested against a real program.
- Do not release over a confirmed finding that violates evidence fidelity, privacy, identity or a
  published contract, whether or not the change under review introduced it. Fix it, or stop and
  ask the owner for an exception and record it
  ([docs/workflows/release-review](docs/workflows/release-review/README.md)). An agent acting
  under a delegation does not accept such an exception itself.
- Do not leave a privacy defect in a published version unannounced once its fix is released:
  draft the security advisory when the defect is confirmed, keep it current, and prepare the
  deprecation notice. Publishing either is the owner's
  ([docs/workflows/release-review](docs/workflows/release-review/README.md#telling-users-of-a-published-version)).
- Do not tag or publish a package as stable while `bun run release-gate -- <package>` refuses
  it, and do not edit, delete or re-point a file under `schemas/released/`. The one exception ever made
  is the reinvention as Parley-vous, recorded in
  [docs/workflows/release-review](docs/workflows/release-review/README.md#the-one-time-reinvention-as-parley-vous).
