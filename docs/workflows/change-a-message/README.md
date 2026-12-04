# Changing a message

How to change the shape of a Parley message: add a field, tighten a constraint, edit a
description. This is a contributor operation. What a message must say is in the
[specification](../../../spec/parley-vous-v0.3.md), and the rules for its version are in spec §4.5.

## The SDL, then `bun run generate`

The Wesley SDL in `spec/parley-vous.graphql` is the source of every message shape, and
`schemas/<id>.schema.json` is the JSON Schema generated from it (spec §4.4). Edit the SDL and run
`bun run generate`, which needs Docker and, the first time, the network to install the two
generators; commit the SDL and what generation wrote, in the same commit
([Message SDL](../../topics/message-sdl/README.md)). Never edit a generated file by hand.

1. **Move the version first, if the message is released.** A version is released once a dated
   heading in `CHANGELOG.md` names it and its snapshot is under `schemas/released/`; today none is,
   and every version in the [schemas table](../../../schemas/README.md) is a draft that may change
   in place, recorded in its `Unreleased` entry. A released version is immutable. The first change after a
   release moves the top-level file to a new draft version and names it under `## [Unreleased]`
   in `CHANGELOG.md`. A description-only change is a patch, an optional field added is a minor
   version, and a required field added, a field removed or a constraint narrowed is a major
   version (spec §4.5). Change the version in the two places that are written by hand: the
   `version:` of the message's `@parley_vous_message` in the SDL, and the pair each writer stamps on
   emitted lines, which is a hand-kept table in `packages/parley-vous/src/write/run.ts` and another
   in `packages/parley-emit-py/parley_emit.py` (search for the message id). The schema's `$id` and
   its `_schema.version` `const` are generated from the SDL's `version:` (step 3); do not edit them.
2. **Edit the SDL**, the source (spec §4.4), using the directive the
   [Message SDL](../../topics/message-sdl/README.md) page lists for the keyword. A required field
   has `!`, and an optional one has no `!` and carries `@parley_vous_optional`.
3. **Regenerate**: `bun run generate` (Docker; the first build also needs the network, to install
   the two generators) writes `schemas/*.schema.json`, the bundle, the core's Rust message types
   (`crates/parley-vous-core/src/messages/generated.rs`) and `generated/manifest.json`.
   Read the diff of the generated files: it is the change the SDL edit made to the contract.
   Any edit to the SDL needs this step, a comment included: the manifest records the SDL's digest,
   so `bun test` fails with `sdl.stale` until the files are regenerated, even when no schema moves.
   **`bun test` does not run the Rust tests.** After a message change run `cargo test -p parley-vous-core`
   (CI's `cargo` job runs it): the types and their tests (`tests/messages.rs`, `tests/messages_limits.rs`)
   must still read the committed lines, and a message that is added or removed needs its type
   registered there, which the test names.
4. **Commit the SDL and what generation wrote.** Do this before the next step: the packages pin
   the commit they were synced at, and that commit must hold the schemas the copies carry.
5. **Sync the packages**, because they ship copies of the schemas: `bun run sync-schemas` in
   `packages/parley-vous` and `packages/parley-emit-py`, then commit the result. The pin now names
   the commit of step 4 (`scripts/release-check.test.ts` `RLC-18b` fails when a pin names a commit
   that does not hold the copied bytes). A test in each package fails while its copy is stale.
6. **Run the gate**: `bun test`, `bun run check` and `bun run typecheck`.

What each check proves:

| Check | Runs in | What a pass shows |
| --- | --- | --- |
| `bun test` (`bun run generate:check -- --offline`) | every `bun test`, with no Docker | the SDL, the Dockerfile, the generator versions and every generated file (the Rust module included) are the ones the manifest recorded. **It cannot show the files are what the SDL generates**: a file edited together with the manifest passes |
| `cargo test -p parley-vous-core` (CI's `cargo` job) | CI's `cargo` job; by hand after a message change | the lines of the writer's fixtures, the doctor's and the docs' examples still read into the types and write back the same value, every message still has a type, and the counts the tests pin still hold. **`bun test` does not run it**: a message change that breaks a line passes `bun test` and fails here |
| `bun run generate:check` | the `generate` job of `checks.yml`; the release gates of both packages and their dry runs; and by hand | the image ran again and what it wrote equals the committed schemas, bundle, Rust module and manifest byte for byte, **and every message's version is what spec §4.5 requires against `schemas/released/`** (`wesley-parley-vous versions`, run inside the image: a released version is its snapshot, an unreleased one is bumped as far as its change needs and is not below the latest release; an empty directory stands in until the first release, and `schemas/released/` is never created for it) |
| `bun run generate:versions-cases` | the `generate` job of `checks.yml`; by hand, with Docker | the three ways the version check fails (a changed released version, a bump too small for its change, an unreleased version below the latest release) fail the image build naming the message, and a clean released tree passes: each is planted in a temporary copy of the pipeline's inputs, and the rules are the generator's, not written again here |

If the change needs a construct that neither the SDL nor the interim directives can state, the
directives are not extended with a raw JSON Schema fragment. Add a named directive that stands for
a Wesley issue: file the issue in flyingrobots/wesley with the Parley example, add it to
the `.blocked_by` of the issue that retires the directive, teach the generator the directive (flyingrobots/wesley-parley-vous), and record it in the Message SDL page's table.
`scripts/message-sdl.test.ts` fails until the SDL declaration and that table name it.
