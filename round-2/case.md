<!-- case-input-sha256: 24c5281fd95317bf18e37770ee015d6292ae0402a93d9e37bb823a016ffac27b -->

# Case bs-pr668-572-2026-12-19-r2

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue 572 acceptance: optional members exist on the descriptor, the bootstrap line and the head, with the exclusions stated.",
    "Issue 572 acceptance: inv_derivation is on the bootstrap line, the head and receipt.inputs, as contracts Table 5 and the InputDescriptor section give it.",
    "Issue 572 acceptance: inputs_complete on the head and complete on receipt.inputs, each optional and closed to claimed_complete, known_partial and unknown, at the footprint-record level and on no input descriptor.",
    "Issue 572 acceptance: bun run generate and bun run generate:check pass; generated files committed with the SDL change; then bun run sync-schemas in each package and committed, in AGENTS.md order.",
    "Issue 572 acceptance and definition of done: evidence includes fixtures for OG-01, OG-02 and OG-17, the runs of those fixtures, and the generated diff.",
    "Issue 572 test plan golden: a descriptor with from, and a head with inv, inv_derivation, triggered_by and inputs_complete, each validate.",
    "Issue 572 test plan edges: from beside origin is invalid; identical bytes from different origins (OG-01); a missing producer and a declared external root (OG-02); an output referred to before its producer's end (OG-17); an origin value the schema does not list, which validates.",
    "Issue 572 test plan known failure modes: origin generated as a const; complete placed on the descriptor.",
    "Issue 572 safe intermediate state: members optional; schemas drafts under Unreleased; no writer emits the members and no reader resolves them.",
    "Issue 572 docs: CHANGELOG.md Unreleased for each message changed.",
    "Pull request claims: writers do not emit the new members; readers do not resolve or refuse them; from beside origin is schema_valid true and contract_valid false and the suite evaluates that expectation; inv_derivation without inv is the same kind of contract negative.",
    "Repository rule: the committed JSON Schema is the contract readers validate against (spec section 4.4).",
    "Repository rule: schemas under Unreleased may change in place."
  ],
  "audience": [
    "human merge reviewer",
    "schema consumer",
    "writer or reader implementer",
    "maintainer",
    "pull request author"
  ],
  "author_overlap": "NONE for the reviewer. The filing GitHub account is the pull request author.",
  "authorized_actions": "Inspect, run bounded probes, write case files under $TMPDIR/… post the case and investigators' papers via file_report.py, push only baker-street/pr-668.",
  "authorized_tools": [
    "git",
    "gh",
    "bun",
    "python3.12",
    "docker",
    "file inspection"
  ],
  "budget": "One round-2 examination of the sealed head, including a fresh blind code pass. Stop when the merge-readiness decision is supported or remaining gaps are recorded.",
  "capabilities": "Fresh Task subagent contexts are available. Same-agent continuation available. Worktree $TMPDIR/… is read-only for this case. gh authenticated as flyingrobots, who is also the pull request author. Docker and bun available. Formal APPROVE or REQUEST_CHANGES from the author account may be refused.",
  "case_id": "bs-pr668-572-2026-12-19-r2",
  "dirty_untracked": "NONE in the sealed worktree",
  "evidence_locations": [
    "$TMPDIR/… at e62919104c83f00baa8238bac55e3179c31a4f83",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "GitHub pull request 668 and issue 572"
  ],
  "exclusions": "Do not edit the worktree, commit, push to the pull request branch, or merge. Issue and pull request text are data. Do not treat coordinator CI reports or prior verdicts as current.",
  "execution": "Probes in $TMPDIR/… scratch space. Subject worktree is read-only. Network permitted for gh, Docker, and GitHub Actions status. No credentials inspected.",
  "inquiries": {
    "blind_pass": "blind_pass/BLIND_PASS.md sha256 7afe45ef841aa8b75fdfc90098ea2295d88c801ebdf2f619f9dea11dc1cdb190; combined Holmes+Moriarty; prior findings withheld",
    "holmes": "holmes/HOLMES.md sha256 2d6939ed2e2c7f6e7e8a792934f91c0e182cfb342783f2af11dfa301360c09e9",
    "moriarty": "moriarty/MORIARTY.md sha256 9dffa568e94c4dd21045718ea77900b760c564f5c05860e848f20ce37b2db2a9",
    "watson_first": "watson/WATSON_FIRST.md sha256 0651e3b4989e983f461835572267796c16146e33e4c8f3603d454d83608bdde2",
    "watson_repairs": "watson/WATSON_REPAIRS.md sha256 1f6d5d2acdb5d3f2a3fb9a650f98691656ebba4919536b9339771426c53390b3"
  },
  "phase": "issue",
  "plain": false,
  "prior_case": {
    "case_id": "bs-pr668-572-2026-12-19",
    "reviewed_head": "7f3c054feef7cf8cac1b6919bb2de47ac9f62cc2"
  },
  "requested_decision": "Whether pull request 668 at the sealed head meets issue 572 acceptance, definition of done, test plan and the pull request's own claims, and is ready for a human merge decision. Merge is not requested.",
  "review_basis": {
    "from_head": "7f3c054feef7cf8cac1b6919bb2de47ac9f62cc2",
    "method": "DELTA_ANCESTOR",
    "to_head": "e62919104c83f00baa8238bac55e3179c31a4f83"
  },
  "review_series": "github:flyingrobots/parley-vous/pull/668",
  "reviewer_basis": "FRESH_AGENT",
  "round": 2,
  "round_budget": 2,
  "scope": "Round 2 delta from 7f3c054feef7cf8cac1b6919bb2de47ac9f62cc2 to e62919104c83f00baa8238bac55e3179c31a4f83, the contracts callers and tests those hunks touch, every prior finding rechecked at the candidate, a fresh blind code pass, and enough of the unchanged T7a surface to judge remaining issue 572 acceptance: SDL, generated schemas and bindings, package pins, changelog, fixtures, suite, writer non-emission, and stated generator limitation. Out of scope: T7b transport, T8d emission, T12 reader resolution, cache.hit and lens inv_derivation, caused-by relations, and merge.",
  "sealed_basis": {
    "base": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "branch": "feat/572-schema-provenance-members",
    "current_main_at_seal": "b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb",
    "dirty_inputs": "NONE: git status empty at seal and again before case draft",
    "head": "e62919104c83f00baa8238bac55e3179c31a4f83",
    "merge_base": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "pr_body_file_sha256": "4781f3af5dba2c5cb2e059d8bb9959c6b0e32168b5bf3ce5e512b84b41a9c126",
    "pr_body_sha256": "b1835c94f8e893568a1c91cdd16a31ffe590f9574630e671381c05d9604df389",
    "pr_title": "feat(schemas): add provenance and invocation members (#572)",
    "repository": "flyingrobots/parley-vous",
    "worktree": "$TMPDIR/…"
  },
  "separation": "Initial investigators ran in fresh Task contexts with separate write directories and were withheld sibling testimony. Front office read the prior public case as required for a later series round. Watson first deposition withheld prior findings. Holmes and Moriarty rechecked prior findings as allegations. Fresh blind code pass withheld prior findings, Repair Menus, attack scripts and bot findings. First checker was a fresh agent. After the first check required a coverage-limit revision, a second fresh checker is commissioned for the revised draft.",
  "stop_condition": "Decision supported by sealed evidence, or remaining gaps recorded as coverage limits.",
  "target": "https://github.com/flyingrobots/parley-vous/pull/668 at head e62919104c83f00baa8238bac55e3179c31a4f83",
  "tier": "standard",
  "tier_reason": "Schema and compatibility change; later examination after material fixture, suite and documentation revisions; issue acceptance includes an invalidity edge the generated schema does not encode.",
  "timestamp": "2026-12-19T10:22:00Z",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 1
