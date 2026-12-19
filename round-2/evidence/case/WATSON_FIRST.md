# Watson first deposition

Role: Watson. Phase: first deposition. Case: bs-pr669-4fd72e9-r1-20261219.

Prior exposure, declared: before this deposition I had already loaded the GitHub pull request metadata, issue 585, and the pull request diff. This is not a blind first reading. Fresh separate contexts were unavailable. I read as an informed member of the intended audience, not as a later investigator.

Audience: a specification reader or implementer meeting `spec/parley-vous-v0.3.md` at `4fd72e9b83c6aa71165293650f31c25a1d1483a9`, and a maintainer asking whether issue 585 is done.

Available material: the specification, the changelog Unreleased entry, the pull request description, issue 585, and the contracts file the issue names as the source of the table.

## Maintainer

Do I need to change anything? On the issue’s own words, the maintainer looks for three things: the table in the specification, the two capability sentences, and a passing `bun run check`. The diff shows those sentences and a table. The changelog records the draft. No schema or package path changed.

Can I tell from this? The pull request says reader behaviour and OG-28 fixtures stay out. The issue says the same. A maintainer can tell this pull request is not the reader-conformance task.

## Specification reader and implementer

Do I need to change anything? The new §4.5 table tells a reader when a line may be folded, used to resolve `from`, or ruled eligible for reuse. The new §4.8 says the first release advertises no capability, and that parsing a capability’s members is not offering it.

Can I tell from this? I can follow the five rows. I cannot, from the specification alone, tell which members are reserved-open, what each fallback is, or what “fold” means as a reader operation. The specification’s earlier use of “folded” is about Unicode case. The reserved-open class and the fallbacks live in `docs/rfc/0001-contracts.md`. The specification already points some vocabularies at contracts tables, so a reader who follows those pointers can continue. A reader who treats the specification as self-contained cannot apply the second row.

The table does not use the specification’s bold **MUST** / **MUST NOT** convention. The surrounding sentence says the last column is what the Law requires. I can infer intended force. I cannot point to a bold keyword on the new rules.

The tool-owned row says a result is “compared for folding as today”. I cannot tell what “today” names.

§4.8 is readable. “The first release” is not defined in that subsection. The specification’s status line says the packages are not yet released, so a reader can take the first release as still ahead. That reading is available, not spelled out in §4.8.

## Observations

W-C-1. The specification at the sealed head contains Table 4.5 and the two capability sentences. Basis: SOURCE. Evidence: `repo:spec/parley-vous-v0.3.md#L726-L827@4fd72e9b83c6aa71165293650f31c25a1d1483a9`.

W-F-1. A specification-only reader cannot apply the reserved-open row from the specification alone. Basis: SOURCE. Related text: Table 4.5 row 2; contracts Tables 1 and 1d.

W-F-2. The new table and §4.8 rules are not marked with the specification’s bold RFC 2119 keywords. Basis: SOURCE. Evidence: specification lines 14–16 and 726–827.

W-F-3. “Fold” and “as today” are used without a local definition. Basis: SOURCE.

## Limits

I ran no probes. I did not assess reader implementations. I do not prescribe repairs in this deposition.

The first reading is frozen here.
