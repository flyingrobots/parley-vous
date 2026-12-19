<!-- case-input-sha256: 989913bc7638997670c44596254ef752411ceefcd42512cabe005aad756838d5 -->

# Provisional findings

## Findings

```json
[
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "mechanism": "Load::defects rustdoc still says the defects belong to no bundle, while a named unreadable receipt is also placed in its bundle when a readable source names the run.",
    "notes": "Origin PRE_EXISTING for read-stage failures, EXPOSED further here. Issue documentation acceptance is met by core-bundles.md.",
    "severity": "LOW",
    "sources": [
      "repo:crates/parley-vous-core/src/read/load.rs#L62-L63@0c7817a861d8028eb97e5d8529291aa1c13cbd62",
      "repo:docs/topics/parley-read/core-bundles.md#L52@0c7817a861d8028eb97e5d8529291aa1c13cbd62"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "Table 1 of core-bundles.md still lists bundle defects without receipt.unreadable.",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:docs/topics/parley-read/core-bundles.md#L15@0c7817a861d8028eb97e5d8529291aa1c13cbd62"
    ],
    "status": "CONFIRMED"
  }
]
```
