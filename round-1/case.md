<!-- case-input-sha256: 6141047fb16c53f7fe222b1070849d9a170e5129cbb4281bd4066feb0600f288 -->

# Case 2026-12-19-pr-671-round-1

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "A fixture with a field first supplied by a later copy verifies both conflicting values and their actual provenance.",
    "A copies.disagree defect names the file and line of the copy that supplied the standing value.",
    "The folded record keeps the first copy's line.",
    "The projection fold path is examined for the same provenance defect."
  ],
  "audience": [
    "the pull request author and code owner",
    "maintainers of the core reader",
    "operators who read copies.disagree diagnostics"
  ],
  "authorized_actions": "Inspect, run bounded probes in scratch, write case files outside the subject, post the case and a formal review with file_report.py, push only baker-street/pr-671. Do not merge, push the subject branch, edit the branch, or close the issue.",
  "authorized_tools": "git, gh, cargo, rustc 1.100.1, python3.13, file inspection. No target mutation.",
  "budget": "One focused round: sequential labeled inquiries, bounded cargo probes in scratch, decision check, and posting.",
  "capabilities": "Fresh subagent contexts were not used. Sequential labeled passes by one reviewer. Scratch space and bounded cargo were available. GitHub read succeeded. prepare_header used Python 3.13 because the default python3 is 3.9.6.",
  "case_id": "2026-12-19-pr-671-round-1",
  "evidence_locations": [
    "$TMPDIR/… at 364e24035b908bdc21cda093b7b1558bbe3cac06",
    "$TMPDIR/…"
  ],
  "execution": "Probes ran locally with CARGO_TARGET_DIR outside the subject. Scratch clones for red and mutant. Isolation is a separate output directory, not a sandbox. No network during cargo.",
  "phase": "issue",
  "plain": false,
  "prior_case": "NONE",
  "requested_decision": "Whether pull request 671 at the sealed head meets issue 449 acceptance: a fixture with a field first supplied by a later copy verifies both conflicting values and their actual provenance; and whether copies.disagree names the copy that supplied the standing value, the record still keeps the first copy's line, and the projection fold path has the same defect.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/671",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 1,
  "scope": "The pull request diff at the sealed head, the core reader's fold and projection fold, the new regression, copies.disagree diagnostics, sidecar copies that pass through fold, record line identity, changelog and core-bundles documentation of standing provenance, and the issue 449 acceptance fixture. TypeScript Wasm packaging is in scope only as the identity pin and reported CI.",
  "sealed_basis": {
    "base": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "dirty": "none observed at seal",
    "head": "364e24035b908bdc21cda093b7b1558bbe3cac06",
    "merge_base": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "preference_file": ".bakerstreetrc absent at $TMPDIR/…",
    "prepare_header": "python3.13 -m scripts.prepare_header --repository $TMPDIR/… --header $TMPDIR/… --case-root $TMPDIR/…",
    "repository": "flyingrobots/parley-vous",
    "runtime": "rustc 1.100.1 (20ddd0171 2026-11-25); cargo 1.100.1; Python 3.13.15 for Baker Street scripts",
    "untracked": "worktree target/ existed before this case; not attributed to HEAD",
    "worktree": "$TMPDIR/…"
  },
  "separation": "One reviewer performed labeled sequential Watson, Holmes, and Moriarty passes, then recall and a sequential self-check. Prior exposure: case opening read pull request metadata, author comments, and the diff. Author overlap: none. Fresh blind code pass: not performed; no fresh context was available.",
  "target": "https://github.com/flyingrobots/parley-vous/pull/671 at head 364e24035b908bdc21cda093b7b1558bbe3cac06 against origin/main 0507d440ae680ef42aba9169544f0288f15a2a97; worktree $TMPDIR/…",
  "tier": "focused",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 0
- LOW: 2
- INFORMATIONAL: 0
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
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "mechanism": "The living test-plan row RD-6c still describes only that a fuller record is returned and a disagreement is reported, and does not name the new provenance witness.",
    "notes": "Raised by Watson and Holmes. core-bundles.md and CHANGELOG.md were updated. Ledger lag does not make the diagnostic false.",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-read/test-plan.md#L84@364e24035b908bdc21cda093b7b1558bbe3cac06",
      "repo:crates/parley-vous-core/tests/read_bundles.rs#L184-L223@364e24035b908bdc21cda093b7b1558bbe3cac06"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "The older test a_disagreement_keeps_every_value_and_says_which_copy_stood still asserts digits that can occur as line numbers rather than distinctive conflicting values.",
    "notes": "PRE_EXISTING. The new fixture uses distinctive values and carries issue 449 acceptance.",
    "severity": "LOW",
    "sources": [
      "repo:crates/parley-vous-core/tests/read_bundles.rs#L1142-L1167@364e24035b908bdc21cda093b7b1558bbe3cac06",
      "https://github.com/flyingrobots/parley-vous/pull/261#discussion_r4778087980"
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
      "SOURCE",
      "EXECUTED"
    ],
    "id": "C-1",
    "proposition": "At 364e2403, copies.disagree names the copy that supplied the standing value."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "id": "C-2",
    "proposition": "The folded record keeps the first copy's line."
  },
  {
    "assessment": "REFUTED",
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "id": "C-3",
    "notes": "Sole projections emit copies.projected_disagree, which names neither standing copy nor conflicting values. field_at is written on that path and is not read by that diagnostic.",
    "proposition": "The projection fold path has the same copies.disagree standing-copy defect."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "id": "C-4",
    "proposition": "The acceptance fixture verifies both conflicting values and their actual provenance."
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
  "F-2"
]
```

## Probe triage

```json
[
  {
    "disposition": "PROMOTE",
    "id": "P-1",
    "originating": "M-A-1",
    "rationale": "The committed regression already expresses the acceptance contract and failed on the red commit and on mutant standing-uses-record-line."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-2",
    "originating": "M-A-2",
    "rationale": "Historical RED of the unfixed fold."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-3",
    "originating": "M-A-3",
    "rationale": "Mutation calibration of the committed regression."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-4",
    "originating": "M-A-7",
    "rationale": "Shows the projection path uses a different diagnostic contract."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "The changed fold is a single pass over copies.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No saved receipt or readiness token is reused as a later positive.",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "M-A-1",
      "M-A-4",
      "M-A-5",
      "M-A-6",
      "M-A-7"
    ],
    "outcome": "NOT_REPRODUCED as a remaining defect of the sealed head.",
    "property": "The standing copy named by copies.disagree is the copy that supplied the retained field; the record keeps the first copy's line.",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "reason": "No recovery command is generated by this change.",
    "row": "CLI and recovery commands",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "cargo fmt --all --check",
      "cargo clippy -p parley-vous-core --all-targets --all-features --locked -- -D warnings"
    ],
    "outcome": "both exit 0",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"READY is valid only for the recorded artifacts, environment, and examined scope. Coverage limits: Wasm boundary suites were not rerun locally; coreSha256 was not independently hashed; CodeRabbit and Codex did not complete a review of this head; the fresh blind code pass was not performed. Follow-ups F-1 and F-2 do not withhold READY. Open findings: F-1 LOW FOLLOW_UP, F-2 LOW FOLLOW_UP."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
