# Schemas

One JSON Schema (draft 2020-12) per message type the protocol defines, versioned separately from
the spec and from any package (spec §4.4). The `$id` of each file ends in `/<id>/<version>`, and
the same exact id and version are pinned inside the schema's `_schema` constraint, because full
validation is against the schema for the exact advertised pair (spec §4.5).

Every version listed below is **released** and snapshotted byte for byte under
`released/<id>/<version>.schema.json` (spec §4.6): `0.4.0` froze all 21 `parley-vous.*` schemas at
`1.0.0`, and `0.5.0` froze the 7 `2.0.0` schemas (`cache.hit`, `doctor.summary`, `end`,
`history.transform`, `lens`, `query`, `redaction`) while keeping their immutable `1.0.0` snapshots
for exact `(id, version)` multi-version validation. A top-level file holds a released version only
when it states the snapshot's JSON value (spec §4.5, rule (A)). The repository's checks read every
number here exactly, by the rules in [`conformance/numbers`](../conformance/numbers/README.md): a
schema that holds a number those rules cannot hold (a decimal no double states, an underflow, an
integer of more than 4,096 digits), or that repeats a member name within one object, is refused
while it is a draft, so it never reaches a release. A second limit is narrower and belongs to the
TypeScript package: its bundle, `packages/parley-vous/src/schemas.ts`, is written through
`JSON.parse`, so it holds every number as a double. An integer that a double does not hold exactly
(`9007199254740993`, or anything past a double's range, such as `1e400`, which it writes as `null`)
passes the loader, but the bundle carries another value, and the release-eligibility checker refuses
the package with `copy.inexact`, naming the number and what the bundle holds; syncing again cannot
help. The Rust/WebAssembly core carries such numbers exactly. No schema holds one today. Snapshots
released under the old `parley.*` ids, which are not versions of any `parley-vous.*` message (spec
v0.3, History), were deleted under the owner's one-time exception
([the reinvention as Parley-vous](../docs/workflows/release-review/README.md#the-one-time-reinvention-as-parley-vous);
flyingrobots/parley-vous#213).
The first change after a release, a description included, moves a schema to a new version; that
version is a draft, which may change in place, while its changelog entry is under `Unreleased` in
[`CHANGELOG.md`](../CHANGELOG.md) (spec §4.5).
`scripts/schemas.test.ts` fails if a top-level file changes a released pair's JSON value, or carries a
version that is neither released nor named under `Unreleased`.

| Schema | Current version | Message | Spec |
| --- | --- | --- | --- |
| `parley-vous.run.bootstrap` | 1.0.0 | First line of stdout, before work begins | §3 |
| `parley-vous.receipt.head` | 1.0.0 | First line of the receipt file | §5 |
| `parley-vous.error` | 1.0.0 | An error, on stderr and in the receipt | §6 |
| `parley-vous.warning` | 1.0.0 | A recovered condition, on stderr and in the receipt | §6.1 |
| `parley-vous.startup.failed` | 1.0.0 | The single stderr line of a run that could not bootstrap; exit 3 | §3.2 |
| `parley-vous.end` | 2.0.0 | The terminal event, on stdout and in the receipt | §3.3 |
| `parley-vous.sidecar` | 1.0.0 | A receipt line standing in for a record stored beside the receipt | §5 |
| `parley-vous.redaction` | 2.0.0 | A receipt line recording a redaction the head's `redacted` field does not cover | §5.3 |
| `parley-vous.receipt.step` | 1.0.0 | One decision and its reason; receipt only | §5 |
| `parley-vous.receipt.inputs` | 1.0.0 | Late input digests and `inv` once settled | §2.2 |
| `parley-vous.receipt.outputs` | 1.0.0 | Observed output entries and optional write-footprint completeness claim | RFC 0001 |
| `parley-vous.receipt.retention` | 1.0.0 | Managed retention plan and execution record | RFC 0001 |
| `parley-vous.cache.hit` | 2.0.0 | The program answered from a prior receipt | §2.3 |
| `parley-vous.page` | 1.0.0 | One page of unbounded output | §7.2 |
| `parley-vous.command` | 1.0.0 | A command's description, effects, secrets and emitted types | §4.1 to §4.3 |
| `parley-vous.schema` | 1.0.0 | One message schema, carried by discovery | §4.1, §4.2 |
| `parley-vous.query` | 2.0.0 | A read against the history, recorded as an event: asker, view, budget, window, and whether it may fold | §9 |
| `parley-vous.lens` | 2.0.0 | The lens a result carries: view, asker, budget, window, loss bound, the runs it names and the runs each stands for, records | §9 |
| `parley-vous.history.transform` | 2.0.0 | The opening line of a projected copy of a run on the shared stream: the projection's name, digest, and declared losses | §8 |
| `parley-vous.doctor.violation` | 1.0.0 | One violation `parley-vous doctor` found in a captured run | flyingrobots/parley-vous#436 |
| `parley-vous.doctor.summary` | 2.0.0 | What `parley-vous doctor` concluded about a captured run | flyingrobots/parley-vous#436 |

Every message type the spec requires has a schema here and a validated example in the spec.
`parley-vous.query` and `parley-vous.lens` are for the reader §9 describes, which is informative and is built
in [`parley-vous/read`](../packages/parley-vous/README.md#reading-parley-vousread); their examples live in
[docs/topics/reader](../docs/topics/reader/README.md), and the representation they encode was
decided in [flyingrobots/parley#46](https://github.com/flyingrobots/parley/issues/46).
`parley-vous.history.transform` belongs to the history stream of §8, which is informative and whose
writer side exists; its example lives in [docs/topics/parley-emit](../docs/topics/parley-emit/README.md).

`scripts/schemas.test.ts` holds the invariants every file here must satisfy, and
`bun run check` validates every example in the repository against these files.

[`spec/parley-vous.graphql`](../spec/parley-vous.graphql) is the source of these 20 messages (spec §4.4), and each file here is the JSON Schema that readers validate against. Each file here is generated from it by `bun run generate` (flyingrobots/parley-vous#119), in a hermetic Docker image, and `generated/manifest.json` records the digest of the SDL and of every file it wrote: `bun test` fails (with no Docker) when the SDL or a generated file changes without regenerating, which cannot show the files are what the SDL generates; CI and the release gates generate again and compare byte for byte. Do not edit a file here by hand; change the SDL ([Message SDL](../docs/topics/message-sdl/README.md), [Changing a message](../docs/workflows/change-a-message/README.md)). The bundle `generated/parley-vous.schema.json` is generated beside them; it is packaging, not a schema, and is not kept here, so no check counts it as one.
