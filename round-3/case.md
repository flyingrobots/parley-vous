<!-- case-input-sha256: 908a86d369db9774a3ad059f06e0620cbbb4e639e7255f7725c132422d205371 -->

# Case pr-659-fresh-r3

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue 570: parley-vous.receipt.outputs exists as a 1.0.0 draft schema that admits the legal output entries of contracts Table 5a and carries the run's complete claim.",
    "Issue 570: legal combinations of the contracts file are enforced by schema where the generator can state them and by fixture where it cannot.",
    "Issue 570: complete is optional, absent when the run makes no claim, never null, closed to claimed_complete, known_partial and unknown, at record level.",
    "Issue 570: an entry with no digest and an entry stated withheld each validate, and withheld is distinct from unknown (OG-47; Table 5a rows 2 and 3).",
    "Issue 570 and AGENTS.md: generated files are committed with the SDL change, then bun run sync-schemas in each package is committed, in that order.",
    "Issue 570: CHANGELOG.md Unreleased records the new draft message.",
    "Repository hard rule: libraries do not define the protocol; the spec and schemas do.",
    "Release eligibility: a stable distribution must not advertise an unreleased schema identity unless that exact (id, version) has been released. This change adds a draft under Unreleased and does not freeze it."
  ],
  "audience": [
    "repository maintainer deciding whether to merge PR 659",
    "schema and spec maintainer applying draft message parley-vous.receipt.outputs 1.0.0",
    "package consumer of parley-vous or parley-emit-py reading shipped schema copies",
    "later T10b writer and T12 reader implementers who bind slots and resolve outputs"
  ],
  "authorized_actions": "Inspect the sealed worktree; run bounded checks without modifying tracked files; write case files only under the case directory; post the Baker Street case with scripts/file_report.py including evidence branch baker-street/pr-659. Do not edit the original checkout, do not commit or push the subject branch, do not merge.",
  "authorized_tools": "Read, Grep, Glob, Shell, Baker Street packet, case and file_report scripts.",
  "budget": "One standard-tier round, issued as series round 3 after concurrent Reviews 1 and 2 posted at the same head. Sequential labeled inquiries in one context; focused execution of schema, fixture, example, conformance, type, generate freshness, validation probes, and generator exclusivity probes; decision check and case filing. The default round budget of 2 is exceeded because this examination was commissioned as a fresh-context review and posting was requested; prior posted cases left no CRITICAL or HIGH finding open.",
  "capabilities": "This reviewer is already a subagent; sequential labeled passes used. Detached subject worktree at the sealed head. Unsandboxed local macOS. gh authenticated. Docker present. Fresh checker context not used; SEQUENTIAL_SELF_CHECK.",
  "case_id": "pr-659-fresh-r3",
  "coverage_limits": "Sequential review; no fresh checker; no fresh blind code pass; local cargo workspace and Wasm suites not fully rerun; Linux Wasm rebuild not repeated; OG-47 still absent from the corpus runner.",
  "evidence_locations": {
    "full_pr_diff": "evidence/case/full-pr.diff",
    "issue_snapshot": "evidence/case/issue-570.json",
    "pr_snapshot": "evidence/case/pr-659.json",
    "subject_worktree": "$TMPDIR/parley-570"
  },
  "execution": "Local macOS, Bun 1.4.5, Python 3.9.6 and 3.13, cargo 1.100.1, Docker present. Tests against the sealed worktree. Network for gh, Docker image build, and posting. Generator probes ran with network none.",
  "phase": "Decision",
  "plain": false,
  "prior_case": {
    "case_id": "pr-659-r2",
    "reviewed_head": "19734a5c2d722cf866c3e7bf06696e1b6c55359c"
  },
  "requested_decision": "Whether head 19734a5c2d722cf866c3e7bf06696e1b6c55359c meets issue 570 / T10a acceptance and is ready to merge into main.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/659",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 3,
  "round_budget": 2,
  "scope": "Full PR range from merge-base 5fb0610292e3b1df5b6cf64ea7dcb258432e4891 to head 19734a5c2d722cf866c3e7bf06696e1b6c55359c: draft message SDL, generated schemas and types, package schema sync, OG-47 fixtures, changelog and docs, core registry and shape table, identity pins. Exclusions: writer emission (T10b), from/OccurrenceRef (T7a), reader resolution of output references (T12), completeness verification, schema freeze or package release, merging other open PRs.",
  "sealed_basis": {
    "base": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "dirty_inputs": "NONE tracked: git status porcelain empty at seal. Gitignored native addon, wasm, node_modules and target were present and are not attributed to HEAD.",
    "head": "19734a5c2d722cf866c3e7bf06696e1b6c55359c",
    "main_checkout_untouched": "The original checkout was left untouched.",
    "merge_base": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "repository": "flyingrobots/parley-vous",
    "worktree": "$TMPDIR/parley-570",
    "worktree_head": "19734a5c2d722cf866c3e7bf06696e1b6c55359c"
  },
  "separation": "One sequential context. Watson first deposition written after some source exposure and after discovering an unpublished local case; blindness is not claimed. Sibling outputs are not independent witnesses. Reviews 1 and 2 posted at the same head while this examination was in progress; this round reassesses the same head in full. Author overlap: this reviewer did not author the change.",
  "target": "GitHub pull request flyingrobots/parley-vous#659 at head 19734a5c2d722cf866c3e7bf06696e1b6c55359c, branch feat/570-receipt-outputs-schema, implementing issue flyingrobots/parley-vous#570.",
  "tier": "standard",
  "write_directory": "case directory for pr-659-fresh-r3"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 2
