<!-- case-input-sha256: 1b0c4a3f94e1162cf3bcef2880a2dbb65d347af1bfc0c0f864dde781a7bc7941 -->

# Errata

## Recorded corrections

```json
[
  {
    "affected_decisions": "none; READY unchanged",
    "correction": "The transcript is now saved at evidence/front/gh-pr-checks.txt. The checker independently re-read GitHub and found the sealed head jobs successful. C-12 remains SUPPORTED.",
    "evidence": "$TMPDIR/… $TMPDIR/…",
    "id": "E-1",
    "original_assertion": "Draft C-12 cited a front-office gh pr checks read of 76e5d1f2 without a saved transcript in the case store.",
    "reason": "Checker proposed errata E-C-1.",
    "timestamp": "2026-12-19T13:36:00Z"
  },
  {
    "affected_decisions": "none; READY unchanged if the limit stays visible",
    "correction": "C-11 remains SUPPORTED only as a shape fixture of the configured fetch-depth control, with the recorded limit that the fixture does not observe the checkout tree. The issued decision keeps that limit.",
    "evidence": "issue 470 snapshot; REL-8 comment; fixture source; C-10",
    "id": "E-2",
    "original_assertion": "C-11 SUPPORTED can be read as the fixture observing actions/checkout resulting history.",
    "reason": "Checker proposed errata E-C-2.",
    "timestamp": "2026-12-19T13:36:00Z"
  }
]
```
