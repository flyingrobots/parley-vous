# Message SDL — test plan

Evidence lives in `scripts/generate.test.ts` (the freshness of the generated files) and
`scripts/message-sdl.test.ts` (what the SDL's directives must keep). Neither needs Wesley or Docker:
the cheap checks read digests, and the Docker comparison is exercised on directories. The real
generation, in the hermetic image of `spec/generate/Dockerfile`, runs in CI (`bun run generate:check`).

This ledger replaced the transitional one of flyingrobots/parley-vous#119's predecessor, which held
hand-written schemas to a derivation of the SDL in `scripts/sdl-to-json-schema.ts`. The generated
schemas are the SDL's rendering by construction, so what that ledger established is carried as
below; the second column says where.

| ID | Requirement | Spec |
| --- | --- | --- |
| SDL-1 | The SDL declares exactly the messages `schemas/` has | §4.4 |
| SDL-2 | Each top-level schema is what the SDL generates, and states one exact JSON value (rule (A) of spec §4.5) | §4.4, §4.5 |
| SDL-3 | The check is a real oracle: a change on either side alone fails, naming the file | — |
| SDL-4 | The generators are pinned exactly in one place, and the pipeline is hermetic | — |
| SDL-5 | Every interim directive is declared in the SDL with the Wesley issue that will replace it, and the docs list the same directives with the same issues | — |
| SDL-6 | Generation refuses SDL it cannot translate faithfully rather than guessing | §4.4 |
| SDL-7 | The bundle is packaging: no `$id`, no version, not a message schema, pinned to the snapshot it was generated from | flyingrobots/parley-vous#215 |
| SDL-8 | The generator script and the pipeline do what they say: the entry point runs the image where it must, the versions are exact, the Dockerfile is hermetic | — |

| ID | Case | Oracle | Evidence | Status |
| --- | --- | --- | --- | --- |
| SDL-1a | The `@parley_vous_message` ids in `spec/parley-vous.graphql` against the files the manifest records | the two sets are equal (17 each) | `message-sdl.test.ts` `SDL-1a` | implemented |
| SDL-2a | The files the image writes against the committed files | byte for byte equal; a difference names the file | `generate.test.ts` `what the image writes equals the committed files`, and in CI the real image through `bun run generate:check` | implemented |
| SDL-2b | The 17 hand-written schemas the generated ones replaced | each equal as a JSON value by rule (A), numbers by the value their text states | compared once, at the change that wired generation (pull request flyingrobots/parley-vous#254, which carries the method and the result), with `scripts/json-value.ts`; 16 files differ in bytes: `§` is written itself where the hand-written files wrote `\u00a7`, and the members of 12 objects across 7 files are in another order. Neither is part of a JSON value | recorded |
| SDL-2c | Every top-level schema | reads as one exact value (no number a double rounds, no repeated member) | `generate.test.ts` `every top-level schema states one exact value`; the number rules are `scripts/schemas.test.ts` and `conformance/numbers` | implemented |
| SDL-3a | The SDL edited, nothing regenerated | `sdl.stale`, naming the SDL and saying to run `bun run generate` | `generate.test.ts` `calibration: editing the SDL without regenerating fails` | implemented |
| SDL-3b | A generated schema edited by hand; one added; one removed | `schema.stale`, `schema.unrecorded`, `schema.missing`, each naming the file | `generate.test.ts` `a generated schema edited by hand fails`, `a schema file the manifest does not record, and one it records that is gone, both fail` | implemented |
| SDL-3d | A manifest `schemas` entry that is not a plain `<id>.schema.json` directly under `schemas/` (`..`, an absolute path, a subdirectory, another name), and one that is a symbolic link, reached through a linked `schemas`, a directory or a FIFO | `schema.path` or `schema.not_regular`, naming the entry, before anything is read; the FIFO case runs in a child with a deadline, so a check that blocks fails. `schemas/` or `generated/bridge` linked, or not a directory: `schema.dir` or `bridge.schema.dir`, naming it, and nothing in it is listed | `generate.test.ts` `the offline check reads a protocol schema only inside the checkout`, `the offline check lists a schema directory only when it is a real directory inside the checkout` | implemented |
| SDL-3e | The byte-for-byte comparison (`bun run generate:check`) with `schemas/` or `generated/bridge` in the checkout linked to an outside directory holding an extra file, linked to a regular file, or a regular file itself; a committed schema that is a symbolic link to the same bytes | `schema.dir` or `bridge.schema.dir`, naming the directory, before it is listed, and the extra file's name in no diagnostic; `schema.not_regular` or `bridge.schema.not_regular`, naming the schema, before it is read | `generate.test.ts` `the Docker comparison lists a schema directory only when it is a real directory inside the checkout`, on a prepared image output without Docker | implemented |
| SDL-3c | A file the image would write differently, one it would add, one it would no longer write | `output.differs`, `output.unrecorded`, `output.missing` | `generate.test.ts` `calibration: a file the image would write differently fails`, `a message the image writes that is not committed, and one committed that it no longer writes, fail` | implemented |
| SDL-4a | A generator version changed in `package.json` without regenerating | `generator.stale` | `generate.test.ts` `a different generator version in package.json fails` | implemented |
| SDL-4b | The Dockerfile changed without regenerating | `dockerfile.stale` | `generate.test.ts` `a changed Dockerfile fails` | implemented |
| SDL-4c | The pipeline's fetch and its offline step | the generators are installed `--locked` at `=<version>` in the only step with a network; the generating step runs `--network=none`, non-root, and first asserts loopback is its only interface | `spec/generate/Dockerfile`; run in CI and recorded in the pull request | implemented |
| SDL-5a | The `directive @parley_vous_*` declarations in the SDL text and the table in `docs/topics/message-sdl/README.md` | the same set of names, each declaration commented with one `flyingrobots/wesley#N`, each row naming the same issue | `message-sdl.test.ts` `SDL-5a` | implemented |
| SDL-6a | An unknown `@parley_vous_` directive, a nullable field not marked absent-when-unset, an object that is neither open nor closed, an unknown field named by a rule, an unknown argument, a field declared twice, a nested list, `exclusive` over three names, `forbidOtherwise` with two required fields, a rule literal that violates its field's constraints | the generator refuses, naming the type and field | the generator's own tests, `crates/wesley-parley-vous/tests/refusals.rs` in flyingrobots/wesley-parley-vous at `v0.1.0-alpha.1`; they are not run in this repository | moved |
| SDL-6g | An SDL text defining one type twice | `bun run generate` refuses before building; `extend type` and the real file pass | `message-sdl.test.ts` `SDL-6g` | implemented |
| SDL-7a | The bundle | no `$id`, no `version`; not among `schemaFiles("schemas")`; embeds each message schema under its id with the same JSON value | `generate.test.ts` `the bundle is packaging, not a schema identity` | implemented |
| SDL-7b | The manifest's entry for the bundle | `schemaSetDigest`, the digest of the set of schemas it was generated from (not a released snapshot), its own digest, and no version | `generate.test.ts` `the manifest pins it to the set of schemas it was generated from` | implemented |
| SDL-7c | A bundle carrying a root `$id`, or edited by hand | `bundle.root_id`, `bundle.stale` | `generate.test.ts` `the bundle edited by hand fails, and a bundle carrying a root $id is refused` | implemented |
| SDL-7d | A bundle with a root `$id` of any value (a URL, `""`, `null`); a manifest whose `schemaSetDigest` is not the digest of the schemas it records | `bundle.root_id`; `bundle.schema_set` | `generate-entry.test.ts` `the bundle's root $id, of any value` | implemented |
| SDL-8a | The entry point: `--check --offline` never runs the image; `--check` runs it and fails on a difference the digests do not show; `--offline` alone is refused; generating writes, then checks what it wrote | exit codes 0, 1 and 2 as stated; 22 mutants of `scripts/generate.ts` are each killed | `generate-entry.test.ts` `which command runs the image`, `writeOutput`, `generating checks what it wrote` | implemented |
| SDL-8b | The generator versions | exact (no range, no `latest`); a change to either fails the offline check; the docker build args are those versions under the names the Dockerfile declares | `generate-entry.test.ts` `the generator versions are exact` | implemented |
| SDL-8c | The Dockerfile | the frontend and every FROM pinned by digest; every `cargo install` `--locked` at an exact `=${ARG}` version; every RUN but the install `--network=none`; the generating step after a non-root USER and asserting loopback; the exported stage is `scratch` | `generate-entry.test.ts` `the Dockerfile keeps the pipeline hermetic` | implemented |
