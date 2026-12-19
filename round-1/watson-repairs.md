# Watson — recall

Role: Watson, recall. Case: `bs-2026-12-19-parley-vous-pr663-r1`.
I received my frozen first deposition, Holmes and Moriarty testimony, and the underlying evidence. The first deposition is unchanged. This is the same sequential context, not a fresh reader.

## What the first reading got right

The command does not call the check; docs disclose T8b2. Operators need change nothing today. The PR body test plan is stale beside the GREEN comment. HC02 claims are injected. HC18/HC19/HC21 are simulated through `HostIdentity`. The Bun corpus test checks shape, not execution.

## Repair menu

**W-R-1.** Findings F-1. Type TEST+DOC. Scope THIS_CHANGE.
Add a demonstration of `establish_local_user_context()` that does not supply a path: at least one positive establishment by the production function, and a negative launch-only result from that same function. If a positive production demonstration cannot be made without an untrusted path, return that feasibility result to the owner as #580 requires, and do not treat evaluator fixtures as the demonstration. Update `record.md` so it does not say the 21 fixtures were run as the production check if they were not.
Audience: owner, T8b2. Acceptance: a test fails if `establish_local_user_context` is replaced by a HOME- or argument-derived check, and a positive production establishment is observed or the owner records that it cannot be.
Validation: PROPOSED.

**W-R-2.** Findings F-2. Type TEST. Scope THIS_CHANGE.
Make HC04 execute the channels its `because` names, on the production function: decoy path via `$HOME`, `$XDG_CONFIG_HOME`, cwd, and any request argument the command currently accepts, with the passwd home lacking a trusted file. Assert `NotEstablished`.
Audience: owner, fixture readers. Acceptance: HC04 fails if the production check reads those channels.
Validation: PROPOSED.

**W-R-3.** Findings F-3. Type CODE+DOC. Scope FOLLOW_UP unless T8b2 starts now.
Keep `evaluate_host_identity` crate-private, or document in `host-context.md` and rustdoc that only `establish_local_user_context` / `LocalUserContext` is authority. Name the T8b2 reader who would otherwise take `HostContextVerdict::Established` as a grant.
Validation: PROPOSED.

**W-R-4.** Findings F-4. Type CODE+TEST. Scope FOLLOW_UP.
Reject duplicate object keys, or document last-wins. Low impact on a host-owned file.

**W-R-5.** Findings F-5. Type PR_BODY. Scope FOLLOW_UP.
Tick the completed test-plan boxes or state the GREEN commit in the body.

**W-R-6.** Findings F-6. Type DOC. Scope FOLLOW_UP.
Rename "What the command checks" to "What the host check examines" until T8b2 wires the command.

## Probe triage

**W-P-1.** M-A-2 spoofed HOME/cwd production probe. Destination: MINIMIZE_THEN_PROMOTE. Keep the decoy tree and the assertion that production does not establish from it. Oracle follows from V1, not from the implementation. PROPOSED.

**W-P-2.** M-A-3 evaluator decoy. Destination: ARCHIVE as investigation of the public seam; if R-3 keeps the function public, add a test that `evaluate_host_identity` cannot mint `LocalUserContext`. PROPOSED.

**W-P-3.** M-A-9 duplicate keys. Destination: MINIMIZE_THEN_PROMOTE if duplicate keys are declared illegal; otherwise ARCHIVE with a documented last-wins rule. PROPOSED.

**W-P-4.** Corpus cargo test. Destination: PROMOTE only after R-1/R-2, because the present oracle does not match the production demonstration contract. PROPOSED.

**W-P-5.** M-A-11 positive production establishment. Destination: RETAIN_IN_SPECIALIZED_SUITE if it needs a dedicated account; otherwise a maintained test. Not validated here.

## Nothing-to-do check

Operators: nothing to do today; reads unchanged. T8b2: do not start enforcement on the present demonstration. Owner: repairs W-R-1 and W-R-2 before treating T8b1 as done.
