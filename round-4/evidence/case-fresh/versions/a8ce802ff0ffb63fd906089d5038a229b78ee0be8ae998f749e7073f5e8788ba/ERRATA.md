<!-- case-input-sha256: a8ce802ff0ffb63fd906089d5038a229b78ee0be8ae998f749e7073f5e8788ba -->

# Errata

## Recorded corrections

```json
[
  {
    "affected": "F-2 remains an oracle-strength follow-up, not a current disagreement.",
    "correction": "Corrected agreement JSON excludes envelope fields. Current HelloGreeting fields agree.",
    "evidence": "investigators/moriarty/evidence/sdl-schema-agreement-corrected.json",
    "id": "E-1",
    "original": "Moriarty first SDL oracle treated SchemaRef id and version as HelloGreeting fields and reported disagreement.",
    "reason": "Faulty probe cannot support an accusation.",
    "timestamp": "2026-12-19T09:20:00Z"
  },
  {
    "affected": "Packed identity claims rest on isolated probes and the maintained test.",
    "correction": "That listing run is not an isolated-history witness. Front-office CLI probes used isolated HOME and XDG_STATE_HOME.",
    "evidence": "investigators/moriarty/evidence/listing-history-side-effect.txt",
    "id": "E-2",
    "original": "Moriarty listing probe inherited login HOME and XDG and appended a history line.",
    "reason": "Faulty isolation.",
    "timestamp": "2026-12-19T09:20:00Z"
  },
  {
    "affected": "CLI claims use the later Python matrix.",
    "correction": "The packed tool was then run by front/probes/cli/run-cases.py. The failed shell attempt is setup failure, not a product result.",
    "evidence": "front/probes/cli/run-cli-matrix.sh",
    "id": "E-3",
    "original": "Front-office CLI matrix script failed after a successful pack and build because zsh treats status as read-only.",
    "reason": "Failed setup is neither a passing test nor diagnostic RED.",
    "timestamp": "2026-12-19T09:20:00Z"
  }
]
```
