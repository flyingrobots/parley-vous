# Watson first deposition

Role: Watson, first deposition.
Case: `bs-2026-12-19-parley-vous-pr657-r1`.
Head examined: `259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276`.
Manner: plain voice.
Phase: first deposition. No probes. No repairs.

## Prior exposure

This is a sequential labeled pass in one context. The front office had already opened the case, sealed the head, and read issue 561, the PR metadata, spec §2.4–§2.5, the identity README, the changelog paragraph, and selected corpus lines before this deposition was written. Blindness is not claimed. No sibling testimony existed at freeze time. This reviewer did not author the change.

## Available material

Read as a fresh encounter with the public and repository materials a reader of this pull request would use:

- Issue `flyingrobots/parley-vous#561` (acceptance list, out-of-scope T15b/T15c, oracle independence).
- PR 657 title and body, including the delivery sequence and the commit-1 RED block.
- `spec/parley-vous-v0.3.md` §1.3–§1.5 and §2.4–§2.5.
- `conformance/identity/README.md`, `conformance/README.md` (overview and identity row), `CHANGELOG.md` Unreleased identity paragraph.
- `conformance/identity/receipt-vectors.jsonl` (40 named rows) and `manifest-vectors.jsonl` (26 named rows).
- Fixture `conformance/identity/files/bytes-unpaired-surrogate-run.jsonl`.
- OG-14, OG-24, OG-25, and OG-45 READMEs.

Oracle source, tests, and executed runs were not used. GitHub review threads were not used.

## Audiences

1. Repository maintainer deciding whether to merge PR 657.
2. Spec reader implementing the three identities from §2.4 and §2.5.
3. Later T15c implementer who will consume the independent vectors.
4. Conformance corpus maintainer running the three test oracles.

## Per-perspective answers

### Maintainer

I can tell what is being shipped: normative identity text, a hand-written corpus, three test oracles, OG fixtures, no schema version move, and no production encoder. I can tell that issue 561 is the closing issue and that T15c is the later four-way run.

I cannot tell from the PR body or the changelog whether the current corpus is the delivered one. The PR body still describes commit 1 as 39 raw files and 39 receipt vectors, and still says the Bash oracle uses `printf`, `shasum`, `cat`, and Bash builtins. The current identity README says 40 receipt vectors and a Bash oracle using only `printf`, `shasum`, and Bash builtins. The changelog Unreleased paragraph still says 39 receipt/artifact vectors. A maintainer who treats the PR body or changelog as the current inventory would count the wrong corpus.

I also cannot tell from the PR body whether the later review repairs are part of the delivered head. The body still stops at the three-commit RED/GREEN story.

Whether I need to change anything before merge is not settled from the public account alone. The account and the current docs disagree on the delivered corpus size and on the Bash oracle's permitted commands.

### Spec reader

I can follow the three domains, the five framing steps, Table 2.2, the grammar-read members, the byte-level JSON rules, and the canonical manifest rules 1–6. The spec does not tell me to copy a reference implementation. That part is readable.

I cannot fully tell what a default reader must report for an escaped unpaired surrogate in `run`. Spec §2.4 says `\ud800` is grammatical RFC 8259 JSON, and that a reader that cannot decide within its own limits must report `undecided` and never `not_framed`. Spec §1.5 says a reader limit is not a rule of the line. The corpus row `bytes-unpaired-surrogate-run` expects `framing` `framed`, `structural_validity` `undecided`, and `reuse_eligible` `false` as the default expected values. The identity README says unpaired surrogates report `undecided`, never `invalid`, and also says that passing `--no-lone-surrogates` demonstrates that a limit-bound reader reports `undecided`. A reader who treats `undecided` as only a limit-bound outcome and a reader who treats the corpus default as normative would implement different default structural validity.

The spec hashing illustration at the end of §2.4 still uses `cat`. Issue 561 and the identity README require the Bash test oracle to use only `printf` and `shasum`. I can treat the illustration as a reader example rather than as the oracle contract, but the PR body still names `cat` as an oracle command.

### T15c implementer

