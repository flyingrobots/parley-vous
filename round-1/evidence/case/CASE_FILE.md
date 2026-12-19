<!-- case-input-sha256: b100053a4445d08fb5ed55bf20bf9cd2e8c3f0c3998590b742eb35635658a433 -->

# Case pr-658-b241259a

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue flyingrobots/parley-vous#628 acceptance: every schema compiles under strict JSON Schema 2020-12 and pins _schema.id and _schema.version.",
    "Positive fixtures validate for started; artifact retained, truncated-with-gap, discarded, disabled, unavailable; completed exit 0, exit 3, fatal signal, handled interrupt.",
    "Negative fixtures fail when a launch failure claims a child exit code, when omitted bytes omit required loss reasons, or when a retained artifact omits its SHA-256 digest.",
    "git diff of schemas/, spec/parley-vous.graphql, and generated/ is empty versus the pull request base; bun test, bun run check, and bun run typecheck pass.",
    "ADR 0012 and RFC 0002: runner schemas stay tool-owned, outside the 17 protocol schemas and generated/manifest.json; protocol envelopes remain unchanged.",
    "RFC 0002 section 7 field contracts for parley_runner.started, parley_runner.artifact, and parley_runner.completed, plus RFC 0002 section 5 capture counters, ranges, gaps, loss reasons, and digest-only-when-retained.",
    "Requested decision: whether head b241259a2dcdb696a19b5408030efa4694fc69d8 is READY to merge."
  ],
  "audience": "Merge reviewers, maintainers of flyingrobots/parley-vous, and later runner writer/reader implementers of issue #628.",
  "author_overlap": "Front office did not author pull request 658. Filing account is flyingrobots, the pull-request author account; the reviewer context did not write the change.",
  "authorized_actions": "Review: inspect, run bounded probes, write case files under $TMPDIR/… and if the checked case is complete, post via scripts/file_report.py including evidence branch baker-street/pr-658. Do not edit ~/git/parley-vous, do not commit or push the subject branch, do not merge, do not dismiss reviews, and do not change the pull request except posting the completed case.",
  "authorized_tools": "Read files; git show/diff/log/status in $TMPDIR/… bun test/check/typecheck in the worktree; python3.13; Ajv and checkRecord as used by the repository tests; gh with login home for read and authorized posting.",
  "budget": "Standard schema and contract review of pull request 658. Reserve time for synthesis and decision check. Stop when the merge decision is supported or a required phase cannot complete.",
  "capabilities": {
    "bounded_execution": "Local bun, git, and python available. No sandbox beyond ordinary process isolation.",
    "fresh_contexts": "Task subagents are available; nested spawn from this reviewer may or may not succeed and will be recorded.",
    "remote_operations": "gh authenticated as flyingrobots with repo scope. Evidence branch baker-street/pr-658 was absent at open.",
    "same_agent_continuation": "Supported in this session.",
    "separate_worktrees": "Subject worktree $TMPDIR/… is present at the sealed head. Main checkout ~/git/parley-vous must not be edited."
  },
  "case_id": "pr-658-b241259a",
  "decision_check": "FRESH_AGENT checker recommended issue as drafted. No FAILS. No UNRESOLVED.",
  "dirty_untracked": "NONE: worktree $TMPDIR/… was clean at seal and at draft.",
  "evidence_locations": [
    "$TMPDIR/…",
    "https://github.com/flyingrobots/parley-vous/pull/658",
    "https://github.com/flyingrobots/parley-vous/issues/628",
    "$TMPDIR/…"
  ],
  "exclusions": "Phase 1 runner implementation, protocol schema changes, merge authorization, and dismissal of existing GitHub reviews.",
  "execution": {
    "credentials": "Do not inspect credential files. gh uses the login home.",
    "isolation": "Scratch under $TMPDIR/… Worktrees share Git metadata and are not sandboxes.",
    "limits": "Bound probes to schema validation and repository checks. Do not run untrusted install hooks.",
    "network": "gh and GitHub as needed for identity and posting; probes run locally without network.",
    "read_mounts": "$TMPDIR/… read-only for review; $TMPDIR/… writable.",
    "write_locations": "$TMPDIR/… only."
  },
  "phase": "issued",
  "plain": true,
  "prior_case": "NONE",
  "requested_decision": "Whether GitHub pull request flyingrobots/parley-vous#658 at head b241259a2dcdb696a19b5408030efa4694fc69d8 is READY to merge.",
  "review_series": "github:flyingrobots/parley-vous/pull/658",
  "reviewer_basis": "FRESH_AGENT",
  "reviewer_basis_front_office": "Front office synthesis; decision check not yet performed.",
  "round": 1,
  "scope": "The 12-file diff of feat/628-runner-tool-record-schemas against base 5fb0610292e3b1df5b6cf64ea7dcb258432e4891: runner schemas, fixtures, scripts/runner-schemas.test.ts, docs/topics/runner-schemas/README.md, and docs/README.md. Contracts: issue #628, ADR 0012, RFC 0002 sections 3-7, spec v0.3 sections 1.3, 4.5, 4.6, 4.7. Exclusions: Phase 1 runner implementation, protocol schema changes, merge authorization.",
  "sealed_basis": {
    "base": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "branch": "feat/628-runner-tool-record-schemas",
    "dirty_untracked": "NONE: worktree status was clean at seal.",
    "head": "b241259a2dcdb696a19b5408030efa4694fc69d8",
    "merge_base": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "repository": "flyingrobots/parley-vous",
    "review_basis": "FULL",
    "worktree": "$TMPDIR/…"
  },
  "separation": "Front office is a fresh-context Baker Street reviewer who did not author the change. Initial inquiries will use fresh Task contexts if they succeed; otherwise labeled sequential passes with Watson first. Sibling testimony is withheld until its designated phase.",
  "separation_actual": "Holmes, Watson first, and Moriarty ran in fresh Task contexts with sibling evidence withheld. Watson recall continued the original Watson context. Front office did not author the change.",
  "target": "https://github.com/flyingrobots/parley-vous/pull/658 at b241259a2dcdb696a19b5408030efa4694fc69d8",
  "tier": "standard",
  "timestamp": "2026-12-19T07:11:19Z",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 2
