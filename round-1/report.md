# Current findings

Decision: READY for the examined scope. Open findings are follow-ups. No required repair.

## F-1. Harness-assigned outer exit is presented as a fixture observation

Severity: LOW. Status: CONFIRMED. Disposition: FOLLOW_UP.

The living page, changelog, and test plan say the fixture observed the outer wrapper returning 0 or 3. The harness assigns `outer_exit` in `finish`. On the child-exit-3 path the writer observations are the recorded child code 3, the structured error, and `end.status` 2. The page opening already says the wrapper is simulated.

Proposed follow-up: name the harness assignment in Table 1, the changelog sentence, WR-2 and WR-3, and the assertion message.

## F-2. Metadata redaction oracle is weaker than the test plan

Severity: LOW. Status: CONFIRMED. Disposition: FOLLOW_UP.

Test-plan WR-5b says runner args and the metadata field contain `[redacted]`. The named test requires `[redacted]` in args and only the absence of the secret in metadata. A missing `note` field would still pass. A dump of this head shows `"note":"[redacted]"`.

Proposed follow-up: assert that `note` is present and equals `[redacted]`.

## Checks

Passed locally at `f71a1db779ae6d7027b6e673ee763e71656aed3e`: focused wrapper-to-recorder suite, 12 passed; `cargo test -p parley-vous-core --locked --offline`; `cargo fmt --all -- --check`; clippy with warnings denied; `bun run check`; `bun run typecheck`.

Reported by GitHub on this head: `cargo` and `checks` success.

Not run locally: `bun test`; `cargo test --workspace --all-features --locked`. Fresh blind code pass not performed.

## Adapter gap

The native `Adapter` still cannot bind dedicated non-stdio sinks. `Adapter::new` and `Adapter::with_callbacks` construct `NativeStreams`, which write to process stdout and stderr. This pull request records that gap and does not add a constructor. The gap is real.
