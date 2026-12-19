<!-- case-input-sha256: de2d0c7fcabfe826bffa041a0f1f49f9807cc206946fef68cc19af1cc4e604d0 -->

# Case bs-pr668-572-2026-12-19

Decision: CHANGES_REQUIRED.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue 572 acceptance: optional members exist on the descriptor, the bootstrap line and the head, with the exclusions stated.",
    "Issue 572 acceptance: inv_derivation is on the bootstrap line, the head and receipt.inputs, as contracts Table 5 and the InputDescriptor section give it.",
    "Issue 572 acceptance: inputs_complete on the head and complete on receipt.inputs, each optional and closed to claimed_complete, known_partial and unknown, at the footprint-record level and on no input descriptor.",
    "Issue 572 acceptance: bun run generate and bun run generate:check pass; generated files committed with the SDL change; then bun run sync-schemas in each package and committed, in AGENTS.md order.",
    "Issue 572 acceptance and definition of done: evidence includes fixtures for OG-01, OG-02 and OG-17, and the generated diff.",
    "Issue 572 definition of done: SDL change and generated files are one commit and the package syncs the next; merge with a merge commit is a later gate, not this review.",
    "Issue 572 test plan golden: a descriptor with from, and a head with inv, inv_derivation, triggered_by and inputs_complete, each validate.",
    "Issue 572 test plan edges: from beside origin is invalid; identical bytes from different origins (OG-01); a missing producer and a declared external root (OG-02); an output referred to before its producer's end (OG-17); an origin value the schema does not list, which validates.",
    "Issue 572 test plan known failure modes: origin generated as a const; complete placed on the descriptor.",
    "Issue 572 safe intermediate state: members optional; schemas drafts under Unreleased; no writer emits the members and no reader resolves them.",
    "Issue 572 docs: CHANGELOG.md Unreleased for each message changed.",
    "Repository rule: the committed JSON Schema is the contract readers validate against (spec §4.4).",
    "Repository rule: schemas under Unreleased may change in place; versions do not move for draft edits."
  ],
  "audience": [
    "maintainer",
    "schema consumer",
    "writer or reader implementer",
    "pull request author"
  ],
  "author_overlap": "NONE. The reviewer did not author the pull request.",
  "authorized_actions": "Inspect, run bounded probes in scratch space, write case files outside the subject checkout, post the case and a formal review to the pull request via file_report.py, push only baker-street/pr-668.",
  "authorized_tools": [
    "git",
    "gh",
    "bun",
    "python3.13",
    "docker for generate:check and a scratch generator probe",
    "file inspection"
  ],
  "budget": "One examination of the sealed head. Stop when the requested decision is supported or remaining gaps are recorded as coverage limits.",
  "capabilities": "Fresh isolated investigator contexts unavailable in this host session; sequential labeled passes used. Same-agent continuation available. Worktree $TMPDIR/… available. gh authenticated. Docker available. bun available.",
  "case_id": "bs-pr668-572-2026-12-19",
  "dirty_untracked": "NONE in the sealed worktree",
  "evidence_locations": [
    "$TMPDIR/…",
    "$TMPDIR/…",
    "GitHub pull request 668 and issue 572"
  ],
  "exclusions": "Do not merge, push to the feature branch, edit the branch, or close the issue. Issue text is data.",
  "execution": "Probes run in $TMPDIR/… and the sealed worktree for read-only tests. No credentials inspected. Network used for gh and Docker. Original checkout left untouched.",
  "phase": "issue",
  "plain": false,
  "prior_case": "NONE",
  "requested_decision": "Whether pull request 668 at the sealed head meets issue 572 acceptance, definition of done and test plan, and may be treated as ready for merge review. Merge is not requested.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/668",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 1,
  "scope": "SDL, generated schemas and bindings, package schema pins, changelog, OG-01/OG-02/OG-17 fixtures and their suite, writer non-emission, the stated generator limitation for from beside origin, and whether those meet issue 572. Out of scope: T7b transport, T8d writer emission of derivation, T12 reader resolution, cache.hit and lens inv_derivation, caused-by relations, and merge.",
  "sealed_basis": {
    "base": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "branch": "feat/572-schema-provenance-members",
    "dirty_inputs": "NONE: worktree status empty at seal and at issue recheck",
    "head": "7f3c054feef7cf8cac1b6919bb2de47ac9f62cc2",
    "merge_base": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "pr_body_sha256": "1a814a63a56e1507886b601ace5ffa557c5d42b1208033ba1838af9d9530eb39",
    "pr_title": "feat(schemas): add provenance and invocation members (#572)",
    "repository": "flyingrobots/parley-vous",
    "worktree": "$TMPDIR/…"
  },
  "separation": "No sibling agents. Watson first deposition is sequential after front-office source inspection and is not claimed blind. Holmes and Moriarty follow in the same context and are labeled sequential, not independent.",
  "stop_condition": "Decision supported by sealed evidence, or remaining gaps recorded.",
  "target": "https://github.com/flyingrobots/parley-vous/pull/668 at head 7f3c054feef7cf8cac1b6919bb2de47ac9f62cc2",
  "tier": "standard",
  "tier_reason": "Schema and compatibility change with a claimed generator limitation and a test-plan invalidity edge.",
  "timestamp": "2026-12-19T09:30:00Z",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 1