- LOW: 1
- INFORMATIONAL: 3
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
    "decision_relevance": "Does not violate the named flyingrobots/parley-vous#628 acceptance fixtures, ADR 0012 isolation, or a documented claim that the draft schemas enforce section 5 sums. RFC 0002 section 7 leaves initial field contracts subject to fixture validation. Writer subset cannot express integer addition. FOLLOW_UP, not REQUIRED_REPAIR.",
    "disclosure": "UNDISCLOSED as a schema limit; DISCLOSED as draft status in README Table 1 and RFC 0002 section 7.",
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "impact": "If a later writer emits inconsistent counters, then a reader that treated schema validity as full RFC 0002 section 5 accounting would misread retained size, omitted span, or digest scope. No writer ships in this change.",
    "intentionality": "UNKNOWN",
    "local_ids": "H-F-1; M-F-1; M-F-2; M-F-3; M-F-4",
    "mechanism": "The draft parley_runner.artifact schema and TypeScript checkRecord accept retained records whose artifact.bytes differs from counts.retained_bytes, whose gap.omitted_bytes differs from counts.omitted_bytes, whose retained-range spans do not sum to retained_bytes, and whose sanitized_bytes does not equal retained_bytes plus omitted_bytes.",
    "origin": "INTRODUCED",
    "prevalence": "Latent until a writer exists. Positive fixtures at this head are internally consistent.",
    "related": [
      "H-F-1",
      "M-F-1",
      "M-F-2",
      "M-F-3",
      "M-F-4",
      "H-C-9"
    ],
    "severity": "MODERATE",
    "sources": [
      "repo:runner/schemas/parley_runner.artifact.schema.json@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "repo:docs/rfc/0002-instrumented-command-runner.md#L134@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "evidence/holmes/probe-counter-arithmetic.txt",
      "evidence/holmes/probe-artifact-bytes-mismatch.txt",
      "evidence/moriarty/adversarial_probe_results.json",
      "evidence/moriarty/sanitized_sum_zero_omission.stdout.txt",
      "evidence/moriarty/checkrecord_violations.stdout.txt",
      "evidence/front/contract-probes.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Withdrawn finding; no active obligation.",
    "disclosure": "N/A",
    "disposition": "ACCEPTED",
    "id": "F-2",
    "impact": "No product defect established. The Moriarty oracle treated drain truncation as a post-interrupt effect. RFC 0002 section 4 requires bounding post-exit pipe drain, including when a descendant holds a descriptor.",
    "intentionality": "N/A",
    "local_ids": "M-F-5",
    "mechanism": "Moriarty treated observed:false with drain_truncated:true as a completed-record contract violation. RFC 0002 section 4 bounds post-exit pipe drain independently of an observed interrupt.",
    "origin": "INTRODUCED",
    "prevalence": "N/A after withdrawal",
    "related": [
      "M-F-5",
      "M-C-8"
    ],
    "severity": "MODERATE",
    "sources": [
      "repo:docs/rfc/0002-instrumented-command-runner.md#L112@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "repo:runner/schemas/parley_runner.completed.schema.json#L80-L112@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "evidence/moriarty/adversarial_probe_results.json",
      "evidence/front/contract-probes.json"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "INFORMATIONAL; cannot be REQUIRED_REPAIR. Accepted for this decision because flyingrobots/parley-vous#628 validation is the strict Ajv suite with real formats.",
    "disclosure": "DISCLOSED in the test module behaviour; check.ts comments state the stub.",
    "disposition": "ACCEPTED",
    "id": "F-3",
    "impact": "No identified adverse consequence for this schema task. The maintained suite uses real format checkers. A later writer that used only checkRecord would not enforce those formats; that is pre-existing writer-package behaviour and later Phase 0 work.",
    "intentionality": "YES",
    "local_ids": "M-F-6; W-C-3",
    "mechanism": "Format-only negative fixtures set check_core false because TypeScript checkRecord stubs Parley-vous formats as always true. Strict Ajv in the runner suite applies real section 4.7 format checkers.",
    "origin": "EXPOSED",
    "prevalence": "Present for format-only negatives at this head.",
    "related": [
      "M-F-6",
      "W-C-3"
    ],
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:scripts/runner-schemas.test.ts#L109-L120@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "repo:packages/parley-vous/src/write/check.ts#L33-L35@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "repo:runner/fixtures/started.negative.jsonl@b241259a2dcdb696a19b5408030efa4694fc69d8"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "INFORMATIONAL. Accepted because the requested decision is the Phase 0 schema and fixture delivery, not runner persistence.",
    "disclosure": "The README does not claim to specify placement.",
    "disposition": "ACCEPTED",
    "id": "F-4",
    "impact": "No identified adverse consequence for this schema change. Placement is owned by RFC 0002 section 6. Phase 1 implementation is out of scope.",
    "intentionality": "UNKNOWN",
    "local_ids": "W-F-1",
    "mechanism": "docs/topics/runner-schemas/README.md documents record shapes and does not state filesystem placement or how seq is allocated relative to protocol receipt lines.",
    "origin": "INTRODUCED",
    "prevalence": "The omission is present in the topic README.",
    "related": [
      "W-F-1",
      "W-C-2"
    ],
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:docs/topics/runner-schemas/README.md@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "repo:docs/rfc/0002-instrumented-command-runner.md#L150-L154@b241259a2dcdb696a19b5408030efa4694fc69d8"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "REPORTED"
    ],
    "decision_relevance": "Process metadata. Does not change schema acceptance. This examination is the Baker Street review named by the remaining box.",
    "disclosure": "DISCLOSED in the pull-request body.",
    "disposition": "ACCEPTED",
    "id": "F-5",
    "impact": "No identified product defect. Merge reviewers can see the unchecked boxes and the later comments.",
    "intentionality": "UNKNOWN",
    "local_ids": "W-F-3; H-C-10",
    "mechanism": "The pull-request delivery checklist still leaves RED, GREEN, flake, footprint, and Baker Street boxes unchecked, while author comments and the footprint comment record later observations.",
    "origin": "INTRODUCED",
    "prevalence": "Current pull-request body at the sealed head.",
    "related": [
      "W-F-3",
      "H-C-10"
    ],
    "severity": "INFORMATIONAL",
    "sources": [
      "https://github.com/flyingrobots/parley-vous/pull/658",
      "evidence/front/identity.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "Does not violate named flyingrobots/parley-vous#628 acceptance. FOLLOW_UP for Phase 0 compatibility work.",
    "disclosure": "UNDISCLOSED as schema limits.",
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "impact": "If a later writer emitted those combinations, schema validation would accept them. Spec section 4.7 has no hex format, so head_oid cannot use pattern. Inherit-mode coupling is RFC 0002 section 3 runtime behaviour; Phase 1 is out of scope. FO-P-2 omitted-without-gap is not included because that oracle is disputed.",
    "intentionality": "UNKNOWN",
    "local_ids": "FO-P-3; FO-P-5; FO-P-8; FO-P-9",
    "mechanism": "The draft schemas accept several RFC-adjacent combinations that the named acceptance fixtures do not require the schema to reject: retained range start greater than end, inherit mode with capture enabled, a retained artifact under inherit, and a 40-character non-hex git.head_oid.",
    "origin": "INTRODUCED",
    "prevalence": "Latent; no writer ships here. Positive fixtures use consistent combinations.",
    "related": [
      "FO-P-3",
      "FO-P-5",
      "FO-P-8",
      "FO-P-9"
    ],
    "severity": "LOW",
    "sources": [
      "evidence/front/contract-probes.json",
      "repo:runner/schemas/parley_runner.started.schema.json#L198-L202@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "repo:docs/rfc/0002-instrumented-command-runner.md#L80@b241259a2dcdb696a19b5408030efa4694fc69d8"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "basis": "EXECUTED probes; SOURCE of issue acceptance, RFC, schemas, and README.",
    "id": "RUL-1",
    "ruling": "FOLLOW_UP. CONFIRMED MODERATE gap between RFC 0002 section 5 prose identities and draft JSON Schema. Not REQUIRED_REPAIR: named acceptance does not require schema rejection of those identities; docs do not claim enforcement; RFC 0002 section 7 defers field contracts to fixture validation; writer subset cannot express addition.",
    "subject": "F-1 disposition"
  },
  {
    "basis": "RFC 0002 section 4 text; FO-P-7; completed schema unobserved branch.",
    "id": "RUL-2",
    "ruling": "WITHDRAWN. Drain truncation is not established as an interrupt-only field.",
    "subject": "F-2"
  },
  {
    "basis": "REPORTED gh pr checks; EXECUTED local scoped gates; EXECUTED local full bun test failure logs.",
    "id": "RUL-3",
    "ruling": "GitHub checks job at the sealed head is REPORTED successful and includes bun test after staging the verified core. Local full bun test is not a green witness because the worktree lacks the bundled Wasm module. Scoped runner suite, bun run check, and bun run typecheck were EXECUTED green. Coverage limit remains visible. This does not withhold READY for the schema change.",
    "subject": "Acceptance gate bun test"
  },
  {
    "basis": "Records decision rules; GitHub review list.",
    "id": "RUL-4",
    "ruling": "READY for head b241259a2dcdb696a19b5408030efa4694fc69d8 within examined scope. No open CRITICAL or HIGH finding. No REQUIRED_REPAIR. GitHub still shows CHANGES_REQUESTED from CodeRabbit on earlier commit a4de3672; this review does not dismiss that review. Merge remains the code owner's act.",
    "subject": "Proposed decision"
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
  "F-6"
]
```

## Probe triage

```json
[
  {
    "contract": "artifact.bytes equals retained_bytes",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-1",
    "origin": "M-A-1 arith-artifact-bytes-mismatch; H-A-5; FO-P-1",
    "rationale": "Valid oracle; schema cannot express the equality. Promotion remains PROPOSED pending mutation calibration.",
    "validation": "PROPOSED"
  },
  {
    "contract": "gap.omitted_bytes agrees with counts.omitted_bytes for a truncation gap",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-2",
    "origin": "M-A-1 arith-gap-count-mismatch",
    "rationale": "Valid oracle for the constructed mismatch. Promotion PROPOSED.",
    "validation": "PROPOSED"
  },
  {
    "contract": "retained range spans sum to retained_bytes",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-3",
    "origin": "M-A-1 arith-ranges-sum-not-retained",
    "rationale": "Valid oracle. Promotion PROPOSED.",
    "validation": "PROPOSED"
  },
  {
    "contract": "sanitized_bytes equals retained_bytes plus omitted_bytes on a fully processed stream",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-4",
    "origin": "M-A-3; H-A-5",
    "rationale": "Valid oracle with omitted_bytes 0. Promotion PROPOSED.",
    "validation": "PROPOSED"
  },
  {
    "contract": "section 5 sum identity",
    "disposition": "ARCHIVE",
    "id": "P-5",
    "origin": "M-A-1 arith-sanitized-not-sum",
    "rationale": "Faulty oracle: rejection was missing loss_reasons.",
    "validation": "N/A"
  },
  {
    "contract": "drain_truncated only after observed interrupt",
    "disposition": "ARCHIVE",
    "id": "P-6",
    "origin": "M-A-1 completed-interrupt-unobserved-drain-truncated",
    "rationale": "Faulty oracle relative to RFC 0002 section 4 post-exit drain.",
    "validation": "N/A"
  },
  {
    "contract": "retained omitted_bytes requires a gap",
    "disposition": "ARCHIVE",
    "id": "P-7",
    "origin": "FO-P-2",
    "rationale": "Oracle may be too strong if omission is not truncation.",
    "validation": "N/A"
  },
  {
    "contract": "retained range start <= end",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-8",
    "origin": "FO-P-3",
    "rationale": "Clear interval defect if later schema tightening is chosen. Promotion PROPOSED.",
    "validation": "PROPOSED"
  },
  {
    "contract": "inherit mode records capture as disabled",
    "disposition": "RETAIN_IN_SPECIALIZED_SUITE",
    "id": "P-9",
    "origin": "FO-P-8; FO-P-9",
    "rationale": "Runtime mode coupling belongs with Phase 0 compatibility and Phase 1 runner tests.",
    "validation": "PROPOSED"
  },
  {
    "contract": "git.head_oid shape",
    "disposition": "RETAIN_IN_SPECIALIZED_SUITE",
    "id": "P-10",
    "origin": "FO-P-5",
    "rationale": "No spec section 4.7 hex format; writer subset forbids pattern.",
    "validation": "PROPOSED"
  },
  {
    "contract": "setup",
    "disposition": "ARCHIVE",
    "id": "P-11",
    "origin": "scratch/moriarty/adversarial_probe.mjs",
    "rationale": "Failed import; superseded by adversarial_probe.ts.",
    "validation": "N/A"
  },
  {
    "contract": "full bun test",
    "disposition": "ARCHIVE",
    "id": "P-12",
    "origin": "H-A-4; M-A-8; front bun-test",
    "rationale": "Environment-blocked local witness; not a product regression probe.",
    "validation": "N/A"
  },
  {
    "contract": "held edges and controls",
    "disposition": "ARCHIVE",
    "id": "P-13",
    "origin": "FO-P-4; FO-P-6; FO-P-10; FO-P-11; FO-P-12; digest-sha-on-discarded",
    "rationale": "Matched expectation; investigative evidence only.",
    "validation": "N/A"
  },
  {
    "contract": "flyingrobots/parley-vous#628 fixture and subset suite",
    "disposition": "PROMOTE",
    "id": "P-14",
    "origin": "scripts/runner-schemas.test.ts",
    "rationale": "Already the maintained suite; EXECUTED 11 pass at the sealed head.",
    "validation": "VALIDATED"
  }
]
```

## Coverage matrix

```json
[
  {
    "attempts": [],
    "reason": "Schema and fixture delivery; no runtime loop.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [],
    "reason": "No persistence or refusal lifecycle in the diff.",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [],
    "reason": "No switch or readiness state machine in the diff.",
    "row": "Identity, switch, or readiness decisions",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [],
    "reason": "No CLI wiring in the diff.",
    "row": "CLI and recovery commands",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "H-A-1",
      "H-A-2",
      "H-A-3",
      "M-A-2",
      "M-A-6"
    ],
    "reason": "Scoped runner suite, bun run check, and bun run typecheck EXECUTED; GitHub checks REPORTED. Local full bun test BLOCKED as a witness.",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
{
  "body_sha256": "ae58c4aef88d05a6099b6a6ba2f0423dabf62bb9091bf325bdf86c769d5d76ec",
  "claims": [
    {
      "assessment": "SUPPORTED",
      "basis": [
        "SOURCE",
        "EXECUTED"
      ],
      "id": "C-1",
      "proposition": "Protocol catalog paths schemas/, spec/parley-vous.graphql, and generated/ have an empty diff versus base 5fb0610292e3b1df5b6cf64ea7dcb258432e4891."
    },
    {
      "assessment": "SUPPORTED",
      "basis": [
        "SOURCE",
        "EXECUTED"
      ],
      "id": "C-2",
      "proposition": "Each runner schema compiles under strict JSON Schema 2020-12 and pins _schema.id and _schema.version 1.0.0."
    },
    {
      "assessment": "SUPPORTED",
      "basis": [
        "EXECUTED"
      ],
      "id": "C-3",
      "proposition": "Named positive and negative acceptance fixtures behave as flyingrobots/parley-vous#628 requires under the runner suite."
    },
    {
      "assessment": "SUPPORTED",
      "basis": [
        "EXECUTED"
      ],
      "id": "C-4",
      "proposition": "bun run check and bun run typecheck pass at the sealed head."
    },
    {
      "assessment": "SUPPORTED",
      "basis": [
        "REPORTED"
      ],
      "id": "C-5",
      "limit": "Local full bun test failed for missing bundled Wasm. GitHub checks job SUCCESS is REPORTED.",
      "proposition": "Full bun test passes at the sealed head."
    },
    {
      "assessment": "REFUTED",
      "basis": [
        "EXECUTED"
      ],
      "id": "C-6",
      "proposition": "The artifact schema rejects every RFC 0002 section 5 counter identity violation."
    }
  ],
  "coverage_limits": [
    "Local full bun test is not a green EXECUTED witness.",
    "Rust core evaluation of runner schemas was not separately executed; TypeScript checkRecord was exercised on fixtures.",
    "WASM boundary suites and cargo were not re-run locally; GitHub reported SUCCESS.",
    "Phase 1 runner runtime is out of scope.",
    "A fresh blind code pass is not required: this examination is the first review of this head, and investigators did not review a later repair."
  ],
  "decision_check": {
    "fails": [],
    "recheck_after_errata": "Added E-5 through E-8 do not change findings, repairs, or the READY decision. Material conclusions were not revised after the check.",
    "recommendation": "issue as drafted",
    "report": "evidence/checker/DECISION_CHECK.md",
    "reviewer_basis": "FRESH_AGENT",
    "unresolved": []
  },
  "executive": "Head b241259a publishes three draft runner-owned JSON Schemas, fixtures, a strict validation suite, and a topic note, with an empty protocol catalog diff. Named flyingrobots/parley-vous#628 acceptance held under executed scoped tests. Draft schemas do not enforce RFC 0002 section 5 counter arithmetic; that gap is FOLLOW_UP.",
  "github_review_state": "reviewDecision CHANGES_REQUESTED from coderabbitai on a4de36720f487d5a64c8e7122a4bf9e4cce35c4d. Author replied that b241259a addressed those findings. This case does not dismiss that review.",
  "repairs_follow_up": [
    {
      "disposition": "FOLLOW_UP",
      "edit": "Document that section 5 arithmetic is semantic and not JSON-Schema-enforced.",
      "finding_ids": [
        "F-1"
      ],
      "id": "R-1",
      "scope": "FOLLOW_UP",
      "type": "DOC",
      "validation": "PROPOSED"
    },
    {
      "disposition": "FOLLOW_UP",
      "edit": "Add a semantic accounting oracle beside Ajv for positive fixtures and minimized negatives.",
      "finding_ids": [
        "F-1"
      ],
      "id": "R-2",
      "scope": "FOLLOW_UP",
      "type": "TEST",
      "validation": "PROPOSED"
    },
    {
      "disposition": "FOLLOW_UP",
      "edit": "Optional later schema tightening for range order and inherit-mode capture, after oracle review.",
      "finding_ids": [
        "F-6"
      ],
      "id": "R-3",
      "scope": "FOLLOW_UP",
      "type": "CODE",
      "validation": "PROPOSED"
    }
  ]
}
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
