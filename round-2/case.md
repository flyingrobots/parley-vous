<!-- case-input-sha256: 6fb8d88f3dd8b8e85dd3510757758a362554ddd092a62b785cece2bfddb2d439 -->

# Case pr-658-r2

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": "Issue 628 acceptance: schemas compile under strict JSON Schema 2020-12 and pin _schema.id and _schema.version; named positive and negative fixtures validate or fail as specified; git diff of schemas/, spec/parley-vous.graphql, and generated/ is empty; bun test, bun run check, and bun run typecheck pass. ADR 0012: keep the 17 draft protocol schemas unchanged. RFC 0002 sections 5 and 7: field contracts for the three records, including four byte counters, retained ranges, gap metadata, loss reasons, digest only when retained, no fictional child exit on launch failure, and no raw bytes in protocol sidecars. Baker Street READY rules for a schema and contract change.",
  "audience": "Repository maintainers deciding whether PR 658 may merge; later Phase 0 fixture authors and schema consumers of parley_runner records.",
  "author_overlap": "NONE: the front-office reviewer did not author PR 658. The GitHub filing account is the author, which may refuse a formal APPROVE.",
  "authorized_actions": "Inspect the sealed worktree and GitHub records; run bounded local probes in case scratch; write only under $TMPDIR/… if the checked case is complete, post via scripts/file_report.py including evidence branch baker-street/pr-658.",
  "authorized_tools": "Read-only file and git inspection of $TMPDIR/… gh with login home; bun test of the existing suite; python3.13; Baker Street packet, case, and file_report scripts.",
  "budget": "Standard-tier review of this head. Stop when the merge decision is supported or remaining decision-critical questions cannot be answered within bounded probes.",
  "capabilities": "Fresh Task contexts are available. Continuation of the same agent is available. Separate worktrees exist; the subject is already a worktree. Bounded shell execution is available. gh is authenticated as flyingrobots. python3 3.9 cannot run prepare_header (TypeGuard); python3.13 succeeded. .bakerstreetrc is absent at the worktree root, so ordinary and explicit choices apply. Fresh-context operational success is unproven until inquiries return.",
  "case_id": "pr-658-r2",
  "evidence_locations": [
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…"
  ],
  "exclusions": "Do not edit the subject worktree, commit or push the subject branch, merge, or dismiss reviews. Do not read $TMPDIR/… until the front office freezes inquiries. Phase 1 runner implementation is out of scope.",
  "execution": "Bounded probes only. No sandbox beyond process isolation of the local host. Do not run untrusted install hooks. Write probes under the assigned evidence or scratch directory. Network permitted for gh reads and later authorized filing. Do not mutate the subject worktree.",
  "fresh_blind_pass": "Not required: this FULL reassessment used investigators who did not see earlier findings. Recorded as a coverage note.",
  "phase": "draft-case",
  "plain": true,
  "prior_case": {
    "case_id": "pr-658-b241259a",
    "reviewed_head": "b241259a2dcdb696a19b5408030efa4694fc69d8"
  },
  "prior_exposure_front_office": "Initial inquiries were frozen before any prior-case papers were read. After freeze, the front office read $TMPDIR/… papers, the posted round-1 case comment, and later GitHub state: CodeRabbit review 6422022650 dismissed by flyingrobots at 2026-12-19T07:29:52Z, and the pull request merged at 2026-12-19T07:30:06Z as 99e487a4dffcf09b131b2913b1f80733475bde09. Investigators did not see those papers. This round does not adopt the prior verdict.",
  "requested_decision": "whether this head is READY to merge",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/658",
  "round": 2,
  "round_budget_note": "Round 2 is within the default budget of 2. Heads are identical, so the basis is FULL.",
  "scope": "PR 658 schema and contract change for issue 628: draft runner-owned JSON Schemas, fixtures, tests, and runner-schemas documentation. Contracts: ADR 0012, RFC 0002 sections 5 and 7, issue 628 acceptance, repository schema isolation and versioning rules. Verify author claims that b241259a closed three CodeRabbit findings from a4de3672. Out of scope: implementing the Phase 1 runner crate or CLI; changing protocol schemas.",
  "sealed_basis": {
    "adr_0012_rfc_digest_match": true,
    "base": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "branch": "feat/628-runner-tool-record-schemas",
    "dirty_tracked": "NONE: git status --porcelain empty at seal",
    "head": "b241259a2dcdb696a19b5408030efa4694fc69d8",
    "ignored_present_unreviewed": [
      "node_modules",
      "target",
      ".parley",
      ".graft",
      ".parley-vous"
    ],
    "merge_base": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "pr_body_sha256": "ae58c4aef88d05a6099b6a6ba2f0423dabf62bb9091bf325bdf86c769d5d76ec",
    "pr_title": "feat(runner): define versioned JSON Schemas for the three runner tool records (#628)",
    "protocol_paths_unchanged": "git diff 5fb0610292e3b1df5b6cf64ea7dcb258432e4891...b241259a2dcdb696a19b5408030efa4694fc69d8 -- schemas spec/parley-vous.graphql generated produced no names",
    "repository": "https://github.com/flyingrobots/parley-vous",
    "rfc_0002_sha256": "f2c8d289a64dd359a5a957e3b8ac90fa95c422afc4978bf72b1297f0e75f2503",
    "untracked": "NONE: git ls-files --others --exclude-standard empty at seal",
    "worktree": "$TMPDIR/…"
  },
  "separation": "Initial inquiries are commissioned into distinct Task contexts with distinct write directories. The host cannot enforce filesystem blindness; investigators are instructed not to read sibling papers or the prior case. The front office did not author the subject change. Filing account flyingrobots is the PR author.",
  "separation_actual": "Holmes, Watson first, and Moriarty ran in fresh Task contexts. Watson recall continued the original Watson context. Front office did not author the change. Filing account is the pull-request author.",
  "subject_now": "Worktree HEAD remains b241259a2dcdb696a19b5408030efa4694fc69d8 and is clean. GitHub reports the pull request MERGED. The requested decision remains whether that examined head is READY.",
  "target": "GitHub pull request flyingrobots/parley-vous#658 at head b241259a2dcdb696a19b5408030efa4694fc69d8, branch feat/628-runner-tool-record-schemas; local worktree $TMPDIR/…",
  "tier": "standard",
  "timestamp": "2026-12-19T07:32:00Z",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 1
