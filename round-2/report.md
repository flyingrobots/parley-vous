## Current findings

No finding requires a repair of this pull request. Three confirmed follow-ups remain open. None is HIGH or CRITICAL.

Round 2 rechecked the same head. Prior F-1 and F-2 remain open. F-3 is new in this round.

### F-1. LOW. Reserved-open and fallbacks are not defined in the specification

Table 4.5 uses `reserved-open` and `stated fallback`. The specification does not define those terms or list the fallbacks. Issue 585 asked the specification to hold the contracts table. This does not fail that acceptance.

Follow-up: define the class in the specification, or name the governing contracts tables beside the row.

Evidence: `spec/parley-vous-v0.3.md` line 733 at `4fd72e9b83c6aa71165293650f31c25a1d1483a9`.

### F-2. LOW. Fold and “as today” are not defined in the specification

Table 4.5 asks whether a reader may fold on a line. The tool-owned last column says compared for folding as today. The specification does not define those phrases. Holding Table 1a kept the contracts wording.

Follow-up: define reader folding, and replace “as today” with the intended rule.

Evidence: `spec/parley-vous-v0.3.md` lines 730–736 at the examined head.

### F-3. LOW. New rules omit the specification’s bold normative keywords

The specification binds MUST and MUST NOT only when they appear in bold. The new table and §4.8 sentences use ordinary words. Issue 585 asked the specification to hold the table and say the two sentences.

Follow-up: mark the new binding rules with the specification’s keyword convention.

Evidence: `spec/parley-vous-v0.3.md` lines 14–16 and 726–827 at the examined head.

## Checks

- Table comparison: five data rows; four exact; the unknown-member rule kept after dropping `(Codex 16)`.
- Required capability sentences: present in §4.8.
- Diff: `CHANGELOG.md` and `spec/parley-vous-v0.3.md` only.
- `bun run check`: exit 0; 65 files, 185 examples, 63 ok, 122 skipped, 0 invalid.
- CI at the examined head: named `checks` jobs success; CodeRabbit neutral. Reported, not re-run here.
- Reader behaviour and OG-28 fixtures: not examined; the issue left them to T18.

## What is needed next

Nothing on this pull request for issue 585 acceptance and `bun run check`. The follow-ups may wait. Merging remains the maintainer’s, after the repository’s other merge requirements.
