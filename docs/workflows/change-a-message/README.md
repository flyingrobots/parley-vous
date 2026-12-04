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
   the generators) writes `schemas/*.schema.json`, the bundle, the message types in Rust
   (`crates/parley-vous-core/src/messages/generated.rs`), TypeScript
   (`packages/parley-vous/src/messages.generated.ts`) and Python
   (`packages/parley-emit-py/parley_vous_messages.py`), and `generated/manifest.json`.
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
| `bun test` (`bun run generate:check -- --offline`) | every `bun test`, with no Docker | the SDL, the Dockerfile, the generator versions and every generated file (the Rust, TypeScript and Python modules included) are the ones the manifest recorded. **It cannot show the files are what the SDL generates**: a file edited together with the manifest passes |
| `cargo test -p parley-vous-core` (CI's `cargo` job) | CI's `cargo` job; by hand after a message change | the lines of the writer's fixtures, the doctor's and the docs' examples still read into the types and write back the same value, every message still has a type, and the counts the tests pin still hold. **`bun test` does not run it**: a message change that breaks a line passes `bun test` and fails here |
| `bun run generate`, `bun run generate:check` | `bun run generate` by hand, whenever the SDL changes; `bun run generate:check` in the `generate` job of `checks.yml`, the release gates of both packages and their dry runs, and by hand | the same image, with Docker, so both catch a version-policy failure: `generate:check` compares what the image wrote with the committed schemas, bundle, Rust module and manifest byte for byte, and only it does (`generate` overwrites those files with what the image wrote, then checks the manifest), **and the version policy holds** in both. The image runs `wesley-parley-vous versions` in the step that renders the schemas, so its success is a dependency of every output: a version that breaks the policy fails the build and nothing is written or passed. What it checks is what the pinned generator checks: a message at a released version is its snapshot, a message at an unreleased version is bumped as far as its change needs over the latest release, and an unreleased version is not below the latest release (spec §4.5). It does not check that a message's first version is 1.0.0. The released history is the **baseline's**: the snapshots at the merge base of `HEAD` and `origin/main` (the release checker's baseline), never a snapshot the candidate adds, so a change cannot release itself. History the baseline holds that the tree lacks or has edited is `generate.released_missing` or `generate.released_modified`, and a symbolic link at `schemas` or anywhere below it on the way to a snapshot (`schemas/released`, an id's directory, the snapshot), or one that leaves the checkout, is `generate.released_symlink`, and `bun run generate` refuses to write through a link at `schemas`, `generated`, the Rust module's directory or any file it writes (a schema, the bundle, the Rust module, the manifest), as `generate.output_symlink`, checked before the image is built (a `schemas` directory that cannot be listed is `generate.output_unreadable`, never an empty listing); so a link at `schemas` is `generate.output_symlink` when generating and `generate.released_symlink` under `generate:check`, which does not write (a link would let a frozen version read as anything), and a baseline that cannot be resolved (a shallow clone, no `origin/main`) is `generate.released_baseline_unresolved`: none of them becomes an empty baseline, and `schemas/released/` is never created to satisfy the tool |
| `bun run generate:versions-cases` | the `generate` job of `checks.yml`; by hand, with Docker | each rule above, and each way the history can go missing, is shown to reject by its own diagnostic: a fixture repository whose baseline holds the planted snapshots, run through the real `scripts/generate.ts` in both modes, must exit 2 and print the exact verdict `versions` gives for the planted message (`ChangedAfterRelease`, `BumpTooSmall { ... }`, `BelowLatestRelease { ... }`) or the named `generate.released_*` code, with every other message `New` and the committed outputs untouched; each has a control that differs only in the trigger and passes |

**`bun test` alone does not certify the version policy.** Its Docker-free tier checks digests, and the version rules live in the image. Run `bun run generate` after any message change: it uses the same image, so it catches a version-policy failure before CI does.

If the change needs a construct that neither the SDL nor the interim directives can state, the
directives are not extended with a raw JSON Schema fragment. Add a named directive that stands for
a Wesley issue: file the issue in flyingrobots/wesley with the Parley example, add it to
the `.blocked_by` of the issue that retires the directive, teach the generator the directive (flyingrobots/wesley-parley-vous), and record it in the Message SDL page's table.
`scripts/message-sdl.test.ts` fails until the SDL declaration and that table name it.
