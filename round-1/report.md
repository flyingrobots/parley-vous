# Current findings

Decision: READY for head `1419dd95ef9f1c9d20886e6a0282d1019a2c640a`. Valid only for the recorded artifacts, environment, and examined scope.

No required repairs. Four follow-ups remain open. None is CRITICAL or HIGH.

## F-1 MODERATE FOLLOW_UP

Human `query` rendering prints each run's id, tool, version, outcome, and `inv`, and omits `argv` and `resolved` that the canonical lens carries. An operator running `query --human --view what-ran` cannot see the command that ran without a JSON query or `open`. Default JSON Lines still carry those fields. Evidence: `human.rs` `write_runs`; probe `query_what_ran_human` versus `query_what_ran_default`.

## F-2 LOW FOLLOW_UP

`docs/topics/parley-read/core-cli.md` Table 2 still lists only JSON Lines invocations. Later paragraphs describe `--human`. Table 1 already marks `--human` as prose.

## F-3 LOW FOLLOW_UP

Living docs, tests, and comments cite spec §1.6. Spec v0.3 has no §1.6. The opt-in rule is §1.1; post-composition is RFC 0001 C11.

## F-4 INFORMATIONAL FOLLOW_UP

The `main.rs` module comment still says the program builds no line of its own. Human stream text is built in `human.rs`.

## Checks

Passed in this case: `cli.rs` 17 tests; `cli_human.rs` 11 tests; `cargo fmt --all -- --check`; `cargo clippy -p parley-vous --all-targets -- -D warnings`; bounded CLI probes for default JSON, human query/open, refusals, decline, discovery, and `--` handling.

Reported: GitHub checks at this head passed.

Not re-run: `bun test`, wasm suites, installed unpublished binary. Warning codes `read.beyond_reader_limit`, `read.source_unreadable`, and `receipt.relocated` were not forced.

Review basis: sequential labeled passes and a sequential self-check. Fresh investigator contexts were unavailable. The first Watson deposition was not blind.
