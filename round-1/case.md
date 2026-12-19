<!-- case-input-sha256: 9a5db51c4b113a622bb6ad2a16e07f669ea65c42dabe2c81f95d013e563a24a3 -->

# Case pr-659-r1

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
    "Release eligibility: a stable distribution must not advertise an unreleased schema identity unless that exact (id, version) has been released. This change adds a draft under Unreleased and does not freeze it.",
    "Generated artifacts, package copies, identity pins, and the repository tests that this change updates stay consistent with the new message set. Public prose that still says seventeen schemas is recorded as follow-up unless it is required by issue 570."
  ],
  "audience": [
    "repository maintainer deciding whether to merge PR 659",
    "schema and spec maintainer applying the draft message parley-vous.receipt.outputs 1.0.0",
    "package consumer of parley-vous or parley-emit-py reading shipped schema copies",
    "later T10b writer and T12 reader implementers who will bind slots and resolve outputs"
  ],
  "authorized_actions": "Inspect the sealed worktree; run bounded checks in the worktree or scratch without modifying tracked files; write case files only under $TMPDIR/… if a checked review is completed, post the Baker Street case with scripts/file_report.py including evidence branch baker-street/pr-659. Do not edit ~/git/parley-vous, do not commit or push the subject branch, do not merge, and do not change the pull request except posting the case.",
  "authorized_tools": "Read, Grep, Glob, Shell (git read-only on subject, bun test/check/typecheck/conformance, cargo test as needed, python3, gh with login home), Baker Street packet, case and file_report scripts.",
  "budget": "One standard-tier round: labeled sequential inquiries because this host context cannot spawn fresh subagents; focused execution of schema, fixture, example, conformance, type and identity checks; Docker generate:check; native addon then bun test; decision check and case filing.",
  "capabilities": "No fresh Task subagents in this context. Sequential labeled passes by one reviewer. Detached subject worktree at the sealed head. Unsandboxed local macOS. gh authenticated. Docker present. Fresh checker context unavailable; SEQUENTIAL_SELF_CHECK.",
  "case_id": "pr-659-r1",
  "evidence_locations": {
    "full_pr_diff": "$TMPDIR/…",
    "holmes": "$TMPDIR/…",
    "issue_snapshot": "$TMPDIR/…",
    "moriarty": "$TMPDIR/…",
    "pr_snapshot": "$TMPDIR/…",
    "subject_worktree": "$TMPDIR/…",
    "watson_first": "$TMPDIR/…",
    "watson_repairs": "$TMPDIR/…"
  },
  "execution": "Local macOS, Bun 1.4.5, Python 3.9.6 for repository tests, Python 3.13 for Baker Street scripts, rustc/cargo 1.100.1, Docker 29.8.2. Tests run against the sealed worktree. Network used for gh and later case posting. Case writes confined to $TMPDIR/…",
  "phase": "Issue checked case",
  "plain": true,
  "prior_case": "NONE",
  "requested_decision": "Whether head 19734a5c2d722cf866c3e7bf06696e1b6c55359c is READY to merge into main.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/659",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 1,
  "scope": "The full PR range from merge-base 5fb0610292e3b1df5b6cf64ea7dcb258432e4891 to head 19734a5c2d722cf866c3e7bf06696e1b6c55359c: draft message SDL, generated schemas and types, package schema sync, OG-47 fixtures, changelog and docs, core registry and shape table, identity pins. Exclusions: writer emission (T10b), from/OccurrenceRef (T7a), reader resolution of output references (T12), completeness verification, schema freeze or package release, merging other open PRs.",
  "sealed_basis": {
    "base": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "dirty_inputs": "NONE observed: worktree status porcelain empty at seal and after checks; gitignored native addon, wasm, and test leftovers were not attributed to HEAD",
    "head": "19734a5c2d722cf866c3e7bf06696e1b6c55359c",
    "main_checkout_untouched": "~/git/parley-vous left untouched",
    "merge_base": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "repository": "flyingrobots/parley-vous",
    "worktree": "$TMPDIR/…",
    "worktree_head": "19734a5c2d722cf866c3e7bf06696e1b6c55359c"
  },
  "separation": "One sequential context. Watson first deposition written before Holmes and Moriarty testimony. Sibling outputs are not independent witnesses. Blindness is not claimed. Author overlap: this reviewer did not author the change.",
  "target": "GitHub pull request flyingrobots/parley-vous#659 at head 19734a5c2d722cf866c3e7bf06696e1b6c55359c, branch feat/570-receipt-outputs-schema, implementing issue flyingrobots/parley-vous#570.",
  "tier": "standard",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 2
- LOW: 2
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

## Rulings

```json
[
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE",
      "EXECUTED",
      "REPORTED"
    ],
    "id": "C-1",
    "proposition": "T10a issue acceptance is met at this head: draft schema, complete optional, withheld distinct from unknown, fixtures for generator gaps, generate:check, sync order, CHANGELOG Unreleased."
  },
  {
    "assessment": "REFUTED",
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "id": "C-2",
    "proposition": "Shipped readers currently implement Table 5a reader checks for receipt.outputs."
  },
  {
    "assessment": "REFUTED",
    "basis": [
      "EXECUTED"
    ],
    "id": "C-3",
    "proposition": "OG-47 ran as a corpus fixture.json case."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "INFERENCE"
    ],
    "id": "R-map",
    "proposition": "Local IDs map as H-F-1/M-F-1/W-F-2 reader-validation to F-1; W-F-2/H-F-2/M-F-2 docs exclusivity to F-2; W-F-3/H-F-3 seventeen count to F-3; W-F-1/H-F-4/M-F-3 corpus absent to F-4; H-F-5 spec silence to F-5. W-F-4 RFC OG-47 resolution is out of T10a scope and is recorded under F-4 limits, not as a separate merge defect."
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
  "F-5"
]
```

## Probe triage

```json
[
  {
    "disposition": "ARCHIVE",
    "id": "P-1",
    "originating_attempt": "M-A-1 M-A-2",
    "rationale": "Dedicated suite already pins schema and Table 5a oracles. Reader-validated observations characterize current §4.5 behavior."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-2",
    "originating_attempt": "M-A-3",
    "rationale": "Three-record Rust characterization; not a maintained suite."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-3",
    "originating_attempt": "faulty exclusive_keywords_present",
    "rationale": "Faulty probe, retracted in E-2."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-4",
    "originating_attempt": "M-A-7",
    "rationale": "Missing native addon was environment setup, not a product regression."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "The change adds a draft schema and fixtures; it does not add a loop.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No writer emits receipt.outputs yet.",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "attempt": "schema-set digest, package pins, worktree wasm hash versus coreSha256",
    "outcome": "Pins match. Linux Wasm rebuild not repeated locally.",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "reason": "No CLI recovery command is in this change.",
    "row": "CLI and recovery commands",
    "status": "INAPPLICABLE"
  },
  {
    "attempt": "bun test after native addon; bun run check; bun run typecheck; generate:check; focused cargo tests",
    "outcome": "Passed, with coverage limits recorded.",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"READY for T10a merge of head 19734a5c. Open findings are FOLLOW_UP and none is HIGH or CRITICAL. Coverage limits: sequential review; no fresh checker; no fresh blind code pass; cargo --workspace and Wasm suites not fully rerun locally; OG-47 corpus runner still absent; spec v0.3 silent. The TypeScript reader accepts any string for parley-vous-sha256, a pre-existing disclosed package limit. Valid only for the recorded artifacts, environment, and examined scope."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
