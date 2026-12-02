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
   version (spec §4.5). Change the version everywhere it is held: the schema's `$id`, its
   `_schema.version` `const`, the `version:` of the message's `@parley_vous_message` in the SDL, and
   the pair each writer stamps on emitted lines, which is a hand-kept table in
   `packages/parley-vous/src/write/run.ts` and another in `packages/parley-emit-py/parley_emit.py`
   (search for the message id).
2. **Edit the SDL**, the source (spec §4.4), using the directive the
   [Message SDL](../../topics/message-sdl/README.md) page lists for the keyword. A required field
   has `!`, and an optional one has no `!` and carries `@parley_vous_optional`.
3. **Regenerate**: `bun run generate` writes `schemas/*.schema.json`, the bundle and
   `generated/manifest.json`. Read the diff of the generated files: it is the change the SDL
   edit made to the contract.
4. **Check it is fresh**: `bun test` fails, naming the stale file, until step 3 is done, and
   `bun run generate:check` runs the image again and compares.
5. **Sync the packages**, because they ship copies of the schemas: `bun run sync-schemas` in
   `packages/parley-vous` and `packages/parley-emit-py`. A test in each fails while its copy is
   stale.
6. **Run the gate**: `bun test`, `bun run check` and `bun run typecheck`.

If the change needs a construct that neither the SDL nor the interim directives can state, the
directives are not extended with a raw JSON Schema fragment. Add a named directive that stands for
a Wesley issue: file the issue in flyingrobots/wesley with the Parley example, add it to
flyingrobots/parley#119's `.blocked_by`, teach the generator the directive (flyingrobots/wesley-parley-vous), and record it in the Message SDL page's table.
`scripts/message-sdl.test.ts` fails until the SDL declaration and that table name it.
