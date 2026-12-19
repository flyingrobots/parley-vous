<!-- case-input-sha256: 908a86d369db9774a3ad059f06e0620cbbb4e639e7255f7725c132422d205371 -->

# Provisional findings

## Findings

```json
[
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Does not fail T10a: generator probes show exclusive cannot name closed state, including the contracts spelling.",
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "impact": "A later producer or reader that treats schema validity as Table 5a validity admits an illegal output entry. Nothing emits the record yet. T10a acceptance allows fixtures where the generator cannot state the rule.",
    "mechanism": "Shipped JSON Schema, TypeScript reader, writer check, and Rust shipped validator accept Table 5a-illegal receipt.outputs records because validation is schema-only and the generated schema cannot state Table 5a conditionals while keeping state closed.",
    "origin": "INTRODUCED",
    "raised_by": "moriarty",
    "severity": "MODERATE",
    "sources": [
      "repo:schemas/parley-vous.receipt.outputs.schema.json@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:packages/parley-vous/src/read/validate.ts#L154-L171@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "evidence/moriarty/probe-validate.out",
      "evidence/moriarty/core-validate.out",
      "evidence/moriarty/generator-exclusive-probe.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Issue 570 required a CHANGELOG record of the draft, which exists. The overstatement is follow-up documentation, not a missing schema-or-fixture acceptance item.",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "impact": "A reader of only those pages can treat schema validation as the Table 5a check. The SDL comment and OG-47 README disclose the generator limit.",
    "mechanism": "CHANGELOG Unreleased and the emit-page draft section state sha256/state exclusivity without saying the shipped schema admits both members together.",
    "origin": "INTRODUCED",
    "raised_by": "watson",
    "severity": "MODERATE",
    "sources": [
      "repo:CHANGELOG.md#L20@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:docs/topics/parley-emit/README.md#L233-L238@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:schemas/parley-vous.receipt.outputs.schema.json@19734a5c2d722cf866c3e7bf06696e1b6c55359c"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Issue 570 did not require those counts. schemas/README.md was updated to 18.",
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "impact": "A consumer counting schemas from those pages looks for the wrong set.",
    "mechanism": "Several public pages still say the packages ship seventeen schemas after this change makes the set eighteen.",
    "origin": "PRE_EXISTING",
    "raised_by": "watson",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-emit/README.md#L20@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:schemas/README.md#L67@19734a5c2d722cf866c3e7bf06696e1b6c55359c"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "T10a evidence is the fixture and the validation run. The dedicated suite ran. The runner currently has only read.lens adapters, and T10a does not own the runner.",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "impact": "A maintainer reading only the corpus runner can conclude OG-47 is unwritten, while the dedicated suite validates the fixtures.",
    "mechanism": "bun run conformance reports OG-47 absent because the runner executes fixture.json files and OG-47 holds records.jsonl.",
    "origin": "INTRODUCED",
    "raised_by": "watson",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/conformance.txt",
      "repo:conformance/og/README.md@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:conformance/og/OG-47/records.jsonl@19734a5c2d722cf866c3e7bf06696e1b6c55359c"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Issue 570 did not require spec prose.",
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "impact": "A spec-only reader does not see the new draft message. schemas/README.md points the row at RFC 0001.",
    "mechanism": "spec/parley-vous-v0.3.md does not mention parley-vous.receipt.outputs.",
    "origin": "INTRODUCED",
    "raised_by": "watson",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:spec/parley-vous-v0.3.md@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:schemas/README.md#L48@19734a5c2d722cf866c3e7bf06696e1b6c55359c"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "T10a is the schema task. Reader interpretation belongs to later work.",
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "impact": "Ranking and view-surface helpers that consult that set will not treat a future receipt.outputs line as a protocol event. Nothing emits the record yet.",
    "mechanism": "TypeScript PROTOCOL_EVENTS omits receipt.outputs. The same set also omits history.transform, which predates this change.",
    "origin": "INTRODUCED",
    "raised_by": "holmes",
    "severity": "LOW",
    "sources": [
      "repo:packages/parley-vous/src/read/rank.ts#L79-L83@19734a5c2d722cf866c3e7bf06696e1b6c55359c"
    ],
    "status": "CONFIRMED"
  }
]
```
