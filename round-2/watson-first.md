# Watson first deposition

Phase: first deposition.
Prior exposure: this pass already knew the prior READY case at 259fd6c2, the merge commit message, and that CodeRabbit reviews remain CHANGES_REQUESTED. Blindness is not claimed.
Manner: plain.
Head examined: `30293426c3f45ed3b59fa49619c1c5886675fa7f`.
Review basis: DELTA_ANCESTOR from `259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276`.

## Audience

A maintainer deciding whether this merged head still supports the identity contract. A spec reader implementing §2.4 and §2.5. A later T15c implementer using the vectors. A corpus maintainer running the three oracles.

## Available material

The pull request body, CHANGELOG Unreleased entries, spec §2.4–§2.5, `conformance/identity/README.md`, `conformance/README.md`, OG-14/24/25/45 READMEs, and the prior public case comment.

## Per-perspective answers

Maintainer: I can tell the identity contract is supposed to be unchanged by this merge. I cannot tell from the pull request body that the corpus now holds 40 receipt vectors, that the Bash oracle no longer uses `cat`, or who wrote each oracle. GitHub still shows CHANGES_REQUESTED, so I would not treat the reviews as dismissed.

Spec reader: §2.4 and §2.5 still state the three domains, framing grammar and canonical manifest without naming an implementation. I can implement from the spec.

T15c implementer: the identity README names the corpus as the source of expected values and names the oracle authors. That is enough to start.

Corpus maintainer: the identity README describes how to run the oracles. `conformance/README.md` still says every case-file value is a string or a boolean, which is false for identity vectors.

## Cited observations

W-F-1. CHANGELOG line 20 and the pull request body still inventory 39 receipt vectors. The identity README and `receipt-vectors.jsonl` hold 40.

W-F-2. The pull request body still names `cat` among Bash oracle commands.

W-F-3. `conformance/README.md` still says every value is a string or a boolean.

W-F-4. OG-14 and OG-45 READMEs still say the identity test cross-checks every expectation against the corpus and all three oracles.

W-C-1. The merge kept both Unreleased changelog entries: identity encodings, and the later `parley-vous.receipt.outputs` draft. A reader of CHANGELOG can see both.

## Limits

This deposition did not run the oracles. It does not decide whether earlier CodeRabbit product defects remain closed.
