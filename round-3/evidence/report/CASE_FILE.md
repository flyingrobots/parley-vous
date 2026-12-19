<!-- case-input-sha256: 941499ea6a610074dcbc2feb49e256c708beb3cabef54af576a64ad8453fcd05 -->

# Case bs-2026-12-18-pr-658-r1

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue #628 Outcome: versioned draft JSON Schemas with positive and negative validation fixtures exist for parley_runner.started, parley_runner.artifact, and parley_runner.completed.",
    "Schemas live under runner-owned paths, never under protocol schemas/.",
    "Field contracts follow RFC 0002 §5, §7 tool-owned records, and ADR 0012: safely represented request; observed resolution; cwd; project/worktree; Git probes; capture policy; sourced links triggered_by, inherited_env_ancestor, correlated_with; four independent byte counters; retained ranges; gap metadata; loss reasons; relative artifact reference with SHA-256 only when retained; monotonic duration; tagged exit code or signal; interruption observations.",
    "Every schema compiles under strict JSON Schema 2020-12 and pins _schema.id and _schema.version.",
    "Positive fixtures validate for started; artifact dispositions retained, truncated-with-gap, discarded, disabled, unavailable; completed exit 0, exit 3, fatal signal, handled interrupt.",
    "Negative fixtures fail when a launch failure claims a child exit code, when retained_bytes + omitted_bytes omits required loss reasons, or when a retained artifact omits its SHA-256 digest.",
    "Issue test-plan edges: exact 16 MiB capture with zero gap; 16 MiB + 1 byte with 1-byte gap; non-UTF-8 redacted argument representation; omitted Git probes outside a repository.",
    "Issue known failure modes: missing digest on retained artifact; absolute or .. artifact path; child exit code on launch failure; unknown link relation.",
    "git diff schemas/ spec/parley-vous.graphql generated/ is empty; bun test, bun run check, and bun run typecheck pass as stated by the issue.",
    "RFC 0002: launch failure cannot produce a fictional child exit or parley_runner.completed; raw bytes stay out of protocol sidecars; unknown counts stay unknown; sanitized_bytes = retained_bytes + omitted_bytes when fully processed; interrupt distinguished from observed termination.",
    "Protocol spec §4.5 open schemas except _schema; §4.7 named formats only; writer subset constraints claimed by the PR (no pattern, $ref, $defs) if they are part of the delivered contract.",
    "Docs: concise runner reference note; no protocol changelog entry required by the issue."
  ],
  "audience": [
    "PR reviewers and maintainers deciding merge readiness of flyingrobots/parley-vous#658",
    "implementers of the later Phase 0 writer/reader fixtures (#629, #630)",
    "consumers who will later validate parley_runner.* tool records"
  ],
  "authorized_actions": [
    "Inspect the sealed worktree and GitHub PR metadata",
    "Run bounded local tests and probes against the sealed worktree or disposable copies",
    "Write case files only under the assigned write directory",
    "Do not edit the subject worktree, implementation branch, or user checkout",
    "Front office is authorized to file reports and post the Baker Street case on PR #658; investigators are not authorized to post, push, or comment"
  ],
  "authorized_tools": [
    "read files under $TMPDIR/…",
    "git show/diff/log against the sealed worktree",
    "gh read of PR 658 and issue 628 using the login-home prefix",
    "bun test and bun run check/typecheck as bounded probes",
    "python for local case-file processing",
    "no network mutation except front-office filing"
  ],
  "budget": "One standard-tier round. Spend inquiry on schema/fixture/docs contract fidelity and bounded executable probes. Stop when the merge-readiness decision is supported or remaining questions are recorded as unresolved obligations.",
  "capabilities": {
    "bounded_execution": "local bun and git available; no declared sandbox",
    "continuation": "Watson recall resumed agent 23bfd524",
    "fresh_contexts": "Task tool present; Holmes, Watson, and Moriarty ran in fresh Task contexts; Watson recall resumed the original Watson context; checker commissioned as a fresh Task",
    "remote": "gh authenticated as flyingrobots; post-pr authorized for front office",
    "separate_worktrees": "inspection worktree $TMPDIR/… no extra worktree created"
  },
  "case_id": "bs-2026-12-18-pr-658-r1",
  "evidence_locations": [
    "$TMPDIR/…",
    "https://github.com/flyingrobots/parley-vous/pull/658",
    "https://github.com/flyingrobots/parley-vous/issues/628",
    "$TMPDIR/…"
  ],
  "execution": {
    "isolation": "no container sandbox; scratch copies allowed under $TMPDIR/… do not run unbounded project install hooks",
    "limits": "prefer existing bun test suite and small schema probes; record commands, cwd, exit, stdout/stderr",
    "network": "GitHub read allowed; no credential inspection; no push from investigators",
    "subject_read": "$TMPDIR/… at b241259a2dcdb696a19b5408030efa4694fc69d8, read-only",
    "writes": "assigned write_directory only"
  },
  "phase": "issue",
  "plain": false,
  "prior_case": {
    "case_id": "pr-658-r2",
    "reviewed_head": "b241259a2dcdb696a19b5408030efa4694fc69d8"
  },
  "requested_decision": "Decide whether PR #658 at the sealed head may be treated as meeting issue #628 and the recorded runner-schema contracts, and whether it is ready for merge consideration within the examined scope.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/658",
  "reviewer_basis": "FRESH_AGENT",
  "round": 3,
  "round_budget_note": "Default round budget is 2. This examination opened before public Review 2 existed and was planned as series round 2 after Review 1 was found. At issue time the evidence branch and case comment already held Review 2 READY for case pr-658-r2 at the same head. Filing this checked case as round 2 would overwrite a different account, which the filer refuses. The user authorized this review and its posting. Prior cases pr-658-b241259a and pr-658-r2 have no open CRITICAL or HIGH finding. This filing therefore proceeds as series round 3 and records the budget exceedance.",
  "scope": {
    "exclude": [
      "Phase 1 Rust runner crate/CLI implementation (out of issue scope)",
      "changing protocol schemas",
      "mutating feat/628-runner-tool-record-schemas or the user checkout",
      "merge, tag, or release authorization"
    ],
    "include": [
      "PR #658 diff at sealed head versus merge-base",
      "runner/schemas, runner/fixtures, scripts/runner-schemas.test.ts",
      "docs/topics/runner-schemas/README.md and docs/README.md index entry",
      "issue #628 acceptance and test plan",
      "RFC 0002 §§4-7 and ADR 0012 contract boundary",
      "protocol spec §4.5 and §4.7 as they constrain these tool schemas",
      "writer subset and checkRecord as used by the test suite",
      "isolation from the 17 protocol schemas, SDL, and generated/manifest.json"
    ]
  },
  "sealed_basis": {
    "base": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "dirty_or_untracked_reviewed_inputs": "NONE observed in $TMPDIR/… git status --porcelain -uall",
    "github_headRefOid": "b241259a2dcdb696a19b5408030efa4694fc69d8",
    "head": "b241259a2dcdb696a19b5408030efa4694fc69d8",
    "merge_base": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "pr_body_sha256": "ae58c4aef88d05a6099b6a6ba2f0423dabf62bb9091bf325bdf86c769d5d76ec",
    "requested_short_head": "b241259a",
    "retrieval_time": "2026-12-18T23:14-08:00 onward; GitHub metadata retrieved 2026-12-18/19",
    "rfc_0002_sha256": "f2c8d289a64dd359a5a957e3b8ac90fa95c422afc4978bf72b1297f0e75f2503",
    "runtime": {
      "bun": "1.4.5",
      "git": "2.56.1",
      "python_prepare": "3.13.15"
    },
    "tree": "94c85b259184b4bcf025c5fe39bafa2f367aba6d",
    "user_checkout": "user checkout on main; not mutated",
    "worktree_clean": true,
    "worktree_head": "b241259a2dcdb696a19b5408030efa4694fc69d8"
  },
  "separation": {
    "actual": "Holmes, Watson first, and Moriarty ran in fresh Task contexts. Sibling papers were withheld until freeze. Watson recall continued the original Watson context and did not read prior/. Front office read the public prior Review 1 only after initial testimony was frozen. Front office inspected incomplete Moriarty probe outputs before MORIARTY.md existed.",
    "author_overlap": "PR commits authored by flyingrobots; this reviewer did not author the candidate. Filing account is the pull-request author account.",
    "planned": "Initial inquiries in fresh Task contexts with distinct write directories; sibling testimony withheld until freeze"
  },
  "target": {
    "branch": "feat/628-runner-tool-record-schemas",
    "issue": 628,
    "pull_request": 658,
    "repository": "flyingrobots/parley-vous",
    "title": "feat(runner): define versioned JSON Schemas for the three runner tool records (#628)",
    "url": "https://github.com/flyingrobots/parley-vous/pull/658",
    "worktree": "$TMPDIR/…"
  },
  "tier": "standard",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 2
