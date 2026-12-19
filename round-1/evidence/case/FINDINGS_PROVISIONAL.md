<!-- case-input-sha256: b100053a4445d08fb5ed55bf20bf9cd2e8c3f0c3998590b742eb35635658a433 -->

# Provisional findings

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