- LOW: 3
- INFORMATIONAL: 8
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
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "Does not violate named issue 628 acceptance, ADR 0012 isolation, or a documented claim that Ajv enforces section 5 sums. Watson W-R-1 proposed REQUIRED_REPAIR documentation. That proposed repair fails the adverse-consequence rule for this decision: no recorded contract requires the extra prose, Table 1 already limits the draft claim, and no writer audience can yet take a wrong operational action from a shipped runner. FOLLOW_UP documentation remains useful.",
    "disclosure": "Draft status DISCLOSED in README Table 1. The arithmetic limit is UNDISCLOSED as an explicit validation-scope statement.",
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "impact": "If a later writer emitted inconsistent counters, a consumer that treated schema validity as full section 5 accounting could accept impossible capture metadata. No writer ships in this change. Named issue 628 acceptance does not require the schema to reject those identities. JSON Schema 2020-12 and the writer subset cannot express integer addition. RFC 0002 section 7 leaves initial field contracts subject to fixture validation. README Table 1 states the contracts remain draft until Phase 0.",
    "intentionality": "UNKNOWN",
    "local_ids": "M-F-1; W-F-1",
    "mechanism": "parley_runner.artifact schema validation accepts retained records whose sanitized_bytes, retained_bytes, omitted_bytes, gap.omitted_bytes, artifact.bytes, or retained_ranges disagree with RFC 0002 section 5 identities and the 20 MiB range example.",
    "notes": "Front office downgrades Watson recall W-F-1 from REQUIRED_REPAIR to FOLLOW_UP.",
    "origin": "INTRODUCED",
    "prevalence": "Latent until a writer exists. Shipped positive fixtures are internally consistent (M-A-5).",
    "severity": "MODERATE",
    "sources": [
      "repo:runner/schemas/parley_runner.artifact.schema.json@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "repo:docs/rfc/0002-instrumented-command-runner.md#L125-L134@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "evidence/front-office/probes/verify-head-rerun.stdout.txt",
      "evidence/moriarty/scratch/probes/counterexamples.stdout.json",
      "evidence/moriarty/scratch/probes/counterexamples-extra.stdout.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Withdrawn. No active obligation. Watson W-R-3 would incorrectly forbid a permitted combination.",
    "disclosure": "N/A",
    "disposition": "ACCEPTED",
    "id": "F-2",
    "impact": "No product defect established. Schema acceptance of drain_truncated true while observed is false is consistent with an independent drain bound.",
    "intentionality": "N/A",
    "local_ids": "M-F-2; W-F-2",
    "mechanism": "Moriarty and Watson treated interruption.observed false with drain_truncated true as a contract violation. RFC 0002 section 4 bounds post-exit pipe drain independently of an observed interrupt.",
    "origin": "INTRODUCED",
    "prevalence": "N/A after withdrawal",
    "severity": "LOW",
    "sources": [
      "repo:docs/rfc/0002-instrumented-command-runner.md#L112@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "repo:runner/schemas/parley_runner.completed.schema.json#L80-L112@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "evidence/front-office/probes/verify-head-rerun.stdout.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "INFORMATIONAL. Accepted.",
    "disclosure": "DISCLOSED in RFC 0002 section 4 and the completed schema launch-failure guards.",
    "disposition": "ACCEPTED",
    "id": "F-3",
    "impact": "No identified adverse consequence for this schema task. RFC 0002 states a numeric code alone cannot distinguish those cases. Named negatives forbid launch-failure fields and launch_failed kinds on completed records.",
    "intentionality": "UNKNOWN",
    "local_ids": "M-F-3; W-F-3",
    "mechanism": "A completed record with termination.kind exit_code and code 127 validates. Schema shape cannot distinguish a child exit of 127 from a launch failure.",
    "origin": "UNKNOWN",
    "prevalence": "Inherent to the completed-record shape.",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:docs/rfc/0002-instrumented-command-runner.md#L100@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "repo:runner/schemas/parley_runner.completed.schema.json@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "evidence/moriarty/scratch/probes/counterexamples.stdout.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "INFORMATIONAL. Accepted.",
    "disclosure": "DISCLOSED in the runner-schemas README and positive fixture started-open-world-extra-field.",
    "disposition": "ACCEPTED",
    "id": "F-4",
    "impact": "No identified adverse consequence. Spec section 4.5 requires open records except _schema. Readers that ignore unknown fields are unaffected.",
    "intentionality": "YES",
    "local_ids": "M-F-4; W-F-4",
    "mechanism": "Open records accept extra properties such as payload_base64. Named sidecar and raw_bytes keys are forbidden.",
    "origin": "INTRODUCED",
    "prevalence": "Present by documented open-world rule.",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:docs/topics/runner-schemas/README.md@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "evidence/moriarty/scratch/probes/counterexamples.stdout.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "INFORMATIONAL. Accepted for this decision.",
    "disclosure": "DISCLOSED in check.ts comments and fixture check_core flags.",
    "disposition": "ACCEPTED",
    "id": "F-5",
    "impact": "No identified adverse consequence for issue 628 validation, which uses strict Ajv with real formats.",
    "intentionality": "YES",
    "local_ids": "front-office SOURCE after freeze; prior case named the same mechanism",
    "mechanism": "Format-only negative fixtures set check_core false because TypeScript checkRecord treats Parley-vous formats as always true. The runner suite Ajv path uses real section 4.7 checkers.",
    "origin": "EXPOSED",
    "prevalence": "Present for format-only negatives at this head.",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:packages/parley-vous/src/write/check.ts#L33-L35@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "repo:scripts/runner-schemas.test.ts#L109-L120@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "repo:runner/fixtures/artifact.negative.jsonl@b241259a2dcdb696a19b5408030efa4694fc69d8"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "Does not violate named issue 628 acceptance. FOLLOW_UP.",
    "disclosure": "UNDISCLOSED as schema limits.",
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "impact": "If a later writer emitted those combinations, schema validation would accept them. Spec section 4.7 has no hex format and the writer subset forbids pattern. Inherit coupling is RFC 0002 runtime behaviour. Phase 1 is out of scope.",
    "intentionality": "UNKNOWN",
    "local_ids": "front-office extra-schema-gaps; prior case F-6 named the same combinations and was rechecked after freeze",
    "mechanism": "The draft schemas accept retained range start greater than end, inherit mode with capture always, a retained artifact under inherit, and a 40-character non-hex git.head_oid.",
    "origin": "INTRODUCED",
    "prevalence": "Latent; no writer ships here. Positive fixtures use consistent combinations.",
    "severity": "LOW",
    "sources": [
      "evidence/front-office/probes/extra-schema-gaps.stdout.txt",
      "repo:runner/schemas/parley_runner.started.schema.json#L198-L202@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "repo:docs/rfc/0002-instrumented-command-runner.md#L80@b241259a2dcdb696a19b5408030efa4694fc69d8"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Process metadata. Does not change schema acceptance.",
    "disclosure": "DISCLOSED as unchecked boxes.",
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "impact": "A maintainer reading only the body may understate delivered verification. Author comments record RED, GREEN, and the b241259a fixes. No product defect.",
    "intentionality": "UNKNOWN",
    "local_ids": "H-F-2; W-F-5",
    "mechanism": "The pull-request delivery checklist still leaves RED, GREEN, calibration, footprint, and Baker Street boxes unchecked.",
    "origin": "INTRODUCED",
    "prevalence": "Present in the sealed PR body.",
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/front-office/pr-body.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Documentation gap for later authors. Not required for named acceptance.",
    "disclosure": "UNDISCLOSED in the topic README.",
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "impact": "Phase 0 fixture authors must copy existing JSONL rows. Named fixtures already exist for this task.",
    "intentionality": "UNKNOWN",
    "local_ids": "W-F-6",
    "mechanism": "docs/topics/runner-schemas/README.md does not document the JSONL fixture row fields name, oracle, record, and optional check_core.",
    "origin": "INTRODUCED",
    "prevalence": "Present in the topic README.",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/runner-schemas/README.md@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "repo:runner/fixtures/artifact.positive.jsonl@b241259a2dcdb696a19b5408030efa4694fc69d8"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "INFORMATIONAL documentation follow-up.",
    "disclosure": "The README states a sufficient local command for the runner suite.",
    "disposition": "FOLLOW_UP",
    "id": "F-9",
    "impact": "No identified product defect. Root bun test includes the runner suite. Maintainers verifying issue acceptance still need the issue text.",
    "intentionality": "UNKNOWN",
    "local_ids": "W-F-7",
    "mechanism": "The topic README verification section names bun test scripts/runner-schemas.test.ts and does not restate issue 628's bun test && bun run check && bun run typecheck.",
    "origin": "INTRODUCED",
    "prevalence": "Present in the topic README.",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:docs/topics/runner-schemas/README.md#L182-L187@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "evidence/front-office/issue-628.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "INFORMATIONAL documentation follow-up.",
    "disclosure": "The field is named in prose and defined in the schema.",
    "disposition": "FOLLOW_UP",
    "id": "F-10",
    "impact": "Consumers can read the schema. No identified adverse consequence.",
    "intentionality": "UNKNOWN",
    "local_ids": "W-F-8",
    "mechanism": "The completed README section mentions correlations and does not give a completed example that includes the field.",
    "origin": "INTRODUCED",
    "prevalence": "Present in the topic README.",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:docs/topics/runner-schemas/README.md#L148-L179@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "repo:runner/schemas/parley_runner.completed.schema.json#L114-L151@b241259a2dcdb696a19b5408030efa4694fc69d8"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "REPORTED"
    ],
    "decision_relevance": "Does not withhold READY. Issue 628 acceptance for full bun test is supported by the packed clone run and GitHub checks.",
    "disclosure": "Recorded as a coverage limit.",
    "disposition": "ACCEPTED",
    "id": "F-11",
    "impact": "The worktree failure is a probe-environment limit, not a product regression at this head. GitHub checks at the same head succeeded. The packed clone run is EXECUTED evidence that full bun test can pass when the core is present.",
    "intentionality": "N/A",
    "local_ids": "H-F-1; W-F-9",
    "mechanism": "Holmes local full bun test on the sealed worktree failed because the packed Wasm core was absent. A later clone with the CI core matching identity.json passed 2112 tests with 0 failures.",
    "origin": "UNKNOWN",
    "prevalence": "Observed on this host without the packed core.",
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/holmes/scratch/probes/worktree_bun_test.log",
      "evidence/front-office/probes/clone-bun-test-packed.stderr.txt",
      "evidence/front-office/pr-checks.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "REPORTED"
    ],
    "decision_relevance": "Does not withhold READY of the examined head. The review instruction not to dismiss was followed.",
    "disclosure": "DISCLOSED on the pull request.",
    "disposition": "ACCEPTED",
    "id": "F-12",
    "impact": "No product defect. The three CodeRabbit findings are closed at b241259a by source and executed probe. Later dismissal and merge are GitHub facts outside this case's authorized actions.",
    "intentionality": "UNKNOWN",
    "local_ids": "W-F-10",
    "mechanism": "At inquiry time CodeRabbit review 6422022650 remained CHANGES_REQUESTED on a4de3672. After freeze, flyingrobots dismissed that review and merged the pull request. This examination did not dismiss the review.",
    "origin": "EXPOSED",
    "prevalence": "One bot review on the earlier commit.",
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/front-office/pr-reviews.json",
      "evidence/front-office/pr-state-after-freeze.json"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "basis": "SOURCE git diff a4de3672..b241259a; EXECUTED verify-head-rerun.stdout.txt; EXECUTED bun test scripts/runner-schemas.test.ts 11 pass.",
    "id": "RUL-1",
    "question": "Are the three CodeRabbit findings from a4de3672 closed at b241259a?",
    "ruling": "Yes. signals_received is forbidden when interruption.observed is false, with negative fixture completed-unobserved-interrupt-with-signals. Manifest isolation checks basename prefix and path substring. The fence loop keeps abridged and illustrative labels, skips abridged before parse, parses illustrative without schema validation, and uses String.prototype.match."
  },
  {
    "basis": "adverse-consequence rule; issue 628 named acceptance; README Table 1; RFC 0002 section 7.",
    "id": "RUL-2",
    "question": "Does Watson W-R-1 required documentation block READY?",
    "ruling": "No. F-1 is FOLLOW_UP."
  },
  {
    "basis": "git rev-parse in $TMPDIR/… gh pr view.",
    "id": "RUL-3",
    "question": "Does the later merge change the examined head?",
    "ruling": "No. The worktree remains at b241259a. The decision is about that head. Merge is a later GitHub fact."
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
  "F-6",
  "F-7",
  "F-8",
  "F-9",
  "F-10"
]
```

## Probe triage

```json
[
  {
    "disposition": "PROMOTE",
    "id": "P-1",
    "intended_contract": "issue 628 schema suite",
    "linked_repairs": [],
    "originating": "H-A-1; M-A-2; front-office runner suite rerun",
    "rationale": "Maintained test scripts/runner-schemas.test.ts already expresses the suite. 11 pass at head.",
    "validation": "VALIDATED EXECUTED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-2",
    "intended_contract": "full bun test on worktree",
    "linked_repairs": [],
    "originating": "H-A-2",
    "rationale": "Weak oracle: packed core missing. Not a product regression.",
    "validation": "ARCHIVED"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-3",
    "intended_contract": "RFC section 5 arithmetic",
    "linked_repairs": [
      "F-1 follow-up"
    ],
    "originating": "M-A-3; M-A-7; verify-head rerun",
    "rationale": "Counterexamples validate today. Promotion waits until a later contract adds arithmetic checks or documents the limit. Not required for this decision.",
    "validation": "PROPOSED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-4",
    "intended_contract": "shipped negatives fail",
    "linked_repairs": [],
    "originating": "M-A-4",
    "rationale": "Redundant with the maintained suite.",
    "validation": "ARCHIVED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-5",
    "intended_contract": "positive artifact RFC geometry",
    "linked_repairs": [],
    "originating": "M-A-5",
    "rationale": "Investigative confirmation that shipped positives match RFC geometry.",
    "validation": "ARCHIVED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-6",
    "intended_contract": "protocol isolation",
    "linked_repairs": [],
    "originating": "M-A-6; seal",
    "rationale": "Empty protocol-path diff.",
    "validation": "ARCHIVED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-7",
    "intended_contract": "issue 628 bun test",
    "linked_repairs": [],
    "originating": "front-office packed clone bun test",
    "rationale": "One-shot gate witness: 2112 pass, 11 skip, 0 fail.",
    "validation": "EXECUTED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-8",
    "intended_contract": "head schema spot check",
    "linked_repairs": [],
    "originating": "verify-head first run",
    "rationale": "Faulty ROOT. Corrected rerun archived separately as investigative evidence.",
    "validation": "ARCHIVED faulty setup"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-9",
    "intended_contract": "additional shape combinations",
    "linked_repairs": [
      "F-6 follow-up"
    ],
    "originating": "extra-schema-gaps",
    "rationale": "Four combinations validate. Optional later negatives. Not required for this decision.",
    "validation": "PROPOSED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-10",
    "intended_contract": "typecheck on archive scratch",
    "linked_repairs": [],
    "originating": "M-A-9",
    "rationale": "Setup failure missing workspace package. Clone typecheck later exited 0.",
    "validation": "ARCHIVED faulty setup"
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "Static schemas, fixtures, and tests only.",
    "row": "Polling / retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No runtime receipt store in this change.",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "_schema pins, writer-subset compile, protocol isolation.",
    "row": "Identity / switch / readiness",
    "status": "EXERCISED"
  },
  {
    "reason": "Phase 1 runner CLI out of scope.",
    "row": "CLI / recovery commands",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "bun test packed clone, bun run check, bun run typecheck, example checker labels.",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"Decision READY for head b241259a2dcdb696a19b5408030efa4694fc69d8 within examined scope. No open CRITICAL or HIGH finding. No REQUIRED_REPAIR.\n\nAcceptance: three schemas compile and pin _schema; named positives and negatives held in the runner suite; protocol paths unchanged; clone bun test 2112 pass 0 fail after staging the CI core whose digest matches identity.json; bun run check and bun run typecheck exited 0; GitHub checks at this head succeeded.\n\nCodeRabbit: all three findings closed at this head.\n\nPrior-case exposure: after inquiries froze, the front office read the earlier case and later GitHub merge and dismissal. This verdict was reached from this round's testimony and rechecked probes, not by adopting the earlier READY.\n\nCoverage limits: Phase 1 runner is out of scope. Schema validation does not close RFC 0002 section 5 arithmetic. Local worktree full bun test without the packed core is not a green witness. Fresh blind pass not required.\n\nValid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.\n"
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
