<!-- case-input-sha256: 5d7c681f3cfab4f4a83107e171912e6765bc18b3f343ffdf0f850648350209bf -->

# Provisional findings

## Findings

```json
[
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Withdrawn after the Round 1 required repair was verified at this head.",
    "disclosure": "DISCLOSED by the repair commit",
    "disposition": "ACCEPTED",
    "id": "F-1",
    "impact": "Repaired. A T8a1 reader of expected_producer now sees unknown for a non-exact quantity.",
    "intentionality": "UNKNOWN",
    "mechanism": "Round 1: CON02 recorded expected_producer.loss_bound as count_only for quantity at_least. At this head CON02 lens_input.loss.bound and expected_producer.loss_bound are unknown.",
    "origin": "INTRODUCED",
    "severity": "HIGH",
    "sources": [
      "repo:conformance/og/OG-58/tables/consumer-table-3a-v.json#L21-L31@fd4b7e6693a274649c574af04aefd45723b2defe",
      "repo:docs/rfc/0001-contracts.md#L266-L273@fd4b7e6693a274649c574af04aefd45723b2defe",
      "evidence/holmes/table-oracle.stdout.txt",
      "evidence/moriarty/mut-con02-wrong-values.stderr.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Withdrawn after the follow-up repair was verified.",
    "disclosure": "DISCLOSED by the repair commit",
    "disposition": "ACCEPTED",
    "id": "F-2",
    "impact": "Repaired. Wrong producer or CON02 values now fail bun test.",
    "intentionality": "UNKNOWN",
    "mechanism": "Round 1: integrity tests did not assert producer postures or CON02 values. At this head scripts/og-58.test.ts asserts the Tables 3a-i to 3a-iii oracle and CON02 producer/consumer values. CON02 and P01 mutants failed the suite.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:scripts/og-58.test.ts#L145-L146@fd4b7e6693a274649c574af04aefd45723b2defe",
      "repo:scripts/og-58.test.ts#L340-L353@fd4b7e6693a274649c574af04aefd45723b2defe",
      "evidence/moriarty/mut-p01-wrong-expected.stderr.txt",
      "evidence/moriarty/mut-con02-wrong-values.stderr.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Withdrawn after the Round 1 required repair was verified. Reader execution of the pair is outside T4b.",
    "disclosure": "DISCLOSED in conformance/og/OG-58/README.md",
    "disposition": "ACCEPTED",
    "id": "F-3",
    "impact": "Repaired as corpus artifacts. T8a1 no longer has to invent the stores. First-release local-user cannot execute the pair; the README discloses that.",
    "intentionality": "UNKNOWN",
    "mechanism": "Round 1: POL04 had descriptions and a boolean, not two stores or two lenses. At this head two stores exist, permitted receipts are byte-identical, stores differ by one secret-audit receipt, and expected_lens objects are identical.",
    "origin": "INTRODUCED",
    "severity": "HIGH",
    "sources": [
      "repo:conformance/og/OG-58/tables/policy-table-3a-iv.json#L44-L91@fd4b7e6693a274649c574af04aefd45723b2defe",
      "repo:conformance/og/OG-58/README.md#L12-L13@fd4b7e6693a274649c574af04aefd45723b2defe",
      "evidence/moriarty/mut-pol04-drop-store.stderr.txt"
    ],
    "status": "WITHDRAWN"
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
      "repo:scripts/conformance.ts#L7@fd4b7e6693a274649c574af04aefd45723b2defe",
      "repo:scripts/conformance.ts#L251@fd4b7e6693a274649c574af04aefd45723b2defe",
      "repo:conformance/og/OG-58/README.md#L24-L26@fd4b7e6693a274649c574af04aefd45723b2defe",
      "evidence/holmes/conformance-head-dual.stdout.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Withdrawn after the follow-up repair was verified.",
    "disclosure": "DISCLOSED by the repair commit",
    "disposition": "ACCEPTED",
    "id": "F-5",
    "impact": "Repaired. The counted not_permitted edge is in the corpus.",
    "intentionality": "UNKNOWN",
    "mechanism": "Round 1: edges.json recorded only count 0. At this head EDGE02 records a counted not_permitted entry as invalid.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:conformance/og/OG-58/tables/edges.json#L14-L20@fd4b7e6693a274649c574af04aefd45723b2defe",
      "repo:docs/rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md#L717@fd4b7e6693a274649c574af04aefd45723b2defe"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Withdrawn after the follow-up repair was verified.",
    "disclosure": "DISCLOSED in record.md",
    "disposition": "ACCEPTED",
    "id": "F-6",
    "impact": "Repaired. A reader of record.md can see the fixture-commit claim, and this case reproduced the member verdicts at this head.",
    "intentionality": "UNKNOWN",
    "mechanism": "Round 1: record.md recorded only origin/main 5fb06102. At this head record.md claims the fixture-commit run reproduces the 48 committed member verdicts. This case's dual-reader run at fd4b7e66 matched those tuples.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:conformance/og/OG-58/record.md#L7@fd4b7e6693a274649c574af04aefd45723b2defe",
      "evidence/holmes/conformance-head-dual.stdout.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "decision_relevance": "Does not withhold merge.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "impact": "A missing core module can look like the intended pre-T8a1 failure. CI packs wasm before bun test. The dual-reader run with wasm and CLI reproduced the intended member failures.",
    "intentionality": "UNKNOWN",
    "mechanism": "The OG-58 runner test asserts four fixtures, OG-58 failing, zero problems and development pass. It passed when wasm was absent and PARLEY_VOUS_CLI was unset.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:scripts/og-58.test.ts#L409-L423@fd4b7e6693a274649c574af04aefd45723b2defe",
      "evidence/holmes/bun-test-og58-no-wasm.stderr.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "INFERENCE"
    ],
    "decision_relevance": "Withdrawn after the follow-up clarification was verified. Issue 565 consumer values remain matched.",
    "disclosure": "DISCLOSED in CON01 because",
    "disposition": "ACCEPTED",
    "id": "F-8",
    "impact": "Repaired as a clarification. A first-release producer would still write examined unknown for unknown kind sampled; the fixture now says it is a later producer.",
    "intentionality": "UNKNOWN",
    "mechanism": "Round 1: CON01 did not name the later kind's group. At this head because names a future producer that knows sampled in the examined, answer coarser group. Consumer values still match Table 3a-v row 1.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:conformance/og/OG-58/tables/consumer-table-3a-v.json#L8-L18@fd4b7e6693a274649c574af04aefd45723b2defe",
      "repo:docs/rfc/0001-contracts.md#L288@fd4b7e6693a274649c574af04aefd45723b2defe"
    ],
    "status": "WITHDRAWN"
  }
]
```
