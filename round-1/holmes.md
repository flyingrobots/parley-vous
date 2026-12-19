# Holmes — verification

Reading basis: sealed worktree at `23fa942b4d4c46e5934dce72ea43b0e3509ecd9d`, the pull-request diff against `0507d440ae680ef42aba9169544f0288f15a2a97`, spec §5, `docs/topics/parley-read/core-locate.md`, the new test, and the CI artifact hash. Sequential pass after Watson's first deposition; prior exposure includes that deposition.

## Claims

H-C-1. The examined head is `23fa942b4d4c46e5934dce72ea43b0e3509ecd9d`. SUPPORTED. SOURCE. Worktree `rev-parse` and GitHub `headRefOid` agreed at seal and again before this paper.

H-C-2. When `state_receipt_dir` returns no state base, `locations_for` emits `receipt.state_base_unavailable` with the sentence `no state directory: XDG_STATE_HOME is not set, empty or not absolute and there is no home directory; receipts there were not looked for`. SUPPORTED. SOURCE. `repo:crates/parley-vous-core/src/read/locate.rs#L123-L131@23fa942b4d4c46e5934dce72ea43b0e3509ecd9d`.

H-C-3. `state_base` uses `XDG_STATE_HOME` only when the value starts with `/`, otherwise the home directory, otherwise `None`. SUPPORTED. SOURCE. `repo:crates/parley-vous-core/src/location/mod.rs#L95-L106@23fa942b4d4c46e5934dce72ea43b0e3509ecd9d`. Spec §5 takes the setting only when set, non-empty and absolute.

H-C-4. `docs/topics/parley-read/core-locate.md` states that, when there is no home directory, the problem says `XDG_STATE_HOME` is not set, empty or not absolute. SUPPORTED. SOURCE. Table 1 of that page at the examined head.

H-C-5. The test `a_missing_state_base_says_xdg_state_home_is_unset_empty_or_not_absolute` requires that sentence fragment for an absent, empty and relative setting with no home, rejects the old fragment `empty or absolute`, requires an absolute setting with no home to locate the state directory, and requires a relative setting with a home directory to fall back without that problem. SUPPORTED. SOURCE. `repo:crates/parley-vous-core/tests/read_locate.rs#L728-L775@23fa942b4d4c46e5934dce72ea43b0e3509ecd9d`.

H-C-6. That test passed on the sealed head. SUPPORTED. EXECUTED. `cargo test -p parley-vous-core --test read_locate --locked a_missing_state_base_says_xdg_state_home_is_unset_empty_or_not_absolute` in a fair copy; exit 0; one passed.

H-C-7. The same test failed on red commit `20eb63c191bb873c7e7f4f778475881ecde373f2`, printing the old sentence. SUPPORTED. EXECUTED. Exit 101. The failure is diagnostic: the assertion printed the old wording.

H-C-8. `packages/parley-vous/core/identity.json` pins `coreSha256` to `0b6c4a8c288e37a15110e0b6bc5bbfb2031bccb7f250a66f89efba14e2ff3d77`, and that is the SHA-256 of `parley_vous_wasm.wasm` from Actions run `50468816753` on this head. SUPPORTED. SOURCE and EXECUTED hash of the downloaded artifact.

H-C-9. GitHub checks on this head reported twelve successful workflow jobs. SUPPORTED as REPORTED. This case did not re-run those jobs.

H-C-10. Issue flyingrobots/parley-vous#455 accepts a diagnostic test that confirms the documented behaviour for absent, empty and relative state-directory settings. SUPPORTED as the recorded acceptance text. Whether this head meets it is H-C-5 through H-C-7 together with H-C-4.

H-C-11. Table 1 names `state_receipt_dir` as the function of the state-base row, including the new sentence. The sentence is written in `locations_for`, not in `state_receipt_dir`. SUPPORTED. SOURCE.

H-C-12. A non-UTF-8 `XDG_STATE_HOME` produces a different `receipt.state_base_unavailable` sentence, `no state directory: not valid UTF-8: XDG_STATE_HOME is not UTF-8; receipts there were not looked for`. SUPPORTED. EXECUTED probe.

## Findings

H-F-1. Table 1 attributes the diagnostic sentence to `state_receipt_dir`. CONFIRMED. SOURCE. LOW. The living page still states the correct sentence. A maintainer who follows the function column looks at the function that returns `None`, not the function that writes the problem. No operator remedy changes. FOLLOW_UP.

H-F-2. Table 1's new sentence is introduced by "When there is no home directory, that problem says…", after a clause that also covers an environment that cannot give a state base. The environment-error path uses a different sentence. CONFIRMED. SOURCE and EXECUTED. LOW. The cited absent, empty and relative settings, with no home, do use the documented sentence. FOLLOW_UP.

## Coverage limits

This paper did not run `bun test`, `generate:check`, a local Wasm rebuild, or a CLI `query`/`open`. Load copies `located.problems` into `Load::defects`; that wiring was inspected, not executed.

The count of the new test is correct. The inference that every `receipt.state_base_unavailable` problem uses the new sentence is not.
