# Watson first deposition

Phase: first deposition. Plain voice. Sequential labeled pass: no fresh context was available. Prior exposure: the front office had already read the pull request metadata, the issue text, the governing files, and the changed spec sections before this deposition. That exposure is disclosed. This deposition is a simulated reader assessment, not a usability study. No probes were run. No repairs are prescribed.

## Audience and available material

Audiences: a reader implementer, a writer implementer, and a maintainer checking issue flyingrobots/parley-vous#585.

Material read: `spec/parley-vous-v0.3.md` at the sealed head, especially §4.2, §4.5, §4.6, §4.8 and §1.2a; `CHANGELOG.md` Unreleased; the added diff against the pull request base. The contracts file was not used as a reader of the specification itself; a specification reader is expected to act from the specification.

## Reader implementer

Do I need to change anything? The table in §4.5 tells me that a known pair with an unknown member stays Validated, that I must not draw a conclusion that depends on that member, that a reserved-open unknown uses a stated fallback, that a closed-set outsider is Invalid and unused, that a protocol id with no schema is Partial and unused for fold, `from` and reuse, and that a tool-owned id is not a source of protocol claims. §4.8 tells me the first release advertises no capability, and that parsing members is not offering a capability.

Can I tell from this? Partly. The last column is readable as a permission table. Two terms in the table are not defined in the specification I am reading: `reserved-open`, and `stated fallback`. The specification uses `fold` elsewhere for not mixing runs, but does not define "fold on a line". The tool-owned row says "compared for folding as today", and the specification does not say what today's folding of a tool-owned result is. §4.6 still says a reader that ships no schema for a tool-owned id MUST NOT validate it against any other schema, MAY parse and pass it through, and SHOULD report that it did not validate it. I can put those sentences beside the new row, but I cannot tell from the specification alone which members are reserved-open or what their fallbacks are.

I would not treat §4.8 as an instruction to advertise a capability because I parse fields. The sentences "Parsing a capability's members is not offering it" and "A component does not advertise a capability because it parses the fields" are clear.

## Writer implementer

Do I need to change anything? The added text does not add a field, a schema, or a declaration format. §4.8 says the first release advertises no capability and that advertising stays voluntary. I would not add a capability advertisement on the strength of this change. I would not treat emitting a core field as optional semantics: the same paragraph says a component that emits a core field is bound by that field's semantics whether or not it advertises a capability.

Can I tell from this? Yes for the first-release advertisement rule. The capability declaration format is not in this change, and §4.8 does not pretend to define one.

## Maintainer

Do I need to change anything? The changelog records the draft under Unreleased and names §4.5 and §4.8. No schema version is said to move. Reader behaviour and OG-28 fixtures are said to stay with T18.

Can I tell from this? Yes as a record of what landed. Whether the table matches the contracts file is a comparison I would still make; the changelog asserts the last column is not strengthened.

## Cited observations

- W-C-1. §4.5 now contains a five-row table captioned as the extension table (OG-28). SOURCE: `spec/parley-vous-v0.3.md` lines 727–738.
- W-C-2. §4.8 states "The first release advertises no capability." SOURCE: `spec/parley-vous-v0.3.md` line 822.
- W-C-3. §4.8 states "Parsing a capability's members is not offering it." SOURCE: `spec/parley-vous-v0.3.md` line 823.
- W-F-1. A specification reader cannot identify reserved-open members or their fallbacks from the specification text that holds the table. The term appears in the new table and is not defined in the specification. HYPOTHESIS pending Holmes on whether issue acceptance required those definitions. SOURCE.
- W-F-2. The tool-owned last column, "compared for folding as today", does not tell a specification reader what the present folding rule is. SOURCE. Decision relevance: reader behaviour is out of scope; the phrase is also in the contracts table.
- W-C-4. §4.2 already said output discovery is not capability discovery. §4.8 repeats that and adds the first-release and parsing sentences. SOURCE.

## Limits

I did not compare the table cell by cell with the contracts file in this deposition. I did not inspect reader code. I did not run repository gates. Reader behaviour under the table is excluded from the requested decision.
