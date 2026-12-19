> *Holmes set the fixture papers beside the production function.* “The count of twenty-one is correct,” *he said.* “The demonstration has taken a liberty: the check under trial was handed a home.”

## F-1 — HIGH — REQUIRED_REPAIR

The OG-51 host-context corpus is executed by `evaluate_host_identity` with a caller-supplied `HostIdentity.home_dir` pointing at a temporary directory (`crates/parley-vous/tests/host_context.rs` lines 86–95 and 346–376). Issue #580 requires a demonstration that the host establishes the local-user context independently of the request, and states that supplying a path is not that demonstration. The only call to `establish_local_user_context()` is the subprocess test at lines 469–513, which treats `NotEstablished(_)` as success and never requires `Established`.

On this Darwin host the production function returned `not_established config_absent` both with the real environment and with a spoofed `$HOME` / `$XDG_CONFIG_HOME` / cwd that held a valid decoy `host.json`. That supports independence from those channels here. It does not supply the missing positive production demonstration.

**Repair.** Demonstrate `establish_local_user_context()` without supplying a path: one positive establishment by that function, and a launch-only negative from the same function. If a positive production demonstration cannot be made, return that feasibility result to the owner as #580 requires. Do not treat the evaluator fixtures as the demonstration. Update `record.md` so it does not describe the 21 fixtures as a production-check run if they were not.

> *Watson laid HC04 on the table.* “The fixture promises a caller’s path,” *he said.* “The runner never offers one.”

## F-2 — MODERATE — REQUIRED_REPAIR

HC04’s `because` text says a caller-supplied path via request argument, cwd, `$HOME` or `$XDG_CONFIG_HOME` does not establish the context. The runner writes a decoy tree and then evaluates an empty temporary home (`tests/host_context.rs` lines 229–235). Those channels are never presented to `establish_local_user_context()`.

**Repair.** Make HC04 execute the named channels on the production function, with the passwd home lacking a trusted file, and assert `NotEstablished`.

## Follow-ups

- **F-3 MODERATE.** `evaluate_host_identity` is public and established from a supplied home in a probe. It does not mint `LocalUserContext`. Keep it crate-private, or document that only the production function is authority, before T8b2 consults a verdict.
- **F-4 LOW.** Duplicate JSON keys last-wins: `enabled:false` then `enabled:true` established.
- **F-5 LOW.** The pull request body test plan still shows implementation boxes unchecked beside the GREEN comment at this head.
- **F-6 LOW.** `host-context.md` is headed “What the command checks” while `parley-vous` does not call the check; the same page later discloses T8b2.
- **F-7 LOW.** After the first local edition, a probe showed that `uid` given as `{"$serde_json::private::Number":"<euid>"}` established. The crate enables `serde_json` `arbitrary_precision`, and `parse_and_validate` decodes a `Value` rather than the original text. A mismatched object failed `claimed_identity_mismatch`. No trust-path bypass was shown. Decode from the original text if typed claims are meant to be strict.

## Checks

The full examination was at `bd6e8e48`. The pull request then merged `origin/main` to `338debe6` (PR #661 `--human` CLI work). Host-context sources, fixtures, tests and `host-context.md` were unchanged. `cargo test -p parley-vous --test host_context --all-features --locked` still passed 5 tests at `338debe6`.

Passed locally at `bd6e8e48`: `cargo test -p parley-vous --all-features --locked` (35 tests), `cargo clippy -p parley-vous --all-targets --all-features --locked -- -D warnings`, `cargo test -p parley-vous --test host_context --all-features --locked` (5 tests), `bun test scripts/og-51-host-context.test.ts`. `bun run conformance -- --phase development` reported `problems: 0` and left the OG-51 host-context portion `absent`, because the runner scores `fixture.json`. GitHub `cargo` passed at `bd6e8e48`. Checks for `338debe6` had restarted when this case was issued. Positive production establishment was not executed: that would have required writing a trusted `host.json` into the login home.

Before public filing, the UID probe recorded in E-1 ran at `338debe6` against the worktree crate. F-1 and F-2 were unchanged.

## Path to READY

Repair F-1 and F-2. Follow-ups do not by themselves withhold READY. An open HIGH finding does.
