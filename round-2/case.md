<!-- case-input-sha256: 2f50b357749a9bbb702c625f00b265ae8e75336c26b4ba67c851ee56fc4510c6 -->

# Case pr-659-r2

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
    "Release eligibility: a stable distribution must not advertise an unreleased schema identity unless that exact (id, version) has been released. A draft schema under Unreleased is allowed.",
    "Repository gates named for this review: bun test, bun run check, and bun run typecheck, plus confirmation that generated artifacts match an SDL change.",
    "Conformance fixtures in conformance/og/ are hand-written from the contracts, with a because citation for every expected field."
  ],
  "audience": [
    "repository maintainer deciding whether to merge PR 659",
    "schema and spec maintainer applying draft parley-vous.receipt.outputs 1.0.0",
    "package consumer reading shipped schema copies",
    "later T10b writer and T12 reader implementers"
  ],
  "author_overlap": "The reviewer did not author the change. The pull request author is flyingrobots.",
  "authorized_actions": "Inspect; run bounded probes; write case files under $TMPDIR/… if the checked case is complete, post via scripts/file_report.py including evidence branch baker-street/pr-659. Do not edit the subject worktree, do not commit or push the subject branch, do not merge, do not dismiss reviews.",
  "authorized_tools": "Read, Grep, Glob, Shell for git read-only on the subject, bun, cargo, python3, docker, gh with login home, and Baker Street packet/case/file_report scripts.",
  "budget": "One standard-tier round. Labeled sequential inquiries because this host cannot spawn fresh investigator contexts. Run repository gates and bounded schema/fixture probes. Reserve time for synthesis and decision check.",
  "capabilities": "No fresh Task subagents in this subagent context. Sequential labeled passes by one reviewer. Detached subject worktree at the sealed head. Unsandboxed local macOS. gh authenticated with login home. Docker present. Fresh checker context unavailable; SEQUENTIAL_SELF_CHECK.",
  "case_id": "pr-659-r2",
  "evidence_locations": {
    "case_directory": "$TMPDIR/…",
    "snapshots": "round-2/evidence/case/case/snapshots",
    "subject_worktree": "$TMPDIR/…"
  },
  "exclusions": "Writer emission and occurrence-slot behavior (T10b); reader resolution of output references (T12); completeness verifier; publishing or tagging; merge of the PR.",
  "execution": {
    "credentials": "gh uses the login home; credentials are not inspected.",
    "isolation": "Subject worktree is read-only for this review. Probes write only under the case directory or use existing worktree artifacts without modifying tracked files.",
    "network": "GitHub API and evidence-branch push only when posting; otherwise local."
  },
  "phase": "decision",
  "plain": true,
  "prior_case": "NONE",
  "requested_decision": "Whether head 19734a5c2d722cf866c3e7bf06696e1b6c55359c of PR 659 is READY to merge.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/659",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 1,
  "scope": "PR 659 schema, generated artifacts, package sync, OG-47 fixtures, related tests and docs at the sealed head. Out of scope: T10b writer emission, T12 reader resolution, schema freeze/release, intersecting draft PRs except as merge-readiness coverage.",
  "sealed_basis": {
    "bakerstreetrc": "ABSENT",
    "base": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "dirty_tracked": [],
    "head": "19734a5c2d722cf866c3e7bf06696e1b6c55359c",
    "ignored_build_artifacts_present": [
      ".graft",
      ".parley",
      ".parley-vous",
      "node_modules",
      "target",
      "packages/parley-vous/core/parley-vous.wasm",
      "packages/parley-vous/native"
    ],
    "merge_base": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "repository": "flyingrobots/parley-vous",
    "requested_commit": "19734a5c2d722cf866c3e7bf06696e1b6c55359c",
    "schemas_released": "ABSENT",
    "worktree": "$TMPDIR/…"
  },
  "separation": "Investigators are labeled sequential passes of one reviewer. Sibling testimony is withheld until reconciliation. The prior incomplete tree at $TMPDIR/… is not used as testimony or verdict. Fresh blind pass is not performed because this review did not author repairs and the candidate was not revised during the case.",
  "target": {
    "branch": "feat/570-receipt-outputs-schema",
    "issue": "https://github.com/flyingrobots/parley-vous/issues/570",
    "kind": "github_pull_request",
    "pr": 659,
    "repo": "flyingrobots/parley-vous",
    "url": "https://github.com/flyingrobots/parley-vous/pull/659",
    "worktree": "$TMPDIR/…"
  },
  "tier": "standard",
  "timestamp": "2026-12-18T23:20:00-08:00",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 1
- LOW: 1
- INFORMATIONAL: 0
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
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "mechanism": "Living documentation still says the packages ship seventeen schemas or seventeen messages after this change added an eighteenth.",
    "notes": "A consumer can under-count the shipped set. SCHEMAS and schemas/ hold eighteen. Not a T10a acceptance failure.",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-emit/README.md#L20@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:packages/parley-vous/README.md#L68@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:docs/topics/message-sdl/README.md#L54@19734a5c2d722cf866c3e7bf06696e1b6c55359c"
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
    "mechanism": "The generated schema and shipped checkRecord admit Table 5a combinations the contracts call invalid, including sha256 beside state, delete with a digest, withheld with bytes, and duplicate slots.",
    "notes": "Issue 570 allows fixture enforcement where the generator cannot state the rule. Fixtures exist. T10b/T12 remain later. Not REQUIRED_REPAIR for this merge.",
    "severity": "MODERATE",
    "sources": [
      "repo:schemas/parley-vous.receipt.outputs.schema.json@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:spec/parley-vous.graphql#L108-L112@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "repo:conformance/og/OG-47/records.jsonl@19734a5c2d722cf866c3e7bf06696e1b6c55359c",
      "evidence/moriarty/checkrecord.stdout"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "id": "RUL-1",
    "text": "Draft schema status under Unreleased is allowed and is not a defect."
  },
  {
    "id": "RUL-2",
    "text": "The prior incomplete tree $TMPDIR/… is not a prior verdict and was not used as testimony."
  },
  {
    "id": "RUL-3",
    "text": "RFC OG-47 resolution is out of scope for issue 570; T10a evidence is Table 5a combination fixtures."
  },
  {
    "id": "RUL-4",
    "text": "OG-06 conformance failure is pre-existing and outside this pull request; development-phase conformance still passed."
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
  "F-2"
]
```

## Probe triage

```json
[
  {
    "disposition": "ARCHIVE",
    "id": "P-1",
    "origin": "M-A-1/M-A-2",
    "rationale": "Investigative schema probes; maintained OG-47 suite already covers the T10a oracle."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-2",
    "origin": "M-A-5",
    "rationale": "generate:check is a maintained repository gate."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-3",
    "origin": "M-A-6",
    "rationale": "Corpus runner absence of OG-47 fixture.json is a coverage observation; RFC resolution belongs to T12."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "schema and fixture change",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "no saved-evidence path under review",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "attempt": "H-C-5/H-C-6",
    "property": "shipped schema identity and package pins match",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "reason": "no CLI change",
    "row": "CLI and recovery commands",
    "status": "INAPPLICABLE"
  },
  {
    "attempt": "M-A-7",
    "property": "named gates and generate:check",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"READY for merge of head 19734a5c against issue 570 T10a criteria. Follow-ups F-1 and F-2 remain. WASM bun-test suites skipped locally. Fresh blind pass not performed because the candidate was not revised in this case. Checker basis SEQUENTIAL_SELF_CHECK."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