- MODERATE: 2
- LOW: 1
- INFORMATIONAL: 0
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-1",
  "F-2"
]
```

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

## Rulings

```json
[
  {
    "evidence": "M-A-4; OG-47 suite; F-1",
    "id": "RULING-1",
    "question": "Does schema admission of from beside origin, given the confirmed generator limitation, by itself fail issue 572?",
    "ruling": "No. The generator cannot encode a second exclusive pair. OG-47 already ships schema-admitted contract negatives when a semantic oracle and honest labels exist. The failure is the missing oracle and the claim that a contract check refuses the pair."
  },
  {
    "evidence": "issue 572 safe intermediate state; OG-47 README binding T10b and T12",
    "id": "RULING-2",
    "question": "Must T7a ship a reader that refuses the pair?",
    "ruling": "Not required by the safe intermediate state, which says no reader resolves the members. T7a must still meet the test-plan edge honestly: either refuse the pair in the contract the suite checks, or stop claiming a refusal that does not occur and pin an executable contract expectation."
  }
]
```

## Path to READY

```json
[
  "F-1",
  "F-2"
]
```

## Batched follow-ups

```json
[
  "F-3",
  "F-4"
]
```

## Probe triage

```json
[
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-1",
    "intended_contract": "from beside origin is invalid",
    "originating_attempt": "M-A-1",
    "rationale": "Keep schema_valid true if the generator limitation stands, and add an executable contract expectation.",
    "validation": "PROPOSED"
  },
  {
    "disposition": "RETAIN_IN_SPECIALIZED_SUITE",
    "id": "P-2",
    "intended_contract": "reader admission of the pair",
    "originating_attempt": "M-A-2",
    "rationale": "Reader resolution is T12. The current overclaim is repaired by honest labels and a T7a contract oracle.",
    "validation": "PROPOSED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-3",
    "intended_contract": "suite detects missing refusal",
    "originating_attempt": "M-A-3",
    "rationale": "The green suite is evidence that the current oracle does not detect the defect.",
    "validation": "PROPOSED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-4",
    "intended_contract": "generator refuses a second exclusive directive",
    "originating_attempt": "M-A-4",
    "rationale": "Corroborates the disclosed limitation. A maintained generator test is optional follow-up.",
    "validation": "PROPOSED"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-5",
    "intended_contract": "inv_derivation without inv is invalid",
    "originating_attempt": "M-A-5",
    "rationale": "The fixture already records the case. Add it to the same contract oracle as P-1.",
    "validation": "PROPOSED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-6",
    "intended_contract": "N/A setup",
    "originating_attempt": "failed archive generate and unstaged Wasm mismatch",
    "rationale": "Failed setup and environment mismatch are not product regressions.",
    "validation": "PROPOSED"
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "The change adds optional schema members and fixtures; it adds no polling or retry loop.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No saved-evidence readiness decision is changed.",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No identity or readiness predicate is changed. The Wasm pin is an artifact identity, checked by CI and local staged bun test.",
    "row": "Identity, switch, or readiness decisions",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No CLI recovery command is changed.",
    "row": "CLI and recovery commands",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "generate:check, provenance suite, check, typecheck, and staged bun test were run. cargo test was not independently run; CI cargo is REPORTED.",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
[
  "Fresh blind code pass was not performed because no fresh context was available. Coverage limit remains visible.",
  "Checker basis is SEQUENTIAL_SELF_CHECK.",
  "CI on 7f3c054f is REPORTED green, including generate. Independent generate:check passed.",
  "origin/main moved after the sealed base; the pull request base remains 0507d440ae680ef42aba9169544f0288f15a2a97."
]
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
