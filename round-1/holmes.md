# Holmes testimony

Case: pr-661-1419dd95
Head: 1419dd95ef9f1c9d20886e6a0282d1019a2c640a
Plain voice: true
Role: Holmes, labeled sequential pass
Prior exposure: Same reviewer as the front office and as Watson's first deposition. Implementation files were read before this pass. This is not a fresh context.

## Reading and execution basis

SOURCE: sealed snapshots and the archive at the sealed head.
EXECUTED: `cargo test -p parley-vous --test cli --locked --offline` (17 passed); `cargo test -p parley-vous --test cli_human --locked --offline` (11 passed); `cargo fmt --all -- --check`; `cargo clippy -p parley-vous --all-targets --locked --offline -- -D warnings`; bounded CLI probes in `evidence/moriarty/runs/probe_cli.json`.
REPORTED: GitHub checks at seal, all named CI jobs pass; CodeRabbit skipped; Codex review did not complete.

## Claims

H-C-1. Default `query` and `open` still emit JSON Lines.
Assessment: SUPPORTED. Basis: EXECUTED, SOURCE.
Evidence: probe `query_default` and `open_default` stdout start with `{`; `cli.rs` 17/17 including `every_line_the_command_prints_validates_against_its_published_schema`.
Limits: seven default invocations in that test, plus the probe cases.

H-C-2. `--human` and `--humanize` on `query` and `open` emit prose, not JSON Lines, and keep exit 0 on a successful read.
Assessment: SUPPORTED. Basis: EXECUTED.
Evidence: probes `query_human`, `query_humanize`, `open_human`, `open_humanize`; tests `query_human_renders_prose_and_keeps_canonical_json_receipt`, `query_humanize_alias_renders_identical_prose_shape`, `open_human_renders_opened_and_missing_records_as_prose_with_canonical_receipt`.
Limits: golden shape is not fully asserted by tests; probes captured actual prose.

H-C-3. Receipts written during `--human` reads remain canonical JSON Lines that validate against shipped schemas.
Assessment: SUPPORTED. Basis: EXECUTED.
Evidence: `cli_human.rs` receipt validation in the query and open human tests; probe receipts for `parley-vous` reads contain `receipt.head` JSON objects.
Limits: validation used `Validator::shipped()` in tests, not a separate schema tool in the probe.

H-C-4. `--help` and `--schema` without `--human` remain JSON Lines discovery.
Assessment: SUPPORTED. Basis: EXECUTED.
Evidence: probes `query_help`, `query_schema`, `top_help`; `cli.rs` help and schema tests.

H-C-5. `--help --human` and `--schema --human` switch discovery stdout away from JSON Lines.
Assessment: SUPPORTED. Basis: EXECUTED.
Evidence: probes `query_help_human`, `query_schema_human`, `top_help_human` print lines beginning `command: {`. Test `discovery_help_with_human_renders_prose_and_exits_0` asserts stdout does not start with `{` and contains `query`.
Limits: discovery uses the core start path and default prose, not `HumanStreams`. The output is a label plus the original JSON object.

H-C-6. Human startup refusals keep status 3 and write prose on stderr; default refusals remain JSON.
Assessment: SUPPORTED. Basis: EXECUTED.
Evidence: probes `query_human_unknown_view` status 3 prose; `query_default_unknown_view` status 3 JSON; test covering broken stderr pipe status 4.

H-C-7. A human budget decline keeps status 2, prose error on stderr, and a non-zero `end` summary on stdout.
Assessment: SUPPORTED. Basis: EXECUTED.
Evidence: probe `query_human_budget`; test `query_human_declined_on_budget_renders_prose_error_and_exits_2`.

H-C-8. Human rendering is post-composed on stream writes; the read still runs through the bridge.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: `main.rs` `read_with_mode` wraps streams and calls `bridge.read_with_callbacks`; receipts remain. RFC 0001 C11.
Limits: `adapter.read` is not used on the human path; the replacement calls the same `read_with_callbacks`.

H-C-9. Spec v0.3 states the `--human` opt-in in §1.1. There is no §1.6.
Assessment: SUPPORTED. Basis: SOURCE.
Evidence: `spec/parley-vous-v0.3.md` headings: §1.1, §1.2, §1.2a, §1.3, §1.4, §1.5, then §2. Living page `core-cli.md` cites §1.6.

H-C-10. Issue #138 remaining product work named in the outcome is `--human` prose for `query` and `open`. Doctor is split to #436.
Assessment: SUPPORTED as a reading of the issue body. Basis: SOURCE.
Evidence: issue #138 outcome paragraph.
Limits: the issue acceptance list still includes "Every line each prints validates against a published schema". That sentence does not mention `--human`. Spec §1.1 makes prose the exception.

H-C-11. The human lens renderer prints every field of each run section.
Assessment: REFUTED. Basis: SOURCE, EXECUTED.
Evidence: `human.rs` `write_runs` prints run, tool, version, outcome, reason, head, inv, folded, dropped. It does not print `argv` or `resolved`. Probe `query_what_ran_default` lens runs include `argv` and `resolved`. Probe `query_what_ran_human` run lines do not.

H-C-12. CI green establishes the repository gate.
Assessment: SUPPORTED as REPORTED for the named GitHub jobs at head 1419dd95. Local fmt, clippy for `parley-vous`, and the two CLI test binaries passed. `bun test` and the wasm job were not re-run in this case.

## Findings

H-F-1. Human run lines omit `argv` and `resolved` that the canonical lens carries.
Status: CONFIRMED. Basis: SOURCE, EXECUTED. Severity: MODERATE.
Impact: operator asks `query --human --view what-ran` → stdout names run, tool, version, outcome, inv → the command that ran is absent unless the operator opens the record or repeats the query without `--human`.
Prevalence: every human digest that includes runs, in the probes run here.
Origin: INTRODUCED. Intentionality: UNKNOWN.
Disclosure: UNDISCLOSED on `core-cli.md`, which says the renderer prints runs.
Disposition candidate: FOLLOW_UP. JSON mode still carries the fields. C11 says prose is not a reversible encoding. The living page does not promise field-complete runs.

H-F-2. `core-cli.md` Table 2 still describes only JSON Lines invocations and says the command prints what the core writes and nothing else.
Status: CONFIRMED. Basis: SOURCE. Severity: LOW.
Impact: reader looking up stdout for an invocation can take Table 2 as complete → miss that `--human` suppresses `run`/`query`/successful `end` and that `open --human` prints opened bodies.
Disclosure: later paragraphs on the same page describe human output.

H-F-3. Living docs, tests, and source comments cite spec §1.6, which is not a section of spec v0.3.
Status: CONFIRMED. Basis: SOURCE. Severity: LOW.
Impact: a maintainer checking the cited rule looks in the wrong place. The actual opt-in rule is §1.1; post-composition is RFC 0001 C11.

H-F-4. `main.rs` module comment still says the program builds no line of its own.
Status: CONFIRMED. Basis: SOURCE. Severity: INFORMATIONAL.
Impact: maintainer reading only that comment gets the pre-change contract. Human stream text is built in `human.rs`.

## Coverage limits

Did not re-run `bun test`, wasm, or `generate:check`. Did not install the unpublished binary. Did not force `read.beyond_reader_limit`, `read.source_unreadable`, or `receipt.relocated`. Discovery `--help --human` was executed; schema documents under `--human` were observed only at the first line.
