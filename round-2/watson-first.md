# Watson — first deposition

Case `2026-12-19-pr-667-round-2`. Head `5c5d9b10c9a85e0046e33c4b07905bc0155989da`. Base `b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb`.

## Exposure

This is a sequential first deposition by the same agent that later performs Holmes and Moriarty. Before writing it, the agent had already sealed the worktree, fetched pull-request metadata, and read the round-1 case comment. Blindness is not claimed. The agent did not author the change.

## Audience and material

Audiences: the coordinator deciding whether head `5c5d9b10` is ready to merge; a maintainer; a caller of the core writer.

Available material: pull request 667 title and body; issue 571; `CHANGELOG.md`; `docs/ARCHITECTURE.md`; `docs/topics/parley-emit/README.md`; `docs/topics/runner-boundary/README.md`; the merge commit message; round-1 READY at `4e052da4`. No probes were run in this phase.

## Maintainer

Do I need to change anything? I cannot yet tell from reading alone whether the merge left the writer unchanged. The merge commit says it kept both Unreleased changelog entries.

Can I tell from this? Partly. The pull-request body still names `4e052da4` as “this head” and records fixture runs there. GitHub’s current head is `5c5d9b10`. Later comments say the only later commit merged `main`. A maintainer who reads only the body may re-run evidence against the earlier SHA.

The changelog at the current tree shows both the wrapper-to-recorder fixtures entry and the run-unique output-slot entry. That matches the merge message.

`docs/topics/parley-emit/README.md` still says “No writer emits it yet”. Round 1 already named that sentence. I can still see it.

The runner-boundary page describes wrapper fixtures brought in by `main`. It does not tell me whether those fixtures still pass on a writer that now records outputs.

## Core writer caller

Do I need to change anything? Only if I call the new methods. The rustdoc and ARCHITECTURE Table 6 still describe slots and the caller’s `complete` claim, and they still say packages do not call this yet.

Can I tell from this? Yes for the claimed contract. The body still states the four completeness statements and omission when the caller makes no claim.

## Observations

W-O-1. The pull-request body still names examined head `4e052da4` after the merge to `5c5d9b10`. Cited: PR body.

W-O-2. `docs/topics/parley-emit/README.md` still says no writer emits `receipt.outputs`. Cited: that page, section “Draft output footprint record”.

W-O-3. The merge commit message says both Unreleased entries stay. The changelog text at the current tree contains both entries. Cited: `CHANGELOG.md` Unreleased.

W-O-4. Issue 571’s test plan still contains the superseded silence-as-`unknown` sentence. Acceptance on the same issue already states the 2026-12-10 ruling.

## Limits

This deposition did not execute tests or inspect the merge diff. Implementation identity and wrapper-suite compatibility remain for Holmes and Moriarty.
