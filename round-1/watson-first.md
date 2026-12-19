# Watson first deposition

Case: pr-661-1419dd95
Phase: first deposition
Plain voice: true
Prior exposure: This is a labeled sequential pass by the same reviewer who opened the case. Before this deposition I had already seen the pull request title, summary, file list, CI check names, issue text, author comment previews, the Codex comment status "failed", and workspace memory notes. During case setup I also read the sealed copies of `human.rs`, `main.rs`, `refusal.rs`, `cli_human.rs`, `core-cli.md`, and the changelog head, because the same reviewer is performing every phase. Blindness is not claimed. This deposition still records what an intended reader can tell from the artifact, not a probe plan.

## Audience

- Operator: runs `parley-vous query` and `open` from a shell and wants readable answers.
- Consumer: parses default JSON Lines and must not receive prose unless `--human` or `--humanize` was given.
- Maintainer: decides whether head `1419dd95ef9f1c9d20886e6a0282d1019a2c640a` meets issue #138 and the CLI contract.
- Reviewer of the pull request: reads the PR body, tests named in it, changelog, and `docs/topics/parley-read/core-cli.md`.

## Available material

- Issue flyingrobots/parley-vous#138, including remaining acceptance items.
- Pull request #661 body and test plan.
- Spec `spec/parley-vous-v0.3.md` §1.1, §1.2, §1.3, §3, §4, §10 question 4.
- RFC 0001 C11 on `--human` as a post-composed renderer.
- `docs/topics/parley-read/core-cli.md` at the sealed head.
- Root `CHANGELOG.md` Unreleased entry at the sealed head.
- Command intent strings in `declaration.rs`.
- Test file `crates/parley-vous/tests/cli_human.rs`.
- Organisation CLI output rules in `CLI_OUTPUT.md`.

I did not run the binary for this deposition.

## Operator: do I need to change anything? Can I tell?

I can tell that `--human` and `--humanize` are now advertised on `query` and `open`, that default output is still meant to be JSON Lines, and that receipts are meant to stay JSON Lines. The command page names the flags and says prose is off by default.

I cannot tell, from Table 2 of `core-cli.md`, what `--human` actually prints. Table 2 still lists only the JSON Lines invocations and opens with "The command prints what the core writes, and nothing else." The later paragraphs describe human rendering of a `lens` digest and of opened records, but they do not replace Table 2. An operator looking up stdout for `query --human` may stop at Table 2 and expect `run`, `query`, `lens`, and `end`.

I cannot tell whether `open --human` prints the record bodies, only the outcomes, or both. The page says it renders "each returned outcome and record body as human prose". I cannot tell the shape of that prose without running the command. The command is not published yet, so the operator is a developer building from the crate.

I cannot tell what `--help --human` or `--schema --human` print. The test plan names `query --help --human`. Table 2 still says discovery prints `run`, `command`, `schema`, and `end`. The human paragraphs talk about `query` and `open`, not discovery.

I cannot tell whether a `what-ran` digest under `--human` still shows each run's `argv`. The page lists "runs" among the rendered digest parts. `argv` is the fact an operator usually wants from `what-ran`.

Wrong action risk: an operator who pipes `query --human` into a JSON Lines consumer would be misusing an opt-in flag the page does describe as off by default. That misuse is avoidable if the operator reads Table 1. An operator who reads only Table 2 may believe default and human output share the same line kinds.

## Consumer: do I need to change anything? Can I tell?

Default remains JSON Lines according to the PR, the command page, and spec §1.1. `--help` and `--schema` are still described as discovery. I can tell I must not pass `--human` if I want schema-valid lines.

I cannot tell from the issue whether human stream lines are still required to validate. Issue #138 still has two open acceptance items: "`--human` renders `query` and `open` as prose" and "Every line each prints validates against a published schema, and `--help` and `--schema` describe them." Spec §1.1 says prose is the opt-in exception to JSON Lines. A consumer who treats the issue text as the contract might expect human lines to validate. A consumer who treats the spec as the contract would not.

`--schema` describes declared `emits`. Those remain the JSON message types. I can tell that `--schema` is the machine description of canonical lines, not of prose. The page does not say that in those words.

## Maintainer and reviewer: do I need to change anything? Can I tell?

The PR claims the remaining `--human` work for #138, with tests, changelog, and command-page updates. CI checks listed as passing. That is reported, not verified in this deposition.

The command page and several source comments cite "spec §1.2, §1.6". Spec v0.3 has §1.1 JSON Lines by default, §1.2 Stream roles, and no §1.6. A maintainer following the citation will not find the human-output rule at §1.6. The actual opt-in rule is §1.1. RFC 0001 C11 is the post-composition rule. This is a citation error a maintainer can notice from the spec headings.

The PR says "Closes #138". The issue still lists doctor as out of this command's remaining work only after #436, but #138's title still includes checking a captured run, and the remaining acceptance items are unchecked on the issue. Closing #138 would also close the doctor's remainder that the issue body says was split to #436 only in the outcome sentence: "The doctor was split out to #436". The outcome still mentions checks a captured run in the title. A reviewer can tell from the issue that doctor is not this PR. A reviewer cannot tell from "Closes #138" whether the issue's third acceptance item is considered satisfied for human output.

The module comment at the top of `main.rs` still says every line the program prints is the core's and that the program builds no line of its own. That is the JSON path. It is no longer true of `--human` stream output, which the new `human.rs` builds. A maintainer reading only the binary crate docs would get the old contract.

Issue acceptance "every line each prints validates" is not updated on the issue. The PR does not say how that item is read after prose lands.

## Observations

W-C-1. Default JSON Lines remains the documented default. Assessment: SUPPORTED as a documentation claim. Basis: SOURCE. Evidence: `core-cli.md` Table 1; spec §1.1. Limits: behaviour not executed here.

W-C-2. An operator can tell from Table 2 what `query --human` prints. Assessment: REFUTED as a reader claim. Basis: SOURCE. Evidence: `core-cli.md` lines 40-54. Table 2 is JSON-only; human behaviour is in later paragraphs that Table 2 does not point to.

W-C-3. The living command page cites a spec section that exists. Assessment: REFUTED. Basis: SOURCE. Evidence: `core-cli.md` cites §1.6; spec v0.3 headings stop at §1.5 before §2.

W-F-1. Command page Table 2 does not describe `--human` stream output. Impact: operator or consumer looking up what an invocation prints may take the JSON table as complete. Severity: LOW if later paragraphs are read; MODERATE if Table 2 is treated as the output contract. Status: CONFIRMED as a documentation gap for the reader. Disposition later.

W-F-2. Living docs cite spec §1.6, which is not a section of spec v0.3. Impact: a maintainer checking the cited rule looks in the wrong place. Severity: LOW. Status: CONFIRMED as citation drift.

W-F-3. Issue #138 still states that every printed line validates against a published schema, without distinguishing `--human` prose. Impact: a reviewer may not know whether that acceptance item is met, unmet, or superseded by spec §1.1. Severity: UNKNOWN until the contract reading is settled. Status: HYPOTHESIS about merge confusion, not a product defect by itself.

W-F-4. `main.rs` crate comment still says the program builds no line of its own. Impact: maintainer. Severity: LOW documentation drift.

## Limits

This deposition is not blind. It is not a usability study. It does not execute `--help`, `query --human`, or receipt inspection. Behaviour claims in the PR remain unverified here.
