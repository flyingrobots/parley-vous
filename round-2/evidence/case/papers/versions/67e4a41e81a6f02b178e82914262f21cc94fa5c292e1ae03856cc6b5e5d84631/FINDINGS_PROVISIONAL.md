<!-- case-input-sha256: 67e4a41e81a6f02b178e82914262f21cc94fa5c292e1ae03856cc6b5e5d84631 -->

# Provisional findings

## Findings

```json
[
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Does not fail the mixed-fixture acceptance. The numbers paragraph and changelogs state the corrected contract. Warning payloads on the exercised mixtures were correct.",
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "mechanism": "The living surface tables still describe UNREPRESENTABLE_WARNING as the warning reported for the runs a load held a line back from, while heldBackRuns still includes depth-held runs and the number warning now names only number-held runs.",
    "origin": "EXPOSED",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-read/README.md#L47@44474dc5d40273a83ff104c4f7803124400628a2",
      "repo:packages/parley-vous/README.md#L1617@44474dc5d40273a83ff104c4f7803124400628a2",
      "repo:docs/topics/parley-read/README.md#L303@44474dc5d40273a83ff104c4f7803124400628a2"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Changelog and core-digest.md already name the depth warning's runs. Not the issue 466 mixed-fixture bar.",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "The living depth section says a query warns read.beyond_reader_limit without saying which runs that warning names, after this change narrowed that run list.",
    "origin": "PRE_EXISTING",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-read/README.md#L238@44474dc5d40273a83ff104c4f7803124400628a2",
      "repo:docs/topics/parley-read/core-digest.md#L67@44474dc5d40273a83ff104c4f7803124400628a2"
    ],
    "status": "CONFIRMED"
  }
]
```
