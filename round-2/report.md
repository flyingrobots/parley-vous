> *Holmes laid the three Linux transcripts upon the cloth.* “The host established the local-user context from the passwd home,” *he said.* “A poisoned HOME did not do it, and a bare launch did not either.”

## Earlier repairs now verified

**F-1 — WITHDRAWN.** At `e4a8d05f`, zero-argument `establish_local_user_context()` was demonstrated without a supplied path. Three preserved Linux runs of `scripts/check-host-context-production.sh` established a real ephemeral passwd-home context and refused the launch-only negative with `config_absent`.

**F-2 — WITHDRAWN.** Production HC04 now presents HOME, `XDG_CONFIG_HOME`, `XDG_STATE_HOME`, cwd, and a request-path environment name, then calls the zero-argument function. Darwin default tests and Linux ephemeral-user negatives returned `ConfigAbsent`.

**F-3 — WITHDRAWN.** `HostIdentity`, `HostContextVerdict`, and `unix::evaluate` are private. External crates cannot import the former evaluator or mint `LocalUserContext`.

**F-4 — WITHDRAWN.** Duplicate JSON keys, including Unicode-escaped duplicates, fail closed as `config_malformed`.

**F-5 — WITHDRAWN.** The pull-request test-plan boxes are checked.

**F-6 — WITHDRAWN.** `host-context.md` is headed “What the host authority-context check verifies” and names T8b2 wiring.

**F-7 — WITHDRAWN.** Configuration is deserialized from the original text. A `$serde_json::private::Number` uid object is rejected.

No finding now requires a repair for this scoped decision.

> *Watson turned the fixture README toward the lamp.* “A later reader may still take the twenty-one cases for the command’s own demonstration,” *he said.* “The production run is elsewhere.”

## Batched follow-ups

**F-8 — FOLLOW_UP — MODERATE.** The fixture README and several because-lines can still be read as the shipped command’s check. The isolated corpus injects a home into the private evaluator. `record.md` now splits production from evaluator. Repair: align the README and because-lines with what the corpus actually runs.

**F-9 — FOLLOW_UP — MODERATE.** Default `cargo test` and the CI cargo job skip the ignored production positive and do not run `scripts/check-host-context-production.sh`. This examination executed that demonstration. Repair: add the production demonstration to a maintained Linux job, or record why CI cannot host it.

**F-10 — FOLLOW_UP — LOW.** Default launch-only and HC04 tests skip or weaken if passwd-home `host.json` exists, while `record.md` reports unconditional Darwin `ConfigAbsent`. This host had no such file, so the strict assertions ran.

**F-11 — FOLLOW_UP — MODERATE.** Living `host-context.md` omits the unique-key rule that the parser, tests, `record.md`, and PR body now state.

**F-12 — FOLLOW_UP — LOW.** `record.md` names RED baseline `5fb06102`; the sealed PR base is `b750163d`. Both trees lack the host-context crate sources. Historical RED was not re-executed.

**F-13 — FOLLOW_UP — INFORMATIONAL.** Production HC04 asserts `PARLEY_VOUS_HC04_REQUEST_PATH`, which the zero-argument check never reads. HOME, XDG, and cwd decoys were executed.

**F-14 — FOLLOW_UP — LOW.** The isolated HC04 harness writes a decoy tree and evaluates a different empty injected home. Production HC04, not this harness, demonstrated the named channels.

## Checks

Passed: three Linux production demonstrations; Darwin host-context default tests; lib host-context corpus; public-API compile-fail probes; duplicate-key and private-Number refusals; local `bun test` with Wasm module and WIT JSON set (2580 pass, 2 skip, 0 fail); `bun run check`; `bun run typecheck`; saved GitHub `checks`, `cargo`, and `generate` SUCCESS at this head.

Unexamined or limited: Darwin production positive; live setuid; UnsupportedPlatform execution; CI job logs line by line; historical RED; Darwin wasm-tools tarball checksum against a published digest.

The command still does not consult the check. That is the recorded T8b1 intermediate state. T8b2 remains out of scope.
