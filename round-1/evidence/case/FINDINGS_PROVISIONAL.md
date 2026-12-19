<!-- case-input-sha256: 2dbf870a2a3dd1763cd5bee487a3afd3d5ae72666263c2f9829ef342813fa747 -->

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
    "mechanism": "docs/topics/parley-emit/README.md still says no writer emits parley-vous.receipt.outputs and that the contract is pinned ahead of T10b writer emission, while the core writer at the examined head emits that record.",
    "notes": "Raised as H-F-1 and M-F-1. Origin EXPOSED. Issue 571 named CHANGELOG and writer documentation of slots and complete, which are present. Not REQUIRED_REPAIR.",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-emit/README.md#L236-L238@4e052da48823a0f065128d86e7e18b8da7635638",
      "repo:CHANGELOG.md Unreleased core writer entry@4e052da48823a0f065128d86e7e18b8da7635638",
      "repo:crates/parley-vous-core/src/write/mod.rs#L144-L164@4e052da48823a0f065128d86e7e18b8da7635638"
    ],
    "status": "CONFIRMED"
  }
]
```