- LOW: 3
- INFORMATIONAL: 1
- UNKNOWN: 0

## Why READY is withheld

```json
[]
```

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

## Rulings

```json
[
  {
    "evidence": [
      "evidence/moriarty/generator-exclusive-probe.txt",
      "evidence/moriarty/generator-exclusive-controls.txt",
      "repo:docs/rfc/0001-contracts.md#L536@19734a5c2d722cf866c3e7bf06696e1b6c55359c"
    ],
    "id": "RUL-1",
    "question": "Does T10a require the shipped schema to refuse sha256 beside state?",
    "ruling": "No. Issue 570 and contracts Table 5a require schema where the generator can state the rule and fixture where it cannot. The pinned generator refuses exclusive on closed state for both GraphQL enum and contracts @parley_vous_enum spellings. Fixtures pin the illegal combinations."
  },
  {
    "evidence": [
      "prior case pr-659-r1 at the same head",
      "prior case pr-659-r2 at the same head"
    ],
    "id": "RUL-2",
    "question": "Do Reviews 1 and 2 bind this examination?",
    "ruling": "No. This round reassesses the same head in full. Findings overlap because the same artifacts were examined, not because an earlier verdict was copied. Review 2 left two follow-ups; this case records six, including changelog exclusivity wording, corpus-runner absence, spec silence, and PROTOCOL_EVENTS."
  },
  {
    "evidence": [
      "evidence branch baker-street/pr-659 round-1 and round-2",
      "posted case comment reviews at 19734a5c"
    ],
    "id": "RUL-3",
    "question": "May this examination be issued above the default round budget of 2?",
    "ruling": "Yes. Reviews 1 and 2 are already posted at this head. Neither prior case left a CRITICAL or HIGH finding open. The user requested this fresh-context review and authorized posting. This case records the budget exceedance and issues as round 3 rather than replacing round 2."
  }
]
```

## Path to READY

```json
[]
```

## Batched follow-ups

```json
[
  "F-1",
  "F-2",
  "F-3",
  "F-4",
  "F-5",
  "F-6"
]
```

## Probe triage

```json
[
  {
    "disposition": "ARCHIVE",
    "id": "P-1",
    "intended_contract": "Table 5a versus schema validation",
    "originating_attempt": "M-A-1",
    "rationale": "Investigative confirmation. The dedicated suite already separates schema_valid from table5a_valid."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-2",
    "intended_contract": "Rust shipped validator is schema-only",
    "originating_attempt": "M-A-2",
    "rationale": "Corroborates F-1. A maintained Table 5a reader test belongs with T12."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-3",
    "intended_contract": "Generator can or cannot emit exclusive on closed state",
    "originating_attempt": "M-A-3",
    "rationale": "Establishes the generator limit that licenses the fixture path."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-4",
    "intended_contract": "Corpus runner executes OG-47",
    "originating_attempt": "M-A-7",
    "rationale": "Observation that OG-47 is absent. A later corpus fixture is follow-up F-4."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "The change adds a draft schema and fixtures, not a poll or retry loop.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No saved receipt or readiness latch is introduced.",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "attempt": "H-C-6",
    "outcome": "SCHEMA_SOURCE commit 83dd6931; schema sha256 8f24678b4f4f277da9f4f04d4c96f00a669dc3cae7e6166008aeb8a9c60c1952.",
    "property": "Package schema pins name the generate commit and the schema digest.",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "reason": "No recovery command is added.",
    "row": "CLI and recovery commands",
    "status": "INAPPLICABLE"
  },
  {
    "attempt": "H-C-8 H-C-9",
    "outcome": "Those checks passed at the sealed head.",
    "property": "bun test, check, typecheck, generate:check, dedicated OG-47 suite.",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"READY for the T10a merge decision at this head. Follow-ups F-1 through F-6 remain. None is HIGH or CRITICAL. Path to READY is empty because no required repair is open. Issued as series round 3 after concurrent Reviews 1 and 2 at the same head; default round budget 2 exceeded because no CRITICAL or HIGH finding is open and this fresh-context review was requested. Valid only for the recorded artifacts, environment, and examined scope."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