I can tell that the vectors, not a TypeScript or Python engine, are the independent source, and that T15c still owns the Rust construction. I can tell the three domains and the closed manifest member order.

I would need the current corpus and README, not the PR body's 39-vector inventory, to know which fixtures T15c must consume. The lone-surrogate default `undecided` versus a full reader that can hold the escape is a decision I would have to take from the corpus, because §2.4 does not pin the default structural verdict for a reader that can hold the escape.

### Corpus maintainer

The identity README gives a CLI, output fields, and the three authors. That is usable.

The same README tells me that `--no-lone-surrogates` is how a limit-bound reader is shown, while the default corpus row for `bytes-unpaired-surrogate-run` already expects `structural_validity` `undecided`. I can run the documented commands, but I cannot tell from the README alone whether default oracle output for that file should be `valid` or `undecided`.

`conformance/README.md` still says every value in a case file is a string or a boolean, then lists `identity` as a topic whose vectors carry integers, nulls, nested objects, and booleans. A maintainer following the one-shape sentence would think the identity files break the corpus shape.

## Cited observations

- W-C-1. Issue 561 requires the spec to state the framing grammar, Table 7a, three domains, and the manifest encoding with membership rules, with no rule left to an implementation. Asserting source: issue 561. Assessment of delivery: not decided here; first-read of §2.4–§2.5 finds those subjects present.
- W-C-2. The current corpus at this reading holds 40 receipt vectors and 26 manifest vectors. Source: `receipt-vectors.jsonl`, `manifest-vectors.jsonl`, identity README Table 1.
- W-C-3. The PR body and changelog still describe 39 receipt vectors. Source: PR body delivery sequence; `CHANGELOG.md` Unreleased identity paragraph.
- W-C-4. The PR body still names `cat` among Bash oracle commands. The identity README and issue 561 name only `printf` and `shasum`. Source: PR body commit 3; identity README Table 1; issue 561.
- W-C-5. Corpus row `bytes-unpaired-surrogate-run` expects `framing` `framed`, `structural_validity` `undecided`, `reuse_eligible` false. Source: `receipt-vectors.jsonl` line 32. The fixture holds `"run":"\ud800"` on both lines.
- W-F-1. CONFIRMED from public text: the PR body and changelog inventory disagree with the current README and corpus counts. Impact: a maintainer or T15c implementer who uses the PR body or changelog as the inventory would look for 39 vectors and miss one. Severity: LOW if the corpus itself is complete; the wrong count is a reader error about inventory, not a wrong identity. Disposition not assigned in this phase.
- W-F-2. CONFIRMED from public text: default expected structural validity for the unpaired-surrogate receipt is `undecided`, while §2.4's `undecided` sentence is written as a reader-limit rule, and the identity README describes `--no-lone-surrogates` as the demonstration. Impact: a spec reader or oracle maintainer could implement default `valid` or default `undecided` and believe the other reading. Severity UNKNOWN at first read because the later ruling for this head is a corpus expectation; the public spec does not pin that default.
- W-F-3. CONFIRMED from public text: `conformance/README.md` keeps the sentence that every value is a string or a boolean after adding the identity topic. Impact: a corpus maintainer could treat identity vectors as a shape violation or "fix" them into strings. Severity LOW for this merge if the identity README is the topic contract; still a misleading overview.
- W-F-4. CONFIRMED from public text: the PR body's Bash command list is stale relative to the identity README. Impact: a maintainer checking issue 561's `printf` and `shasum` only rule against the PR body would think `cat` is still part of the oracle contract. Severity LOW for the merge decision if the shipped oracle no longer uses `cat`; the public account is wrong.

## Limits

This deposition did not execute the oracles, the tests, or the repository gates. It did not inspect oracle source. It did not read review threads. It does not decide whether the head is READY. It does not prescribe repairs.

"I can follow this and know what to do" is not the result. I can follow the identity rules far enough to implement a first draft. I cannot tell, from the public account, which inventory is current, or which default structural verdict a full reader must give the unpaired-surrogate receipt.
