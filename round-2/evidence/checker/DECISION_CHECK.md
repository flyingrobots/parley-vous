# Decision check

Reviewer basis: SEQUENTIAL_SELF_CHECK.
Prior exposure: this checker is the same sequential context that wrote Watson, Holmes and Moriarty testimony. Freshness is not claimed.
Author overlap: this reviewer did not author the change. The filing account is the PR author.
Manner: plain voice.
Case input: `case.json` sha256 of canonical form `727f824e8723a4e67e87e98dbb09e2c0a59d39be0ae2d39c22c68984332be59d`.
Draft decision examined: READY.
Head: `30293426c3f45ed3b59fa49619c1c5886675fa7f`.
Review basis: DELTA_ANCESTOR from `259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276`.

## Decision obligations

| ID | Result | Evidence |
| --- | --- | --- |
| Spec states domains, framing, Table 7a, manifest | HOLDS | Spec blob unchanged from 259fd6c2; §2.4–§2.5 present; identity spec test passed |
| Required hand-written vectors | HOLDS | 40 receipt and 26 manifest rows |
| Three oracles produce every value | HOLDS | Oracle JSONL matched corpus with 0 mismatches; identity suite 10 pass |
| Three runs at one commit; PR names authors | HOLDS with FOLLOW_UP F-8 | Identity suite ran all three oracles at this head; README names authors. PR body does not |
| Libraries do not define the protocol | HOLDS | Identity change remains spec, corpus, oracles, tests, docs |
| Undecidable byte-level input not reported as not_framed or invalid | HOLDS | Lone-surrogate default framed/undecided; `--no-lone-surrogates` framing undecided |
| Lone-surrogate ruling | HOLDS | Corpus line 32 unchanged; four default oracle runs |
| No identity encoding change from merge or being behind main | HOLDS | Identity files unchanged vs 259fd6c2; 9f345cee..0507d440 does not touch spec, contracts, or identity corpus; merge-tree with 0507d440 had no conflicts |
| Earlier CHANGES_REQUESTED product defects | HOLDS as closed in substance | `evidence/front/prior-findings-closure.md`; residuals F-5/F-6/F-7 |
| No open CRITICAL or HIGH | HOLDS | F-1..F-8 LOW FOLLOW_UP; F-9 WITHDRAWN |
| Cargo CI | UNRESOLVED as a merge-gate fact, not an identity-contract fail | Last snapshot still pending. Identity suite, check and typecheck passed in scratch |

## Material reassurances

| Claim | Result |
| --- | --- |
| Oracles match corpus | HOLDS. `evidence/moriarty/oracle-corpus-compare.txt` |
| `cat` removed from oracle.sh | HOLDS. Token scan |
| Merge kept both Unreleased changelog entries | HOLDS. CHANGELOG lines 20–21 |
| Prior CHANGES_REQUESTED verdict defects closed | HOLDS for named identity/reuse/framing defects. Residuals remain FOLLOW_UP |
| Being behind current main | HOLDS that identity claims are unchanged. OG-58 correctness was not re-reviewed |

## Required repairs

None. No REQUIRED_REPAIR finding. FOLLOW_UP repairs are proposed, not required for this decision. Adverse-consequence rule: F-1..F-8 do not force a wrong digest if the reader uses the corpus, spec and identity README.

## Probe dispositions

P-1, P-2, P-4, P-5, P-6 ARCHIVE: HOLDS.
P-3 MINIMIZE_THEN_PROMOTE: HOLDS as PROPOSED, not a validated maintained test. It does not block READY.

## Decision

READY HOLDS for the examined identity contract at this head.

Coverage limits that remain visible: sequential self-check; no fresh blind code pass; delta basis did not re-review merged main product behaviour except identity interaction; full local `bun test` not run; cargo CI pending at last snapshot.

Recommendation: issue as drafted.

No seeded cross-examination was assigned.
