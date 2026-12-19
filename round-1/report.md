# Current findings

No finding requires a repair of this pull request.

The specification at `4fd72e9b83c6aa71165293650f31c25a1d1483a9` holds contracts Table 1a. The five data rows keep the contracts last columns. The unknown-member row drops the citation `(Codex 16)` and keeps the rule. §4.8 says the first release advertises no capability, and that parsing a capability's members is not offering it. Nearby text does not treat parsing as offering.

## Follow-up, not blocking this decision

**F-1 (LOW).** Table 4.5 uses `reserved-open` and `stated fallback`. The specification does not define those terms. A later spec task can import the contracts definitions. This task's acceptance is that the spec holds the table.

**F-2 (LOW).** Table 4.5 uses `fold` and `as today` in the contracts wording. The specification does not define those phrases. Changing them here would be a transcription change. Reader behaviour is T18.

## Checks

- `bun run check`: passed locally; 65 files, 185 examples, 63 ok, 122 skipped, 0 invalid.
- `bun run typecheck`: passed locally.
- `bun test scripts/spec-rfc0001.test.ts scripts/check-examples.test.ts`: 29 pass, 0 fail.
- Local `bun test` after staging the CI core module: 2380 pass, 3 skip, 89 fail. Those failures are outside the changed spec files.
- CI `checks` on this head: reported success, including the job that runs `bun test`.

Reader behaviour and OG-28 fixtures were not examined.
