# Decision check

Reviewer basis: SEQUENTIAL_SELF_CHECK.
Prior exposure: this checker is the same sequential context that wrote Watson, Holmes and Moriarty testimony. Freshness is not claimed.
Author overlap: this reviewer did not author the change. The filing account is the PR author.
Manner: plain voice.
Case input: `case.json` sha256 of canonical form `4652fd1b3aaa87ccbfa5eb6d2b1891b4d010ffb06b0805f3f79e03038f08af23`.
Draft decision examined: READY.
Head: `259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276`.

## Decision obligations

| ID | Result | Evidence |
| --- | --- | --- |
| Spec states domains, framing, Table 7a, manifest | HOLDS | `spec/parley-vous-v0.3.md` §2.4–§2.5; identity spec test passed |
| Required hand-written vectors | HOLDS | 40 receipt and 26 manifest rows; identity README; OG fixtures present |
| Three oracles produce every value | HOLDS | Saved oracle JSONL matched corpus with 0 mismatches; identity suite 10 pass |
| Three runs at one commit; PR names authors | HOLDS with FOLLOW_UP F-8 | Identity suite runs all three oracles at this head; README names authors. PR body does not. Body staleness is not a wrong identity. |
| Libraries do not define the protocol | HOLDS | Diff is spec, corpus, oracles, tests, docs. No production encoder. |
| Undecidable byte-level input not reported as not_framed or invalid | HOLDS | Lone-surrogate default framed/undecided; `--no-lone-surrogates` framing undecided |
| Lone-surrogate ruling | HOLDS | Corpus line 32; four default oracle runs; OG-45 expected structural_validity undecided |
| No schema version move | HOLDS | Diff names no `schemas/` path |
| No open CRITICAL or HIGH | HOLDS | Findings F-1..F-8 LOW FOLLOW_UP; F-9 WITHDRAWN |
| Local bun test | HOLDS as a coverage limit, not a product fail | Local bun test failed on missing wasm. CI checks reported 2111/0/11. Identity suite, check and typecheck passed locally. |

## Material reassurances

| Claim | Result |
| --- | --- |
| Oracles match corpus | HOLDS. `evidence/front/oracle-corpus-compare.txt` |
| Independent V1 and lone-surrogate hashes | HOLDS. Executed SHA-256 |
| `cat` removed from oracle.sh | HOLDS. Token scan |
| Prior CHANGES_REQUESTED verdict defects closed | HOLDS for named identity/reuse/framing defects. Residuals F-5/F-6/F-7 remain FOLLOW_UP |
| Merge-tree with origin/main | HOLDS. Exit 0, no conflict markers |

## Required repairs

None. No REQUIRED_REPAIR finding. FOLLOW_UP repairs are proposed, not required for this decision. Adverse-consequence rule: F-1..F-8 do not force a wrong digest if the reader uses the corpus, spec and identity README.

## Probe dispositions

P-1..P-5, P-7, P-10, P-11 ARCHIVE: HOLDS.
P-5 faulty probe ARCHIVE: HOLDS.
P-6, P-8, P-9 MINIMIZE_THEN_PROMOTE: HOLDS as PROPOSED, not validated maintained tests. They do not block READY because the requested decision does not depend on graduating them.

## Decision

READY HOLDS for the examined identity contract at this head.

Coverage limits that remain visible: sequential self-check; no fresh blind code pass; local full `bun test` failed; CI bun test is REPORTED; earlier Baker Street case files were not recovered.

Recommendation: issue as drafted.

No seeded cross-examination was assigned.
