<!-- case-input-sha256: 941499ea6a610074dcbc2feb49e256c708beb3cabef54af576a64ad8453fcd05 -->

# Provisional findings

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
