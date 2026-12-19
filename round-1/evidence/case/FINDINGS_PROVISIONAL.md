<!-- case-input-sha256: 451bd54396d923e8c7aeadd304ad19a9f69a3ee9cb0e8a615f81fd0450c535e5 -->

# Provisional findings

## Findings

```json
[
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Issue 565 and RFC OG-58 require expected values written by hand from the tables. A wrong producer value is the risk issue 565 names.",
    "disclosure": "UNDISCLOSED",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "impact": "T8a1 or a later adapter author treating expected_producer as the producer oracle writes or accepts count_only for a non-exact quantity.",
    "intentionality": "UNKNOWN",
    "mechanism": "CON02 records expected_producer.loss_bound as count_only while lens_input carries quantity at_least. Table 3a-iii maps any quantity that is not exact to loss.bound unknown.",
    "origin": "INTRODUCED",
    "severity": "HIGH",
    "sources": [
      "repo:conformance/og/OG-58/tables/consumer-table-3a-v.json#L22-L31@cb36468ccec584afaaba03ff41de2217839464f4",
      "repo:docs/rfc/0001-contracts.md#L266-L273@cb36468ccec584afaaba03ff41de2217839464f4",
      "evidence/holmes/table-oracle.stdout.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Does not by itself withhold merge if F-1 is repaired with a detecting assertion; remains a follow-up for the rest of the table.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "impact": "A later edit can change a correct expected value and still pass bun test. At this head the 30 producer postures matched an independent table oracle.",
    "intentionality": "UNKNOWN",
    "mechanism": "scripts/og-58.test.ts checks producer tuple completeness and some policy, drill-down and consumer fields, but does not assert producer expected examined or bound, and does not assert CON02 values. Mutants that falsified those values left the suite green.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:scripts/og-58.test.ts#L24-L128@cb36468ccec584afaaba03ff41de2217839464f4",
      "repo:scripts/og-58.test.ts#L209-L247@cb36468ccec584afaaba03ff41de2217839464f4",
      "evidence/moriarty/mut-p01-wrong-expected.stderr.txt",
      "evidence/moriarty/mut-con02-wrong-values.stderr.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Issue 565 background and RFC OG-58 require the two-store pair among OG-58 fixtures.",
    "disclosure": "DISCLOSED as a table row with a pair flag; the missing stores are not disclosed as a gap.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-3",
    "impact": "T8a1 cannot execute the Table 3a-iv noninterference pair from this corpus and must invent the stores.",
    "intentionality": "UNKNOWN",
    "mechanism": "POL04 describes a noninterference pair and sets must_produce_identical_ledger_and_posture, but supplies neither two stores nor two expected lenses.",
    "origin": "INTRODUCED",
    "severity": "HIGH",
    "sources": [
      "repo:conformance/og/OG-58/tables/policy-table-3a-iv.json#L44-L66@cb36468ccec584afaaba03ff41de2217839464f4",
      "repo:docs/rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md#L717@cb36468ccec584afaaba03ff41de2217839464f4",
      "evidence/front/issue-565.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Does not withhold this merge: T4b cannot change the runner, and the Definition of Done asks for the corpus and a runner result for OG-58.",
    "disclosure": "DISCLOSED in conformance/og/OG-58/README.md",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "impact": "Issue 565 golden test-plan sentence is unmet for table records. T4b does not own the runner. The README discloses that those combinations wait for a later adapter. Four runnable fixtures give an OG-58 runner result.",
    "intentionality": "YES",
    "mechanism": "The conformance runner discovers fixture.json only. Dual-reader execution listed four OG-58 fixtures and did not list tables/*.json.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:scripts/conformance.ts#L7@cb36468ccec584afaaba03ff41de2217839464f4",
      "repo:scripts/conformance.ts#L251@cb36468ccec584afaaba03ff41de2217839464f4",
      "repo:conformance/og/OG-58/README.md#L21-L23@cb36468ccec584afaaba03ff41de2217839464f4",
      "evidence/holmes/conformance-head-dual.stdout.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Follow-up against RFC OG-58; not an issue 565 acceptance item.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "impact": "The counted not_permitted rejection is not in the corpus. Issue 565 test plan names count 0 and unknown unit; T4c owns negative fixtures for forbidden members.",
    "intentionality": "UNKNOWN",
    "mechanism": "RFC case OG-58 requires rejection of a not_permitted entry with a count. edges.json records only count 0.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:conformance/og/OG-58/tables/edges.json@cb36468ccec584afaaba03ff41de2217839464f4",
      "repo:docs/rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md#L717@cb36468ccec584afaaba03ff41de2217839464f4"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Issue 565 evidence asks for the runner result on a named origin/main commit, which record.md supplies.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "impact": "A reader of record.md cannot see the fixture-commit run. This case ran that commit and matched the 48 committed member verdicts.",
    "intentionality": "UNKNOWN",
    "mechanism": "conformance/og/README.md item 3 asks for a run at the fixture commit as well as origin/main. record.md records only origin/main 5fb06102.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:conformance/og/README.md#L78-L79@cb36468ccec584afaaba03ff41de2217839464f4",
      "repo:conformance/og/OG-58/record.md@cb36468ccec584afaaba03ff41de2217839464f4",
      "evidence/holmes/conformance-head-dual.stdout.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "decision_relevance": "Does not withhold merge; the dual-reader run with wasm and CLI reproduced the intended member failures.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "impact": "A missing core module can look like the intended pre-T8a1 failure. CI packs wasm before bun test.",
    "intentionality": "UNKNOWN",
    "mechanism": "The OG-58 runner test asserts four fixtures, OG-58 failing, zero problems and development pass. It passed when the TypeScript adapter failed for a missing wasm module and the Rust reader was unavailable.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:scripts/og-58.test.ts#L259-L273@cb36468ccec584afaaba03ff41de2217839464f4",
      "evidence/holmes/conformance-head-no-cli.stdout.txt",
      "evidence/holmes/bun-test-og58.stderr.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "INFERENCE"
    ],
    "decision_relevance": "Not decision-critical for issue 565 consumer values. Remains a follow-up hypothesis.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "impact": "A later producer oracle could assume the wrong group for sampled. Consumer values for CON01 match Table 3a-v row 1, which is the issue 565 obligation for that row.",
    "intentionality": "UNKNOWN",
    "mechanism": "CON01 expected_producer.coverage_examined is whole for invented kind sampled. A first-release producer would treat an unknown kind as not classified. The fixture does not name the later kind's group.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:conformance/og/OG-58/tables/consumer-table-3a-v.json#L8-L18@cb36468ccec584afaaba03ff41de2217839464f4",
      "repo:docs/rfc/0001-contracts.md#L253@cb36468ccec584afaaba03ff41de2217839464f4",
      "repo:docs/rfc/0001-contracts.md#L288@cb36468ccec584afaaba03ff41de2217839464f4"
    ],
    "status": "HYPOTHESIS"
  }
]
```
