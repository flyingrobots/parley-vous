<!-- case-input-sha256: 727f824e8723a4e67e87e98dbb09e2c0a59d39be0ae2d39c22c68984332be59d -->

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
      "repo:CHANGELOG.md#L20@30293426c3f45ed3b59fa49619c1c5886675fa7f",
      "evidence/github/pr-657.json"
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
      "evidence/github/pr-657.json",
      "repo:conformance/identity/oracles/oracle.sh@30293426c3f45ed3b59fa49619c1c5886675fa7f"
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
      "repo:conformance/README.md#L10-L13@30293426c3f45ed3b59fa49619c1c5886675fa7f"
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
      "repo:conformance/og/OG-14/README.md#L9@30293426c3f45ed3b59fa49619c1c5886675fa7f",
      "repo:scripts/identity-vectors.test.ts#L514-L623@30293426c3f45ed3b59fa49619c1c5886675fa7f"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "mechanism": "The Bash command test is a blacklist and does not invoke Bash 3.2, so the issue 561 command and compatibility constraints are incompletely guarded.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/identity-vectors.test.ts#L676-L692@30293426c3f45ed3b59fa49619c1c5886675fa7f",
      "evidence/moriarty/oracle-bash32-receipts.jsonl"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "mechanism": "OG cross-check still ignores nested differs_from and with_catalog_9_9_9 outcomes.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/identity-vectors.test.ts#L541-L596@30293426c3f45ed3b59fa49619c1c5886675fa7f",
      "repo:conformance/og/OG-45/vectors.json@30293426c3f45ed3b59fa49619c1c5886675fa7f"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "mechanism": "OG-14 manifest vector supplies defect code invalid; oracles encode that input rather than deriving the code from sidecar assessment.",
    "severity": "LOW",
    "sources": [
      "repo:conformance/identity/manifest-vectors.jsonl#L26@30293426c3f45ed3b59fa49619c1c5886675fa7f",
      "evidence/moriarty/og14-manifest-code-change.txt"
    ],
    "status": "CONFIRMED"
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
      "evidence/github/pr-657.json",
      "repo:conformance/identity/README.md#L58-L66@30293426c3f45ed3b59fa49619c1c5886675fa7f"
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
    "notes": "Withdrawn as a verdict defect. Corpus and oracles agree: framed, structural_validity undecided, reuse_eligible false. Head 30293426 did not change that expectation.",
    "severity": "LOW",
    "sources": [
      "repo:conformance/identity/receipt-vectors.jsonl#L32@30293426c3f45ed3b59fa49619c1c5886675fa7f",
      "evidence/moriarty/oracle-corpus-compare.txt"
    ],
    "status": "WITHDRAWN"
  }
]
```
