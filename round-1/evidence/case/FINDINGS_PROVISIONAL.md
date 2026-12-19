<!-- case-input-sha256: de2d0c7fcabfe826bffa041a0f1f49f9807cc206946fef68cc19af1cc4e604d0 -->

# Provisional findings

## Findings

```json
[
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Issue 572 test plan edge and acceptance that exclusions are stated. Spec §4.4 makes the committed JSON Schema the reader contract. Safe intermediate state does not waive the test-plan edge.",
    "disclosure": "DISCLOSED to readers of the changelog and SDL comment as a generator limitation; UNDISCLOSED as a missing refusal to readers of the fixture because-text, the suite name, and the living README",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "impact": "A schema consumer or TypeScript reader presented with from beside origin validates the record, although issue 572's test plan calls the pair invalid and the contracts call the members mutually exclusive. The fixture because-text and pull request say a contract check refuses it.",
    "intentionality": "YES",
    "mechanism": "from beside origin is claimed refused by a contract check, but the suite only inspects fixture keys and the shipped schema and TypeScript reader admit the pair",
    "notes": "The generator limitation itself is independently confirmed and is not this finding. OG-47 is the repository precedent for schema-admitted generator-inexpressible rules, and that suite evaluates a semantic oracle. T7a does not.",
    "origin": "INTRODUCED",
    "severity": "HIGH",
    "sources": [
      "repo:conformance/og/OG-01/records.jsonl#L7@7f3c054feef7cf8cac1b6919bb2de47ac9f62cc2",
      "repo:scripts/provenance-members.test.ts#L67-L77@7f3c054feef7cf8cac1b6919bb2de47ac9f62cc2",
      "repo:scripts/provenance-members.test.ts#L99-L123@7f3c054feef7cf8cac1b6919bb2de47ac9f62cc2",
      "repo:schemas/parley-vous.receipt.head.schema.json#L145-L165@7f3c054feef7cf8cac1b6919bb2de47ac9f62cc2",
      "evidence/moriarty/ajv-probe.json",
      "evidence/moriarty/reader-validate-probe.json",
      "evidence/moriarty/checkrecord-probe.json",
      "issue 572 test plan: from beside origin is invalid"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Named audience taking a wrong action from the papers this pull request added. Issue 572 docs criterion names the changelog, which is present; the README is part of this change and is the living pin a package reader meets.",
    "disclosure": "UNDISCLOSED in the living README; DISCLOSED in the changelog as a contract check after a generator limitation",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-2",
    "impact": "A writer or reader implementer reading the living README may omit a later check, believing the schema already refuses the pair.",
    "intentionality": "UNKNOWN",
    "mechanism": "living README states that from and origin are mutually exclusive and that the schema pins the vocabulary, without saying the generated schema admits the pair",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:docs/topics/parley-emit/README.md#L307@7f3c054feef7cf8cac1b6919bb2de47ac9f62cc2",
      "repo:CHANGELOG.md#L20@7f3c054feef7cf8cac1b6919bb2de47ac9f62cc2"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Does not by itself fail T7a if reader resolution is out of scope. The fixture should still carry an executable contract expectation if it claims invalidity.",
    "disclosure": "DISCLOSED in the fixture because-text as a reader check",
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "impact": "A line with inv_derivation and no inv validates. Contracts already name this a reader check. Issue 572 safe intermediate state says no reader resolves the members. The missing suite oracle is the same class as F-1 and should be repaired with F-1 if the fixture remains.",
    "intentionality": "YES",
    "mechanism": "inv_derivation without inv is schema-valid and reader-validated; the fixture records a reader check that this pull request does not evaluate",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:conformance/og/OG-01/records.jsonl#L13@7f3c054feef7cf8cac1b6919bb2de47ac9f62cc2",
      "docs/rfc/0001-contracts.md Table 5",
      "evidence/moriarty/ajv-probe.json",
      "evidence/moriarty/reader-validate-probe.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Outside the recorded issue scope. Does not prevent this scoped decision once F-1 and F-2 are repaired.",
    "disclosure": "UNDISCLOSED in the spec prose; DISCLOSED in SDL, schemas and changelog",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "impact": "A spec reader may not see the new members in §2.2. Issue 572 scope lists SDL, generated files, fixtures and changelog, not a spec prose update.",
    "intentionality": "UNKNOWN",
    "mechanism": "spec v0.3 §2.2 still describes input descriptors without the new optional members",
    "origin": "EXPOSED",
    "severity": "LOW",
    "sources": [
      "spec/parley-vous-v0.3.md §2.2",
      "issue 572 scope"
    ],
    "status": "CONFIRMED"
  }
]
```
