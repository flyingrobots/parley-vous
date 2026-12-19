<!-- case-input-sha256: 8ddedfe710ed6408a0e1a70938a9f6091fb187c074e251687a25f74eff2fa1a8 -->

# Provisional findings

## Findings

```json
[
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "Issue #630 acceptance bullet 3 names missing history segments and unreadable sources, which do change the bound. The known-failure test plan asks truncated lines and conflicting copies to surface explicit defects/coverage limits. Those defects are surfaced. Reader protocol change is out of scope unless Phase 0 rules otherwise. The remaining coverage-bound interpretation is recorded for #631.",
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "impact": "A caller who names a truncated or conflicting project history segment and looks only at loss.bound none can miss a quarantined fragment or disagreed copies. Defects, quarantine, and reuse unavailability remain on the load. The gap is disclosed for R0-4.",
    "mechanism": "Truncated project history and conflicting (run, seq) copies surface line.unterminated and copies.disagree, while queries still report loss.bound none when the budget cuts nothing.",
    "origin": "PRE_EXISTING",
    "related": "H-F-1, W-F-1, M-F-1, W-INV-1",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/parley-vous-core/tests/read_explicit_project.rs#L382-L477@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25",
      "repo:packages/parley-vous/test/read/explicit-project.test.ts#L155-L184@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25",
      "repo:runner/fixtures/explicit-project/README.md@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25",
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Recorded for #631. #630 acceptance does not require a new reader parameter.",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "impact": "A caller using default discovery does not find runner receipts stored only in the RFC 0002 project directory. Named-file and named-segment load still work. Issue #630 risks asked that this gap be surfaced for R0-4.",
    "mechanism": "Neither reader entry point takes an explicit project directory; default discovery does not find receipts under projects/<project-key>/.",
    "origin": "PRE_EXISTING",
    "related": "H-F-2",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/parley-vous-core/src/read/locate.rs#L40-L47@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25",
      "repo:packages/parley-vous/src/read/locate.ts#L31-L36@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25",
      "repo:crates/parley-vous-core/tests/read_explicit_project.rs#L100-L140@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Definition of done is met by the linked command results, reproduced counts, and R0-4 summary. Full stdout paste is optional packaging.",
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "impact": "A reviewer who wants pasted logs finds command comments and counts. The named commands were independently reproduced on the sealed head. The R0-4 gap summary is present.",
    "mechanism": "The sealed pull-request body quotes the two fixture commands and pass counts rather than pasting full stdout.",
    "origin": "INTRODUCED",
    "related": "W-F-2",
    "severity": "LOW",
    "sources": [
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Acceptance requires the behavior. The probed readers met it. Automating the case is a follow-up.",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "impact": "A maintainer treating the suites as the whole of acceptance bullet 3 lacks an automated present-unreadable case. Moriarty probed chmod 000 and directory-as-segment; both readers reported history.unreadable and did not claim complete coverage.",
    "mechanism": "The sealed suites automate a missing named history segment, not a present unreadable source.",
    "origin": "INTRODUCED",
    "related": "M-F-3",
    "severity": "LOW",
    "sources": [
      "repo:packages/parley-vous/test/read/explicit-project.test.ts#L141-L153@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Does not prevent the #630 decision.",
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "impact": "A TypeScript fixture reader who treats end.receipt as the copy path would look at the wrong filesystem location. Named-file load still succeeded. No identified adverse product consequence.",
    "mechanism": "Fixture end.receipt names the Rust in-memory path, not the TypeScript temporary copy path.",
    "origin": "INTRODUCED",
    "related": "M-F-2",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:runner/fixtures/explicit-project/golden.jsonl@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25",
      "repo:packages/parley-vous/test/read/fixtures/explicit-project.ts@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Ruling-author follow-up. Does not enlarge #630 acceptance.",
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "impact": "An R0-4 author who treats this pull request as the whole of RFC 0002 §8 rows 2 and 3 could over-close the Phase 0 gate. #630 acceptance is narrower and is the bar for this decision.",
    "mechanism": "Issue #630 background can be read as finishing RFC 0002 §8 rows 2 and 3, while this suite tests placement and reader pass-through rather than schema validation after redaction or unsupported views.",
    "origin": "PRE_EXISTING",
    "related": "W-F-3",
    "severity": "LOW",
    "sources": [
      "$TMPDIR/…",
      "repo:docs/rfc/0002-instrumented-command-runner.md#L218-L223@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25"
    ],
    "status": "CONFIRMED"
  }
]
```
