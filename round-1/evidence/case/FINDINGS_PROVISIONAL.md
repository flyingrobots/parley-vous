<!-- case-input-sha256: 9a5db51c4b113a622bb6ad2a16e07f669ea65c42dabe2c81f95d013e563a24a3 -->

# Provisional findings

## Findings

```json
[
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "mechanism": "Shipped TypeScript and Rust validators mark Table 5a-illegal parley-vous.receipt.outputs records as validated because validation is schema-only and the generated schema cannot state Table 5a's conditional rules.",
    "notes": "T10a acceptance requires schema where the generator can state the rule and fixture where it cannot. Fixtures exist. Spec §4.5 full validation is against the schema. Nothing emits the record yet. Later reader check remains a contract obligation.",
    "severity": "MODERATE",
    "sources": [
      "repo:packages/parley-vous/src/read/validate.ts#L154-L171@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:docs/rfc/0001-contracts.md#L536-L547@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "evidence/moriarty/probe-validate.out",
      "evidence/moriarty/core-validate.out"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "CHANGELOG Unreleased and docs/topics/parley-emit/README.md say sha256 and state are mutually exclusive without saying the shipped schema admits both members together.",
    "notes": "SDL comment and OG-47 README disclose the generator limit. The audience that reads only CHANGELOG or the emit page can still confuse schema validity with Table 5a validity.",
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
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "mechanism": "Several public pages still say the protocol or packages ship seventeen schemas after this change ships eighteen.",
    "notes": "schemas/README.md line 67 now says 18 and is cited as the corrected count, not as a leftover seventeen. Synced bundles show 18 files. Issue 570 required a CHANGELOG entry, which exists. Several leftover seventeen sentences sit on pages this pull request did not edit.",
    "severity": "LOW",
    "sources": [
      "repo:README.md#L15@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:docs/ROADMAP.md#L25@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:packages/parley-vous/README.md#L68-L69@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:packages/parley-vous/README.md#L79@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:packages/parley-vous/README.md#L1613@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:packages/parley-emit-py/README.md#L42@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:docs/topics/parley-emit/README.md#L20@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:docs/topics/parley-read/README.md#L447@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:schemas/README.md#L67@19734a5c2d722cf866c3e7bf06696e1b6c55359c"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "mechanism": "bun run conformance reports OG-47 absent because the runner executes fixture.json files and T10a added records.jsonl plus a dedicated suite.",
    "notes": "Development phase passed. RFC OG-47 resolution is T12 and out of issue 570 scope. T10a owns the message's legal combinations, which the dedicated suite ran.",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/conformance-human.txt",
      "repo:conformance/og/README.md#L53-L71@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:conformance/og/OG-47/README.md@19734a5c2d722cf866c3e7bf06696e1b6c55359c"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "mechanism": "spec/parley-vous-v0.3.md does not mention parley-vous.receipt.outputs.",
    "notes": "Issue 570 scope did not require spec text. schemas/README.md points the new row at RFC 0001.",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:spec/parley-vous-v0.3.md@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:schemas/README.md#L47@19734a5c2d722cf866c3e7bf06696e1b6c55359c"
    ],
    "status": "CONFIRMED"
  }
]
```
