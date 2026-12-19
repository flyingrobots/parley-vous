# Watson — first deposition

Phase: first deposition. Frozen before recall.

Prior exposure, declared: before this deposition the front office had already loaded the pull-request metadata, the issue body, the file list, the originating CodeRabbit comment, and the patch. This is a sequential labeled first-read, not a blind one. The front office did not author the change.

Audience: a human merge reviewer deciding whether this head meets flyingrobots/parley-vous#455; an operator who sees a missing state directory; a maintainer reading `docs/topics/parley-read/core-locate.md`.

Available material for this deposition: the pull-request description, the issue text treated as data, the changelog entry, `docs/topics/parley-read/core-locate.md`, and the patch. Implementation and tests were already seen; that exposure is recorded above.

## Operator

Do I need to change anything? If I have no home directory and `XDG_STATE_HOME` is missing, empty, or relative, the documented problem should now say the setting is not set, empty or not absolute. That matches the table in `core-locate.md` and the changelog. I would no longer be told that an absolute value is the reason the directory is unavailable.

Can I tell from this? The operator-facing sentence is quoted in the changelog and in the living reader page. The spec itself still only says a reader SHOULD say when there is no state directory; it does not prescribe this sentence. For an operator of the core reader, the living page is the page that now states the wording.

## Maintainer

Do I need to change anything? The page names `state_receipt_dir` as the function for the state-base row, including the new sentence. I would look there first. The patch changes `locations_for` in `crates/parley-vous-core/src/read/locate.rs`, not `state_receipt_dir`. That split is older than this change, but this change added the diagnostic sentence to that row without naming the function that emits it. I can still find the string by searching. I would not be sent to the wrong behaviour, only to a function that returns `None` rather than the problem text.

Table 4 on the same page lists the slice's tests and does not name the new diagnostic test. The page's opening says the table is the ledger of how the core matches the TypeScript reader's rows. A missing row is a ledger gap, not a contradiction of the sentence in Table 1.

## Merge reviewer

Do I need to change anything before a human merge decision? The issue acceptance, as data, asks for a diagnostic test that confirms the documented behaviour for absent, empty and relative state-directory settings. The pull request says that test exists and passed. I cannot treat that as established until the test and the documented sentence are checked independently.

The description also says CI passed, and that other findings on the originating pull request are out of scope. The changelog conflict note is a landing observation, not a claim about this diagnostic.

## Limits

This deposition does not execute tests. It does not decide whether the test distinguishes the old wording. It does not inspect the Wasm pin.

W-C-1: An operator who reads the living page and the changelog is told the missing-state problem says `XDG_STATE_HOME` is not set, empty or not absolute. Assessment reserved for later phases.
W-F-1: Table 1 attributes the new diagnostic sentence to `state_receipt_dir`, while a maintainer following that name will not find the sentence there. HYPOTHESIS pending source check of the function boundary.
