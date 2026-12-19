# Watson — first deposition

Role: Watson. Phase: first deposition. Case: `bs-2026-12-19-parley-vous-pr663-r1`.
Head examined: `bd6e8e480a8ac4806fbe2afe1b9a5d8d5478dbd8`.
Prior exposure: I am the same sequential reviewer who later performs Holmes and Moriarty. I had already read issue #580, the pull request metadata, the governing RFC excerpts, and the public documentation and fixtures. I had not run probes. I had glimpsed crate export lines and the command `main` import list, and I had opened the start of the integration test. I prescribe no repairs and I issue no verdict.

## Audience

Three readers matter.

The **code owner** must decide whether T8b1 is done: a stated host check, fixtures, and the two non-protocol choices, without T8b2 enforcement.

The **operator** who will later run `parley-vous query` under `local-user` needs to know whether anything changes today, and what they will have to create.

The **T8b2 implementer** needs a check whose result they can consult, and must not be told that the shipped command already consults it.

## Available material

I read the pull request body and the author's later GREEN comment; issue #580; `docs/topics/parley-read/host-context.md`; the one-line mention in `core-cli.md`; `CHANGELOG.md` Unreleased; `conformance/og/OG-51/host-context/` README, `cases.json`, sample configs and `record.md`; `scripts/og-51-host-context.test.ts`; the first half of `crates/parley-vous/tests/host_context.rs`; and the command entry `crates/parley-vous/src/bin/parley-vous/main.rs` as far as its imports. I did not run the check.

## Per-perspective answers

**Code owner.** I can follow the intended outcome. The pull request names T8b1, the fixture-first commit, and the safe intermediate state. The later comment claims the implementation and checks passed. The body itself still leaves the implementation test-plan boxes unchecked, so I cannot tell from the body whether the work is finished.

**Operator.** `host-context.md` tells me launching, paths, cwd and environment do not establish `local-user`, and that the policy is not multi-tenant authorization. The same page, `core-cli.md` and the changelog say reads do not consult the check yet. I know I need change nothing today. I am less sure how I would later create `<pw_dir>/.config/parley-vous/host.json` with the stated modes, because the page describes the format and trust rules and does not give the operator steps.

**T8b2 implementer.** I am told the check lives at `parley_vous::host_context::establish_local_user_context()` and takes zero arguments. The tests I opened mostly call `evaluate_host_identity` with a fabricated `HostIdentity` whose `home_dir` is a temporary directory. I cannot yet tell whether the 21 fixtures demonstrate the shipped command's real passwd home, or only the injectable evaluator.

## Cited observations

**W-C-1.** Issue #580 Outcome: "The shipped command, as its own host, has a stated check". Approach: "the check, as one function of the host's own state that takes nothing from the request." Docs name `establish_local_user_context()`. The command `main.rs` imports `Adapter` and `process_arguments` and does not import `host_context`. Docs say wiring is T8b2. The first-read question is whether a stated library function, unconsulted by the command, is the check the issue asked the shipped command to have. That question is unresolved at first read.

**W-C-2.** Heading of `host-context.md` section: "What the command checks". Opening of the same page: launching the command does not establish the context. Closing: "Reads on `main` do not consult it yet". A reader can reconcile those sentences, but the heading overstates present command behaviour.

**W-C-3.** Pull request Test Plan still shows implementation, docs and local checks unchecked. The author's comment at `bd6e8e48` claims GREEN. A reviewer who stops at the body may think the implementation is absent.

**W-C-4.** `cases.json` HC02 setup kind is `trusted_layout_with_matching_identity_claims`, while `configs/valid-full.json` has no `uid` or `user`. The integration test helper `with_local_user_claims` suggests the claims are injected at run time. A reader of the corpus alone cannot see the claimed identity.

**W-C-5.** HC18 `privilege_escalated`, HC19 `passwd_unavailable` and HC21 `owner_mismatch` name conditions a ordinary test user cannot create on a real passwd home without privilege. The setups do not say the evaluator is given a synthetic identity. I cannot tell from the fixtures whether those cases are demonstrated or simulated.

**W-C-6.** `scripts/og-51-host-context.test.ts` checks corpus shape, file existence, required kinds, and that the conformance index runner reports zero problems. It does not execute the host check. The execution claim lives in `record.md` and the Rust test.

**W-C-7.** `record.md` states all 21 fixtures fail on `origin/main` because no check exists, and that the branch `cargo test` exercises all 21. I have not seen those runs.

**W-C-8.** Operator documentation names the fixed path and the JSON fields. It does not show `mkdir`, `chmod 0700` / `0600`, or how to learn `<pw_dir>` independently of `$HOME`. Until T8b2 this causes no wrong read. After T8b2 a legitimate local user may be refused with no how-to. V1 also says a refusal tells the user how to proceed; that wording is T8b2's.

**W-C-9.** `docs/topics/parley-read/README.md` does not link `host-context.md`. The command page does. A TypeScript-reader maintainer using the topic README would miss the new page.

**W-F-1.** First-read candidate: the command is documented as the host that checks, while the binary I opened does not call the check. Impact depends on whether T8b1 required only a stated function or a check the command actually makes. Status: observation, not yet a finding.

## Limits

I ran no probes. I did not read `unix.rs` or `config.rs` in full. I did not verify CI. Sibling inquiries were not available. These notes are a simulated first reading, not a usability study.
