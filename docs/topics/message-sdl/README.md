# Message SDL

Parley-vous's 20 message shapes are stated in Wesley SDL, in
[`spec/parley-vous.graphql`](../../../spec/parley-vous.graphql). This page is the reference for that
file: what it is today, how it is organised, the interim directives it uses and the Wesley issue
that retires each one, and what the test that holds it to the schemas does and does not
establish. Its [test plan](test-plan.md) is the contract ledger.

## The SDL is the source; `bun run generate` writes the schemas

**The SDL is the source of every message shape, and the generated JSON Schema is the contract**
(spec §4.4). Each `schemas/<id>.schema.json` is the schema generated from the SDL at the same
commit, and it is the JSON Schema that a `schema` line carries and a reader validates against. No
reader needs the SDL or Wesley. This is normative in spec v0.3, decided by the owner on
flyingrobots/parley-vous#116 and written into the spec by flyingrobots/parley-vous#117;
flyingrobots/parley-vous#119 wired the generation.

| What | How |
| --- | --- |
| Where a message's shape is stated | the SDL only |
| How `schemas/<id>.schema.json` is made | `bun run generate`: the image `spec/generate/Dockerfile` installs `wesley-cli` and `wesley-parley-vous` at the exact versions `config.wesley` and `config.wesleyParleyVous` in the root `package.json` name, and the two pure-Python wheels `wesley-parley-vous` and `wesley-python` at `config.wesleyParleyVousPy` and `config.wesleyPython`, each refused unless its SHA-256 (written in the Dockerfile) matches, then lowers the SDL once and renders every schema, the bundle and the Rust, TypeScript and Python message types from that IR with `--network=none`, as a non-root user. The files are committed. Building the image needs the network once, to install the generators; generating does not |
| The bundle | `generated/parley-vous.schema.json`, generated beside them. It is packaging, not a schema: it has no `$id` and no version, it is not under `schemas/`, and no check counts it as a message schema (owner decision, flyingrobots/parley-vous#215). It embeds every message schema unchanged under `$defs`, so a JSON Schema 2020-12 validator can be given the whole set in one document and resolve each message by its own versioned `$id`, offline. No package of this repository reads or ships it today, and whether and where it is published is not decided (flyingrobots/parley-vous#215); nothing should key on its path or content yet, and a reader needs none of it, only the messages |
| The Rust message types | `crates/parley-vous-core/src/messages/generated.rs`, from `wesley-parley-vous rust`, one type per message with its schema's `SCHEMA_ID` and `SCHEMA_VERSION`. The core includes it (`messages/mod.rs`), because the core holds every rule and the types they use; the Rust adapter will re-export it (flyingrobots/parley-vous#242). It is the generator's own bytes: nothing edits it, and a stale one fails `bun test` as a stale schema does. Free JSON values are `serde_json::Value`, with `arbitrary_precision` on, so a number a double cannot hold survives; the integer fields are `i64`, which is the range the schemas allow (spec §1.5) |
| The TypeScript and Python message types | `packages/parley-vous/src/messages.generated.ts` (from `wesley-parley-vous typescript`) and `packages/parley-vous-py/parley_vous_messages.py` (the Python module of `TypedDict`s, rendered by `python -m wesley_parley_vous python` from the model `wesley-parley-vous model` prints; Python 3.9 or later). The paths are where the packages consume them: `parley-vous` imports the TypeScript module, exports it as `Messages` and takes its message-shaped types from it (flyingrobots/parley-vous#120), and no package imports the Python one yet (#121). Nothing edits either. A stale one fails `bun test` (`typescript.stale`, `python.stale`) and `generate:check` as a stale schema does |
| What records the generation | `generated/manifest.json`: the digests of the SDL, of the Dockerfile (plus its pinned `baseImageDigest` and `buildkitFrontendDigest`) and of every generated file (the Rust, TypeScript and Python modules included), the generator versions, `contracts` (`irVersion`, `wesleyCore`, `targetVersion` read from the generator crate metadata), and `bundle.schemaSetDigest`, the digest of the set of schemas the bundle was generated from (a digest over each schema's path and digest; the schemas are drafts, so it is not a released snapshot of `schemas/released/`) |
| What `bun test` checks (no Docker) | `bun run generate:check -- --offline`, which `scripts/generate.test.ts` runs: the SDL, the Dockerfile, the generator versions, every schema, the bundle and the Rust, TypeScript and Python modules are the ones the manifest recorded, so an SDL edited without regenerating fails. It cannot show the files are what the SDL generates: a file edited together with the manifest passes. Any SDL edit, a comment included, needs a regeneration, so it needs Docker |
| What CI checks (Docker) | `bun run generate:check`, in the `generate` job of `checks.yml`, in the release gate of both packages (`release-parley-vous.yml`, `release-parley-emit-py.yml`) and in their dry runs: the image runs again and what it writes must equal the committed schemas, bundle, Rust, TypeScript and Python modules and manifest byte for byte, and its step that renders the schemas also runs `wesley-parley-vous versions` against the released snapshots of the release checker's baseline (an empty directory only when the baseline holds none), so a message that changed without the version bump spec §4.5 requires fails the build, and `bun run generate` writes nothing. The Docker-free `bun test` tier does not certify this |
| What readers and writers ship | copies of the files under `schemas/`: after a regeneration, commit it, then run `bun run sync-schemas` in each package and commit that, so each package's pin names a commit that holds the schemas it copied |

_Table 1. The source rule and what holds the generated files to it._

The generated files are the generator's own bytes (its canonical printer), so a regeneration can
change a file's bytes without changing its JSON value; rule (A) of spec §4.5 says that such a
difference does not move a released version. When the pipeline replaced the hand-written files
(2026-12-01), all 17 stated the same JSON value as before, each compared by rule (A) with the file
it replaced, and 16 files differ in bytes: the printer writes `§` itself where the hand-written
files wrote `\u00a7`, and it orders the members of some objects differently (12 objects across 7
files: `lens`, `query`, `receipt.head`, `receipt.inputs`, `redaction`, `run.bootstrap` and
`sidecar`, for example `minItems` after `items`). Member order is not part of a JSON value. The
packages' copies were synced.

## The bridge SDL

The bridge's payloads, the requests and results that cross between the core and a language
package and are not protocol messages (ADR 0001, Decision 1), are stated in a second file,
[`spec/parley-vous-bridge.graphql`](../../../spec/parley-vous-bridge.graphql), so that a change
to the bridge never moves the specification's version or a message schema's. The same image
lowers it on its own and renders it as the protocol SDL is rendered (flyingrobots/parley-vous#330).

| What | Where, and how it is held |
| --- | --- |
| The payloads | `ToolDeclaration`, `StartConfiguration`, `StartOutcome`, `EmitRequest`, `EmitOutcome`, `EndOutcome`, `AbortOutcome`, `CloseOutcome`, `ReadRequest`, `ReadAnswer` and `Identity`, each `@parley_vous_payload` and closed. A payload has no `event`, no `_schema`, no id and no version: the operation that takes or returns it identifies it (ADR 0001, Table 7) |
| An embedded protocol message | A field typed `ProtocolMessage`, `@parley_vous_scalar(json: "object")`, as the owner decided on 2026-12-04 (flyingrobots/parley-vous#330): the first line a start wrote, the record to emit, the line written, the sidecar line, the `end` line, the query record and the reader's answer. Its schema is `type: object` and nothing more, so a payload that is valid against its schema says nothing about the message in it; the core's schema lookup, validation, warning and redaction decide that, and the bridge adds no refusal ADR 0002 did not accept. The payload carries the message as it is, under ADR 0001's transport rules: its fields, its exact values, `null` apart from absence, and its `_schema` pair. Rust holds it as `serde_json::Map` with `arbitrary_precision` and reads it with `messages::from_line`; TypeScript as `Record<string, unknown>`; Python as `Dict[str, Any]`. Neither of the last two parses anything: they are types only |
| The payload schemas | `generated/bridge/<Type>.schema.json`, one per payload, from `wesley-parley-vous json-schema` with no `--bundle`: no `$id`, and not in the bundle, which stays the 20 messages' |
| The payload types | Rust: `crates/parley-vous-core/src/bridge/generated.rs`, which the core includes as `bridge`. TypeScript: `packages/parley-vous/src/bridge.generated.ts`. Python: `packages/parley-vous-py/parley_vous_bridge.py`. The core's bridge (`Bridge`, the module's `bridge` export, flyingrobots/parley-vous#311) reads and writes the Rust types, holding a payload to its schema; no package uses them yet (the packages' migrations) |
| What records the generation | `generated/manifest.json` `bridge`: the bridge SDL's digest, each payload schema's, each module's, and `bridgeSetDigest`, the digest of the set of payload schemas, built as `schemaSetDigest` is. It is the bridge's own digest, which the core's `identity` export reports (ADR 0001, Decision 3) |
| What `bun test` checks | `bridge.sdl.stale`, `bridge.schema.stale`, `.missing`, `.unrecorded` and `.id` (a payload schema with an `$id`), `bridge.set_digest`, and `bridge.rust`, `bridge.typescript` and `bridge.python` `.stale` and `.missing` (`scripts/generate.test.ts`); and what the files must say (`scripts/bridge-sdl.test.ts`) |
| What CI checks | `bun run generate:check`, as for the messages: the image's payload schemas and modules must equal the committed ones byte for byte |

_Table 2. The bridge SDL and what holds its generated files._

The bridge SDL declares the interim directives it uses, each declared exactly as the protocol SDL
declares it, and `@parley_vous_payload`, which only it uses. `scripts/message-sdl.test.ts` holds
both files' declarations to the table below.

## How the file is organised

It is one file because Wesley 0.3.0-alpha.4 keeps only the last of several `--schema` flags
(flyingrobots/wesley#846) and silently merges two definitions of one type name
(flyingrobots/wesley#845).

- **The interim directive declarations** come first, each with a comment naming its Wesley issue.
- **Three scalars**: `Int64` (POSIX milliseconds and byte counts, which pass GraphQL's 32-bit
  `Int`), `JSON` (any value: `measured`, `limit`) and `JSONObject` (a tool-shaped object:
  `resolved`, `detail`, `schema`).
- **Shared shapes**: `SchemaRef` (the `_schema` object, the one closed type) and
  `InputDescriptor` (shared by `parley-vous.receipt.head` and `parley-vous.receipt.inputs`).
- **One section per message**, holding its nested types. A message type carries
  `@parley_vous_message(id:, version:, title:)`. Where two messages nest a shape with different
  descriptions (the asker, budget and window of `parley-vous.query` and `parley-vous.lens`), each has its
  own type, because a field's description belongs to the type that declares it.

These conventions are enforced by the generator (`wesley-parley-vous`), which refuses SDL that breaks them:

- `!` means required. A field without it carries `@parley_vous_optional`: absent when unset and never
  `null`, which no Parley schema admits.
- Every integer field carries a `@parley_vous_maximum` of 9007199254740991 or less, as spec §1.5
  rules. A field that is a `@parley_vous_const` is bounded by its constant, and the generator does
  not accept a maximum on it. JSON Schema cannot say that an integer has no fraction or exponent;
  that part of the rule is spec text.
- A string or integer constraint on a list field constrains its items. `@parley_vous_minItems`,
  `@parley_vous_maxItems` and `@parley_vous_uniqueItems` constrain the list.
- Every object type is `@parley_vous_open` or `@parley_vous_closed`. Only `SchemaRef` is closed (spec §4.5).
- A nested type has no description of its own, since the JSON Schema has nowhere to put one. The
  field that uses it carries the description.
- Fields follow the schema's property order, which is the order `required` lists them in.

## Interim directives

Each directive stands for a construct Wesley does not have yet. When the issue in the last column
ships, the directive is replaced with Wesley's canonical form. The column
"Renders as" is what the generator renders from the directive.

| Directive | On | Renders as | Wesley issue |
| --- | --- | --- | --- |
| `@parley_vous_message(id, version, title)` | object | a message document: `$schema` 2020-12, `$id` `https://flyingrobots.dev/parley-vous/schemas/<id>/<version>`, `title`, the type's description, `type: object` | flyingrobots/wesley#856 |
| `@parley_vous_payload` | object | a bridge payload, in the bridge SDL only: `$schema` 2020-12, `title` (the type name), the type's description, `type: object`; no `$id`, not in the bundle; no `SCHEMA_ID` in Rust and no `Line` member. It is the generator's own directive, not a stand-in for a Wesley construct | flyingrobots/wesley-parley-vous#35 |
| `@parley_vous_int64` | scalar | `type: integer`; Rust needs 64 bits | flyingrobots/wesley#850 |
| `@parley_vous_scalar(json)` | scalar | `"any"`: no keyword at all; `"object"`: `type: object` | flyingrobots/wesley#851 |
| `@parley_vous_optional` | field | left out of `required`, and never `null` | flyingrobots/wesley#852 |
| `@parley_vous_const(string \| int \| bool)` | field | `const`, with no `type` | flyingrobots/wesley#853 |
| `@parley_vous_message_ref` | field | `_schema`: the closed `{id, version}` with `const` set to the message's own id and version | flyingrobots/wesley#853 |
| `@parley_vous_enum(values)` | field | `enum` with values that are not GraphQL names (`what-ran`, `count-only`); legal names use a GraphQL `enum` | flyingrobots/wesley#854 |
| `@parley_vous_open` | object | no `additionalProperties` | flyingrobots/wesley#855 |
| `@parley_vous_closed` | object | `additionalProperties: false` | flyingrobots/wesley#855 |
| `@parley_vous_minLength(value)` | field | `minLength` | flyingrobots/wesley#857 |
| `@parley_vous_format(name)` | field | `format` | flyingrobots/wesley#857 |
| `@parley_vous_minimum(value)` | field | `minimum` | flyingrobots/wesley#857 |
| `@parley_vous_maximum(value)` | field | `maximum`; its `value` is an `Int64`, because GraphQL's `Int` is 32-bit and a validator would refuse 9007199254740991 for it | flyingrobots/wesley#857 |
| `@parley_vous_not_equal(int)` | field | `not: {const}` | flyingrobots/wesley#857 |
| `@parley_vous_minItems(value)` | field | `minItems` | flyingrobots/wesley#857 |
| `@parley_vous_maxItems(value)` | field | `maxItems` | flyingrobots/wesley#857 |
| `@parley_vous_uniqueItems` | field | `uniqueItems: true` | flyingrobots/wesley#857 |
| `@parley_vous_minProperties(value)` | field | `minProperties` | flyingrobots/wesley#857 |
| `@parley_vous_exclusive(fields)` | object | `not: {type: object, required: fields, properties: {f: {type}}}`: at most one of exactly two is present; the derivation refuses any other number of names, because `not` of all present lets two of three through | flyingrobots/wesley#857 |
| `@parley_vous_any_non_empty(fields)` | object | `anyOf`, one branch per field requiring it as a non-empty array | flyingrobots/wesley#857 |
| `@parley_vous_when(path, equals, guarded, require, forbidOtherwise, set)` | object | `if` the field at `path` is `const` `equals`, `then` the named sibling fields are required with their shape, or hold the `set` values; `else: {not: then}` with `forbidOtherwise`; `guarded` lists the path's fields as required in `if` | flyingrobots/wesley#857 |

The three cross-field rules are named rules, never raw JSON Schema fragments, as
flyingrobots/wesley#857 proposes. They cover every cross-field construct the 20 schemas use:

- `@parley_vous_exclusive`: `parley-vous.receipt.head` and `parley-vous.receipt.inputs` `inputs[]` carry
  `sha256` or `error`, never both.
- `@parley_vous_any_non_empty`: `parley-vous.receipt.head` `redacted` names at least one non-empty list.
- `@parley_vous_when`, three times:
  - `parley-vous.page` requires `cursor` when `has_more` is `true`.
  - `parley-vous.lens` `runs[]` has `reason` exactly when `outcome` is `undetermined`.
  - `parley-vous.lens` forces `loss.excluded` and `loss.folded` to `0` when `loss.bound` is `none`.

`guarded` is the one argument that only shows in the rendering. In the schemas on disk the
`if` of `parley-vous.page` does not list `has_more` as required, while the `if` of `parley-vous.lens` lists
`loss` and `loss.bound` though both are required. For a document that satisfies the rest of its
schema the two forms mean the same thing, but they are different JSON values. Rule (A) of
flyingrobots/parley#116 lets a released version stay current only when the generated file parses
to the same JSON value as its snapshot (spec §4.5), so the renderer has to be able to produce
both.

## What the freshness checks establish

- **The generator is exact.** Its versions are the numbers in `package.json` `config`
  (`wesley`, `wesleyParleyVous`, `wesleyParleyVousPy`, `wesleyPython`), installed with `cargo install --locked --version =X`, or downloaded as a wheel whose SHA-256 must match, in the one
  step of the image that has a network. Changing one is a change to a pin, reviewed together
  with what the new version changes: the offline check fails until `bun run generate` is run again.
- **Generation is hermetic.** Every step after the install runs with `--network=none` (the step
  first asserts its only network interface is loopback), as a non-root user, from one base image
  and one BuildKit frontend (named on the Dockerfile's first line), both pinned by digest. It
  reads only the SDL. `scripts/generate-entry.test.ts` holds the Dockerfile to these
  properties.
- **A stale file cannot be committed unnoticed.** `bun test` fails for an SDL edited without
  regenerating (`sdl.stale`), a generated file edited by hand (`schema.stale`, `bundle.stale`), a
  file the manifest does not record or one it records that is gone, and a generator version
  changed without regenerating. CI proves the files are what the SDL generates.
- It cannot see what the JSON Schema value does not carry: GraphQL type names, the choice of
  `Int64` over `Int` (both are `type: integer`), and the scalars' descriptions. The Rust
  types (flyingrobots/parley-vous#123) and the TypeScript types (flyingrobots/parley-vous#120)
  read those, and so will the Python bindings once a package uses them (flyingrobots/parley-vous#121).
- Wesley keeps no directive definitions in its IR (flyingrobots/wesley#772) and accepts
  undeclared directives without complaint, so the generator refuses any `@parley_vous_*` directive
  outside its vocabulary, and `scripts/message-sdl.test.ts` holds the `directive @parley_vous_*`
  declarations in the file's text to the table above.
- Wesley also drops directives on `schema` / `extend schema` from the IR, so the `$id` template
  is a constant in the generator, standing for the project configuration flyingrobots/wesley#856
  proposes.
- Wesley merges two definitions of one type without a word (flyingrobots/wesley#845), so
  `bun run generate` refuses an SDL that defines a type twice before it builds the image.
