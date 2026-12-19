<!-- case-input-sha256: b100053a4445d08fb5ed55bf20bf9cd2e8c3f0c3998590b742eb35635658a433 -->

# Errata

## Recorded corrections

```json
[
  {
    "affected_decisions": "None. Testimony content is otherwise unchanged.",
    "correction": "The examination occurred on 2026-12-18 America/Los_Angeles, which is 2026-12-19 UTC. The year 2025 is a clerical error.",
    "evidence": "evidence/holmes/HOLMES.md; GitHub pull request 658 commit dates 2026-12-19Z.",
    "id": "E-1",
    "original_assertion": "Holmes testimony timestamp 2025-12-18T23:07:00-08:00.",
    "reason": "Frozen testimony date disagrees with the case clock and pull-request timestamps.",
    "timestamp": "2026-12-19T07:11:19Z"
  },
  {
    "affected_decisions": "None.",
    "correction": "The examination occurred on 2026-12-18 America/Los_Angeles. The year 2025 is a clerical error.",
    "evidence": "evidence/moriarty/MORIARTY.md",
    "id": "E-2",
    "original_assertion": "Moriarty testimony timestamp 2025-12-18 America/Los_Angeles.",
    "reason": "Same clerical year error as E-1.",
    "timestamp": "2026-12-19T07:11:19Z"
  },
  {
    "affected_decisions": "Removes a claimed MODERATE interruption defect from the open set.",
    "correction": "RFC 0002 section 4 requires bounding post-exit pipe drain independently of an observed interrupt. observed:false with drain_truncated:true is not established as invalid. F-2 is WITHDRAWN. The Moriarty probe is archived as a faulty oracle.",
    "evidence": "repo:docs/rfc/0002-instrumented-command-runner.md#L112; FO-P-7; Watson recall W-P-6.",
    "id": "E-3",
    "original_assertion": "M-C-8 and M-F-5: unobserved interruptions cannot carry drain_truncated true; schema acceptance is a contract violation.",
    "reason": "Probe oracle over-constrained drain truncation.",
    "timestamp": "2026-12-19T07:11:19Z"
  },
  {
    "affected_decisions": "F-1 still CONFIRMED on the valid probes.",
    "correction": "That probe omitted required loss_reasons while omitted_bytes was 5. Rejection was missing loss_reasons, not the sum identity. Holmes H-A-5 and Moriarty M-A-3 establish the arithmetic hole with valid oracles.",
    "evidence": "evidence/moriarty/adversarial_probe_results.json; evidence/moriarty/sanitized_sum_zero_omission.stdout.txt; evidence/holmes/probe-counter-arithmetic.txt",
    "id": "E-4",
    "original_assertion": "Moriarty probe arith-sanitized-not-sum ALIGNED because the schema rejected a sanitized-sum violation.",
    "reason": "Faulty probe.",
    "timestamp": "2026-12-19T07:11:19Z"
  },
  {
    "affected_decisions": "None.",
    "correction": "Two findings are recorded at MODERATE severity, but F-2 is WITHDRAWN. One MODERATE finding remains open: F-1.",
    "evidence": "case.json findings F-1 CONFIRMED and F-2 WITHDRAWN.",
    "id": "E-5",
    "original_assertion": "CASE_FILE findings reckoning lists MODERATE: 2.",
    "reason": "Counts include withdrawn findings.",
    "timestamp": "2026-12-19T07:18:00Z"
  },
  {
    "affected_decisions": "None.",
    "correction": "Those files record outcomes only. They omit command, working directory, inputs, and oracle. F-1 remains CONFIRMED on Moriarty probes, front-office contract probes, and the checker replay.",
    "evidence": "evidence/holmes/probe-counter-arithmetic.txt; evidence/holmes/probe-artifact-bytes-mismatch.txt; evidence/checker/f1-f6-probe.json",
    "id": "E-6",
    "original_assertion": "H-A-5 cites probe-counter-arithmetic.txt and probe-artifact-bytes-mismatch.txt as EXECUTED evidence.",
    "reason": "Executed probes must identify command and related fields.",
    "timestamp": "2026-12-19T07:18:00Z"
  },
  {
    "affected_decisions": "None.",
    "correction": "That file is absent from the case tree. checkrecord_violations.stdout.txt still reports checkRecord acceptance. The checker independently confirmed checkRecord accepts the F-1 mismatches.",
    "evidence": "evidence/moriarty/checkrecord_on_violations.ts; evidence/checker/f1-f6-probe.json",
    "id": "E-7",
    "original_assertion": "Moriarty checkrecord_on_violations.ts loads violation_records.json.",
    "reason": "A cited execution input is missing.",
    "timestamp": "2026-12-19T07:18:00Z"
  },
  {
    "affected_decisions": "None while the coverage limit remains visible.",
    "correction": "Keep that basis. After the checker reopened CI, C-5 remains SUPPORTED as REPORTED, not as a local EXECUTED full-suite pass.",
    "evidence": "evidence/front/bun-test.txt; evidence/checker/ci-checks-job.log",
    "id": "E-8",
    "original_assertion": "C-5 SUPPORTED on a REPORTED basis, with a local-fail limit.",
    "reason": "No local green full bun test was obtained.",
    "timestamp": "2026-12-19T07:18:00Z"
  }
]
```
