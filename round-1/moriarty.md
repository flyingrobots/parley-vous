# Moriarty testimony

Case: pr-661-1419dd95
Head: 1419dd95ef9f1c9d20886e6a0282d1019a2c640a
Plain voice: true
Role: Moriarty, labeled sequential pass
Prior exposure: Same reviewer as the other sequential passes. Not a fresh context.

## Execution and isolation

Scratch archive: `$TMPDIR/…` from `git archive` of the sealed head.
`CARGO_TARGET_DIR=$TMPDIR/…`.
CLI probes used temporary work, home, and state directories, with a replaced environment holding HOME, XDG_STATE_HOME, and PATH. Public filing copy: the frozen original named those three temporary directories in one slash-separated phrase, which the filer treats as a home path.
Not a sandbox. Network unused for probes. Subject worktree left clean at the sealed head. Main checkout HEAD remained `f8fa544c8a8e7eca2f3d21e86fc087c46e3e45d3`.
Commands and outputs: `evidence/moriarty/probe_cli.py`, `evidence/moriarty/runs/probe_cli.json`, `evidence/tests/`, `evidence/checks/`, `evidence/moriarty/runs/tty.json`.

## Attempts

M-A-1. Default JSON contract still holds without `--human`.
Hypothesis: adding human rendering changed default stdout.
Method: run `query` and `open` without `--human`; run `cli.rs`.
Oracle: stdout starts with `{`; existing schema test.
Outcome: NOT_REPRODUCED. Default query and open started with JSON. `cli.rs` 17 passed.
Untested boundary: wasm and installed binary.

M-A-2. `--human` silently remains JSON, or `--humanize` differs in kind.
Hypothesis: flags are accepted but streams stay JSON Lines.
Method: `query --human`, `query --humanize`, `open --human`, `open --humanize`.
Oracle: stdout does not start with `{`; exit 0 on the seeded success cases.
Outcome: NOT_REPRODUCED as a failure. All four produced prose and status 0.

M-A-3. Receipts become prose under `--human`.
Hypothesis: wrapping streams also rewrites receipt files.
Method: inspect receipts after human query and open; rely on `cli_human.rs` validators.
Oracle: receipt lines parse as JSON objects with protocol events.
Outcome: NOT_REPRODUCED. Receipts remained JSON Lines. Tests validated them.

M-A-4. Sink failure status is lost under human rendering.
Hypothesis: suppressed or rewritten writes hide a broken pipe.
Method: existing tests for broken stdout on query and open `--human`, and broken stderr on human startup refusal. Source: `HumanStreams::write` returns the inner `StreamError`; empty prose returns `Ok(())` without writing.
Oracle: status 4.
Outcome: NOT_REPRODUCED for the tested broken-pipe cases (`cli_human` passed). Untested: broken pipe on a suppressed-only prefix before the first prose write.

M-A-5. `-- --human` enables human mode, or `--human` after `--` is treated as the writer flag.
Hypothesis: parser handling of `--` is wrong.
Method: `query -- --human --asker cli-test --view everything`.
Oracle: writer flags are recognised only before `--` (`discovery.rs`). After `--`, `--human` is a tool flag.
Outcome: NOT_REPRODUCED as a human-mode leak. Status 3, JSON `startup.failed`, problem `query has no flag --human`. Human mode was not selected. That matches the writer's `--` rule.

M-A-6. TTY detection changes the contract.
Hypothesis: prose appears without `--human` on a TTY, or JSON appears with `--human` on a pipe.
Method: run `query --human` once on a pipe and once on a pty, sequential in one directory.
Oracle: both stdout streams are prose, not JSON Lines.
Outcome: NOT_REPRODUCED as TTY switching. Both runs printed prose starting `view: everything`. Byte identity failed because the second run included the first read in history. That is a probe limit, not a contract failure.

M-A-7. Human `what-ran` still shows `argv`.
Hypothesis: the renderer preserves the lens run section.
Method: compare default `what-ran` lens JSON with `what-ran --human`.
Oracle: core-digest Table 1, run section includes `argv`.
Outcome: CONFIRMED_FINDING M-F-1. JSON runs included `argv: ["sample","count"]`. Human run lines omitted `argv` and `resolved`.

M-A-8. `--help --human` produces a readable help page, or remains JSON Lines.
Hypothesis: discovery under `--human` is either still JSON or fully rewritten.
Method: `query --help --human`, `--schema --human`, `--help --human`.
Oracle: spec §1.1 opt-in prose; `cli_human` test only checks stdout does not start with `{`.
Outcome: NOT_REPRODUCED as remaining JSON Lines. stdout began `command: {` plus the original object. Discovery uses core default prose, not `HumanStreams`. Recorded as observation, not a failed query/open rendering.

M-A-9. Human refusal paths keep JSON on stderr.
Hypothesis: `refuse` ignores the human flag.
Method: unknown view, missing asker, with `--human`.
Oracle: status 3, prose on stderr, empty stdout.
Outcome: NOT_REPRODUCED. Both refusals were prose. Default unknown view remained JSON.

M-A-10. Human budget decline loses status 2.
Method: `query --human --bytes 1`.
Oracle: status 2, prose error, non-zero end line.
Outcome: NOT_REPRODUCED. Status 2, stderr `error query.over_budget: ...`, stdout `end: status 2; receipt at ...`.

## Findings

M-F-1. Human lens rendering drops `argv` and `resolved` from run sections.
Same mechanism as H-F-1. Basis: EXECUTED, SOURCE. Severity: MODERATE.
Conditional impact: an operator using `--human --view what-ran` cannot see the command line from the digest.

M-F-2. `--help --human` and `--schema --human` print `command:` / `schema:` labels followed by the original JSON objects.
Status: CONFIRMED observation. Severity: INFORMATIONAL for this decision. Query and open prose is the issue outcome. Discovery human output matches the core default prose fallback `{event}: {raw_line}`.

## Stateful coverage

CLI and recovery commands: EXERCISED for parser-to-result on `query`/`open` with and without `--human`, refusals, decline, discovery, `--` handling. Recovery commands that name another owner: INAPPLICABLE; this CLI reads the working directory.
Polling/retry: INAPPLICABLE.
Saved positive evidence: INAPPLICABLE.
Identity/readiness: INAPPLICABLE beyond CLI flag identity. `--human` is taken from `parse_invocation`, not from TTY.
Repository conventions: EXERCISED `cargo fmt --check`, clippy `-D warnings` on `parley-vous`, CLI tests. `bun test` not run here.

## Faulty probes

The TTY comparison is not a byte-identity oracle. It still shows both channels produced prose.

## Limits

No mutation calibration of the new tests. No warning-path probe for `receipt.relocated`. No non-Unicode argv probe. No concurrent writers.
