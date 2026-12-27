# FlyingRobots Engineering Standard Adoption Record

This document records the FlyingRobots Engineering Standard revision adopted by `parley-vous`, the
distribution profile selected for each artifact, the §4.2 TypeScript publishing-channel ruling, and
every local exception (§8). It satisfies `flyingrobots/parley-vous#682` for coordinated `0.4.0`
distribution release gating (`flyingrobots/parley-vous#595`). Protocol, schema, and distribution
versions remain independently meaningful.

## Adopted standard revision

| Field | Value |
| --- | --- |
| Standard | FlyingRobots Engineering Standard, **Draft 1** (`§1`, `§4.2`, `§8`) |
| Status | Approved (D1) |
| Repository | `flyingrobots/parley-vous` |
| Owner | James Ross (`@flyingrobots`) |
| Decision issue | `flyingrobots/parley-vous#682` |
| Effective for | Coordinated `0.4.0` distribution release gating (`flyingrobots/parley-vous#595`); protocol, schema, and distribution versions remain independently meaningful |
| Last reviewed | 2026-12-27 |

## Distributable artifacts and selected profiles

The table lists every distributable artifact in the repository alongside internal crates that are
compiled into them, using the exact manifest names and current release state on `main`.

| Artifact | Manifest path | Current version | Publish state | Target channel | Selected profile |
| --- | --- | --- | --- | --- | --- |
| `parley-vous` | `packages/parley-vous/package.json` | `0.1.0` | public (`publishConfig.access: "public"`) | npm (`https://registry.npmjs.org/`) | TypeScript/Node/Bun library with bundled Wasm core (`core/parley-vous.wasm`, `core/identity.json`) and native Node-API `.node` directory bindings (`native/`). Single-channel npm (§4.2 ruling below). |
| `parley-vous-core` | `crates/parley-vous-core/Cargo.toml` | `0.0.0` | `publish = false` (not yet published) | crates.io (planned) | Rust `no_std` + `alloc` core library (`wasm32v1-none`-compatible, `[lints] workspace = true`, `unsafe_code = "deny"`). |
| `parley-vous` (crate) | `crates/parley-vous/Cargo.toml` | `0.0.0` | `publish = false` (not yet published) | crates.io (planned) | Rust native host library wrapping `parley-vous-core` (`[lints] workspace = true`, `unsafe_code = "deny"`). |
| `parley-vous` (CLI binary) | `crates/parley-vous/Cargo.toml` (`[[bin]] name = "parley-vous"`) | `0.0.0` | `publish = false` (`doc = false`) | crates.io / GitHub release binary (planned) | Native CLI binary shipped alongside the `parley-vous` crate; library docs remain the crate's. |
| `parley-vous-py` | `packages/parley-vous-py/pyproject.toml` | `0.3.0` | `package.json` is `private: true` | PyPI (planned) | Python wheel (`requires-python >= 3.9`, `wasmtime` dependency) bundling `parley_vous/core/{parley-vous.wasm,identity.json}` and PEP 561 sibling stubs (`*.pyi`). Referred to as "`parley-vous` PyPI" in `#682`; manifest name is `parley-vous-py`. |

### Supporting internal artifacts (not standalone registry packages)

| Artifact | Manifest path | Role |
| --- | --- | --- |
| `parley-vous-node` | `crates/parley-vous-node/Cargo.toml` | `cdylib` (`publish = false`) compiled into `packages/parley-vous/native/` for the npm package. |
| `parley-vous-wasm` | `crates/parley-vous-wasm/Cargo.toml` | `cdylib` (`publish = false`) compiled with `--profile wasm` into `core/parley-vous.wasm` for the npm and Python packages. |
| `wesley-parley-vous` | `crates/wesley-parley-vous/Cargo.toml` | Wesley codegen target (`0.1.0-alpha.3`) used to generate message schemas and bindings. |
| Message schemas | `schemas/released/<id>/<version>.schema.json` | Repository-tracked immutable JSON Schema 2020-12 snapshots (not published to a package registry). |

## Registry preflight (2026-12-26)

Live registry availability checked on `2026-12-26` ahead of the coordinated `0.4.0` distribution
release:

| Registry | Package name | HTTP status | Result |
| --- | --- | --- | --- |
| npm | `parley-vous` | `404` | Not yet published |
| PyPI | `parley-vous-py` | `404` | Not yet published |
| crates.io | `parley-vous-core` | `404` | Not yet published |
| crates.io | `parley-vous` | `404` | Not yet published |

## §4.2 TypeScript channel ruling

**Decision:** Option B — **npm only** (single-channel distribution on `https://registry.npmjs.org/`),
approved under D1.

**Rationale:**

1. `packages/parley-vous` bundles platform-specific native Node-API directory bindings
   (`native/darwin-arm64.node*`, `native/linux-x64.node*`) alongside the pinned WebAssembly core
   (`core/parley-vous.wasm`, `core/identity.json`). JSR targets pure ESM/TypeScript packages and
   does not distribute native `.node` binaries.
2. The package exports runtime-specific entrypoints (`"bun": "./src/write/index.ts"`,
   `"node": "./dist/write.js"`) and depends on npm-hosted packages (`@flyingrobots/secret-shapes`,
   `ajv`, `ajv-formats`).
3. Publishing on npm alone avoids maintaining a duplicate `jsr.json`, Deno-specific shims, and JSR
   score-100 metadata for a package that cannot execute as a pure JSR module.

**Reversibility:** Yes. If a pure-TypeScript consumer entrypoint or Wasm-only build becomes
desirable, JSR can be added in a subsequent minor release without breaking npm consumers.

## Local exceptions (§8)

| Rule | Scope | Rationale | Owner | Compensating check | Review date |
| --- | --- | --- | --- | --- | --- |
| §4.2 (dual npm + JSR TypeScript distribution) | `packages/parley-vous` | Ships native Node-API `.node` directory bindings, a bundled Wasm core, and Node/Bun export conditions; see the §4.2 ruling above. | James Ross (`@flyingrobots`) | `.github/workflows/release-parley-vous.yml` (`sanity`, `gate`, packed Node 22 clean-consumer check), `scripts/release.test.ts`, and `scripts/release-gate.test.ts`. | 2027-06-01 |
| §1 (release-ready crate metadata) | `crates/parley-vous-core`, `crates/parley-vous` (library and `parley-vous` CLI binary) | Crates remain at `version = "0.0.0"` with `publish = false` until the crates.io publication workflow and inventory gate land. | James Ross (`@flyingrobots`) | Workspace `cargo test`, `clippy` lints (`[workspace.lints]` with `unsafe_code = "deny"` and `unwrap_used = "deny"`), and CI checks. | 2027-06-01 |
| §1 (workspace lint inheritance) | `crates/wesley-parley-vous` | Opts out of `[workspace.lints]` (`edition = "2021"`, `rust-version = "1.85"`) for the initial minimal fold so existing codegen lands unchanged; tightening to `[lints] workspace = true` is a follow-up. | James Ross (`@flyingrobots`) | `wesley-parley-vous` crate tests and codegen golden verification in CI. | 2027-06-01 |
| §1 (PyPI distribution naming) | `packages/parley-vous-py/pyproject.toml` | Declares `name = "parley-vous-py"` rather than `parley-vous` while transitioning from the retired standalone `parley_emit.py` package. | James Ross (`@flyingrobots`) | `python3 -m unittest discover -s tests` in `packages/parley-vous-py` and wheel build checks (`scripts/build-py-wheel.ts`). | 2027-06-01 |