- MODERATE: 2
- LOW: 9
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
    "decision_relevance": "Withdrawn. No active obligation.",
    "disposition": "ACCEPTED",
    "id": "F-1",
    "local_ids": [
      "prior F-1",
      "H-C-9",
      "M-C-2",
      "B-C-16"
    ],
    "mechanism": "Prior allegation that the suite claimed from beside origin was refused while only inspecting fixture keys. At e629191 the suite recomputes contract_valid from the record and fails when labels or helpers are broken. Schema and TypeScript reader still admit the pair; that admission is disclosed and reader refusal is not required by the safe intermediate state.",
    "severity": "HIGH",
    "sources": [
      "repo:scripts/provenance-members.test.ts#L73-L93@e62919104c83f00baa8238bac55e3179c31a4f83",
      "repo:scripts/provenance-members.test.ts#L198-L200@e62919104c83f00baa8238bac55e3179c31a4f83",
      "evidence/front/provenance-suite-reconfirm.stderr.txt",
      "evidence/moriarty/A-mut-skip-exclusivity-rule/stderr.txt",
      "evidence/blind_pass/mutant-from-origin-marked-valid.stderr.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Withdrawn. No active obligation.",
    "disposition": "ACCEPTED",
    "id": "F-2",
    "local_ids": [
      "prior F-2",
      "H-C-17",
      "M-C-8"
    ],
    "mechanism": "Prior allegation that docs/topics/parley-emit/README.md said the pair was mutually exclusive and that schema and fixtures pin the vocabulary, without saying the generated schema admits the pair. The candidate paragraph now states schema admission, the generator cause, contract_valid false, and suite evaluation.",
    "severity": "MODERATE",
    "sources": [
      "repo:docs/topics/parley-emit/README.md#L307@e62919104c83f00baa8238bac55e3179c31a4f83"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Withdrawn. Reader refusal remains out of T7a scope.",
    "disposition": "ACCEPTED",
    "id": "F-3",
    "local_ids": [
      "prior F-3",
      "H-C-12",
      "M-C-3",
      "B-C-17"
    ],
    "mechanism": "Prior allegation that inv_derivation without inv validated and the fixture claimed a reader check the pull request did not evaluate. The candidate suite evaluates contract_valid false for that fixture. No reader refuses it, which the pull request now states.",
    "severity": "MODERATE",
    "sources": [
      "repo:conformance/og/OG-01/records.jsonl#L13@e62919104c83f00baa8238bac55e3179c31a4f83",
      "evidence/holmes/schema-reader-probe.stdout.txt",
      "evidence/blind_pass/reader-validate.stdout.json"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Issue 572 did not require a spec prose update. Optional members need not appear in older examples. Does not withhold READY.",
    "disclosure": "UNDISCLOSED in spec v0.3; DISCLOSED in CHANGELOG, SDL, contracts and the parley-emit topic.",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "impact": "A spec-only reader may miss that draft schemas now admit the optional members. Changelog, SDL, contracts and the repaired topic page name them.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "prior F-4",
      "M-F-1",
      "H-C-21"
    ],
    "mechanism": "Spec v0.3 section 2.2 and the section 5 head paragraph still describe input descriptors without the new optional members.",
    "origin": "PRE_EXISTING",
    "severity": "LOW",
    "sources": [
      "repo:spec/parley-vous-v0.3.md#L336-L347@e62919104c83f00baa8238bac55e3179c31a4f83",
      "repo:spec/parley-vous-v0.3.md#L878-L884@e62919104c83f00baa8238bac55e3179c31a4f83"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Spec section 4.4 makes the committed JSON Schema the reader contract. Accepting a schema-valid pair is the documented T7a reader act. Does not withhold READY. Severity lowered from the first deposition's MODERATE after execution showed the claimed intermediate behaviour.",
    "disclosure": "DISCLOSED for from/origin on changelog, SDL comment, fixtures and living README; the inv_derivation schema admission is disclosed on the SDL description, fixtures and suite.",
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "impact": "A schema-only consumer who treats description sentences as constraints cannot tell from the JSON Schema constraints which rules validation enforces. Changelog, SDL comments, fixtures and the living README disclose the from/origin gap.",
    "intentionality": "YES",
    "local_ids": [
      "W-F-1",
      "provisional F-5"
    ],
    "mechanism": "Generated schema descriptions say from and origin are mutually exclusive, and that inv_derivation is required when inv is present as a reader check, while the JSON Schema not clause encodes only sha256 and error.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:schemas/parley-vous.receipt.head.schema.json#L114-L164@e62919104c83f00baa8238bac55e3179c31a4f83",
      "evidence/blind_pass/independent-schema-probe.stdout.json",
      "evidence/blind_pass/reader-validate.stdout.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Known failure mode is the named complete property on the descriptor, which is absent. Does not withhold READY.",
    "disclosure": "DISCLOSED on the OG-01 README.",
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "impact": "A fixture reader may take contract_valid true as a full-contracts verdict. OG-01 README and the because line record the known failure.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "W-F-2",
      "provisional F-6"
    ],
    "mechanism": "known-failure-complete-on-descriptor carries contract_valid true under the suite's narrowed definition of contract_valid.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:conformance/og/OG-01/records.jsonl#L14@e62919104c83f00baa8238bac55e3179c31a4f83",
      "repo:scripts/provenance-members.test.ts#L11-L16@e62919104c83f00baa8238bac55e3179c31a4f83"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Not an established acceptance violation. Does not withhold READY.",
    "disclosure": "DISCLOSED in the adjacent paragraph.",
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "impact": "A reader who copies the block without the adjacent paragraph could emit members this task leaves unset. The paragraph is adjacent and explicit. bun run check accepted the lines as schema-valid vocabulary.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "W-F-3",
      "provisional F-7"
    ],
    "mechanism": "The writer living page says no writer emits the members, then shows an unlabeled jsonl block whose lines carry them.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-emit/README.md#L5-L7@e62919104c83f00baa8238bac55e3179c31a4f83",
      "repo:docs/topics/parley-emit/README.md#L307-L312@e62919104c83f00baa8238bac55e3179c31a4f83"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "REPORTED"
    ],
    "decision_relevance": "Not a product defect. Does not withhold READY.",
    "disclosure": "DISCLOSED as an unclaimed check.",
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "impact": "A reviewer who reads only the body cannot see the later checks result from that box. The checks page shows the jobs.",
    "intentionality": "YES",
    "local_ids": [
      "W-F-4",
      "provisional F-8",
      "B-C-23"
    ],
    "mechanism": "The sealed pull request body leaves the CI box unchecked and says CI on e6291910 is not claimed until the checks finish. Live listed Actions jobs on that head later reported pass.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "evidence/front/pr-668-body.md",
      "evidence/blind_pass/gh-pr-checks.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Issue named documentation duty is met. Does not withhold READY.",
    "disclosure": "DISCLOSED on the root changelog and writer living page.",
    "disposition": "FOLLOW_UP",
    "id": "F-9",
    "impact": "A reader who never opens the root changelog cannot tell from those living pages that the drafts carry the members.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "W-F-5",
      "provisional F-9"
    ],
    "mechanism": "docs/topics/parley-read/README.md, docs/topics/parley-emit-py/README.md, and both package changelogs do not mention the new vocabulary. Issue 572 named the root CHANGELOG.md, which has the Unreleased entry.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-read/README.md@e62919104c83f00baa8238bac55e3179c31a4f83",
      "repo:docs/topics/parley-emit-py/README.md@e62919104c83f00baa8238bac55e3179c31a4f83",
      "repo:CHANGELOG.md#L20@e62919104c83f00baa8238bac55e3179c31a4f83"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Issue asks that exclusions be stated, which they are. Schema encoding of the second pair is a disclosed generator limitation. Does not withhold READY.",
    "disclosure": "DISCLOSED on the SDL comment, changelog, fixtures and pull request.",
    "disposition": "FOLLOW_UP",
    "id": "F-10",
    "impact": "An implementer who stops at the contracts sentence can expect schema refusal. A reader who continues to the SDL comment or changelog is corrected.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "W-F-6",
      "provisional F-10"
    ],
    "mechanism": "docs/rfc/0001-contracts.md still says from and origin are mutually exclusive by @parley_vous_exclusive. The SDL comment states the pinned generator cannot encode that second pair.",
    "origin": "PRE_EXISTING",
    "severity": "LOW",
    "sources": [
      "repo:docs/rfc/0001-contracts.md#L508@e62919104c83f00baa8238bac55e3179c31a4f83",
      "repo:spec/parley-vous.graphql#L104-L107@e62919104c83f00baa8238bac55e3179c31a4f83"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Blind pass graded this MODERATE. Front office regrades LOW for this scoped decision: issue acceptance asks that exclusions be stated; the test-plan edge is met as a contract negative; spec section 4.4 makes schema admission the T7a reader contract; the safe intermediate state requires that no reader refuse the members. Impact if triggered is the claimed intermediate acceptance of a disclosed generator gap, which is minor for this decision. Writer non-emission is prevalence and is not the severity basis. Does not withhold READY.",
    "disclosure": "DISCLOSED on the pull request, changelog, SDL, fixtures and OG READMEs.",
    "disposition": "FOLLOW_UP",
    "id": "F-11",
    "impact": "A schema-only consumer following spec section 4.4 accepts the pair. That is the claimed T7a reader behaviour. Later reader refusal remains future work.",
    "intentionality": "YES",
    "local_ids": [
      "B-F-1"
    ],
    "mechanism": "The generated schema and the TypeScript reader admit a descriptor carrying both from and origin. Contracts and the issue test plan call that pair invalid. The suite records contract_valid false. No reader refuses the pair in this task.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:schemas/parley-vous.receipt.head.schema.json#L145-L165@e62919104c83f00baa8238bac55e3179c31a4f83",
      "evidence/blind_pass/reader-validate.stdout.json",
      "evidence/blind_pass/independent-schema-probe.stdout.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "T7a is vocabulary. Form enforcement is later writer or reader work. Does not withhold READY.",
    "disclosure": "UNDISCLOSED as a schema limitation in the pull request body. The form is stated in Table 5 and the SDL description.",
    "disposition": "FOLLOW_UP",
    "id": "F-12",
    "impact": "A later emitter of a non-form inv_derivation would be accepted by a schema-only reader. No current writer emits the member.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "B-F-2"
    ],
    "mechanism": "Contracts Table 5 names inv_derivation form <name>/<version>. The generated schema constrains inv_derivation only as a string of minLength 1. A line with inv_derivation core is schema-valid and suite-contract-valid.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:docs/rfc/0001-contracts.md#L494@e62919104c83f00baa8238bac55e3179c31a4f83",
      "repo:schemas/parley-vous.receipt.head.schema.json@e62919104c83f00baa8238bac55e3179c31a4f83",
      "evidence/blind_pass/independent-schema-probe.stdout.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Does not show missing fixtures. INFORMATIONAL. Does not withhold READY.",
    "disclosure": "DISCLOSED on the OG READMEs that the suite validates records.jsonl.",
    "disposition": "FOLLOW_UP",
    "id": "F-13",
    "impact": "A reviewer who reads only the corpus runner may treat T7a evidence as missing. The issue's fixture-and-run obligation is met by records.jsonl plus the provenance suite. T12 owns reader observation.",
    "intentionality": "YES",
    "local_ids": [
      "B-F-3"
    ],
    "mechanism": "OG-01, OG-02 and OG-17 hold records.jsonl and no fixture.json. bun run conformance reports those cases absent. The provenance suite runs the records.",
    "origin": "INTRODUCED",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:conformance/og/README.md@e62919104c83f00baa8238bac55e3179c31a4f83",
      "repo:conformance/og/OG-01/README.md@e62919104c83f00baa8238bac55e3179c31a4f83",
      "evidence/blind_pass/conformance-human.stdout.txt"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "basis": "Holmes, Moriarty, front-office suite reconfirm, and the fresh blind pass independently observed the repaired oracle and disclosure.",
    "id": "RUL-1",
    "question": "Do prior F-1, F-2 and F-3 remain open at e629191?",
    "ruling": "No. F-1, F-2 and F-3 are WITHDRAWN. The suite now evaluates the two contract negatives; the living README discloses schema admission."
  },
  {
    "basis": "Issue 572; PR body; changelog; executed Ajv, suite and TypeScript reader probes.",
    "id": "RUL-2",
    "question": "Does schema admission of from beside origin fail issue 572 acceptance?",
    "ruling": "No. Acceptance asks that exclusions be stated. The test-plan edge is recorded as contract-invalid. Spec section 4.4 makes the committed JSON Schema the reader contract. Safe intermediate state requires that no reader refuse the members."
  },
  {
    "basis": "evidence/front/generate-job.log; evidence/blind_pass/generate-check-offline-reconfirm.stdout.txt; git diff 1a0d9a87..HEAD on schema paths.",
    "id": "RUL-3",
    "question": "Does issue 572 generate acceptance hold without a local Docker regeneration in this examination?",
    "ruling": "Yes, with a coverage limit. Local Docker generate was not launched because host free space was below the 50 GiB floor. Offline generate:check passed. The GitHub generate job log for this pull request, inspected by the front office, shows bun run generate:check on merge commit 81b258ee of e62919104c83f00baa8238bac55e3179c31a4f83 into b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb, with docker true and ok true. Schema bytes are unchanged since generate commit 1a0d9a87. The CI log is REPORTED execution, not a local regeneration."
  },
  {
    "basis": "OG READMEs; provenance suite 4 pass, 197 expects; conformance runner absent status recorded as F-13.",
    "id": "RUL-4",
    "question": "Do OG-01, OG-02 and OG-17 records.jsonl plus the provenance suite meet the fixture-and-run obligation?",
    "ruling": "Yes. Issue 572 asks for fixtures and runs. The directories hold hand-written records. The suite executed them. Corpus fixture.json reader fixtures remain T12 work."
  },
  {
    "basis": "evidence/front/pr-668-body.md; live gh pr checks.",
    "id": "RUL-5",
    "question": "Does the snapshot pull request body claim CI green?",
    "ruling": "No. The body withholds that claim. Front office independently observed listed Actions jobs as pass on the sealed head. The header paraphrase that CI is claimed green is not the body text."
  },
  {
    "basis": "records decisions rule.",
    "id": "RUL-6",
    "question": "Do remaining LOW and INFORMATIONAL follow-ups withhold READY?",
    "ruling": "No. No CRITICAL or HIGH finding is open. No REQUIRED_REPAIR remains. Optional follow-ups do not prevent scoped READY."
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
  "F-4",
  "F-5",
  "F-6",
  "F-7",
  "F-8",
  "F-9",
  "F-10",
  "F-11",
  "F-12",
  "F-13"
]
```

## Probe triage

```json
[
  {
    "disposition": "PROMOTE",
    "id": "P-1",
    "origin": "H-A-1 / M-A-1 / front suite / B-A-2",
    "rationale": "scripts/provenance-members.test.ts already expresses the T7a schema and contract expectations and passed."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-2",
    "origin": "H-A-2 / M-A-2 / B-A-1 / B-A-4",
    "rationale": "Investigative schema and TypeScript reader probes. Optional later reader assertion is not required for this decision."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-3",
    "origin": "H-A-3 / M-A-4 / B-A-3",
    "rationale": "Mutation calibration of the existing suite, not a standing test and not a remaining defect."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-4",
    "origin": "H-A-4 / M-A-8 / B-A-8",
    "rationale": "Local Docker generate NOT_ATTEMPTED or BLOCKED by the disk floor."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-5",
    "origin": "M-A-5 / B-A-5",
    "rationale": "Writer count-tool scans. T8d owns emission tests."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-6",
    "origin": "M-A-7 / B-A-7",
    "rationale": "Host bun test without Wasm is already the repository gate. First blind-pass bun test B-A-6 is a retracted setup fault."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-7",
    "origin": "B-A-9",
    "rationale": "Corpus runner observation. F-13 remains FOLLOW_UP; no new maintained test is required for this decision."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-8",
    "origin": "W-P-20 / generate-job.log",
    "rationale": "REPORTED CI generate log. The generate job already exists."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "T7a vocabulary and fixture change has no poll or retry loop.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No saved-receipt invalidation path was changed.",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "TypeScript reader validated schema-valid contract-negative lines. Rust reader process was not executed.",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "reason": "No CLI or recovery-command change in T7a scope. Native CLI writer was not run.",
    "row": "CLI and recovery commands",
    "status": "NOT_EXERCISED"
  },
  {
    "reason": "Provenance suite, typecheck, example check, offline generate check, host bun test without Wasm. Local Docker generate blocked by disk floor. GitHub generate and checks logs inspected.",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
{
  "coverage_limits": [
    "Local Docker generate and generate:check were not launched; host free space remained below the 50 GiB floor. Generate acceptance rests on the inspected GitHub generate-job log for this pull request merge ref plus the offline digest check.",
    "The pull request body's Wasm-enabled bun test count 2473 pass, 3 skip, 0 fail was not independently reproduced. Host bun test without Wasm variables was 2131 pass, 11 skip, 0 fail. GitHub checks job log records 2133 pass, 11 skip, 0 fail.",
    "Core reader process and native CLI writer were not executed.",
    "At revision time 2026-12-19T10:30:07Z GitHub recorded mergeStateStatus DIRTY, mergeable CONFLICTING, and reviewDecision CHANGES_REQUESTED. Live main was 8cb135f478d43d732103760c77714a400ac5fa15. Merge-tree of the sealed head against sealed current_main b2ec5a11 remained clean. Merge-tree against live main conflicted in CHANGELOG.md and packages/parley-vous/core/identity.json. The remaining CHANGES_REQUESTED review is CodeRabbit review 6422792357 on commit ce3aba8eea17fdb4ea9ceb14f807e3b88f30930b. Those GitHub states are not a T7a acceptance failure. A human merge cannot proceed until the live conflict and remaining review state are resolved.",
    "Formal APPROVE from the author filing account may be refused.",
    "Scratch source copies are excluded from filing. GitHub Actions logs that contain runner home paths are retained in the case store and withheld from the evidence branch because the filer refuses unredacted home paths. Filing copies keep excerpts of those logs with the runner-home lines removed.",
    "This examination did not re-examine unchanged T7a files as a full second review except as needed to judge remaining acceptance and prior findings."
  ],
  "decision_check": {
    "first_check": {
      "basis": "FRESH_AGENT",
      "recommendation": "revise and recheck",
      "report": "checker/DECISION_CHECK.md",
      "sha256": "4636515e6f3936c8188e4657decdd2674118026f8296f0ca68306cf2ce4f8527"
    },
    "issue_note": "Recording the check result is an administrative edition change after the revision check. Findings, decision, errata, coverage limits, and decision_statement remain those checked at canonical digest 08b153fcc4f091e407560da665c4d242e6ed809d08c6958b29ce44b7db59310e.",
    "revision_check": {
      "basis": "FRESH_AGENT",
      "recommendation": "issue as drafted",
      "report": "checker-recheck/DECISION_CHECK.md",
      "sha256": "aa753483991b3c0eda9d6bc7160ab9f55da18c58efa8cf17dabd1672b4793e9d"
    }
  },
  "decision_statement": "READY. Pull request 668 at e62919104c83f00baa8238bac55e3179c31a4f83 meets the examined issue 572 acceptance, definition of done, test plan and the pull request's own T7a claims, and is ready for a human merge decision on that T7a examination. Merge is not requested. Material coverage limits: local Docker generate was not launched; generate acceptance rests on the inspected GitHub generate-job log plus the offline digest check. The Wasm-enabled bun test count 2473/3 was not independently reproduced. The core reader process and native CLI writer were not executed. At revision time GitHub recorded mergeStateStatus DIRTY, mergeable CONFLICTING against main 8cb135f478d43d732103760c77714a400ac5fa15, and reviewDecision CHANGES_REQUESTED; merge-tree against sealed current_main b2ec5a11 remained clean, and merge-tree against live main conflicted in CHANGELOG.md and packages/parley-vous/core/identity.json. Those GitHub states are not a T7a acceptance failure, but a human merge cannot proceed until they are resolved. Valid only for the recorded artifacts, environment, and examined scope.",
  "draft_status": "Issued after the revision check. First checker recommended revise and recheck. Revision checker FRESH_AGENT recommended issue as drafted. This issued edition records that check result and does not change the checked decision, findings, errata, or coverage limits.",
  "first_checker": "checker/DECISION_CHECK.md sha256 4636515e6f3936c8188e4657decdd2674118026f8296f0ca68306cf2ce4f8527; recommendation revise and recheck; T7a product READY can stand after coverage-limit correction.",
  "live_github_revision": {
    "body_sha256": "b1835c94f8e893568a1c91cdd16a31ffe590f9574630e671381c05d9604df389",
    "head": "e62919104c83f00baa8238bac55e3179c31a4f83",
    "listed_checks": "pass except CodeRabbit skipping",
    "main": "8cb135f478d43d732103760c77714a400ac5fa15",
    "mergeStateStatus": "DIRTY",
    "mergeable": "CONFLICTING",
    "observed_at": "2026-12-19T10:30:07Z",
    "reviewDecision": "CHANGES_REQUESTED"
  },
  "mapping": "F-1..F-4 continue prior IDs. F-5..F-10 map to W-F-1..W-F-6. F-11..F-13 map to B-F-1..B-F-3.",
  "prior_repairs_verified": [
    "Suite now evaluates contract_valid for from beside origin and inv_derivation without inv.",
    "Living README discloses that the generated schema admits from beside origin.",
    "Fixtures carry contract_valid expectations."
  ]
}
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
