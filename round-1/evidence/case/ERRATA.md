<!-- case-input-sha256: a4ccd02e4f6b668fe972e33d18b76cbddf91056b77b3bb12c43101a7fe0f970b -->

# Errata

## Recorded corrections

```json
[
  {
    "affected_decisions": "The contaminated FAILED result is not diagnostic of the skip-0 patch and is not a product finding.",
    "correction": "That FAILED result is a contaminated probe: it reused scratch/mutant-target after the swallow-port-error mutant. Clean re-runs on fresh target directories passed.",
    "evidence": "evidence/moriarty/mutants/pending-read-refuse-first-read/fair/stderr.txt versus evidence/moriarty/rerun-continuation/pending-read-refuse-first-read/stdout.txt",
    "id": "E-1",
    "original_assertion": "The first skip-0 mutant trial FAILED with unwrap_err on an empty Ok(FileRead).",
    "reason": "Shared CARGO_TARGET_DIR across different fair-copy trees can reuse a mutant library.",
    "timestamp": "2026-12-19T09:45:00Z"
  },
  {
    "affected_decisions": "NONE for the merge decision; the calibration still detects a reader that swallows the port error.",
    "correction": "The test failed at unwrap_err on Ok(FileRead) with an Unterminated defect. The helper string did not appear. The mutant is still KILLED because the mutated reader returned success instead of refusing.",
    "evidence": "evidence/moriarty/rerun-continuation/pending-read-swallow-port-error/stderr.txt",
    "id": "E-2",
    "original_assertion": "Mutant pending-read-swallow-port-error expected_red was the helper text not an unreadable file.",
    "reason": "unwrap_err fires before the helper's panic text.",
    "timestamp": "2026-12-19T09:45:00Z"
  }
]
```
