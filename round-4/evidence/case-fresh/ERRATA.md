<!-- case-input-sha256: 2761979d3fa7fbb41d277f9688f3be9a16f1794fa1845df59e36e8ab08e3b6c9 -->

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
  },
  {
    "affected": "F-12 remains CONFIRMED FOLLOW_UP LOW. Decision unchanged.",
    "correction": "The page states --help and --schema, not -h. The test runs neither --help nor -h.",
    "evidence": "README line 62; test lines 245-284",
    "id": "E-4",
    "original": "F-12 mechanism said the page now states those discovery exceptions for --help or -h.",
    "reason": "Checker CE-1. The original mechanism attributed a -h documentation statement to a page that does not name -h.",
    "timestamp": "2026-12-19T09:35:00Z"
  },
  {
    "affected": "Decision unchanged.",
    "correction": "Status EXERCISED, with the named limit that full bun test was not run.",
    "evidence": "case.json coverage_matrix",
    "id": "E-5",
    "original": "Coverage matrix Repository conventions status EXERCISED in part.",
    "reason": "Checker CE-2. Records name EXERCISED, NOT_EXERCISED, or INAPPLICABLE.",
    "timestamp": "2026-12-19T09:35:00Z"
  },
  {
    "affected": "F-1 remains WITHDRAWN. Decision unchanged.",
    "correction": "Cite the saved packed consumer tree front/probes/cli/work-20261219T0905/tool/node_modules/parley-vous.",
    "evidence": "front-office packed install observation recorded during CLI setup",
    "id": "E-6",
    "original": "F-1 source locator was informal.",
    "reason": "Checker CE-3.",
    "timestamp": "2026-12-19T09:35:00Z"
  },
  {
    "affected": "Decision remains READY for the examined head, labeled historical as a merge action because the merge already occurred. Post-merge packing was not executed.",
    "correction": "At issue, pull request 664 is MERGED. mergedAt 2026-12-19T09:17:57Z. origin/main is d930bed09d0ff04d64b7b2670d5402d995692472. The examined head remains 94338ef983c479c304643a978d9345187210e247.",
    "evidence": "gh pr view 664; git rev-parse origin/main",
    "id": "E-7",
    "original": "Draft and checker treated origin/main as 0507d440 and the pull request as open.",
    "reason": "Subject base identity advanced after the draft check. The sealed head did not change.",
    "timestamp": "2026-12-19T09:35:00Z"
  }
]
```