- LOW: 2
- INFORMATIONAL: 2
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
    "decision_relevance": "Named #628 acceptance fixtures hold. RFC 0002 §7 leaves initial field contracts subject to fixture validation. The writer subset cannot express addition. The adverse-consequence rule is not met for REQUIRED_REPAIR: named acceptance is not violated, the concise note links RFC 0002 and marks the contracts draft, and MODERATE schema tightness is not automatic integrity loss. FOLLOW_UP documentation and a later custody oracle remain.",
    "disclosure": "UNDISCLOSED as a schema limit in the runner note; DISCLOSED as draft status in Table 1 and RFC 0002 §7.",
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "impact": "If a later writer emits truncated or arithmetically inconsistent capture metadata, then Phase 0 implementers and later consumers who treat schema validity as RFC 0002 §5 custody would accept a contradictory tool record. No writer ships in this change. Positive fixtures at this head are internally consistent.",
    "intentionality": "UNKNOWN",
    "local_ids": "H-F-1; M-F-1; W-O-5; W-C-4",
    "mechanism": "The draft parley_runner.artifact schema types counters, retained ranges, gap, and artifact.bytes independently. Strict Ajv with spec §4.7 formats and TypeScript checkRecord accept a retained truncated record with omitted_bytes >= 1 and truncated_budget but no gap; a fully processed record whose sanitized_bytes is not retained_bytes plus omitted_bytes; artifact.bytes unequal to retained_bytes; gap.omitted_bytes unequal to counts.omitted_bytes; a retained range with start greater than end; and overlapping ranges. The claimed writer subset cannot express integer addition. Requiring gap when retained truncation is declared is expressible with if/then, but a blanket retained-plus-omitted gap rule may also catch non-truncation omissions.",
    "origin": "INTRODUCED",
    "prevalence": "Latent until a writer exists.",
    "related": [
      "H-F-1",
      "M-F-1",
      "H-C-4",
      "H-C-17",
      "W-O-5"
    ],
    "severity": "MODERATE",
    "sources": [
      "repo:runner/schemas/parley_runner.artifact.schema.json#L85-L277@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "repo:docs/rfc/0002-instrumented-command-runner.md#L122-L134@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "repo:docs/rfc/0002-instrumented-command-runner.md#L204@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "repo:docs/topics/runner-schemas/README.md#L19-L20@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "holmes/evidence/probe-runner-schemas.stdout.json",
      "moriarty/evidence/probes/probe-runner-schemas.stdout.jsonl",
      "evidence/front-office/probe-rfc-relations.stdout.json",
      "evidence/front-office/probe-gap-and-interrupt.stdout.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Not a named #628 negative. Docs already state the distinction. FOLLOW_UP, with a carefully scoped predicate rather than a guessed one.",
    "disclosure": "DISCLOSED as prose in the runner note; not enforced by the schema.",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "impact": "A consumer trusting schema-valid completed records could accept a record that both says the child handled a signal and died by a signal. A blanket handled-implies-exit rule would be wrong, because a child can handle one signal and later die by another.",
    "intentionality": "UNKNOWN",
    "local_ids": "M-F-2; H-C-19 limits",
    "mechanism": "parley_runner.completed accepts interruption.child_handled true together with termination.kind signal. RFC 0002 §4 requires distinguishing a forwarded interrupt from the termination actually observed.",
    "origin": "INTRODUCED",
    "prevalence": "Only contradictory emitters; current fixtures do not include this shape. Positive handled-interrupt fixture pairs handled SIGINT with exit 0.",
    "related": [
      "M-F-2",
      "H-C-19"
    ],
    "severity": "MODERATE",
    "sources": [
      "repo:runner/schemas/parley_runner.completed.schema.json#L80-L113@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "repo:docs/rfc/0002-instrumented-command-runner.md#L112@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "repo:docs/topics/runner-schemas/README.md#L151-L152@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "moriarty/evidence/probes/probe-runner-schemas.stdout.jsonl",
      "evidence/front-office/probe-gap-and-interrupt.stdout.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Issue negatives fail under the Ajv oracle named by the suite. FOLLOW_UP for #629/#630 oracle choice and optional note text. Do not repair the pre-existing check.ts stub in this schema PR.",
    "disclosure": "DISCLOSED in check.ts and fixture flags; not restated in the runner note.",
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "impact": "A later fixture or consumer that substitutes checkRecord for a format-aware validator would accept relative cwd, parent-traversal or absolute artifact paths, and invalid SHA-256 spelling. This PR's maintained suite uses Ajv with real format functions, so named issue negatives still fail.",
    "intentionality": "YES for the suite flags and the documented stub; UNKNOWN whether later tasks will treat checkRecord as a complete oracle.",
    "local_ids": "H-F-2; M-F-3; W-O-6; W-C-5",
    "mechanism": "TypeScript checkRecord stubs Parley-vous formats as always true. Format-only negatives in the runner suite set check_core false. The suite's Ajv path registers real §4.7 checkers and rejects those fixtures.",
    "origin": "EXPOSED",
    "prevalence": "Every format-bearing field on these schemas under the TypeScript checker.",
    "related": [
      "H-F-2",
      "M-F-3",
      "W-O-6"
    ],
    "severity": "LOW",
    "sources": [
      "repo:packages/parley-vous/src/write/check.ts#L33-L35@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "repo:scripts/runner-schemas.test.ts#L330-L345@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "holmes/evidence/probe-runner-schemas.stdout.json",
      "moriarty/evidence/probes/probe-runner-schemas.stdout.jsonl"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Not in the issue's explicit acceptance list. FOLLOW_UP.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "impact": "A started record can carry a non-OID revision string. RFC 0002 does not name a hex format for this tool field. Spec §4.7 has no Git OID format, and the writer subset forbids pattern.",
    "intentionality": "UNKNOWN",
    "local_ids": "H-F-3",
    "mechanism": "started.git.head_oid is length-bounded 40 to 64 characters and is not hex-constrained. A 40-character non-hex string validates.",
    "origin": "INTRODUCED",
    "prevalence": "Any started record that includes git.head_oid.",
    "related": [
      "H-F-3"
    ],
    "severity": "LOW",
    "sources": [
      "repo:runner/schemas/parley_runner.started.schema.json#L198-L202@b241259a2dcdb696a19b5408030efa4694fc69d8",
      "holmes/evidence/probe-runner-schemas-followup.stdout.json",
      "moriarty/evidence/probes/probe-runner-schemas.stdout.jsonl"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "REPORTED"
    ],
    "decision_relevance": "INFORMATIONAL process metadata. Cannot be REQUIRED_REPAIR. Historical RED/GREEN were not replayed by this case.",
    "disclosure": "DISCLOSED in the pull-request body.",
    "disposition": "ACCEPTED",
    "id": "F-5",
    "impact": "A reviewer who stops at the body may treat delivery as unfinished. Comments, CI, and this examination remain available. No product defect.",
    "intentionality": "UNKNOWN",
    "local_ids": "W-O-4; W-C-3; H-C-24",
    "mechanism": "The pull-request body still leaves RED, GREEN, calibration/flake, Footprint, and Baker Street unchecked. Later author comments claim the delivery steps except this review.",
    "origin": "INTRODUCED",
    "prevalence": "Current pull-request body at the sealed head.",
    "related": [
      "W-O-4",
      "H-C-24"
    ],
    "severity": "INFORMATIONAL",
    "sources": [
      "https://github.com/flyingrobots/parley-vous/pull/658",
      "sealed pr_body_sha256 ae58c4aef88d05a6099b6a6ba2f0423dabf62bb9091bf325bdf86c769d5d76ec"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "REPORTED"
    ],
    "decision_relevance": "Withdrawn as a product finding. The local coverage limit remains visible. The issue bun test criterion is supported by reopened CI at the sealed head.",
    "disclosure": "Local failure recorded in testimony. CI success is public on the pull request.",
    "disposition": "ACCEPTED",
    "id": "F-6",
    "impact": "No product defect established. Local full-suite failure is a setup/coverage limit, not a #628 RED.",
    "intentionality": "N/A",
    "local_ids": "H-F-4; H-C-11; M-A-5; M-C-9",
    "mechanism": "Local repository-wide bun test failed because the bundled Wasm module was absent or did not match identity.json. GitHub checks at this head ran bun test after staging the verified core: 2112 pass, 11 skip, 0 fail, including the runner-schema suite.",
    "origin": "UNKNOWN",
    "prevalence": "This review worktree lacked the bundled Wasm module.",
    "related": [
      "H-F-4",
      "H-C-11",
      "M-A-5"
    ],
    "severity": "INFORMATIONAL",
    "sources": [
      "holmes/evidence/bun-test-full.stderr.txt",
      "holmes/evidence/bun-test-full-rustup-path.stderr.txt",
      "moriarty/evidence/gates/bun-test.stderr.txt",
      "evidence/front-office/ci-checks-excerpt.txt",
      "evidence/front-office/ci-run.json"
    ],
    "status": "WITHDRAWN"
  }
]
```

## Rulings

```json
[
  {
    "basis": "EXECUTED probes; SOURCE of issue #628, RFC 0002 §§5 and 7, schemas, and the runner note; records adverse-consequence rule.",
    "id": "RUL-1",
    "ruling": "FOLLOW_UP. The schema hole is CONFIRMED. Watson recall proposed REQUIRED_REPAIR for a blanket gap-presence rule and a required runner-note rewrite. Those repairs are not required for this scoped decision. Named #628 acceptance fixtures hold. RFC 0002 §7 leaves initial field contracts subject to fixture validation. Table 1 marks the contracts draft. The runner note describes current schema rules accurately and links RFC 0002. A retained-plus-omitted gap requirement may over-reach non-truncation omissions, and contains is outside the writer subset. Arithmetic equalities cannot be honest JSON Schema constraints here. The adverse-consequence rule is not met.",
    "subject": "F-1 disposition"
  },
  {
    "basis": "EXECUTED probes; SOURCE of completed schema and RFC 0002 §4.",
    "id": "RUL-2",
    "ruling": "FOLLOW_UP. The contradictory handled-and-signal-death shape is CONFIRMED accepted. It is not a named acceptance negative. Docs already state the distinction. A blanket handled-implies-exit repair is rejected.",
    "subject": "F-2 disposition"
  },
  {
    "basis": "CI excerpt; Holmes and Moriarty local logs; front-office suite rerun.",
    "id": "RUL-3",
    "ruling": "SUPPORTED as REPORTED CI at the sealed head, with a visible local coverage limit. Local full bun test is not a green witness. Scoped runner suite, bun run check, and bun run typecheck were EXECUTED green. F-6 is WITHDRAWN as a product finding.",
    "subject": "Issue bun test gate"
  },
  {
    "basis": "Records decision rules; findings; reopened CI; named fixture suite; front-office GitHub recheck after the first decision check; issue-time recheck of public Reviews 1 and 2 and unchanged head.",
    "id": "RUL-4",
    "ruling": "READY for head b241259a2dcdb696a19b5408030efa4694fc69d8 within examined scope. No open CRITICAL or HIGH finding. No REQUIRED_REPAIR. No unresolved decision-critical question. Follow-ups F-1 through F-4 remain. At issue time GitHub reports PR #658 MERGED at 2026-12-19T07:30:06Z, merge commit 99e487a4dffcf09b131b2913b1f80733475bde09, head still b241259a2dcdb696a19b5408030efa4694fc69d8, reviewDecision empty. CodeRabbit's earlier review on a4de3672 is DISMISSED. Public Reviews 1 and 2 were also READY at this head. This examination is filed as series round 3 because Review 2 already occupied round 2. This examination does not merge, dismiss reviews, or authorize publication. The product examination remains of the sealed head.",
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
  "F-2",
  "F-3",
  "F-4"
]
```

## Probe triage

```json
[
  {
    "contract": "Issue #628 named fixtures, compile/pin, isolation, doc examples",
    "disposition": "PROMOTE",
    "id": "P-1",
    "origin": "H-A-1; M-A-2; front-office suite rerun; W-P-1",
    "rationale": "Already the maintained suite. 11 pass observed independently.",
    "validation": "EXECUTED suite pass; does not cover F-1/F-2 holes"
  },
  {
    "contract": "RFC 0002 §5 store the gap on truncation",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-2",
    "origin": "M-A-6 atk-truncated-without-gap; front-office truncated-without-gap; W-P-7",
    "rationale": "Confirmed hole. Minimal negative: retained + omitted + truncated_budget + no gap. Oracle is RFC gap storage, not current schema text.",
    "validation": "PROPOSED; probe EXECUTED; maintained fixture not in tree"
  },
  {
    "contract": "Exact 16 MiB capture with zero gap",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-3",
    "origin": "M-A-7 exact-16mib-with-spurious-gap; Holmes artifact-exact-16mib-with-gap-present; W-P-8",
    "rationale": "Issue edge requires zero gap at exact 16 MiB. Schema currently allows a gap object when omitted bytes are 0.",
    "validation": "PROPOSED"
  },
  {
    "contract": "RFC 0002 §5 sanitized equality when fully processed",
    "disposition": "RETAIN_IN_SPECIALIZED_SUITE",
    "id": "P-4",
    "origin": "Holmes complete-sanitized-mismatch; Moriarty atk-count-equation-broken; front-office complete-sanitized-mismatch; W-P-9",
    "rationale": "Real contract, not expressible as JSON Schema addition.",
    "validation": "PROPOSED"
  },
  {
    "contract": "artifact.bytes equals retained_bytes",
    "disposition": "RETAIN_IN_SPECIALIZED_SUITE",
    "id": "P-5",
    "origin": "Holmes artifact.bytes mismatch; Moriarty atk-artifact-bytes-mismatch; front-office artifact-bytes-ne-retained; W-P-10",
    "rationale": "Field-to-field equality.",
    "validation": "PROPOSED"
  },
  {
    "contract": "gap.omitted_bytes agrees with counts.omitted_bytes",
    "disposition": "RETAIN_IN_SPECIALIZED_SUITE",
    "id": "P-6",
    "origin": "Holmes gap/count mismatch; Moriarty gap-omitted-bytes-disagrees-with-counts; W-P-11",
    "rationale": "Equality across objects.",
    "validation": "PROPOSED"
  },
  {
    "contract": "Head/tail ranges locate the omitted interval",
    "disposition": "RETAIN_IN_SPECIALIZED_SUITE",
    "id": "P-7",
    "origin": "Holmes range start after end and overlapping ranges; Moriarty atk-range-sum-mismatch; front-office range probes; W-P-12",
    "rationale": "Ordering, non-overlap, and range length are custody rules.",
    "validation": "PROPOSED"
  },
  {
    "contract": "Spec §4.7 formats on runner fields",
    "disposition": "PROMOTE",
    "id": "P-8",
    "origin": "Holmes formatResults; Moriarty M-A-8; W-P-17",
    "rationale": "Issue path/digest negatives already live in the Ajv suite. Do not promote checkRecord success as the format oracle.",
    "validation": "Maintained Ajv negatives EXECUTED"
  },
  {
    "contract": "RFC 0002 §4 distinguish handled interrupt from observed termination",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-9",
    "origin": "Moriarty atk-handled-interrupt-as-signal-death; front-office handled-interrupt-as-signal-death; W-P-24",
    "rationale": "Confirmed contradictory shape. Minimal negative must not ban handled-then-later-signal-death.",
    "validation": "PROPOSED; FOLLOW_UP"
  },
  {
    "contract": "git.head_oid spelling",
    "disposition": "RETAIN_IN_SPECIALIZED_SUITE",
    "id": "P-10",
    "origin": "Holmes follow-up head_oid_40_nonhex; Moriarty atk-nonhex-head-oid; W-P-16",
    "rationale": "LOW, no named format.",
    "validation": "PROPOSED"
  },
  {
    "contract": "Git OID spelling",
    "disposition": "ARCHIVE",
    "id": "P-11",
    "origin": "Holmes H-A-2 started-head-oid-non-hex-40; W-P-15",
    "rationale": "Faulty probe: value shorter than 40. Corrected later.",
    "validation": "N/A"
  },
  {
    "contract": "Unobserved interruption vs drain_truncated",
    "disposition": "ARCHIVE",
    "id": "P-12",
    "origin": "Holmes H-A-2 completed-unobserved-drain-truncated; W-P-20",
    "rationale": "Faulty input still had child_handled true.",
    "validation": "N/A"
  },
  {
    "contract": "drain_truncated when interrupt unobserved",
    "disposition": "ARCHIVE",
    "id": "P-13",
    "origin": "Holmes follow-up unobserved_drain_truncated; Moriarty atk-unobserved-drain-truncated; W-P-21",
    "rationale": "RFC does not clearly make drain truncation interrupt-only. Limit, not a finding.",
    "validation": "N/A"
  },
  {
    "contract": "Launch failure vs child 127",
    "disposition": "ARCHIVE",
    "id": "P-14",
    "origin": "Holmes and Moriarty unlabeled exit 127; W-P-22",
    "rationale": "A real child may exit 127. Named launch-marker negatives already fail.",
    "validation": "N/A"
  },
  {
    "contract": "Raw bytes out of protocol sidecars; §4.5 openness",
    "disposition": "ARCHIVE",
    "id": "P-15",
    "origin": "Holmes and Moriarty open extra fields; W-P-14",
    "rationale": "Extra unnamed fields must validate. Named sidecar/raw_bytes already fail.",
    "validation": "N/A"
  },
  {
    "contract": "Issue bun test pass",
    "disposition": "ARCHIVE",
    "id": "P-16",
    "origin": "H-A-6; H-A-7; M-A-5; W-P-28",
    "rationale": "Local full-suite RED is setup: missing bundled Wasm. Not diagnostic of #628.",
    "validation": "N/A"
  },
  {
    "contract": "Issue bun test / check / typecheck at this head",
    "disposition": "ARCHIVE",
    "id": "P-17",
    "origin": "front-office CI excerpt; W-P-29",
    "rationale": "REPORTED CI success. Source inspection of a transcript is not local execution. Full log withheld for runner home paths.",
    "validation": "N/A"
  },
  {
    "contract": "typecheck gate",
    "disposition": "ARCHIVE",
    "id": "P-18",
    "origin": "Moriarty typecheck setup-fail; W-P-34",
    "rationale": "Faulty setup, corrected.",
    "validation": "N/A"
  },
  {
    "contract": "Unknown counts stay unknown",
    "disposition": "ARCHIVE",
    "id": "P-19",
    "origin": "Moriarty retained-omitted-unknown-with-gap; W-P-26",
    "rationale": "Gap present with omitted_bytes absent validated. RFC unknown-count rule is about not inventing zeroes.",
    "validation": "N/A"
  },
  {
    "contract": "check, typecheck, protocol isolation",
    "disposition": "PROMOTE",
    "id": "P-20",
    "origin": "H-A-4; H-A-5; M-A-1; M-A-4; W-P-2; W-P-3; W-P-4",
    "rationale": "Existing gates held.",
    "validation": "EXECUTED"
  }
]
```

## Coverage matrix

```json
[
  {
    "attempts": [],
    "reason": "Schema, fixture, test, and docs change; no runtime loop.",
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
    "asserted_property": "Named fixtures and repository gates",
    "attempts": [
      "H-A-1",
      "H-A-4",
      "H-A-5",
      "M-A-2",
      "M-A-4"
    ],
    "outcome": "Scoped suite, check, and typecheck green; full bun test supported by REPORTED CI",
    "reason": "Issue gates and dedicated runner suite examined; CI checks job reopened.",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"Executive: Named #628 schemas, isolation, compile/pin, writer subset, and named fixtures hold at b241259a. Draft schemas do not enforce every RFC 0002 §5 identity; that remains FOLLOW_UP. Local full bun test was not a green witness; GitHub checks at this head passed. The pull request later merged at the same head. Valid only for the recorded artifacts, environment, and examined scope.\n\nDisagreement: Watson recall required W-R-1, W-R-2, and W-R-3. Front office holds those as FOLLOW_UP under RUL-1. Proposed follow-up repairs remain PROPOSED: document schema limits and half-open ranges; add gap-presence negatives if a precise truncated_budget predicate is chosen; add a non-schema custody oracle; document checkRecord format limits; optional same-signal handled/death constraint.\n\nMaterial reassurances: protocol catalog diff empty; three 1.0.0 drafts under runner/schemas; suite 11 pass; check and typecheck pass; CI bun test 2112 pass 0 fail.\n\nBatched follow-ups: F-1, F-2, F-3, F-4.\n\nSeries: inquiries commissioned as round 1; filed as round 2 after discovering public Review 1 READY at the same head. Prior findings F-1 and F-6 from that case remain open follow-ups in substance; this round's F-1 consolidates the §5 identity hole, including gap presence. Prior withdrawn drain finding is not reopened: this Moriarty did not raise drain_truncated as a finding.\n\nFirst decision check: FRESH_AGENT recommended revise and recheck because RUL-4 contained stale GitHub-state sentences. Product findings, F-1 FOLLOW_UP, and the empty required-repair set HOLDS. RUL-4 was revised; E-4 records the GitHub-state correction.\n\nWithheld from public evidence: full CI job log containing GitHub runner home paths; scratch tree copies; packets containing the user checkout path.\n\nIssue-time series correction: public Review 2 READY for case pr-658-r2 was already posted at the sealed head. This case is filed as round 3. Default round budget 2 is exceeded because the user authorized this review and posting, and neither prior case has an open CRITICAL or HIGH finding. Prior Review 2 open follow-ups F-8, F-9 and F-10 remain visible on source inspection of the topic README at the sealed head: fixture row fields are undocumented, the verification section names only the runner suite, and the completed example omits correlations. Those documentation items were not registered as findings of this examination. Prior Review 2 F-6 inherit-mode combinations were not re-probed here; this case's F-1 covers inverted retained ranges and F-4 covers non-hex head_oid. This case's F-2, handled interrupt accepted with signal death, was not an open finding of Reviews 1 or 2."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
