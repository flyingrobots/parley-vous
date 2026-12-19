<!-- case-input-sha256: 24b547f3338babd327a6731d2387731e6d8c055c47d76698318d0e50acdbe5ca -->

# Provisional findings

## Findings

```json
[
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Does not fail the mixed-fixture acceptance. Quarantine paragraph and changelogs state the corrected contract.",
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "mechanism": "The living surface tables still describe UNREPRESENTABLE_WARNING as the warning reported for the runs a load held a line back from, while heldBackRuns still includes depth-held runs and the number warning now names only number-held runs.",
    "origin": "EXPOSED",
    "severity": "LOW",
    "sources": [
      "docs/topics/parley-read/README.md Surface table",
      "packages/parley-vous/README.md surface table"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Changelog and core-digest.md already name the depth warning's runs. Not the issue 466 bar.",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "The TypeScript README depth section says a query warns read.beyond_reader_limit without saying which runs that warning names, after this change narrowed that run list.",
    "origin": "PRE_EXISTING",
    "severity": "LOW",
    "sources": [
      "docs/topics/parley-read/README.md depth section"
    ],
    "status": "CONFIRMED"
  }
]
```
