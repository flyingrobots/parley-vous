# Watson recall

Case: pr-661-1419dd95
Plain voice: true
Prior exposure: This recall is a new phase of the same sequential reviewer. The first deposition is unchanged in `WATSON_FIRST.md`. Holmes and Moriarty testimony were available.

## Audiences after the other testimony

Operator: `--human` now prints a digest and opened records. For `what-ran`, the human run lines omit `argv`. The operator can still run the same query without `--human`, or `open` the run. Nothing in the command page says the human run line includes the command.

Consumer: default invocations remain JSON Lines and the existing schema test passed. A consumer must not pass `--human`. `--schema` still describes the JSON types.

Maintainer: citation §1.6 is wrong; Table 2 is incomplete; `main.rs` comment is stale. Those can mislead a later editor. They do not change the binary's default contract.

Reviewer: issue #138's remaining `--human` item is demonstrated for `query` and `open`. The "every line validates" item holds for default output, which is the protocol contract. Human prose is the spec §1.1 exception.

## Repair menu

W-R-1. Finding H-F-1 / M-F-1. Type: CODE and TEST. Scope: FOLLOW_UP.
Audience: operator using `query --human --view what-ran`.
Edit: print `argv` and `resolved` on human run lines when the lens carries them; add a test that `what-ran --human` stdout contains the sample argv.
Rationale: the digest's run section exists to say what ran. Omitting `argv` is a bounded impairment of the human view. It is not a default-contract break, and C11 does not require a reversible encoding.
Disposition: FOLLOW_UP. Adverse-consequence rule: the JSON path still answers; the operator is not forced into a wrong protocol action. Not REQUIRED_REPAIR for this merge decision.
Validation: PROPOSED.

W-R-2. Finding H-F-2. Type: DOC. Scope: FOLLOW_UP.
Audience: operator or consumer reading `core-cli.md` Table 2.
Edit: add a Table 2 row, or a sentence immediately under Table 2, stating that `--human` replaces those JSON lines with the prose described below, and that `open --human` prints opened bodies on stdout.
Wrong action: treating Table 2 as the `--human` stdout contract. Table 1 already marks `--human` as prose, so the wrong action is avoidable. FOLLOW_UP.
Validation: PROPOSED.

W-R-3. Finding H-F-3. Type: DOC. Scope: FOLLOW_UP.
Audience: maintainer following the spec citation.
Edit: replace §1.6 with §1.1 and RFC 0001 C11 in `core-cli.md`, tests, and source comments.
Wrong action: looking up a non-existent section. Does not change runtime behaviour. FOLLOW_UP.
Validation: PROPOSED.

W-R-4. Finding H-F-4. Type: DOC. Scope: FOLLOW_UP.
Audience: maintainer of the binary crate docs.
Edit: qualify the `main.rs` module comment so it describes canonical lines, and names human stream rendering as a post-composition.
Validation: PROPOSED.

No required repair is proposed. No audience is left with "nothing to do" without that check: follow-ups remain listed.

## Probe triage

W-P-1. `cli.rs` default schema suite. Destination: PROMOTE already maintained. Oracle follows spec §1.1 and issue default output. Already in tree.

W-P-2. `cli_human.rs` tests. Destination: PROMOTE as the maintained human suite, with a later strengthening to assert `argv` if W-R-1 is taken. Current oracles are weak on golden text (`contains` checks) but they do check prose-versus-JSON, statuses, and receipt validation. Mutation calibration was not run in this case. Destination remains maintained tests; validation of the new oracles is PARTIAL.

W-P-3. Probe `probe_cli.py`. Destination: ARCHIVE. Investigative capture of actual stdout.

W-P-4. TTY probe. Destination: ARCHIVE. Faulty as a byte-identity oracle; useful only as a same-mode check.

W-P-5. `--help --human` observation. Destination: ARCHIVE unless a later change claims readable discovery prose. Current behaviour matches core default prose.
