<!-- case-input-sha256: 6dbf73282a648c6dd4317f5809bbad4f8486591abd853ba3502a15e2c78eb7ff -->

# Provisional findings

## Findings

```json
[
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Does not defeat issue 629 acceptance. The writer observations required by the acceptance bullet hold. Issue 629 allows a simulated wrapper.",
    "disclosure": "Partial: simulation is disclosed; harness assignment of outer exit is not named in Table 1.",
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "impact": "An R0-4 reader of Table 1 can treat outer exit 3 as a writer-observed wrapper return. The page opening already says the wrapper is simulated.",
    "intentionality": "UNKNOWN",
    "mechanism": "Living texts and the child-exit-3 assertion present the harness-assigned outer exit as a fixture observation of the outer wrapper.",
    "next_check": "W-R-1 wording, if taken up later.",
    "origin": "INTRODUCED",
    "prevalence": "Present in the living page, changelog, test plan, and one assertion message on this head.",
    "related_claims": [
      "H-C-3",
      "H-C-8",
      "W-F-1",
      "M-F-2"
    ],
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/runner-boundary/README.md#L24-L25@f71a1db779ae6d7027b6e673ee763e71656aed3e",
      "repo:crates/parley-vous-core/tests/wrapper_recorder/harness.rs#L338-L370@f71a1db779ae6d7027b6e673ee763e71656aed3e",
      "repo:crates/parley-vous-core/tests/wrapper_recorder.rs#L82-L87@f71a1db779ae6d7027b6e673ee763e71656aed3e",
      "evidence/moriarty/dump.stdout",
      "evidence/mutants/child-exit-3-outer-exit-set-to-2-manual/stderr.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Acceptance bullets do not name metadata. Current writer output meets the stronger claim. The suite does not fully pin it.",
    "disclosure": "UNDISCLOSED in the test plan, which states the stronger oracle.",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "impact": "A writer that dropped the note field would still pass WR-5b. The dump of this head shows note present and redacted.",
    "intentionality": "UNKNOWN",
    "mechanism": "WR-5b asserts only that runner metadata does not contain the secret, while the test plan requires the metadata field to contain [redacted].",
    "next_check": "W-R-2, if taken up later.",
    "origin": "INTRODUCED",
    "prevalence": "One named test on this head.",
    "related_claims": [
      "H-C-9",
      "M-F-1"
    ],
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/runner-boundary/test-plan.md#L28@f71a1db779ae6d7027b6e673ee763e71656aed3e",
      "repo:crates/parley-vous-core/tests/wrapper_recorder.rs#L200-L227@f71a1db779ae6d7027b6e673ee763e71656aed3e",
      "evidence/moriarty/dump.stdout"
    ],
    "status": "CONFIRMED"
  }
]
```
