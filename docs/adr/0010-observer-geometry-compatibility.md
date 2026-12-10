# ADR 0010: Adopt Observer Geometry compatibility as foundational evidence semantics

- **Status:** **Accepted.** The owner ratified this record and RFC 0001 on 2026-12-09, as presented at commit `d21920cf` ([ratification](#ratification-2026-12-09)). The commit that records the ratification changes status lines and records only, and no governing semantics. Acceptance is of the architecture: no schema is frozen, nothing is implemented, and the release gate F1 to F16 is unmet.
- **Ratified:** 2026-12-09, at commit `d21920cf03686dccdbe4cf2acf53be39b0ef67ff`
- **Date:** 2026-12-07
- **Decision owner:** James Ross
- **Accepts:** [RFC 0001, Editor's edition as reconciled](../rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md)
- **Companions:** [reconciliation report](../rfc/0001-reconciliation.md), [contracts](../rfc/0001-contracts.md), [task plan and traceability](../rfc/0001-task-plan.md), [decisions](../rfc/0001-decisions.md)
- **Release gate:** flyingrobots/parley-vous#224; schema-freezing and release portion of PR #363
- **Amends:** Previous #378 timing ruling recorded in #437; ADR 0006 implementation timing; ADR 0005 and ADR 0008 no-protocol-change premise to the limited extent identified below.

The text is the owner's Editor's edition. Changes made in reconciliation are marked **[Δ]** and listed [at the end](#changes-made-to-the-editors-edition). Numbers 0003 to 0009 are taken by records on research branches that are not yet on `main`, so this record is 0010.

This is the proposed accepting ADR, not a record that the owner has already accepted it. On explicit owner ratification of the reviewed RFC and this ADR, change the status to **Accepted**, record the date and exact reviewed revision, and carry out only the separately authorized next steps.

## Context

Parley-vous is preparing its first coordinated release. Its existing distinction between testimony and proof is necessary but insufficient for an interoperable evidence ecosystem aligned with Observer Geometry. Readers must represent what they could legitimately observe, which distinctions were lost, what their evidence supports, and where authority or custody limits the answer. Invocation, content, occurrence, receipt and evidence-basis identities must not be conflated.

The original RFC reports that the 17 `parley-vous.*` schemas remain drafts, while legacy `parley.*` packages have been published. Releasing the new contracts without settling their evidence semantics risks immediate incompatible amendments and unearned claims of completeness, causality or lawful reuse. The release-status finding must be independently reverified before freezing. **[Δ]** It was verified again on 2026-12-07, and one suspected defect was confirmed by running it: a reader with an unreadable receipt in scope states `loss.bound: none` ([reconciliation report](../rfc/0001-reconciliation.md#the-unreadable-receipt-defect)). This decision does not purport to prove Observer Geometry theorems or certify current implementation behavior.

## Decision drivers

- Observer Geometry compatibility is foundational, not an optional profile for avoiding epistemic overstatement.
- A basic participant must be able to express uncertainty without implementing heavyweight verification, storage or replay mechanisms.
- Required vocabulary and observable guarantees must be established before affected contracts are frozen; optional capability implementation may follow.
- Authority, privacy, and truthful reporting apply to evidence and to metadata about evidence.
- Stable content commitments and occurrence references are needed for portable evidence, reproducibility and integrity without confusing them with proof or authentication.
- Releases must be gated by verified obligations and independent fixtures, not merely accepted prose or agreement between generated types.

## Options considered

| Option | Disposition | Rationale |
| --- | --- | --- |
| A. Adopt core semantics and land freeze-critical contracts before first release | **Accepted as amended** (ratified 2026-12-09) | Establishes the semantics and minimal vocabulary before freezing, while deferring advanced capabilities. The amended gate is F1–F16. |
| B. Adopt spec prose but freeze existing schemas | Rejected | Known schema and behavioral incompatibilities would contradict the adopted law; planned major versions are avoidable. |
| C. Release writer without reader | Rejected as the current plan | Avoids some reader schema freezes but does not resolve invocation, effect, identity, retention and extension semantics, and fragments the coordinated release. Could be reconsidered only by a new explicit scope decision. |
| D. Decline compatibility | Rejected | Contradicts the architectural purpose of Parley-vous. |

## Decision

**Adopt option A, as amended, and accept RFC 0001 — Editor’s edition as the normative architectural direction of Parley-vous.** **[Δ]** The owner made this decision on 2026-12-09 ([ratification](#ratification-2026-12-09)). The owner ruled on the choices returned inside it in [round 2](../rfc/0001-decisions.md#round-2-rulings) (2026-12-07) and in rounds [3](../rfc/0001-decisions.md#round-3-rulings) and [3.5](../rfc/0001-decisions.md#round-35-rulings) (2026-12-08). The last two points returned (V1, V2) were ruled in the [contract closure rulings](../rfc/0001-decisions.md#contract-closure-rulings) of 2026-12-08. The reading of V1 then returned (W1) was ruled on 2026-12-09, with X1.

All twelve core rules C1–C12, including the Law of Non-Overstatement, are mandatory semantic commitments. A component MUST claim only what its admitted evidence, observation scope and applicable authority justify. Where lawful disclosure prevents explaining a material limitation, the dependent claim must be weakened or withheld.

Accept all sixteen freeze-critical obligations F1–F16. No affected `parley-vous.*` schema or associated public contract may be frozen or released under #224 until the applicable obligations have been implemented or the unsupported operation explicitly disabled, tested on the exact candidate, independently reviewed, and verified by the owner’s release gate. PR #363 may continue as draft preparation; its freezing/release changes remain held. Advanced capabilities remain optional, separately scoped, versioned and testable; no capability claim is authorized merely by supporting its wire vocabulary.

The initial contract MUST include optional causal/data references and output occurrence slots, a typed loss ledger, versioned invocation derivation when `inv` exists, explicit footprint completeness semantics, and typed retention intent/observed outcomes. These are not requirements that every producer emit every record. Existing destructive managed retention must conform or be disabled. **[Δ]** Round 2 (A2) makes this precise: it conforms in the Rust core; the TypeScript and Python writers delegate to the core, show equivalent conformance on the same cases, or perform no destructive managed retention. Existing projections, caches, doctors and readers must meet the core for the claims they ship.

Receipt commitments are out of band, typed and domain-separated, covering exact framed receipt bytes including `end`. Raw content digests remain raw-byte commitments. The exact receipt/artifact/manifest identity and extension contracts, independently checkable vectors and verification rules must be settled before freeze. No in-band seal is added to the receipt's `end` copy.

The decision narrowly supersedes the earlier permission in #378/#437 to defer release-critical portions of §§8–9. It amends ADR 0006 to require minimal causal-link vocabulary now, while preserving later full graph work. It amends the no-protocol-change premise in ADR 0005 and ADR 0008 only to accommodate required shared receipt/evidence identities and their core obligations; it does not accelerate unrelated capsule or attestation implementation. Verify the exact historical ADR wording and record explicit supersession/amendment links rather than silently editing prior decisions. **[Δ]** The wording was verified and differs from this paragraph in three ways, set out under [Amendments to earlier decisions](#amendments-to-earlier-decisions).

## Owner questionnaire dispositions

| ID | Decision |
| --- | --- |
| D1 | A, amended to adopt C1–C12 and F1–F16. |
| D2 | Yes. Gate #224 and hold the schema-freezing/release portion of PR #363. |
| D3 | None struck. Strengthen F11 and add F12–F16. |
| D4 | Minimal optional `cause`, `from`, `origin` and output occurrence semantics in the first release; defer full causal traversal/slicing. **[Δ]** Round 2 (A1): the member is `triggered_by`; ADR 0006's four relations stay apart. |
| D5 | Yes. `cache.hit.receipt_id` is required; verify identity and required evidence before use. **[Δ]** Round 2 (B6): in the first release `receipt_id` asserts identification only, and the release ships no receipt index, no store of expected commitments, no reuse server and no path that emits `cache.hit`; "before use" binds the first component that serves. |
| D6 | No. The external commitment covers all framed receipt bytes, including `end`. A local recomputation without an independent expected commitment is not integrity verification. |
| D7 | Yes. Rename cached-answer replay to reuse now, subject to actual legacy public-contract migration obligations. |
| D8 | Rename to `reported_succeeded` / `reported_failed`; include a not-established posture with typed limitation. Keep outcome separate from verification, support and completion. **[Δ]** Superseded in round 2 (B2): the producer's reported outcome and the reader's assessment are two members, never one value. |
| D9 | `asker.on_behalf_of` optional on wire, policy may require authenticated delegation; asserted principal is not a grant. |
| D10 | Yes. Defer step alternatives and narrow categorical Kairos exclusion to a scoped deferral. |
| D11 | Independent Codex protocol/implementation review plus a separate adversarial Observer Geometry/authority/privacy review; owner ratifies after material findings are resolved. **[Δ]** Both were run on the Editor's edition on 2026-12-07, and again on the round 2 revision (P1). |
| D12 | Open `og-compat-rfc` as a document-only draft PR, after the owner authorizes that action; mark ready after independent review/reconciliation. Do not merge automatically. |
| D13 | Show the reconciled task drafts and exact dependency DAG first. No competing task creation or execution without owner approval. |
| D14 | Yes, draft a separate issue for owner approval. The proposed `-c tag.gpgsign=false` must be scoped to synthetic fixture tag creation; do not weaken production release signing or modify the user's global config. Confirm root cause and regression under both signing settings. |

## Amendments to earlier decisions

**[Δ]** This section is new. Each earlier record was accepted by the owner on 2026-12-05 and lives on its own research branch, in an open pull request. None is edited here. If this record is accepted, the note under each heading is added to that record, dated, under a heading "Amended by ADR 0010", leaving its text and its ruling as they stand.

### The ruling on #378, recorded in #437

- **Ruled:** making §8 and §9 normative may follow the first release.
- **Amendment:** the parts of §8 and §9 that F1 to F4, F6, F10, F12 and F16 touch precede the first release. The sections stay informative except where a rule of RFC 0001 names them. The rest of #437 follows the release as ruled.

### ADR 0006, causal invocation links (PR #415, built in #440)

- **Ruled:** "build later". Tools record explicit, tool-owned causal claims for now. "When standardizing, distinguish caused by (a claimed causal predecessor), triggered by (an explicit initiating request), derived from (evidence used to compute a result) and correlated with (association without a causal claim); do not collapse them into one `cause` field."
- **What the Editor's edition says of it:** that only the timing is revised.
- **What is in fact revised:** the timing, and the interim rule that such claims are tool-owned. The instruction not to collapse the four relations is **kept**, which is why the single `cause` member of the record's option C is not adopted as named: round 2 (A1) names it `triggered_by`.
- **Amendment:** two of the four relations are standardized in the first release as optional members: *triggered by*, on the bootstrap line and the head, and *derived from*, as `from` on an input descriptor. *Caused by* and *correlated with* stay tool-owned, and no name is reserved for them. The record's own preconditions for option C (per-child transport with no stale value, exclusion from `inv`, the secret check, the fold rule) are acceptance criteria of the task. Graph traversal stays later, as ruled.

### ADR 0005, portable evidence capsules (PR #414, built in #438)

- **Ruled:** "build later, high priority", verbatim and whole runs only, with no protocol change; a manifest of every file's SHA-256 "whose own digest is the capsule's identity".
- **Amendment:** the capsule itself still needs no protocol change, and its packaging identity and its per-file raw SHA-256 values stay as the record describes. What changes is around it: `cache.hit` gains a required `receipt_id`, and a capsule that names a receipt uses that typed identity **in addition to** the raw digest of the file. The raw digest and the `receipt-bytes/1` digest of one file differ by construction. The record's option B (narrowing after the fact, which needs a new message) stays deferred.

### ADR 0008, independent receipt attestation (PR #417, built in #442)

- **Ruled:** "build later, high priority", as a command with tool-owned records and no protocol change. Its sketch names the subject by `receipt` (a path) and `receipt_sha256` (a raw digest).
- **Amendment:** the attester still needs no protocol message. It names its subject by the typed `receipt_id` as well, so that its findings refer to the same identity a `cache.hit` or a manifest does. Its three constraints stand, and the third ("a digest matching an artifact today does not establish that the artifact existed in that state at execution time") is the reason RFC 0001 calls a recomputed digest identification, not verification.

## Consequences

**Benefits.** The first release has a durable boundary between claims, evidence and verification; distinct content and causal identities; portable receipt commitments; lawful observation and loss reporting; and a clear path to richer capabilities. A simple tool remains able to participate by representing only what it can support.

**Costs.** More pre-release work than the original F1–F11 gate; reader/doctor/cache and retention behavior must be aligned with the schema, and canonical identity rules and privacy fixtures require deliberate review. Some current draft decisions and PRs need reconciliation. Managed retention may need to be disabled until witnessed semantics exist.

**Risks and mitigations.** Avoid turning the release gate into a requirement for a complete distributed evidence system. Keep the mandatory vocabulary and behavior small, capability-specific work separate, and extension handling explicit. Avoid overclaiming mathematical compatibility, cryptographic authenticity, complete footprints, reproducibility, or global deletion. Treat unauthorized metadata and raw digests as potential disclosure surfaces. Require independent review and exact-head negative conformance evidence.

**Compatibility.** Prior public `parley.*` contracts remain subject to their actual release/version history. Optional additive changes after the freeze are governed by the real released grammar and semantic guarantees, not by an assumption that every addition is minor. No silent weakening, reinterpretation or schema snapshot rewrite is permitted.

## Verification and execution boundaries

- Revalidate publication and repository status; confirm existing ADRs, issues and exact PR heads.
- Independently review the RFC and precise identity, authority, coverage, causality and extension semantics before ratification.
- **[Δ]** Done as a draft: the [task plan](../rfc/0001-task-plan.md) holds the reconciled tasks, their acceptance criteria and the traceability matrix. Nothing is filed.
- Reconcile the original T1–T9 task plan against the amended F1–F16 gate. Present task drafts, DAG, acceptance criteria, scope limits, review boundaries and traceability to conformance cases for owner approval.
- Use the independent corpus tracked by #226. Demonstrate relevant OG cases and all applicable F obligations against the exact release candidate, including adversarial and cross-language vectors. Record unresolved/unsupported capabilities honestly.
- Freeze only after all applicable obligations are verified and material review findings settled. No self-authorized exception, merge, release or broader implementation is granted by this decision text.

If a release-critical obligation cannot be met, return to the owner with the precise obstruction, proposed narrower behavior or revised release scope, and compatibility consequences. Do not silently lower the gate.

## Changes made to the Editor's edition

- The status line says "Proposed", in the repository's own form, and the links are repository-relative.
- The context records that the release status was verified again and that one defect is confirmed.
- The decision paragraph says the decision is proposed and names the returned choices.
- D4, D8 and D11 each carry a note of what reconciliation found.
- [Amendments to earlier decisions](#amendments-to-earlier-decisions) is new, and corrects the description of ADR 0006: the earlier ruling is revised in more than timing, and its instruction against a single `cause` field is kept.
- The execution boundaries point at the drafted task plan.

Nothing else differs from the Editor's edition. In particular the decision, the options, the drivers and the D1 to D14 dispositions are the owner's text.

### Round 2, 2026-12-07

- The status line records the owner's intent to accept, which is not acceptance.
- The decision paragraph, D4, D8 and D11 record the round 2 rulings. D8 is superseded by B2.
- Two rulings bear on this record's scope and are stated here so that the accepting text carries them:
  - **Generated code is not the authority.** For the identity contracts the order is the semantic contract, the canonical encoding, independently built vectors with a hand-built oracle, and only then generated implementations (A5). A generator that cannot produce the encoding does not change it.
  - **The Wesley CLI is outside this gate.** Parley-vous releases first; the CLI contract and a generated parser follow, after behavioural parity including refusals and exit statuses (A6). No new toolchain dependency, release-critical contract or version axis enters this freeze.
- Semantic conservation, the principle the owner named in round 2, is recorded in RFC 0001 §3 as under exploration. This record does not adopt it.

### After the second review round, 2026-12-07

- Both reviews read the round 2 revision at commit `3c154ff5`: Codex 21 findings, adversarial 17. Findings and dispositions are in the [reconciliation report](../rfc/0001-reconciliation.md#round-2-reviews). No reviewer has read the text as changed after that round.
- The options table, A2's wording under the decision, and D5 carry notes from that round.
- A5, as it bears on this record: the first release includes the manifest's declaration in the protocol SDL as a type that is not a message, and a reference encoder in the Rust core checked against the independently built vectors and the hand-built oracle. Adopting a generated encoder is a separate, later gate. If the pinned generator refuses the declaration itself, the owner decides what follows.
- Two further questions were returned (U4, U5), making five; all were ruled in round 3, below, and the fixture issue was approved and filed.

### Round 3, 2026-12-08

The owner ruled on the five questions and three approvals then open: approve with targeted amendments. This record stays **Proposed**. The rulings are in the [decisions file](../rfc/0001-decisions.md#round-3-rulings); as they bear on this decision:

- **Two earlier rulings are changed, and the change is recorded as one.** A2's "durable intent" is narrowed to process-crash consistency for the first release: operating-system crash, power loss and storage failure are explicitly outside what is established, and `synced` is deferred to a capability specified on its own (U1). B7(iii)'s allowance of a default `local-user` in a trusted local context is withdrawn: every read selects its authority policy explicitly, and an absent policy is a typed refusal before any evidence is acquired (U2).
- **One sentence of the Editor's edition is amended by the owner.** An unestablished snapshot prevents a snapshot-relative completeness claim; listing-relative completeness may be established independently, provided the listing basis and the snapshot limitation accompany the claim (U4).
- **The Law of Non-Overstatement is read as three obligations**: non-amplification, non-substitution, and conservation of material limitations. "Unknown" is a claim, written only when its rule yields it (R1).
- **The retention lock becomes a recovery anchor** kept until settlement, with recovery specified as a state machine and outcomes observed part by part (U5).
- **An error with no terminal record is failure reported, not termination shown.** The reported terminal is `none_in_window` and the assessment `failed`, with the error record named as its support. The error is evidence that the run reported an unrecovered failure, and not that the process terminated or which effects occurred (U3).
- **Review has an exit criterion.** A finding blocks ratification when it is a contradiction between normative requirements, an unspecified legal wire state, an unsupported guarantee, an authority or privacy violation, or a missing release-critical verification mechanism. Implementation detail with established semantics goes to its execution task; editorial preference does not block; an optional future capability is deferred (R3).
- The fixture-signing defect is filed on its own as #537 and is no part of this decision.

Nothing in round 3 removes the release gate, and nothing in it authorizes the gated implementation, a schema freeze, a release, or filing the gated tasks.

### Round 3.5 and the third review round, 2026-12-08

Two independent reviews of the round 3 text (commit `22732d5b`) found it not ready for ratification, and the owner, reading the same commit, ruled on the eight shapes round 3 had added: approve the direction, six sound with qualifications, two to reconcile. This record stays **Proposed**. The rulings are in the [decisions file](../rfc/0001-decisions.md#round-35-rulings) and every finding's disposition is in the [reconciliation report](../rfc/0001-reconciliation.md#third-review-round). As they bear on this decision:

- **Retention's contract is a set of invariants.** The recovery procedure of round 3 could settle one intent twice. The contract is now eleven invariants, each to be decided by an interruption-injected test; the procedure is a reference design. Not finding an intent is distinct from being unable to look: an anchor or receipt that cannot be read authorizes neither retirement nor deletion. No exact outcome is recovered from a count.
- **Outcome is decided by two total tables.** Unsupported evidence erases neither an established conflict nor a recognized invalid status, and an established failure does not degrade because an accompanying record is at a version the reader lacks.
- **A policy block is a known gap only where it is established.** Narrowing, a unit outside the authorized scope, an established examination that policy blocked, and a block that cannot be established are four cases with four answers, and no entry depends on a fact the policy forbids disclosing.
- **The three authority refusals precede acquisition** at every released entry point that lists, opens or probes a source.
- **The sentence for spec §3.3 is approved**, to be applied with the gated specification revision.
- **F1 to F16 are unchanged.** No obligation and no case was added.

One point about authority came from the review after the owner's message and was returned, not decided: what establishes that `local-user` applies (V1). It is ruled below.

Nothing in round 3.5 authorizes the gated implementation, filing the gated tasks, a schema freeze, a release, or accepting this record.

A focused re-review of the five contracts that changed then read commit `39899847` and again returned not ready, on eighteen clause-level defects, all since applied ([reconciliation](../rfc/0001-reconciliation.md#the-focused-re-review)). No reviewer has read the text with those fixes.

### Contract closure rulings, 2026-12-08

The owner read the contracts at `0d9aac2b` and ruled the two points returned, approved a correction to spec §3.3 for the gated revision, and authorized a closure review. This record stays **Proposed**.

- **Source selection is not authorization (V1).** `local-user` applies only where the host establishes the authority context independently of the request. A caller's argument, a configuration the host trusts, and an environment variable that configuration enables select sources within that context; an inherited environment variable alone is refused, and a path from an untrusted caller establishes nothing. `local-user` is not a multi-tenant authorization mechanism.
- **An outcome whose references may not be disclosed is withheld (V2).** No `runs[]` entry is written, by the policy and the permitted query context and independently of whether the evidence exists. Omission does not establish that no run occurred. No wire state is added.
- **Absence of `end` does not establish that a run did not finalize (§3.3).** The specification's present sentence is replaced with the gated revision.
- **F1 to F16 are unchanged**, and the estimate of the gated work is neither a deadline nor a grant.

A closure review read the commit that applied these rulings (`45a6551e`) and returned not ready. That commit had also corrupted the RFC by a mechanical editing error, repaired in `c175374c`. The findings are applied and recorded in the [reconciliation report](../rfc/0001-reconciliation.md#the-closure-review); no reviewer has read the repaired text, and one reading of V1 is returned to the owner for confirmation (W1). This record is not yet a ratification candidate.

Two further reads followed, of `e1e245b3` and of `6bac9ff9`, each by both reviewers on one commit, and each returned not ready, on seven findings apiece. Every one was a sentence restating a corrected rule and still giving the old answer; none was a defect in a table, shape or invariant that survived its fix. The contracts file proposed which text governs when a restatement and its table differ, returned to the owner as X1 with W1.

The owner ruled both on 2026-12-09 ([decisions](../rfc/0001-decisions.md#closure-rulings-of-2026-12-09)): the selection mechanisms of V1 are exhaustive (W1), and each rule has one normative home (X1). A final design review then read the RFC, the contracts file and the task plan. It was given their text and named no commit; the text it was given is what `32f9f06f` holds, committed unchanged afterwards, and nothing in the repository binds the review to those blobs. It approved the architecture, C1 to C12, F1 to F16 and X1; required three corrections to governing contracts (the receipt framing grammar, its independence from a reader's schemas, and the manifest's membership rule); asked that superseded sentences leave the RFC's operative sections; and returned seven amendments to the task plan ([decisions](../rfc/0001-decisions.md#final-design-review-2026-12-09)). Those are applied. F1 to F16 are unchanged, and no field, capability or gate row was added. Those were applied in commit `c9b1c21b`. Two independent reviewers then read that one commit, and each returned not ready on narrow points. Both found an ambiguity left in the framing grammar and defects in the task plan; the adversarial reviewer alone found two cases the manifest rule did not decide. Their findings and what was done with each are in the [reconciliation report](../rfc/0001-reconciliation.md#the-final-design-review). An amendment applied is not a finding verified closed: that report says, finding by finding, which state each is in, and this record claims no more than it does. As that report stands, one independent verifier has verified all eighteen findings closed, ten at `a3fd0397` and eight at `f4f5e1e5`, and the adversarial reviewer has not read the commits after `c9b1c21b`. The owner confirmed the choices returned by this review on 2026-12-09, having read `a3fd0397` ([decisions](../rfc/0001-decisions.md#owner-confirmations-of-2026-12-09)); the six amendments made after that commit are returned for the owner's disposition. This ADR stayed Proposed until the ratification recorded below.

### Ratification, 2026-12-09

The owner ratified RFC 0001 and this record on 2026-12-09, as presented at commit `d21920cf`: "I hereby ratify RFC 0001 and ADR 0010, as presented at commit `d21920cf`. Option A, as amended, is accepted. C1–C12, F1–F16 and all recorded owner rulings are binding architectural commitments for Parley-vous." The owner also approved the six amendments of `f4f5e1e5` and the restored example of equal `run` values ([decisions](../rfc/0001-decisions.md#ratification-of-2026-12-09)).

The owner accepted the closure evidence as it is, and as a narrow amendment to the review procedure for this RFC, "not a claim that both independent reviewers approved the final revision". The facts the owner asked to be preserved:

- Both reviewers examined `c9b1c21b` and returned not ready.
- Codex then verified all eighteen findings closed, and the six defects its own first verification raised.
- The adversarial reviewer did not examine any later revision.
- The final verification was focused, and was not a complete fresh review.
- The RFC and the contracts file at `d21920cf` are unchanged from `f4f5e1e5`.
- Conformance of an implementation has not been established.

The review-and-repair cycle that produced `f4f5e1e5` ran without the owner's authorization. The owner approved its amendments, and said that doing so "does not retroactively authorize that cycle".

What acceptance authorizes is the next steps the owner named: recording it, settling T0, preparing PR #538 for its ordinary review and merge gate, and preparing T1's reconciliation of the live issues as a proposal. The task plan is the planning baseline, and its 193 hours and 77-hour path are estimates. What it does not authorize: merging PR #538, filing the gated tasks, changing an existing issue, implementation, a schema freeze or a publication. The hold on PR #363's freeze and release stays. Conform-or-disable stays. "The design is accepted. Its implementation has yet to earn its guarantees."

### Amendments after ratification, 2026-12-09

The repository's ordinary review of pull request #538 found defects after the ratification, two of them in the contracts. The owner ruled a targeted amendment for each ([decisions](../rfc/0001-decisions.md#rulings-on-the-pull-requests-review-2026-12-09)): a row 8a in the outcome table for a tool-owned status beside an unread error, and `receipt_unit` on a sidecar's defect entry in the manifest. The owner also ruled on the plan: #513's work goes into T3, the OG-06 fixture's result on today's `main` is recorded as observed, an adapter scope reduction needs its graph changes approved, and T0 is not filed. This record remains Accepted, and the revision ratified is still `d21920cf`. The amendments follow it and are recorded as amendments; they add no message, capability or gate row.
