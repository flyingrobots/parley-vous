<!-- case-input-sha256: 941499ea6a610074dcbc2feb49e256c708beb3cabef54af576a64ad8453fcd05 -->

# Errata

## Recorded corrections

```json
[
  {
    "affected_decisions": "None. Head identity was never in doubt.",
    "correction": "The sealed digest is the exact UTF-8 pull-request description from the GitHub API, 1553 bytes. jq and some CLI exports append a trailing newline, producing the 1554-byte digest. The current API body still matches the seal.",
    "evidence": "front-office API body hash after Holmes testimony",
    "id": "E-1",
    "original_assertion": "Holmes H-C-1 and handling event: packet pr_body_sha256 ae58c4ae... did not match the GitHub body retrieved as 1554 bytes, SHA-256 85006f59...",
    "reason": "Export artifact, not a body change.",
    "timestamp": "2026-12-19T07:40:00Z"
  },
  {
    "affected_decisions": "Filing round number and prior-verdict preservation. Product findings were adjudicated from this case's evidence, not by repeating the prior verdict.",
    "correction": "After initial testimony was frozen, the front office found a public Review 1 READY at the same head, case pr-658-b241259a. This examination is a user-requested FULL reassessment of that unchanged head and is filed as series round 2. Investigators were not given the prior case. The original round-1 header remains the inquiry packet header.",
    "evidence": "prior/case.md SHA-256 425f2f8eff1ede55e4fabec5d55705485b0bbd1d3c64f6333944dc96634c98d7; PR comment 7862991956",
    "id": "E-2",
    "original_assertion": "This case was opened and commissioned as series round 1 with prior_case NONE.",
    "reason": "Series bookkeeping discovered after freeze; heads identical, so FULL is the permitted basis.",
    "timestamp": "2026-12-19T07:40:00Z"
  },
  {
    "affected_decisions": "None by itself.",
    "correction": "The front office inspected incomplete Moriarty probe outputs before MORIARTY.md existed. Testimony was later frozen from the completed paper. That is a coverage and separation limit, not a change to the probe results.",
    "evidence": "case history",
    "id": "E-3",
    "original_assertion": "Front-office synthesis waited for frozen Moriarty testimony.",
    "reason": "Disclose actual exposure.",
    "timestamp": "2026-12-19T07:40:00Z"
  },
  {
    "affected_decisions": "RUL-4 process sentences and DEC-1 issued text. Product READY remains a separate conclusion after revision and recheck.",
    "correction": "At the first decision check and the front-office recheck, PR #658 is MERGED at 2026-12-19T07:30:06Z with merge commit 99e487a4dffcf09b131b2913b1f80733475bde09; head remains b241259a2dcdb696a19b5408030efa4694fc69d8; reviewDecision is empty; CodeRabbit's review on a4de3672 is DISMISSED. Issue #628 is CLOSED. Holmes's inquiry-time CHANGES_REQUESTED observation is historical. The sealed-head product examination is unchanged.",
    "evidence": "gh pr view 658; gh api pulls/658/reviews; gh issue view 628; checker DECISION_CHECK.md E-C-1",
    "id": "E-4",
    "original_assertion": "RUL-4 draft: GitHub still shows CHANGES_REQUESTED from CodeRabbit on earlier commit a4de3672. This review does not dismiss that review. Merge remains the code owner's act.",
    "reason": "GitHub state changed after the draft ruling was written. The first checker failed RUL-4 and DEC-1 on those stale process sentences.",
    "timestamp": "2026-12-19T07:42:00Z"
  },
  {
    "affected_decisions": "Series round number, prior_case, and public filing path. Product READY remains a separate conclusion.",
    "correction": "At issue time GitHub already showed Review 2 READY, case pr-658-r2, filed at 2026-12-19T07:37:57Z on the same head. This checked examination is filed as series round 3. prior_case is now pr-658-r2. Product findings and READY are unchanged. Finding IDs in this case are this examination's IDs; prior round 2 used F-2 for a withdrawn drain oracle, while this case's F-2 is the handled-interrupt shape.",
    "evidence": "PR comment 7862991956 changelog Review 2; evidence branch baker-street/pr-658 round-2/; $TMPDIR/…",
    "id": "E-5",
    "original_assertion": "This examination is filed as series round 2 after public Review 1, case pr-658-b241259a, at the same head.",
    "reason": "A later public round appeared after this case's decision check and before filing.",
    "timestamp": "2026-12-19T07:40:34Z"
  }
]
```
