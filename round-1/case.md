<!-- case-input-sha256: 6d0b632b59bd0e3860bd5ee33df815107566d02978d46279674d223824ffa8c5 -->

# Case pr-661-1419dd95

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue #138: --human renders query and open as prose.",
    "Issue #138: every line each prints validates against a published schema, and --help and --schema describe them. Default (non-human) output remains JSON Lines that validate.",
    "Spec §1.1: JSON Lines by default; prose is opt-in via --human (alias --humanize). Nothing else changes the format. No TTY detection. §1.2 names stream roles. Spec v0.3 has no §1.6.",
    "RFC 0001 C11: --human is a renderer post-composed on the authoritative records, not a second execution path. Receipts on disk remain canonical JSON Lines.",
    "Spec §3.4: exit statuses, including sink failure status 4, remain correct under --human.",
    "CLI_OUTPUT.md: --human/--humanize switches to prose; JSON Lines is the default of programs in this organisation.",
    "Repository definition of done for #138: CHANGELOG under Unreleased; CI green is necessary but not sufficient for this merge decision.",
    "Non-negotiable: receipts and default machine output must not silently become prose; human rendering must not invent protocol records on disk."
  ],
  "audience": [
    "The pull request submitter and reviewers deciding merge.",
    "Operators who run parley-vous query and open from a shell.",
    "Consumers that parse the CLI's default JSON Lines output.",
    "Maintainers of crates/parley-vous and docs/topics/parley-read/core-cli.md."
  ],
  "author_overlap": "The reviewer did not author this change. The PR author is flyingrobots. This session is a delegated Baker Street reviewer.",
  "authorized_actions": "Review: inspect, run bounded probes in scratch, write case files under the case directory, and if a checked case is completed post it with scripts/file_report.py including evidence branch baker-street/pr-661. Do not edit the user's main checkout, do not commit or push the subject branch, do not merge or change the pull request except posting the Baker Street case.",
  "authorized_tools": "Read-only git in the worktree and archive; gh with login home for GitHub metadata; cargo in scratch; python3.13 for Baker Street scripts; file writes only under $TMPDIR/…",
  "budget": "Standard tier. Source inspection of the PR diff, surrounding CLI, spec sections, issue, docs, and tests. Bounded local probes of the built CLI in scratch. Reserve time for reconciliation, Watson recall, and a sequential self-check. Stop when the merge decision is supported or the budget is exhausted; record uncovered questions.",
  "capabilities": {
    "bounded_execution": "Shell can run cargo and CLI probes with timeouts.",
    "continuation": "Same agent continuation is available.",
    "fresh_contexts": "Host Task tool exists, but this session is a subagent instructed not to spawn additional subagents. Fresh investigator contexts are therefore unavailable. Sequential labeled passes will be used, Watson first.",
    "preference_reader": "python3.13 is available. python3 is 3.9.6. .bakerstreetrc is absent at the subject worktree root.",
    "remote_operations": "gh is authenticated as flyingrobots with repo scope. Evidence branch baker-street/pr-661 was absent at seal. Push access not yet exercised.",
    "separate_worktrees": "Subject worktree $TMPDIR/… is present. Case writes go to $TMPDIR/… Scratch archive is a copy, not a worktree.",
    "tool_presence_not_success": "Recorded from inspection; operational success of posting is not yet observed."
  },
  "case_id": "pr-661-1419dd95",
  "evidence_locations": [
    "$TMPDIR/…",
    "$TMPDIR/… at 1419dd95ef9f1c9d20886e6a0282d1019a2c640a",
    "$TMPDIR/…",
    "https://github.com/flyingrobots/parley-vous/pull/661",
    "https://github.com/flyingrobots/parley-vous/issues/138"
  ],
  "execution": {
    "isolation": "Scratch tree from git archive. Not a sandbox. No credential inspection. Do not run untrusted install hooks.",
    "limits": "Bounded cargo test and CLI invocations; timeout per command recorded with the probe.",
    "main_checkout_untouched": "main checkout left at its original HEAD; path withheld from the public case",
    "network": "GitHub API reads and, if posting, the evidence-branch push and comment. Probes of the CLI do not require network.",
    "scratch": "$TMPDIR/…",
    "subject_worktree_readonly": "$TMPDIR/…"
  },
  "phase": "issue",
  "plain": true,
  "prior_case": "NONE",
  "requested_decision": "Whether this head is READY to merge.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/661",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 1,
  "scope": "The pull request's behaviour and CLI contract for --human/--humanize on parley-vous query and open: parser wiring, stream rendering, receipts, exit statuses, help/schema, tests, changelog, and core-cli.md. Surrounding contracts the change claims to honour. Exclusions: doctor command (#436), new reader behaviour, publishing, and unrelated packages except where they define the --human contract this CLI is said to follow.",
  "sealed_basis": {
    "archive": "$TMPDIR/… at the sealed head",
    "base": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "dirty_inputs": "NONE: git status --porcelain at the worktree was empty when sealed.",
    "head": "1419dd95ef9f1c9d20886e6a0282d1019a2c640a",
    "merge_base": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "pr": 661,
    "repository": "flyingrobots/parley-vous",
    "requested_head_matches_worktree": true,
    "worktree": "$TMPDIR/…"
  },
  "separation": "No sibling investigator agents. One reviewer performed labeled sequential passes. Watson first deposition was not blind: implementation snapshots had already been read. Checker basis is SEQUENTIAL_SELF_CHECK. Fresh blind code pass was not performed because this review introduced no material code revision; the coverage limit is disclosed.",
  "target": "GitHub pull request flyingrobots/parley-vous#661, branch feat/138-cli-human-prose, head 1419dd95ef9f1c9d20886e6a0282d1019a2c640a. Issue flyingrobots/parley-vous#138: CLI --human/--humanize prose for query and open.",
  "tier": "standard",
  "timestamp": "2026-12-19T07:06:19Z",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 1
