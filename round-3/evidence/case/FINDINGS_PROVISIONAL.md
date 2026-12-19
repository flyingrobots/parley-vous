<!-- case-input-sha256: cfdfc89c7e79971ea01e28a3a371af8d8096eafcec0b32a8fecb591468c8b5dd -->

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
    "mechanism": "Changelog and PR body still inventory 39 receipt vectors while the corpus and identity README hold 40.",
    "severity": "LOW",
    "sources": [
      "repo:CHANGELOG.md#L20@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6",
      "repo:conformance/identity/README.md#L10@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "PR body still names cat among Bash oracle commands after oracle.sh stopped using cat.",
    "severity": "LOW",
    "sources": [
      "evidence/github/pr-body.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "mechanism": "conformance/README.md still says every case-file value is a string or a boolean after adding identity vectors that carry other JSON types.",
    "severity": "LOW",
    "sources": [
      "repo:conformance/README.md#L10-L12@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "mechanism": "OG-14/24/25/45 READMEs claim the identity test cross-checks every expectation against the corpus and all three oracles; that test compares OG expected objects to corpus rows and does not invoke the oracles.",
    "severity": "LOW",
    "sources": [
      "repo:conformance/og/OG-14/README.md#L9@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-5",
    "mechanism": "The Bash command test is a blacklist and does not invoke Bash 3.2, so the issue 561 command and compatibility constraints are incompletely guarded.",
    "notes": "Repaired at this head. The guard is a permitted-command check. The default suite runs /bin/bash without requiring version 3.2. PARLEY_VOUS_REQUIRE_BASH32=1 is the macOS assertion. Local identity suite passed, including the Bash 3.2 receipts and manifests test.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/identity-vectors.test.ts#L586-L594@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6",
      "repo:scripts/identity-vectors.test.ts#L1973-L1987@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-6",
    "mechanism": "OG cross-check still ignores nested differs_from and with_catalog_9_9_9 outcomes.",
    "notes": "Repaired for present nested values. Residual omission of a whole collection is F-11.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/identity-vectors.test.ts#L1893-L1925@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6",
      "repo:scripts/identity-vectors.test.ts#L1989-L2023@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-7",
    "mechanism": "OG-14 manifest vector supplies defect code invalid; oracles encode that input rather than deriving the code from sidecar assessment.",
    "notes": "Repaired. A missing sidecar now emits unavailable on all three oracles.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/identity-vectors.test.ts#L2254-L2268@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "mechanism": "PR body does not name oracle authors or hold current three-way GREEN output; the identity README names authors and the identity suite runs all three oracles.",
    "severity": "LOW",
    "sources": [
      "evidence/github/pr-body.txt",
      "repo:conformance/identity/README.md#L58-L63@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-9",
    "mechanism": "First-read concern that the unpaired-surrogate default verdict was unpinned as a product defect.",
    "notes": "Remains withdrawn. The maintained identity suite, which includes the corpus comparison, passed at this head.",
    "severity": "LOW",
    "sources": [
      "repo:conformance/identity/receipt-vectors.jsonl@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-10",
    "mechanism": "TypeScript and Python skip a sidecar defect when that (source, receipt_unit) was not file-observed and some other named receipt resolved. TypeScript also skips an unusable-path refusal in that condition. Bash keeps the defect and refuses the missing path. Spec section 2.5 scopes a failed sidecar to the naming receipt and requires no manifest when a path is unusable.",
    "severity": "HIGH",
    "sources": [
      "repo:conformance/identity/oracles/oracle.ts#L1600-L1605@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6",
      "repo:conformance/identity/oracles/oracle.py#L1710-L1712@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6",
      "repo:conformance/identity/oracles/oracle.sh#L3264-L3273@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6",
      "probes/sidecar-fallback/summary.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-11",
    "mechanism": "crossCheckOgFixtures iterates receipt_vectors and manifest_vectors only when those members are arrays, so omitting a whole collection still lets the OG cross-check pass.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/identity-vectors.test.ts#L1863-L1867@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6"
    ],
    "status": "CONFIRMED"
  }
]
```
