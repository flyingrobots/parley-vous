> *Holmes set the diagnostic beside the page that now describes it.* “The sentence is the one the table records,” *he said.* “The test failed while the old wording stood, and it passed when that wording changed.”

No finding requires a repair before a human merge decision.

The recorded acceptance is a diagnostic test that confirms the documented behaviour for absent, empty and relative state-directory settings. On head `23fa942b4d4c46e5934dce72ea43b0e3509ecd9d`, `docs/topics/parley-read/core-locate.md` states that, when there is no home directory, the problem says `XDG_STATE_HOME` is not set, empty or not absolute. The maintained test `a_missing_state_base_says_xdg_state_home_is_unset_empty_or_not_absolute` requires that fragment for those three settings, failed on red commit `20eb63c191bb873c7e7f4f778475881ecde373f2` with the old sentence, and passed on this head. An independent probe required the full problem text and passed.

> *Watson asked what a reader of Table 1 would do next.* “The sentence is right,” *he said.* “The function named beside it is not the function that writes it.”

## Follow-ups

F-1, LOW, CONFIRMED, FOLLOW_UP. Table 1 attributes the diagnostic sentence to `state_receipt_dir`. `locations_for` writes it. The documented sentence itself matches the code.

F-2, LOW, CONFIRMED, FOLLOW_UP. Table 1 can be read as promising that sentence whenever there is no home directory. A non-UTF-8 `XDG_STATE_HOME` still produces `no state directory: not valid UTF-8: XDG_STATE_HOME is not UTF-8; receipts there were not looked for`. The cited absent, empty and relative settings do use the new sentence.

## Checks

Passed in this case: the named diagnostic test on the sealed head; the same test failing on the red commit; the locate suite, 37 tests; `cargo fmt` and `cargo clippy` for `parley-vous-core`; a mutant that restored the old wording, which the maintained test killed; SHA-256 of the CI Wasm artifact from run `50468816753`, matching `packages/parley-vous/core/identity.json`.

Reported, not re-run here: the twelve GitHub workflow jobs on this head, all successful.

Not run: `bun test`, `bun run generate:check`, a local Wasm rebuild, and a CLI `query` or `open`. Load copies location problems into the load defects; that wiring was inspected only.

Coverage limits: sequential labeled passes in one context; no fresh investigator; sequential self-check; no nested fresh blind pass.

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