- LOW: 2
- INFORMATIONAL: 1
- UNKNOWN: 0

## Why READY is withheld

```json
[]
```

## Findings

```json
[
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Does not prevent READY: default JSON still carries argv; C11 does not require reversible prose; follow-up is below HIGH.",
    "disclosure": "UNDISCLOSED on core-cli.md, which says the renderer prints runs.",
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "impact": "Operator runs query --human --view what-ran → human run lines omit argv → the command that ran is not visible without a second JSON query or open.",
    "intentionality": "UNKNOWN",
    "mechanism": "Human lens rendering prints run, tool, version, outcome, inv and related markers, and omits argv and resolved that the canonical lens run section carries.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/parley-vous/src/bin/parley-vous/human.rs#L249-L292@1419dd95ef9f1c9d20886e6a0282d1019a2c640a",
      "evidence/moriarty/runs/probe_cli.json cases query_what_ran_default and query_what_ran_human",
      "docs/topics/parley-read/core-digest.md Table 1"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "FOLLOW_UP documentation; not a default-contract break.",
    "disclosure": "Later paragraphs on the same page describe human output. Table 1 marks --human as prose.",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "impact": "A reader who stops at Table 2 may treat JSON line kinds as the stdout contract for every invocation, including --human.",
    "intentionality": "UNKNOWN",
    "mechanism": "core-cli.md Table 2 still lists only JSON Lines invocations and says the command prints what the core writes and nothing else.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-read/core-cli.md#L40-L54@1419dd95ef9f1c9d20886e6a0282d1019a2c640a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Citation drift; runtime behaviour is judged against §1.1 and C11.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "impact": "A maintainer checking the cited section looks in the wrong place.",
    "intentionality": "UNKNOWN",
    "mechanism": "Living docs, tests, and source comments cite spec §1.6 for --human. Spec v0.3 has no §1.6; the opt-in rule is §1.1.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-read/core-cli.md#L3@1419dd95ef9f1c9d20886e6a0282d1019a2c640a",
      "repo:spec/parley-vous-v0.3.md#L55-L86@1419dd95ef9f1c9d20886e6a0282d1019a2c640a",
      "repo:crates/parley-vous/src/bin/parley-vous/human.rs#L4@1419dd95ef9f1c9d20886e6a0282d1019a2c640a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "INFORMATIONAL; cannot be REQUIRED_REPAIR.",
    "disclosure": "UNDISCLOSED in the module comment; CHANGELOG and core-cli.md describe human rendering.",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "impact": "A maintainer reading only that comment gets the pre-change contract. Human stream text is built in human.rs.",
    "intentionality": "UNKNOWN",
    "mechanism": "main.rs module comment still says the program builds no line of its own.",
    "origin": "INTRODUCED",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:crates/parley-vous/src/bin/parley-vous/main.rs#L1-L7@1419dd95ef9f1c9d20886e6a0282d1019a2c640a"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "assessment": "SUPPORTED",
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "id": "C-1",
    "proposition": "Default query, open, --help and --schema still emit JSON Lines that the existing CLI schema test accepts."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "EXECUTED"
    ],
    "id": "C-2",
    "proposition": "--human and --humanize render query and open as prose and keep receipts canonical JSON Lines."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE",
      "INFERENCE"
    ],
    "id": "C-3",
    "proposition": "Issue #138 acceptance that every printed line validates applies to default protocol output; --human prose is the spec §1.1 exception."
  },
  {
    "assessment": "REFUTED",
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "id": "C-4",
    "proposition": "Human what-ran output includes argv."
  }
]
```

