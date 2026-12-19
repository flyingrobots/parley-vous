# Current findings

Head examined: `9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6`.
Decision: CHANGES_REQUIRED.
Review basis: DELTA_ANCESTOR from `30293426c3f45ed3b59fa49619c1c5886675fa7f`.

Open HIGH finding F-10 prevents READY. Repairing F-10 is the path to READY. LOW follow-ups do not withhold READY by themselves.

## Required repair

**F-10. HIGH.** TypeScript and Python skip a sidecar defect when that `(source, receipt_unit)` was not file-observed and some other named receipt resolved. TypeScript also skips an unusable-path refusal in that condition. Bash keeps the defect and refuses the missing path. Spec §2.5 scopes a failed sidecar to the naming receipt. A scratch probe with stored-hex receipt `r1.jsonl`, a sidecar defect naming that receipt, and a second file-backed receipt whose sidecar resolved produced: Bash kept the defect; TypeScript and Python built a manifest without it. A second probe with `unit_state: missing` on the unobserved receipt: Bash and Python refused `sidecar_path_missing`; TypeScript built a manifest. The two-file-backed control kept the missing defect on all three oracles. The maintained identity suite stayed green because the corpus does not include this mix.

Repair: omit a sidecar defect only when that exact coordinate resolved. Do not treat an unobserved coordinate as resolved because another sidecar resolved. Refuse an unusable path even when another sidecar resolved. Add a three-oracle regression.

## CodeRabbit items on 1b33d60f

1. Skip the sequence-coverage gate when a line is partial: closed.
2. Determine sidecar membership independently of receipt reuse, scoped to the exact coordinate: closed for reuse and for two file-backed receipts; open for the remaining fallback (F-10).
3. Never substitute a stored receipt commitment when live framing fails: closed.
4. Include restored-record validation in the README reuse conditions: closed.
5. Do not require Bash 3.2 at `/bin/bash` in the default test suite: closed.

## Prior findings

F-5, F-6 and F-7 are repaired. F-9 remains withdrawn. F-1, F-2, F-3, F-4 and F-8 remain LOW follow-ups. F-11 is a new LOW follow-up: the OG cross-check still skips a missing collection.

## Checks

- Identity suite: executed, 23 pass, 0 fail.
- Fallback, undecided-blank, and empty-event probes: executed.
- CI at this head: named checks including `checks` and `identity-bash32` succeeded.
- Local full `bun test`, `bun run check`, and `bun run typecheck`: not run.
- Fresh blind code pass: not performed.
- Decision check: SEQUENTIAL_SELF_CHECK.

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
