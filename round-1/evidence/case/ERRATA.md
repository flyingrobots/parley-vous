<!-- case-input-sha256: 6d0b632b59bd0e3860bd5ee33df815107566d02978d46279674d223824ffa8c5 -->

# Errata

## Recorded corrections

```json
[
  {
    "affected_decisions": "None. The acceptance bar remains JSON by default and opt-in prose.",
    "correction": "Those rules are spec §1.1. §1.2 names stream roles. Spec v0.3 has no §1.6.",
    "evidence": "spec/parley-vous-v0.3.md headings",
    "id": "E-1",
    "original_assertion": "Opening header acceptance criteria cited spec §1.2 for JSON Lines by default and --human opt-in.",
    "reason": "Heading check of spec/parley-vous-v0.3.md during Holmes.",
    "timestamp": "2026-12-19T07:06:19Z"
  },
  {
    "affected_decisions": "The draft READY was not issued from the defective edition. Recheck required.",
    "correction": "Acceptance criteria restored: §1.1 once, and §3.4 exit statuses including sink failure status 4.",
    "evidence": "papers first edition CASE_FILE.md acceptance_criteria",
    "id": "E-2",
    "original_assertion": "The first prepared case edition duplicated the §1.1 criterion and omitted spec §3.4.",
    "reason": "A criterion rewrite replaced every item starting with Spec, including §3.4.",
    "timestamp": "2026-12-19T07:06:19Z"
  }
]
```