## Path to READY

```json
[]
```

## Batched follow-ups

```json
[
  "F-1",
  "F-2",
  "F-3",
  "F-4"
]
```

## Probe triage

```json
[
  {
    "disposition": "PROMOTE",
    "id": "P-1",
    "originating": "cli.rs maintained suite",
    "rationale": "Already maintained default contract tests; executed green."
  },
  {
    "disposition": "PROMOTE",
    "id": "P-2",
    "originating": "cli_human.rs",
    "rationale": "Maintained human suite; executed green. Oracles are partial on golden text. Mutation calibration not run."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-3",
    "originating": "M-A-7 / probe_cli.py",
    "rationale": "Investigative capture of argv omission."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-4",
    "originating": "M-A-6 TTY probe",
    "rationale": "Faulty byte-identity oracle; both channels produced prose."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-5",
    "originating": "M-A-8 help --human",
    "rationale": "Observation of core default discovery prose."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "The CLI change has no poll or retry loop.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No saved receipt or token is treated as a later readiness proof.",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "M-A-5",
      "M-A-6"
    ],
    "outcome": "NOT_REPRODUCED as a contract switch",
    "property": "--human is selected from argv before --, not from TTY; default remains JSON without the flag.",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "attempts": [
      "M-A-1",
      "M-A-2",
      "M-A-3",
      "M-A-4",
      "M-A-7",
      "M-A-9",
      "M-A-10"
    ],
    "outcome": "See Moriarty attempts",
    "property": "Parser-to-result wiring for query/open with and without --human, refusals, decline, receipts.",
    "row": "CLI and recovery commands",
    "status": "EXERCISED"
  },
  {
    "attempts": [
      "fmt",
      "clippy parley-vous",
      "cli tests"
    ],
    "outcome": "local pass; bun test and wasm not re-run",
    "property": "fmt and clippy -D warnings on parley-vous; CLI tests.",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"READY is withheld by no open CRITICAL/HIGH, REQUIRED_REPAIR, or INVESTIGATE finding. Follow-ups F-1 to F-4 remain. Coverage limits: sequential non-blind passes; no fresh checker; bun test and wasm not re-run; unpublished binary not installed; warning codes beyond_reader_limit, source_unreadable and receipt.relocated not forced."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
