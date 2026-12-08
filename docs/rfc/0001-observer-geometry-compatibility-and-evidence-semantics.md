# RFC 0001: Parley-vous: Observer Geometry Compatibility and Evidence Semantics

- **Status:** Editor's edition, reconciled against the repository, with the owner's round 2, round 3 and round 3.5 rulings applied and the third review round's findings disposed. **Proposed; not ratified.**
- **Date:** 2026-12-08 (round 3.5)
- **Supersedes:** RFC 0001, draft for review, 2026-12-07 (commit `66840e90`)
- **Decision:** [ADR 0010](../adr/0010-observer-geometry-compatibility.md), status proposed
- **Companions:** [reconciliation report](0001-reconciliation.md), [field-level proposals and identity contracts](0001-contracts.md), [task plan and traceability](0001-task-plan.md), [decisions](0001-decisions.md)
- **Release gate:** flyingrobots/parley-vous#224 and the schema-freezing portion of PR #363
- **Principle:** Claim only as supported.

The text is the owner's Editor's edition. Every change made to it in reconciliation carries a mark, **[Δn]**, and is listed in [section 13](#13-changes-made-to-the-editors-edition). An unmarked sentence is the Editor's edition's own. A mark of the form **[A1]** or **[B2]** points at a choice the owner ruled on in round 2 (2026-12-07); the text beside it applies that ruling, which is recorded in the [decisions file](0001-decisions.md#round-2-rulings). A mark of the form **[U1]** points at a question that applying the rulings raised. The owner ruled on all five in round 3 (2026-12-08), and reviewed Table 0a row by row (**[R1]**); the text beside each mark now applies the ruling, which is recorded in the [decisions file](0001-decisions.md#round-3-rulings). The rulings fix what each contract must achieve. The exact shapes written to achieve it are proposals until the third review round has read them.

This document specifies the semantic foundation of Parley-vous, the vocabulary that must exist before its first coordinated release, and the additional obligations of optional evidence capabilities. It does not itself change schemas, accept an ADR, authorize implementation, or certify conformance.

## 1. Summary

Parley-vous already has a fundamental epistemic boundary: a receipt is a record, not a proof. This RFC extends that boundary to readers, cross-run relations, projections, custody, and result reuse.

A Parley-vous participant may communicate ordinary testimony, incomplete evidence, or evidence backed by stronger verification. The protocol must preserve those distinctions. A compatible Bash script need not become an Echo runtime; an Echo witness must not be reduced to an unsupported assertion of success.

There are twelve core semantic rules (C1–C12), six optional capabilities, and a freeze-critical set (F1–F16). The core applies to every component. Optional capabilities may be implemented later, but the released vocabulary, default behavior, and obligations must not force a later incompatible change to express them honestly.

The original draft correctly identified that required fields and closed-set changes become expensive after release. This edition additionally treats semantic changes, extension handling, and existing behavior that would violate the core as release-critical. A reserved name in prose alone is not an extensibility guarantee.

## 2. Evidence, release status, and limitations

**[Δ1]** The checks below were run again on 2026-12-07, after the Editor's edition was written, against `origin/main` at `e0551efa` and the public registries. The commands and their output are in the [reconciliation report](0001-reconciliation.md#release-status).

| Question | Finding | Evidence |
| --- | --- | --- |
| Released `parley-vous.*` schemas? | None; 17 drafts at `1.0.0` | No `schemas/released/`; schemas under Unreleased in `CHANGELOG.md` |
| Packages published under the new name? | None | `parley-vous` is 404 on npm, PyPI and crates.io, as are `parley-emit-py` on PyPI and `parley-vous-core` on crates.io; no `parley-vous` tag exists |
| Earlier public contracts? | Yes | `@flyingrobots/parley-emit` 0.4.0 and `@flyingrobots/parley-read` 0.2.0; legacy `parley.*` IDs; deprecation tracked by #225 |
| First coordinated release? | In preparation | #224 is open; PR #363 is open and a draft |

Recheck every emitted schema, package, tag, public API and generated contract before implementation and immediately before freezing. Earlier public names do not become unreleased merely because the repository was renamed. If an affected contract is already public, follow its versioning and migration obligations; do not rewrite published history.

The original author reviewed the research definitions and engineering sections, not their proofs, and compared the spec, SDL, and reference documentation. No mathematical theorem about Parley-vous is established here.

**[Δ1]** One suspected defect is now confirmed. With one readable receipt and one unreadable receipt in the same directory, the TypeScript reader loads the first, records `receipt.unreadable` in `load.defects`, and writes a lens with `loss: {"bound":"none","excluded":0,"folded":0}`, no warning and exit status 0. This was run, not inferred (the script and its output are in the reconciliation report). `none` is defined as "nothing in the window was left out". The cause is that the lens counts loss from the records that reached the ranking (`packages/parley-vous/src/read/digest.ts`, `buildDigest`). The Rust core computes the bound the same way (`crates/parley-vous-core/src/read/lens.rs`); that was read, not run. No other suspected defect in this document has been reproduced, and each stays a risk until its case does so.

## 3. The principle and layers

**Claim only as supported.**

Parley-vous is an interoperable protocol for accountable computation and observation. Observer Geometry supplies the conceptual foundation; Parley-vous supplies operational evidence contracts. Compatibility is not equality of assurance and is not a certification of all results a participant emits.

```mermaid
flowchart TB
  subgraph caps[Optional evidence capabilities]
    P[Causal provenance]
    O[Reproducible observation]
    R[Witnessed retention]
    A[Evidence attestation]
    F[Verified footprints]
    D[Deterministic replay]
  end
  caps --> Core[Mandatory core evidence semantics]
  Core --> Wire[Wire protocol: envelope, messages, schemas, streams]
```

**[Δ2]** "Compatible" needs a meaning that can be checked. Table 0 traces each rule to the definition it draws on and says how closely. A component is Observer Geometry compatible, in this RFC's sense, when it contradicts no row marked *adopts* or *narrows*. That is the whole claim. No shipped text may say more than this table does.

| Rule | Research definition | Relation | What is and is not taken |
| --- | --- | --- | --- |
| C1, C7 | OG II: causal history is a partial order of events; clock time does not order it | Adopts | Occurrence is kept apart from content, and `t` never orders across runs |
| C2 view, fold | OG I: the structural observer's projection, basis and accumulation | Analogy only | A view orders and a fold coarsens. The shipped reader keeps no memory between reads, so it has no accumulation |
| C2 evidence manifest | OG II: the frontier, an antichain of maximal events | Not represented | A manifest lists what a reader held. Its holdings are not closed under causal predecessors, so it is not a frontier |
| C3 loss entries | OG III: the ledger of carried, declared-loss, blocked and refuting atoms, relative to an obligation | Narrows | `unavailable`, `redacted`, `not_retained` and `unknown` are declared loss; `not_permitted` is blocked. `budget`, `folded` and `filtered` are the observer's own coarsening, which the ledger does not hold. Entries are relative to a scope, not to a claim's obligation. `invalid` is not a refutation of any claim |
| C3 `none_in_scope` | OG III: an absence claim needs a negative witness relative to aperture and frontier | Narrows | The posture is relative to a listing (`coverage.basis`) and claims nothing a listing cannot show |
| C4 | OG III: authority-blocked support | Narrows | Policy is applied before observation. No obligation is evaluated |
| C5 | OG II: the footprint (reads, writes, deletes, anchors) and a footprint authority that never under-approximates | Narrows | Reads, writes and deletes, as testimony. Anchors and dependencies on absence are not represented, and nothing is an authority |
| C6 | OG III: equivalence indexed by purpose | Not represented | `inv` names a declared question under a named derivation. It is not an equivalence of results |
| C10 law | OG III: a report is sound when it is no stronger than what is justified; overreport | Narrows | The rule is adopted vocabulary by vocabulary, each value written only when its rule yields it (Table 0a). There is no universal order. No justified status is computed |
| C10 dimensions | OG I: no exact scalarisation of an observer | Adopts | No single trust score |
| Budgets | OG II: a budget whose failure is an obstruction | Analogy only | `budget` caps the size of an answer |
| None | OG III: obligations, discharge, support statuses, witness debt, the degradation budget. OG I: aperture and degeneracy measures | Not represented | Nothing in the first release computes or carries them |

_Table 0. What each rule takes from the research. "Adopts": the rule states the definition's distinction. "Narrows": the rule holds a weaker statement that the definition implies. "Analogy only" and "Not represented": no conformance is claimed._

**[Δ38]** One thread runs through the rules, and the owner has named it **semantic conservation**: when evidence crosses a boundary, the receiving representation must not manufacture a distinction or a guarantee that its source did not justify. The boundaries in this RFC are computation to receipt (testimony), receipt to observation (support and authority), observation to projection (declared loss), SDL to generated codec (the encoding the specification defines), and evidence to tombstone (custody). It is recorded here as a design principle under exploration. It is not a rule of this RFC, no case tests it as such, and it is not claimed as a theorem.

The core is not a profile a reader can decline. A component need not implement a capability, but it MUST NOT claim its guarantees without meeting the associated obligations. When a component emits a core field, it is bound by its semantics even if it does not advertise an advanced capability.

Normative language in C1–C12 and the freeze gate is proposed for adoption by ADR 0010. Field spellings and examples are design targets, not claims about existing schemas. The implementation work must specify exact types, cardinality, legal combinations, defaults, extension behavior, and test vectors before the freeze. Any change that weakens an accepted semantic requirement requires an explicit decision, not an implementation convenience.

## 4. Core semantics

### C1. Content identity is not occurrence identity

**Rule.** Equal content MUST NOT establish causal origin. Content equivalence may support discovery, deduplication of bytes, and candidate association. A candidate association MUST remain distinguishable from an asserted or independently supported provenance relation.

| Identity | Answers | Carrier |
| --- | --- | --- |
| Run | Which execution occurrence? | `run` |
| Event | Which event within that occurrence? | `(run, seq)` |
| Value occurrence | Which specific production or observation? | `(run, slot)`; `seq` optionally names the record that binds it **[A3]** |
| Content | Which bytes? | Raw `sha256` commitment |
| Invocation | Which declared question, under which derivation? | `inv` + `inv_derivation` |
| Receipt evidence | Which exact framed receipt bytes? | Typed `receipt_id` (C9) |
| Evidence basis | Which authorized inventory and acquired evidence did the reader hold? | Typed manifest identity (C2, C9) |
| Derived copy | Which distinct representation or projection? | Typed artifact identity and derivation (C11) |

**Fields.** Add optional `from` and `origin` to input descriptors, and define output occurrence slots in `receipt.outputs` in the initial release. A slot MUST uniquely identify one output within its event. The reference is a claim by the consumer, not a proof of its own truth. **[A3]** Ruled: the earlier sentence "A slot MUST uniquely identify one output within its event" is superseded. A slot is unique within its **run** and names one production occurrence, not a path, a role or a content. `(run, slot)` is the occurrence identity. `seq` is optional in a reference and, when given, names the record that binds the slot. The reason is the Editor's edition's own case OG-17: a consumer that reads an output before the producer has written the record that reports it cannot know that record's `seq`, which is assigned when the line is written (spec §1.3). The invariants:

- A slot is bound at most once in a run. A second binding of a slot already bound is a conflict, which a writer MUST NOT emit and a reader marks and keeps (C7).
- Producing the same content again, or writing the same path again, is a new occurrence and takes a new slot.
- A consumer MAY name a slot before the record that binds it is available. Such a reference is **unresolved**, and stays so until a record binding that slot is held. It is never resolved from a matching digest or path.
- When a reference gives `seq`, it MUST agree with the record that binds the slot. A disagreement is an invalid reference, not a second occurrence.

Allocating a slot and recording evidence about it are thus separate acts. The first release defines no way for a producer to tell a streaming consumer the slot it has allocated; that transport is tool-owned, and a consumer that was not told names nothing.

```json illustrative
{
  "path": "build/tokens.json",
  "role": "configuration",
  "sha256": "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08",
  "from": {"run": "01JD3KP5W2X8Y4Z1A7B3C9D6E2", "seq": 7, "slot": "tokens"}
}
```

`origin: "external"` declares a root outside the modeled provenance history, not a claim that no producer exists anywhere. Absence of both fields means origin unstated. `from` and `origin: "external"` MUST NOT contradict one another. **[Δ3]** They are mutually exclusive on one descriptor, as `sha256` and `error` already are; `from` may accompany `error` (the consumer names what it tried to read). Round 1 added that it may name only an output that carries a digest; that was withdrawn in round 2 (contracts Table 1b, OG-47) and survived here until the third review found it. A composite value may name distinct constituent inputs or a separately recorded production; a single occurrence reference does not silently represent an arbitrary multi-source derivation.

**Invariants.**

- Separate reference declaration, target resolution, digest/size consistency, causal consistency, and evidential support for actual consumption. A successful resolution does not prove that the bytes were actually consumed.
- A reader MUST NOT invent a producer from a digest match, even if exactly one matching producer is currently visible.
- A producer's `end` need not precede its consumer. A pipeline can consume a produced occurrence while the producing run is still active. The relation concerns production and consumption occurrences. A record binding an occurrence may be emitted later than the underlying effect; its emission time must not be substituted for the effect time. Stronger temporal claims require their own support.
- Incidental producer occurrence identity MUST NOT enter a content-based `inv` derivation merely because `from` is present. If origin itself changes the computational question, declare the relevant origin as an explicit semantic dependency under C6.
- Deduplicating bytes does not deduplicate distinct run or value occurrences.

**Refusals and limitations.** An absent target is unresolved, not automatically false. A resolved mismatching digest is a contradiction of the claimed content relation. **[Δ4]** An unauthorized target MUST NOT be opened, and MUST resolve exactly as a target that does not exist would. A writer MUST NOT emit `from`, or the invocation link of C7, naming an occurrence outside the disclosure scope configured for its own receipt; absence then means unstated. A run id carries its creation time, so a reference discloses when the named run began. A cyclic causal assertion is not admitted as a valid causal relation (C7).

### C2. An observation is a first-class derived evidence artifact

**Rule.** A digest, summary, ranking, or audit is a computation over evidence. Its result MUST declare its question, authority, evidence basis, observer plan, examination, reading, support, and residual. A reader MUST NOT substitute paths or a wall-clock interval for evidence identity.

| Coordinate | Meaning |
| --- | --- |
| Question | Asker, principal if applicable, purpose, focus |
| Authority | Policy and effective authorization/disclosure context (C4) |
| Evidence | Authorized sources, inventory, acquired artifacts, defects, snapshot posture |
| Plan | Projection/view, native representation, fold (a coarsening; the shipped reader has no accumulation) **[Δ5]**, window axis, budget, relevant versioned rules |
| Examination | What was actually evaluated and whether the declared scope was covered |
| Reading | The returned records, runs, or derived answer |
| Support | Claim targets, admitted evidence references, obligations and their status. **[B4]** Ruled: a generic `support` member and a general claim calculus are deferred; the support obligations are not. See below |
| Residual | Losses, unknowns, and limitations (C3) |

**[B4]** The first-release lens makes a small, fixed set of derived assertions of its own: which records are in the window, what was examined (`coverage`), what was lost (`loss`), what each run reported and what the reader concludes from that (`runs[]`), and which runs stand for others (the fold). Each of these is a claim, and each MUST have:

- a **normative interpretation rule**, fixed by the version of the lens schema that `_schema` names, so that a change of rule is a change of version (the decision table for coverage and loss, the outcome rule, the fold rule, each in the [contracts file](0001-contracts.md#parley-vouslens));
- **identifiable evidence**: the records it rests on by `(run, seq)`, the evidence basis by its manifest identity or its stated `unidentified` or `withheld` posture, and the defects by their entries;
- its **scope** (`coverage.scope`, the window and its axis, the authority) and its **limitations** (`loss.by`, `coverage.basis`);
- an **honest unknown** wherever the rule cannot decide.

What is deferred is a general member in which a reader judges an arbitrary named claim, with obligation ledgers, proof material or attestations. That belongs to an attester's records (ADR 0008). The lens does not assess a claim it has no rule for, and says nothing that reads as if it had.

Reserve the word `basis` for the observer's native distinctions where used in its mathematical sense. Use `evidence` for the reader's historical holdings.

**Fields.** `lens.evidence` and `lens.coverage` are required. Evidence identity and reproducibility are not the same thing. Evidence identity names a manifest when one can be constructed and lawfully disclosed; it may name an incomplete acquisition. A tagged posture distinguishes `identified`, `unidentified`, and policy-based `withheld`. `id` is required for `identified` and absent for the other variants. A stable snapshot is a separate property, not implied by a manifest digest. **[Δ7]** `identified` names the reader's manifest. It does not name the evidence: two different unreadable files with the same name in the same source give one manifest, so equal identities do not show equal evidence. (Round 2 review: files with different names or sources give different manifests, since each entry names its source and unit.) Asserting a stable snapshot requires naming the mechanism that established it, and the first release defines none, so a first-release reader MUST state `unknown`.

Illustrative shape (digest omitted because the example is unidentified):

```json illustrative
{
  "evidence": {
    "identity": "unidentified",
    "stable": "unknown",
    "sources": [{"kind": "receipts", "location": "repository"}]
  },
  "coverage": {
    "scope": "authorized_query_window",
    "inventory": "unknown",
    "examined": "partial"
  },
  "loss": {
    "bound": "unknown",
    "by": [{"kind": "unavailable", "unit": "receipt", "quantity": "unknown"}]
  }
}
```

The final SDL MUST express these distinctions, not necessarily these precise spellings. `stable` has established-stable, established-unstable, and unknown postures (a Boolean with an explicit unknown alternative is acceptable). `coverage.inventory` describes completeness of the authorized inventory within the stated focus/window. **[Δ6]** It MUST state what it rests on (`coverage.basis`). The only basis the first release defines is a listing made at acquisition. A listing shows what was present when it ran; it is not a witness that nothing else existed. Every coverage and loss posture is therefore relative to the stated basis, and under `listing` none of them is a claim about units a listing cannot show. `coverage.examined` describes examination of that scope. The scope MUST be identified independently of successful loading; redefining the scope as only what loaded is forbidden when the query asked for a wider scope.

**Manifest.** Define a versioned, immutable evidence manifest before release (C9). **[Δ9]** The exact encoding proposed, with three independently built sets of vectors, is in the [contracts file](0001-contracts.md#the-canonical-manifest). A manifest is not a causal frontier. By default only its identity is written; the manifest body is kept only where a policy says so, because it is an inventory of what the asker held. The manifest binds the authorized source scope and source snapshot/position where established, source units and copy kinds, identities of acquired artifacts (including incomplete and projected artifacts), and permitted acquisition or enumeration defects. Unknown inventory or content MUST be explicit; a generic "no receipt identity" token is not an identity for different byte sequences. Logical locators are not commitments. A manifest containing an explicit acquisition failure is a manifest of partial acquisition, not a claim that the failed content is known.

The query, effective policy context, reader version, projection and accumulation versions, budget semantics, and any other result-influencing inputs MUST be recorded in the observation plan if reproducibility is claimed. A basis identity alone does not identify the answer.

**Invariants.**

- `examined: whole` requires an established inventory for the named scope, successful examination of all required evidence in that scope, and no unresolved condition that could change the claim. An unreadable expected receipt, a possibly relevant quarantine, or an unestablished snapshot prevents a whole-scope claim. **[U4]** Ruled (round 3, B+): the last clause of that sentence is amended by the owner. Every first-release lens states `stable: unknown`, so as written it made `whole`, and with it `none_in_scope`, unreachable in the first release. The sentence now ends: an unreadable expected receipt or a possibly relevant quarantine prevents a whole-scope claim, and

  > An unestablished snapshot prevents a snapshot-relative completeness claim. Listing-relative completeness MAY be established independently, provided the listing basis and snapshot limitation accompany the claim.

  So `examined: whole` under `basis: listing` with `stable: unknown` is a legitimate claim: the authorized sources were enumerated and every enumerated unit in scope was examined. It is not a claim that the listing captured a complete or stable history, and it is never shown, carried or summarized without its scope, its basis and the snapshot limitation. A human rendering says "all enumerated records examined; stable snapshot not established", never "complete history examined". `none_in_scope` is permitted only under its own scoped loss contract: an empty ledger, within that scope, on that basis ([contracts](0001-contracts.md#parley-vouslens), Table 3a; OG-61). **[Δ8]** A defect may be set aside only when coordinates that can be read without the defective content place the unit outside the scope, and the exclusion is itself recorded; or when the unit is of a run withheld under V2, whose only trace is the policy's fixed marker (contracts, the two exclusions). An unreadable receipt has no readable `t`, so it is never outside a `writer_t` window.
- A stable snapshot may be incomplete; an unstable enumeration may still yield a particular materialized collection. Neither licenses a claim of complete history.
- A reader can compute from a fixed authorized materialization even if the live source changes later. A before/after listing, matching timestamps, or absence of detected changes is not by itself proof of snapshot consistency.
- Readers MUST surface relevant load defects, missing units, sidecar defects, and unknown inventory instead of returning a misleading empty result.
- The reader's own receipt records the observation. Reading observations as evidence is allowed when admitted as derived artifacts with their provenance and limitations; they never silently substitute for the original records.
- A disclosed basis MUST obey C4. Withholding its identity or manifest for policy reasons does not confer reproducibility on the disclosed answer.

**Refusals.** If no authorized evidence source can be established, decline or emit a typed unsupported/undetermined answer with no unsupported negative claim. Distinguish an established empty authorized scope from failure to establish the scope. Do not assert absence of events beyond the scope.

### C3. Coverage, support, and loss are distinct

**Rule.** Loss MUST be typed, scoped, and relative to the declared observation. An inability to examine evidence is not evidence of its absence. Counts are not bounds on semantic distortion.

| Loss category | Meaning |
| --- | --- |
| `budget` | Required examination or representation cut by the budget |
| `folded` | Distinctions represented through a declared aggregation/equivalence |
| `filtered` | In-scope evidence omitted by a purpose/view rule |
| `unavailable` | Required evidence could not be retrieved or opened |
| `invalid` | Evidence failed decoding or a specified validation obligation |
| `redacted` | Information withheld in the producer's or derived representation |
| `not_permitted` | Authority prevented an operation, disclosable only under C4 |
| `not_retained` | Evidence known to have left specified custody |
| `unknown` | Extent or cause of a material limitation is not established |

Do not map these mechanically to Observer Geometry support statuses. Invalid evidence may be refuting evidence about a validation claim, but it need not refute the object claim the reader was investigating. A category describes a limitation; a support status concerns a named obligation.

**Fields.** `loss.by` is required in the first release. A ledger entry names its cause, unit, quantity posture (exact count or unknown; permitted bounded quantities may be added under a defined contract), and scope where necessary. A known zero differs from unknown. The ledger MAY contain multiple units and overlapping causes; counts are not summed unless the contract establishes a disjoint, common-unit partition. If the existing `excluded` and `folded` aggregates remain, they MUST be precisely defined derived summaries and must not imply more than the ledger. They may be omitted or explicitly unknown if their quantity is not established; do not use zero as a placeholder.

| `loss.bound` | Meaning |
| --- | --- |
| `none_in_scope` | Established inventory, whole examination and an empty `loss.by`; not a claim about anything outside the stated scope or beyond the stated basis **[Δ10]** |
| `count_only` | Established inventory, and every entry's quantity exact in a named unit; no semantic distortion bound is established **[Δ10]** |
| `unknown` | A material loss or its extent is not established, or the report cannot justify either stronger posture |

**[Δ10]** The three postures follow from the inventory and the entries by two rules, each total, which are in the [contracts file](0001-contracts.md#parley-vouslens) (Tables 3a-i to 3a-iii; one table until round 3). An empty `loss.by` is a claim of no loss only where the inventory is established: with an unknown inventory the bound is `unknown` whatever the ledger holds with the entry each existing load defect becomes (Table 3). A fold or a budget cut is an entry, so a folded or cut answer is never `none_in_scope`. An empty `loss.by` is a claim that nothing was lost, never a default.

Retire `none`. Do not report `none_in_scope` merely because every record read was named, if a projection, fold, material defect, unknown inventory, or in-scope omission remains. A focus/window can narrow the query's scope explicitly before evaluation; a later projection cannot retroactively narrow coverage to hide a loss. `count_only` never establishes that the answer is approximately correct.

A policy that restricts disclosure is not, by itself, evidence of missing authorized records. If the authorized scope is complete and a no-loss assertion about that scope is itself permitted, `none_in_scope` remains possible. Conversely, restricted reporting MUST NOT yield a stronger public posture by hiding an authorized material limitation. When disclosure forbids detail, use a permitted coarse/unknown posture or withhold the dependent conclusion.

**[Δ11]** As first written, and superseded by the four cases at the end of this paragraph (contracts Table 3a-iv), which are the rule: a `not_permitted` entry was to be a function of the query and the effective policy alone, present in every answer to that query under that policy. What survives of it is that no entry carries a count or names what the policy does not permit naming, and that the presence of an entry never depends on a fact the policy forbids disclosing. A refusal by the operating system to open a file in an authorized source is `unavailable`. Without this, the entry would itself be the leak C4 forbids. **[Δ40]** The second review round showed that the sentence "It is present in every answer to that query under that policy" put a unit outside the authorized scope into the ledger of that scope, made every such answer `partial`, and said what `authority.narrowing` (B5) now says. So: a narrowing of the scope by the policy is stated by `authority.narrowing` alone and is never a loss entry. `not_permitted` is kept for an operation inside the authorized scope that the policy forbids, under the rest of this paragraph ([contracts](0001-contracts.md#parley-vouslens)). **[R1]** Rounds 3 and 3.5 fixed the boundary in four cases, which the contracts file states as Table 3a-iv: a policy that may narrow the scope says so in `authority.narrowing` and writes nothing in the ledger; a unit outside the authorized scope is never an entry; an examination of a unit in scope that is established to have been blocked, where the policy lets that be stated, is a `not_permitted` entry and leaves the examination incomplete (`partial`); and where the policy forbids a class of operation and whether any unit was affected may not be stated, the entry is of kind `unknown`, written whether or not any unit was affected, and the examination is what Table 3a-ii gives with that entry in the ledger. Table 3a-iv is the rule, and its rows 5 and 6 give the two cases where that may be stated: what could not be established is the defect Table 3 gives it, and an established absence is no entry. In no case does an entry depend on a fact the policy forbids disclosing.

**Refusals.** Loss alone is not necessarily grounds to refuse. A claim whose required support was lost or cannot be lawfully described MUST be weakened or refused under C10. A reader MUST NOT manufacture a reason or count to fill an unobservable ledger entry.

### C4. Authority precedes observation; disclosure is independent

**Rule.** Evidence not authorized to influence an answer MUST NOT influence its selection, grouping, ranking, ordering, counts, identifiers, wording, error choice, or other declared result fields. Evaluate-then-redact is non-conforming. Disclosure separately constrains the output of the authorized computation.

Authorization, focus, projection, purpose, and disclosure are five distinct coordinates. Permission to query a scope does not imply permission to learn all metadata about that scope or the excluded universe.

**Fields.** `query.authority` and `lens.authority` are required. They distinguish requested context from the effective context applied by the host. Record a policy identity/version and, on the lens alone, a disclosure posture (the query carries the requested context, on which the requester cannot know the disclosure: second review, Codex 12); a shared reader also needs an authenticated effective principal/delegation context where required by policy. A context reference may be opaque or withheld if disclosure requires it. `asker.tool` names the acting program. `asker.on_behalf_of` is optional and represents an asserted principal; the host MUST NOT treat it as an authenticated delegation grant. **[Δ16]** It is recorded as asserted and unauthenticated, and it never appears in `authority`. The effective principal comes only from the host's authentication. Where a policy requires an authenticated principal, a mismatch is refused before observation. (Round 2 review, Codex 12: round 1 required this of every policy but `local-user`, which went further than D9 and is withdrawn.) Shared-reader policies MAY require authenticated delegation and reject missing or mismatched claims.

```json illustrative
{
  "asker": {"tool": "agent", "on_behalf_of": "principal-17"},
  "authority": {
    "policy": {"id": "local-user", "version": "1"},
    "disclosure": "authorized_scope",
    "narrowing": "none"
  }
}
```

This is the lens's effective `authority`. The query carries the requested context instead, which records whether a policy was named or not; a read that names none is refused (**[U2]**, below) ([contracts](0001-contracts.md#parley-vousquery)).

`local-user` is an explicitly selected local policy, not an assertion that OS readability authorizes every file for every purpose. Host configuration MUST delimit admitted sources and disclosure; OS access is an upper bound on access, not a grant created by the protocol. A shared reader MUST NOT silently fall back to this policy. **[B7]** Ruled, in three parts.

- **A policy label does not establish equal authority.** Two hosts that both write `local-user` need not admit the same sources or disclose the same things. Wherever a claim depends on the identity or the reproducibility of the effective context (that two observations were made under the same authority, or that one can be reproduced), the effective source and policy context MUST be bound to it, and a component MUST NOT rest that claim on the policy's id and version alone. The lens's source list contributes to the distinction and does not by itself establish it: its tokens are logical (`receipts`, `repository`) and are the same on every host. The first release adds no member for this and claims no reproducibility; a comparison of two lenses across hosts therefore treats the effective context as not established. A member that binds the context can be added later as an optional one, because a reader that ignores it claims less.
- **`on_behalf_of` is asserted.** It is recorded as asserted unless authentication and delegation have each been independently established, which nothing in the first release does. An agent acting for someone else does not acquire permission to disclose everything its operating-system user can read: the admitted sources and the disclosure are the host configuration's, and the assertion widens neither.
- **A default is not a grant, and the first release has no default.** **[U2]** Ruled (round 3, C); this supersedes the default-policy allowance of round 2, which read: "A reader applies `local-user` when no policy is named only in a trusted local context." No component can establish a trusted local context from the fact that a command was launched: an agent or a service can launch it, a subprocess inherits its environment from whatever started it, and a program that reads locally can relay what it read. So every read selects its authority policy explicitly. Neither the command nor the library applies a policy the caller did not name; a read that names none receives a typed refusal before any evidence is acquired, and nothing falls back to operating-system permissions. Selecting `local-user` is a selection: it is not authentication, delegation or a grant, and the host must still establish that the policy applies. A user-owned configuration that selects a policy for the user's own reads could give the ergonomics back without inferring authority; that is a separate decision and is not made here. The refusal codes are in the [contracts file](0001-contracts.md#parley-vousquery). **[round 3.5]** The three refusal codes are approved as written, and each is decided before acquisition from the request and the host configuration alone, so a refusal shows nothing about what the sources hold. Two points came from the third review. "Every read" is every released entry point that lists, opens or probes a source, the exported loaders included. **[V1]** Ruled (closure rulings): source selection is not authorization. The host establishes the authority context independently of the request; a caller's argument, a configuration the host trusts, or an environment variable that configuration enables then selects sources within it. An inherited environment variable alone is refused, a path from a caller the host does not trust establishes nothing, and `local-user` is not a multi-tenant authorization mechanism.

**[B5]** Ruled: `authority.narrowing` is added. It states whether the policy can make the authorized scope smaller than the scope asked for: `none` or `possible`. It is a function of the policy alone. `possible` MUST NOT depend on, and does not establish, that any excluded evidence exists.

**Invariants.**

- Apply authority before loading or evaluating evidence for the requested observation. A trusted host may perform necessary access-control operations, but their internal results MUST NOT become unauthorized query inputs.
- All public counts, manifest identities, source listings, references, loss entries, and errors are evaluated over admitted information and permitted disclosure. A `full` label never authorizes discovering or counting forbidden records.
- A separately authorized policy-metadata observation may report permitted blocked-scope information; this does not authorize blocked payloads or linkage. No `not_permitted` count is produced by inspecting inaccessible records merely to count them.
- For fixed query, effective policy and permitted inputs, adding or changing evidence outside the authorized surface MUST NOT change the disclosed semantic result. Policy-declared fixed withholding markers are allowed. An error or bound that changes only when a hidden record exists is a leak.
- **[Δ12]** Stated so that it can be tested: let Auth(π, E) be the evidence that policy π authorizes in store E. For any two stores E and E′ with Auth(π, E) = Auth(π, E′), and any query, everything the reader emits on every channel (stdout, stderr, exit status, its own receipt, sidecars, cache and retention records) is identical, except the fields this specification lists as specific to the occurrence (the read's own `run` and `t`), whose values MUST NOT depend on anything outside Auth(π, E). Whether a unit is authorized MUST be decidable from attributes of its source, without opening its content; a unit whose authorization cannot be decided that way is excluded and uncounted.
- **[Δ13]** Whether a field is disclosed or withheld (a value against a withholding marker, `withheld`, an omitted locator, a present or absent reason) is a function of the effective policy alone. **[R1]** That decides disclosure and nothing else. Where the policy discloses, which value is written is a fact about what the reader did: under a disclosing policy `evidence.identity` is `identified` or `unidentified` by whether a manifest identity was established; under a withholding policy it is `withheld` always.
- **[Δ14]** A derived record (a lens, a manifest, a retention record, a cache record, a projection) is authorized to a principal only if every unit of evidence it was computed from, names or copies is. Otherwise it is projected first under C11.
- **[Δ15]** A time budget makes timing part of the answer. Under a policy that can exclude evidence present in a source, a reader MUST refuse `budget.ms`, or report its expiry identically whatever caused it.
- Disclosure constraints apply to the reader's own receipt, diagnostics, projections, cache references, and retention records. They apply to the presence or absence of an optional field, not just its value.
- The protocol does not certify physical side-channel resistance (timing, resource use, cache state, etc.) without separate implementation evidence. A shared implementation MUST document such limits and MUST NOT claim stronger noninterference than tested.

**Refusals.** If effective authority cannot be established, refuse before observation. An authorized query MUST NOT reveal whether an inaccessible target exists through its refusal. A required field that cannot be lawfully disclosed must use a defined non-disclosing variant, or the dependent observation/operation must be withheld; never fill it with a secret or fabricated value.

### C5. Footprints are declared, observed, and verified separately

**Rule.** What a program declares it may touch, what it or a witness reports having touched, and what a specified verifier establishes are different evidence objects. No one may be reported as another.

| Footprint | Carrier | Assurance |
| --- | --- | --- |
| Declared | `effects` on the command line | Permitted/intended pattern, not evidence of actual effects |
| Observed/reported | `receipt.inputs` and `receipt.outputs`, with source and completeness posture | Testimony or instrumentation evidence, not automatically verified |
| Verified | Separate check/attestation referring to exact evidence and obligation | Only what the named procedure establishes |

Add `receipt.outputs` in the first release with optional emission by participants and a defined absence meaning. **[Δ17]** A completeness claim covers reads, writes and deletes at the paths the run names. It does not cover anchors or dependencies on absence (Table 0), so `claimed_complete` is not a footprint authority and MUST NOT be used as one. An output whose content was observed and whose digest would confirm a guess of short or predictable bytes may state `withheld` in place of the digest and size, which is distinct from `unknown`. Add `complete` at the footprint-record level, not separately on each input descriptor. Distinguish `claimed_complete`, `known_partial`, and `unknown`. A producer's own completeness claim is testimony. A verifier's finding is a separate check, even when the producer supplies proof material.

Illustrative output payload:

```json illustrative
{
  "outputs": [
    {"slot": "tokens", "path": "build/tokens.json", "op": "produce", "sha256": "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08", "bytes": 18422},
    {"slot": "stale", "path": "build/old.json", "op": "delete"},
    {"slot": "index", "path": "build/index.json", "op": "modify", "state": "unknown"}
  ],
  "complete": "known_partial"
}
```

An output occurrence with known content has a digest of the actual observed bytes, not intended bytes. A deletion describes an observed transition to absence at a named coordinate/scope; it carries no new-content digest (a prior content reference MAY be supported separately). An attempted but unconfirmed effect must be distinguishable from a completed effect. `state: unknown` does not assert a particular resulting value. Slot uniqueness and legal field combinations MUST be validated.

**Invariants.**

- A component reporting actual effects MUST preserve known effects and unknown extents, including on handled failures. It MUST NOT treat failure as rollback unless rollback is supported by evidence.
- A run that crashes may be unable to emit a terminal footprint. Missing outputs or a missing terminal event means unknown/incomplete, not no writes or a clean abort. An explicitly claimed empty complete footprint differs from omission.
- Where a writer settles a footprint before `end`, it MUST ensure its asserted scope includes relevant subsequent effects or explicitly excludes them. Bookkeeping remains separately described in `effects.bookkeeping`; it cannot be hidden if relevant to a stated claim.
- Bind digests to the bytes actually consumed or observed, or to a valid pinned snapshot/dependency commitment. Hashing a mutable file before or after an unbound read is not evidence that those bytes were read.
- A declared upper bound on dependencies is not an independently verified footprint. A signature or another observer's report is not proof of completeness without a suitable verification procedure.

**Refusals.** A basic producer can omit an unsupported footprint claim. A reader asked for a verified or complete footprint MUST distinguish claimed completeness, supporting verification, partial knowledge, and unknown. It must not grant reuse eligibility merely because `complete` says `claimed_complete`.

### C6. Invocation identity has a limited, versioned meaning; reuse is not replay

**Rule.** `inv` names a declared computational question under a particular derivation. It is not a proof of determinism, semantic equivalence, successful execution, or lawful reuse.

**Fields.** Wherever `inv` is carried, its derivation identity/version MUST be available unambiguously. Add `inv_derivation` to the head and relevant invocation records in the initial contract. Require it when an `inv` is present; repeated carriers MUST agree. **[Δ19]** The SDL has five carriers of `inv`: the bootstrap line, the head, `receipt.inputs`, `cache.hit` and a lens's run section. Each gains the member. A fold or a lookup keys on the pair, never on `inv` alone; the reader folds on the bare value today. The three writers do not share one derivation today (flyingrobots/parley-vous#293 and the Python writer's member order), so each needs its own name until it runs on the core. The derivation contract defines tool identity, resolved question, dependency commitments, relevant execution context, serialization and digest procedure. A common derivation for all tools is not required now, but the derivation a tool uses MUST be named and defined before it claims interoperable comparison.

A producer MUST omit `inv` if it cannot establish a sound basis for declaring a read footprint that conservatively covers relevant dependencies under its derivation, or cannot bind the required dependency commitments. **[Δ18]** "Sound" here is the producer's own claim: the presence of `inv` is testimony that the declared read footprint covers the dependencies the derivation names, and is never evidence of that coverage. This includes undeclared environment/tool state, unbound mutable reads, and relevant secret inputs which cannot be lawfully committed. A producer may retain an explicitly weaker diagnostic `fingerprint` under a separately defined contract; it has no invocation-equivalence or reuse semantics. The first release need not introduce `fingerprint`.

For lookup before execution, the dependency basis used by the lookup must already be established under the reuse contract; a post-hoc footprint cannot retroactively justify a lookup. `inv` may be a sound declaration without a verified footprint, but the reuse decision MUST meet its own eligibility obligations.

| Comparison | Permitted statement |
| --- | --- |
| Same comparable `inv`, same comparable result | Agreement on the declared question and result representation |
| Same comparable `inv`, different comparable result | Observed divergence; no cause inferred merely from the digest |
| Different comparable `inv`, same result bytes | Content agreement; identity keys differ |
| No `inv` | Invocation equivalence not established |
| Different or unavailable derivations | No invocation-equivalence comparison unless a separately established translation permits it |

No row independently proves determinism. Differences in derivation or declared inputs need not establish semantic inequivalence.

| Term | Meaning |
| --- | --- |
| Re-execution | Run the computation again |
| Replay | Reconstruct an execution or state transition under a defined replay contract |
| Reuse | Return a previously produced result |
| Verification | Check a named claim against its evidence obligations |

Rename the cached-answer operation from replay to reuse throughout spec §§2.3, 5.3, 5.4, public reader/API names, examples, and documentation. Respect any already-published legacy API contracts. **[Δ20]** No component in the repository serves a cached answer or emits `cache.hit` today; what ships is the reader's ruling on whether a bundle would be eligible (`Replay`, `ReplayReason`, `Ruling`, `Bundle.replay`, `Load::replay_of`, the `replay_unavailable` counts). The rename gives that ruling a name that says how little it decides, and keeps it apart from a decision to serve.

**Refusals.** `cache.hit` MUST NOT assert or imply fresh execution or repeated effects. Preserve the existing two-sided redaction/secret eligibility rules. Missing/invalid commitments, unsupported derivations, unverified required conditions, disallowed disclosure, incompatible context, or missing required original evidence prevent reuse. Return typed reasons at the permitted disclosure level. A reuse operation is its own occurrence, not another copy of the original execution. **[Δ21]** A reuse lookup is an observation under C4: candidates are drawn only from evidence authorized to the effective principal, an unauthorized candidate is a miss that cannot be told from no candidate, and a typed refusal reason is given only about an authorized candidate.

### C7. Causality is not chronology

**Rule.** Cross-run wall-clock order does not establish causality. Distinguish invocation, data, and knowledge relationships.

| Relation | Carrier | Claim |
| --- | --- | --- |
| Invocation | Optional `triggered_by` on bootstrap/head **[A1]** | An explicit request, recorded at the named event, initiated this invocation |
| Data | Optional `from` on an input descriptor (C1) | This input derives from the named output occurrence |
| Knowledge | Evidence manifest and plan on the lens (C2) | This observation used or held the named evidence under its stated scope |

Bring the minimal optional `cause` and `from` vocabulary into the first release. Reconcile bootstrap and head copies and reject contradictory assertions. This revises the implementation timing of ADR 0006, not the intended distinction between relations. **[A1]** Ruled: the member is `triggered_by`, and "`cause`" in the two sentences above and in the table as the Editor's edition had it is superseded. ADR 0006's ruling goes further than timing: it names four relations and says "do not collapse them into one `cause` field". They stay four:

| Relation | Meaning | First-release carrier |
| --- | --- | --- |
| Triggered by | An explicit initiating request | `triggered_by` on the bootstrap line and the head |
| Derived from | A particular input's provenance | `from` on an input descriptor (C1) |
| Caused by | A broader asserted causal relation | Tool-owned; no protocol member |
| Correlated with | Association without causation | Tool-owned; no protocol member |

`triggered_by` MUST name the initiating request. It MUST NOT name whichever process merely launched the current one: a shell, a supervisor or a scheduler that started the process without asking for this run is not its trigger, and a writer that cannot tell omits the member. Where the bootstrap line and the head both carry it, the two MUST agree. ADR 0006 also lists what must be settled before its option C: how the value reaches a child without a stale value reaching a grandchild, that the link stays out of `inv`, the secret check, and how a fold treats two runs of one `inv` with different links. Those are acceptance criteria of the task. **[Δ22]** "Reject contradictory assertions" binds the writer, which MUST NOT emit two copies that disagree; a reader that finds them marks the conflict and keeps both. Full distributed graph traversal, causal slicing and cross-repository transport remain optional.

In §1.3, specify that `seq` orders records within a run, not necessarily the real-world times of every effect they describe. `t` records the writer's clock. Across runs it MAY define a named display or writer-reported temporal window, but MUST NOT establish happens-before or data dependence. Freshness conclusions need a defined clock/trust/uncertainty policy or remain writer-reported time observations. A causal reference is an asserted relation whose support is separately assessed; it is not a proof of the ordering just by appearing in a field.

**Fields.** Require `window.axis` on query and lens. **[Δ23]** `from` and `to` are required exactly when the axis is `writer_t`, so that a later axis can carry members of its own without retyping two integers. Define `writer_t` as the initial axis with explicit endpoint inclusivity, units, record versus run membership, and partial-run treatment. Specify the exact interpretation in the normative query reference before freeze. A later stream-order axis is allowed only under the actual versioning rules; a wall-clock axis never masquerades as a frontier.

**Invariants and refusals.** A component resolving relationships MUST distinguish unresolved, conflicting, invalid and supported assertions. An unsupported causal cycle must not be admitted into the valid causal graph. Validate cycles at the level of the endpoints defined by each causal relation. Do not mix record-emission order with effect-occurrence order unless the relevant contract establishes that correspondence. A run-level graph may appear cyclic because runs stream data to one another. If an output occurrence can be reported after its consumption, the later report must not itself create a fictitious causal cycle. Distinct original records claiming the same `(run, seq)` with different authoritative content are a conflict. A declared transformed copy is not automatically such a conflict (C11). Preserve conflicting testimony without silently selecting a winner.

### C8. Retention is a witnessed, scoped custody transition

**Rule.** A component that intentionally removes retained evidence MUST record the custody transition, or refrain from claiming witnessed removal. No record of removal establishes global deletion, revocation of disclosure, or historical nonexistence.

The core defines `receipt.retention` before freeze. Implement it for retention performed by the released Parley-vous components; alternatively, disable destructive protocol-managed retention in the first release until its obligations can be met. **[A2]** This reaches further than the reader work the reconciliation table names. Spec §5.1 is normative today ("MUST state a retention policy and SHOULD enforce it"), and all three writers delete receipt bundles in the ordinary life of a run, and history segments where a stream is configured, and record one `receipt.step` after the deletion. The Rust core already has a lock, an atomic move aside, a check before deleting and recovery of an interrupted pass (`crates/parley-vous-core/src/write/retain.rs`); the TypeScript and Python writers delete and then record. "Conform or disable" is therefore a choice about every writer's default behaviour. Ruled: destructive managed retention conforms **in the Rust core**. The TypeScript and Python writers either delegate to that mechanism, or independently demonstrate equivalent conformance against the same cases, or perform no destructive managed retention. The minimum order of a pass:

1. Acquire the applicable custody lock.
2. Durably record the retention intent. **[U1]** "Durably" is process-crash consistency in the first release, and no more.
3. Perform the custody transition.
4. Determine the observed outcome.
5. Durably record the outcome. **[U1]** As step 2.
6. Release the lock, where the retention invariants allow the anchor to be removed (contracts, invariant 6).

An interrupted pass MUST be recoverable, or its outcome MUST remain explicitly unknown. **[U5]** Ruled (round 3, A+). The second review showed that recovery as it exists cannot find an intent whose pass deleted every part and then stopped, and that an abandoned lock stops every later pass until a person acts. The lock file is now a **recovery anchor**, kept until the intent it stands for is settled. The ruling's invariants: the anchor is written before any change and is never overwritten by a later pass; abandonment is established by the documented procedure, never guessed from a timeout; recovery takes exclusive retention authority before it proceeds; a settlement that already exists is recognized, including one appended just before the pass stopped; repeated recovery is idempotent in its custody operations and manufactures no conflicting settlement; a recovery that would destroy anything more does so only under a witnessed intent of its own; and the intent and any settlement are found from the anchor, without an unbounded scan of the history. The owner also found that a receipt's commitment identifies the receipt's bytes and not its sidecars, so a bundle whose receipt is gone and whose sidecars remain is not absent: outcomes are now observed part by part. An observation that a subject is absent does not establish which operation removed it. The state machine, the lookup by part and the cases are in the [contracts file](0001-contracts.md#parley-vousreceiptretention-new-100-draft). Two existing contracts bound what steps 1, 2 and 5 can mean, and the ruling says they must match the storage contract: **[U5, round 3.5]** The owner approved the anchor naming the acting run and its receipt, and required the recovery contract to be reconciled; the third review found that the procedure written in round 3 could settle one intent twice. The contract is now eleven invariants, which are release-critical, and the procedure is a reference design that the implementation task proves by interruption-injected tests. The invariants add what the owner required: not finding an intent is different from being unable to look, and an anchor that does not decode or a receipt that cannot be read is an obstruction that stops destructive retention and is cleared by a person; a count cannot be recovered into subjects, so a counts-only intent that is interrupted settles as unknown, and the naming intent is the protected recovery plan wherever the policy permits it; and a receipt that recovery depends on is never itself a retention subject. The anchor is an internal, versioned type, not a message.

- **The lock.** The core's lock excludes other retention passes. Spec §5.1 defines no lock between retention and a running writer, "and the window this leaves is accepted" (the owner's ruling of 2026-12-04, for cooperating writers). Step 1 is the first of these and does not create the second.
- **Durability.** **[U1]** Ruled (round 3, A+): the first release guarantees process-crash consistency and explicitly excludes more. This narrows the round 2 ruling's "durable intent", and is recorded as a narrowing. Spec §5.4 makes "no `fsync` or power-loss promise", and the core's filesystem port has no operation that syncs (`crates/parley-vous-core/src/write/retain.rs`: "No durability is claimed across a crash. No step is synced to disk"). `persisted: written` means the complete record was successfully handed to the operating system with no userspace buffering outstanding. It does not mean the bytes reached stable storage. With normal completion, the intent precedes the change and the observation precedes the unlock. If the process stops, the intent and the unsettled custody state are recoverable. Across an operating-system crash, a power loss or a storage failure, nothing is established. A failed, partial or uncertain write of the anchor or append of the intent prevents any destructive change; whether the operation is settled after a failed or uncertain settlement append is decided by whether a complete `observed` record is held, and where none is the operation is unsettled and recoverable; evidence missing after a failure outside the model is `unknown` custody and never a witnessed removal. No document describes this as power-loss-safe or as durable retention without the qualification. `synced` is deferred to a capability specified separately, and adding it later is compatible only if the released grammar and its handling of unknown values in fact permit it, which the release must show. Unmanaged external deletion remains possible and is reported as unavailable or unknown when evidence is missing. This is not a guarantee that the system controls every storage operation.

**Fields.** Retention has a durable intended phase (**[U1]**: written through before any change, which is process-crash consistency and not power-loss durability) and a recorded observed phase, with scoped outcomes and linkage. A subject names the exact evidence/copy and custody scope, not just a run that may have many copies. Policy identity/version, applicable parameters, action, and an operation identifier MUST be recorded at the permitted disclosure level. The observed phase references the intent and gives a per-subject outcome. For example (payloads only; **[U5]** the outcome names what was observed, part by part, and `of` names the intended record by run and `seq`):

```json illustrative
{
  "phase": "intended",
  "policy": {"policy": {"id": "count-retention", "version": "1"}, "parameters": {"keep": 200}},
  "custody": "repository-receipts",
  "pass": "1", "persisted": "written",
  "subjects": [{"slot": "a", "kind": "receipt", "run": "01JD3KP5W2X8Y4Z1A7B3C9D6E2", "tool": "sitegen", "id": {"over": "receipt-bytes/1", "alg": "sha256", "hex": "3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855b"}}]
}
```

```json illustrative
{
  "phase": "observed",
  "of": {"run": "01JD3KQ8Z6V9X2M4N7P1R3T5W8", "seq": 3},
  "outcomes": [{"slot": "a", "outcome": "observed_absent", "parts": [{"part": "receipt", "outcome": "observed_absent"}, {"part": "sidecars", "outcome": "observed_absent"}]}]
}
```

Examples use illustrative digests and assume `of` refers to the intention in the same run. Cross-run recovery, if supported, needs an unambiguous event reference. The exact subject and outcome types MUST also support evidence that has no receipt seal, such as an incomplete artifact, without conflating distinct subjects.

**Invariants.**

- Persist the intention under a stated durability contract before acting. **[Δ24]** The contract proposed is spec §5.4's own: the intended record is appended to the acting run's receipt before the first change, and §5.4 makes no `fsync` or power-loss promise, so neither does this. **[A2]** Round 2 adds that a record still in a buffer of the process is not recorded: "appended" means written through to the operating system, and the record names the level it met (**[U1]** above). Do not delete the only record of that intention as part of the same unrecorded operation. The observed result is recorded after checking the scoped effect. A request, planned deletion, failed syscall, or interrupted operation is not proof of absence.
- Recovery MUST distinguish an intent without a settled result from a completed operation. Reconciliation is a new recorded observation, not retroactive rewriting. An outcome `failed` does not by itself prove no partial effect occurred. Recovery must not report more than its evidence supports.
- A reference to unavailable evidence resolves, when permitted, to a scoped custody statement, unavailable, or unknown. **[Δ25]** For an unauthorized target the resolution is the one a target that never existed would get. A retention record is the remover's own testimony, so its outcomes say what was observed (`observed_absent`, `observed_present`, `unknown`). It also keeps, for every subject, a run id, its creation time and (where recorded) a commitment to its bytes: recording a removal retains the fact that the thing existed. A policy may omit the commitment. Lack of a tombstone does not establish that the evidence never existed. **[B9]** Ruled: a retention record MUST be able to identify exact subjects, subject to lawful custody and disclosure. The record held in custody and the representation disclosed to a particular observer are different things: a ledger may name each removed receipt and a reader may lawfully show a given observer only a count, which is a projection under C11 and C4, and only where every subject is authorized to that observer and only disclosure is restricted (second review round: a count over unauthorized subjects leaks). An aggregate count MUST NOT be used to resolve what happened to a particular receipt. Where a retention policy removes the identifying record itself, the custody claims that can be supported narrow accordingly, and a component reports the narrower claim (custody `unknown`), never a reconstruction.
- Retention policies for payloads, digests, references and tombstones may differ. Tombstones are evidence, have their own retention and disclosure policies, and do not guarantee perpetual lookup. Oldest surviving timestamp alone does not establish a complete retention horizon.
- A receipt previously emitted to stdout, a stream, capsule or other replica remains outside the scoped deletion unless that copy is separately subject to a supported custody transition.
- No storage backend is required. Filesystems, Keep, git-cas and other stores may provide different custody guarantees. Releasing a retention root is not equivalent to physical destruction.

| Supported statement | Does not establish |
| --- | --- |
| No longer retained in named custody | No copy exists anywhere |
| Commitment retained | Payload is recoverable |
| Evidence unavailable | Run never happened |
| Released from retention | Bytes physically destroyed |
| Once disclosed | Disclosure can be undone |

**Refusals.** If the applicable policy requires witnessed deletion and the intent cannot be made durable (**[U1]**: written through, as above), do not perform the managed deletion. Never assert `removed` merely because deletion was requested. **[U5]** The record has no `removed`: it says `observed_absent`, which states what the look found and attributes the absence to no operation. A reader unable to resolve custody must narrow the claim, not infer absence.

### C9. Receipt identities are external commitments over complete bytes

**Rule.** A receipt has a location-independent identity; a locator is not that identity. A commitment supports integrity relative to an independently supplied expected identity, not authorship, authority, completeness, or truth.

**Receipt identity contract.** For this edition, adopt an explicitly domain-separated SHA-256 commitment to the exact stored receipt bytes:

```text
receipt_id = {
  over: "receipt-bytes/1",
  alg: "sha256",
  hex: lowercase_hex(SHA256(ASCII("parley-vous:receipt-bytes/1") || 0x00 || receipt_bytes))
}
```

1. `receipt_bytes` is the exact byte sequence of one framed receipt from its first byte through the LF terminating its terminal `end` record. Reject trailing bytes or extra records for this identity contract. If the wire grammar permits CRLF or alternative encodings, hash the bytes actually stored; do not normalize them. The spec must explicitly settle the allowed framing before freeze. **[Δ26]** The spec already settles most of it: only LF ends a line (§1.4), nothing follows `end` (§3.3, §5.1), and a final line with no LF is ignored (§5.4). What it does not define is which files count as framed. Round 1 proposed a test that read the first and last lines only, the one retention applies. The second review showed that weakened the Editor's text, and the test now reads every line and is not retention's; it is in the [contracts file](0001-contracts.md#receipt-artifact-and-evidence-set), with what it leaves to validation.
2. File byte order is hashed. Structural rules for ordering, sequence uniqueness, completion and schema validity are checked independently; a matching commitment does not establish that the records satisfy them.
3. No in-band `end` seal is added. The identity covers `end` and is carried by an external referring record or manifest. Recomputing a digest without a trusted expected commitment is identification, not verification against a prior commitment.
4. A missing or malformed terminal framing is not a complete receipt and has no `receipt-bytes/1` identity. Raw incomplete, invalid and projected artifacts can still be identified under their own exact-byte artifact domain, without becoming complete receipts. An independently invalid but correctly framed receipt may have an identity and must remain ineligible where validation is required.
5. A receipt commits transitively to sidecars through the typed sidecar records containing their content digest, size and relevant association. Verification for reuse or another claim requiring sidecars MUST obtain and check their actual bytes and sizes. Missing or mismatching sidecars are limitations/refusals, not an automatic invalidation of the raw receipt-file identity.
6. Raw input and sidecar `sha256` remains SHA-256 over raw bytes. Compare structured identities as the complete `(over, alg, hex)` tuple, never as untyped digest strings. Structured domains use a distinct prefix as above. Do not reinterpret raw hashes as invocation, receipt, evidence-set or projection identities.

**Evidence manifest identity.** Define `evidence-set/1` using the same typed, domain-separated construction, over the exact bytes of a versioned, immutable evidence manifest. The manifest MUST bind the coordinates listed in C2 and distinguish raw/projected copies, acquisition failures and unestablished inventory. For portable identity over equivalent manifests, the first release MUST publish one deterministic canonical manifest encoding, including field order, UTF-8 and string/number rules, absent versus unknown distinctions, ordering, duplicate/conflict behavior, and framing. Adopt bytewise ordering over canonical entry encodings, not host-language string collation. A length-framed encoding or a fully specified canonical JSON subset is acceptable; settle the encoding and independent cross-language vectors before accepting the schema implementation. Do not treat the same identity for a different manifest as a permissible placeholder. **[A4]** Ruled: the encoding is the canonical JSON subset of the [contracts file](0001-contracts.md#the-canonical-manifest), subject to the owner's review of its exact rules and of the independent vectors. **[A5]** Ruled: the manifest is declared in the protocol SDL as a normative type that is not a message, and the order of authority is fixed:

1. the normative semantic contract (this section and C2);
2. the normative canonical encoding (the contracts file, then the specification);
3. independently constructed conformance vectors, with a hand-built oracle among them;
4. generated implementations.

Never the reverse. A generated codec is adopted when the generator is shown to produce the normative encoding on every vector, and not before. Until then a small reference encoder in the shared Rust core, conforming to the same contract and vectors, is acceptable. The canonical encoding MUST NOT be changed to match what a generator emits. That the Wesley Rust and TypeScript targets emit binary codecs today establishes nothing about this encoding, which is JSON text; whether they can emit it was not checked.

Use `artifact-bytes/1` for exact-byte commitments to artifacts that are not full original receipts (same prefix construction with that domain name). An artifact ID commits to its bytes, not to the source relation or its validity. The manifest records the copy kind and source relation where admitted. A disclosure-safe opaque reference or `withheld` identity posture is distinct from a content commitment. **[Δ27]** A commitment names bytes, not a copy: a verbatim copy elsewhere has the same identity, and copies are told apart by where they are held. A commitment also confirms any guess of the whole bytes, so it is not confidential for a short or predictable receipt, and the domain prefix does not change that.

**Fields.** Require `cache.hit.receipt_id` in the first release. Retain `receipt` only as a locator, with its disclosure and lookup semantics defined. A locator may be omitted where not permitted or needed if the final schema defines that variant. Require adequate exact evidence references for lens support and transformations; if a reference cannot be bound or disclosed, state that limitation rather than implying reproducible support. A typed store locator is optional and not a content commitment.

**[B6]** Nothing in the repository supplies an expected receipt identity before a reuse: no writer records one at close, and there is no in-band seal by the owner's ruling. A server that computes the digest of the bytes it is about to serve and writes it into `cache.hit` has identified those bytes; it has not verified them against anything. Ruled: the first release requires no receipt index, no other persistent store and no reuse server. It defines `cache.hit` and the identity. Two acts stay apart:

- **Identification**: these bytes have identity X.
- **Verification**: these bytes match a commitment held independently of them.

`cache.hit.receipt_id` written by a component that only computed it is an identification, and in this version of the message it asserts identification only: a consumer MUST NOT read it as a verification (round 2 review). The first release ships no receipt index, no other store of expected commitments, no reuse server and no path that emits `cache.hit`, and T5 proves it with an inventory of the release surface. A future conforming reuse server MUST hold an expected commitment before it serves, obtained from a source other than the bytes it is about to serve (a lawful index, a capsule, an attestation or another admissible source), and MUST refuse without one. The integrity and the authority of that source are obligations of their own, which a matching digest does not discharge. OG-14 and OG-16 are therefore decided, before the freeze, as schema and identity cases; their serving halves bind the first server.

**Refusals.** Check the expected receipt identity, applicable structural and reuse eligibility obligations, and required sidecars before serving the result. Use the verified bytes or an appropriately pinned handle; do not verify one mutable path and then serve a different unverified read. A changed terminal status, trailing data, missing expected commitment, changed payload, or required sidecar mismatch prevents reuse. When the required `cache.hit` reference cannot be lawfully emitted, do not perform an undisclosable reuse operation on that channel. Never infer integrity or authorization from a path, store handle, or a hash alone.

### C10. The Law of Non-Overstatement

**Rule.** Adopt in §1.2a:

> A Parley-vous component MUST NOT assert a conclusion, guarantee, coverage claim or verification status stronger than its admitted evidence, its declared observation scope and its applicable authority justify. Material limitations MUST accompany any report whose interpretation depends on them, subject to lawful disclosure. Where the necessary limitation cannot be lawfully disclosed, the dependent claim MUST be weakened or withheld.

**[B3]** A reviewer showed that this text forbids only a *stronger* claim. A status that is neither stronger nor weaker than the justified one (for example "refuted" where the evidence leaves the claim undetermined) is not forbidden by it, and "stronger" has no defined meaning for any vocabulary in this RFC. The owner's text is left as written. Ruled: the Law is extended to forbid unsupported substitution, with the owner's sentence, adopted in §1.2a after the text above:

> A component MUST NOT substitute a different claim, claim target, scope, or epistemic status unless that substitution is justified by the admitted evidence and applicable interpretation rules.

There is no universal order of epistemic statuses, and none is to be created. A strength relation exists only inside one vocabulary, about the one claim that vocabulary's values are about, and only where this specification declares it. The substitutions below are forbidden whatever a reader's intuition about "weaker" says, because the two statuses are about different things:

| Available evidence | Unsupported substitution |
| --- | --- |
| Unverifiable | Refuted |
| Underdetermined | Supported |
| Authority-blocked | Nonexistent |
| Stale | False |
| Structurally valid | Correct |

_Table 0b. The owner's examples. The first release defines no vocabulary of support statuses (Table 0), so these bind any component that states one: a doctor, an attester, a tool._

For each vocabulary this RFC does define, Table 0a states what its values are about, which of them never stand in for one another, and the value written when the rule cannot decide, with the only condition under which it is written. No value is a weakening that may be written without its rule. It replaces the table of round 1, which gave each vocabulary a single line "strongest first" and was wrong in two rows: `partial` is not a weaker `whole` (it asserts a known gap), and `count_only` is not a weaker `none_in_scope` (it is the posture of a non-empty ledger).

| Vocabulary | The claim its values are about | Values, none of which stands in for another | The value for "the rule cannot decide", and the only condition under which it is written |
| --- | --- | --- | --- |
| `loss.bound` | What this answer lost, within `coverage.scope`, on `coverage.basis` | `none_in_scope`, `count_only` | `unknown`, when the inventory is `unknown` or any entry's quantity is not exact. Table 3a-iii is total: every legal ledger, an entry of unknown kind with an exact count included, has one row **[R1]** |
| `coverage.inventory` | Whether every authorized source was enumerated, relative to the named acquisition basis and to nothing beyond it **[R1]** | `established` | `unknown`, when a source could not be enumerated |
| `coverage.examined` | Whether every unit in the stated scope, on the stated basis, was obtained and could be read as a record. Whether a record that was read was also validated is `validation`, a separate member, so acquisition and interpretation stay apart **[R1]** | `whole`, `partial` | `unknown`, when the inventory is `unknown`, or when an entry of unknown kind leaves examination unestablished and no known gap is stated. `whole` is listing-relative and never a snapshot claim **[U4]** |
| `validation.unvalidated` **[R1]** | How many distinct protocol records in scope, other than those of a run withheld under V2, the reader read and left partially validated (each `(run, seq)` once) | Every count. `0` says none was left unvalidated; it does not say the evidence conforms | None. It is always exact, because it counts what the reader did |
| `evidence.stable` | Whether a named mechanism established a stable snapshot | `stable`, `unstable` | `unknown`, always in the first release, which defines no mechanism |
| `complete`, `inputs_complete` | The run's own claim about its footprint | `claimed_complete`, `known_partial` | `unknown`, written only by the producer. A reader never replaces a producer's statement with it. A reader reads an absent member as `unknown`, and that is the reader's reading: it is never reported as something the producer stated, and a value the reader does not know is not an absent one **[R1]** |
| `runs[].reported.terminal` | What terminal records the window holds | Every value. It transcribes; `none_in_window` is a statement about the window, and is not written when the window holds a terminal record the reader could not interpret (`not_interpreted`). Such a record is also named beside any other value (`unread`), so it erases neither a conflict nor a usable `end` **[R1]** | None |
| `runs[].assessment.status` | What the outcome rule establishes from the run's protocol records in the window | `succeeded`, `failed`, `not_assessed`. `not_assessed` is a status: the reader did not apply the rule. It is never a reason for `not_established` **[R1]** | `not_established`, only when the rule was applied and with a reason the rule yields **[U3]** |
| Retention `outcome`, for a subject and for each of its parts | What was observed in the named custody when the pass looked | `observed_absent`, `observed_present` | `unknown`, when the look failed or could not be made. Never a choice, and never written over an earlier observation. A subject's outcome is derived from its parts; a receipt's commitment identifies the receipt file and not the bundle; absence observed is not removal attributed **[U5]** |
| `losses.known` on a transform | Whether the transform's author declared its losses | `declared`, `withheld` | `unknown`, when the transform declares nothing. Fixed by the transform's contract. A declaration in a vocabulary the reader does not know is a declaration the reader could not interpret, never "declared nothing" **[R1]** |
| Resolution of `from` and `triggered_by` (contracts Tables 1b, 1c) | What the held evidence shows about the named occurrence or record | Every value, `unresolved` included: it says no binding is held | None. A reader that did not examine the reference writes nothing, and never `unresolved`; a binding record it held and could not interpret gives `binding_not_interpreted`, never `unresolved` |
| `evidence.identity` | Two things kept apart: whether the policy permits disclosure, and whether a manifest identity was established **[R1]** | `identified` (disclosure permitted, and a valid manifest identity established), `unidentified` (disclosure permitted, and none established), `withheld` (the policy requires withholding, whether or not one exists) | None. The policy decides what may be disclosed. It cannot decide that an identity was computed |
| Other disclosure variants (`withheld` markers, an omitted locator) | Not a strength at all | Every value | None. The policy fixes which is written (C4) |

_Table 0a, round 3. The owner reviewed the round 2 table row by row, approved its approach, and required the amendments marked **[R1]**, **[U3]**, **[U4]** and **[U5]**. The principle stands as the owner confirmed it: every value in this table, the last column included, is written only when its rule yields it, and no relation holds between two rows. Round 2's first version said the last column "may always be written"; both reviewers showed that false (Codex 15, adversarial 7). "Admitted" in this RFC means accepted as support; evidence a policy lets a reader use is "authorized"._

**[R1]** The owner's statement of what this table protects, recorded as the owner gave it (round 3): *unknown is a claim, too*. It is not a value a component may write whenever reporting what it established is inconvenient. A reader that establishes conflicting evidence reports the conflict and does not retreat to `unresolved`; a verifier that establishes failure does not report that verification was never performed; each subject to lawful disclosure. Three obligations follow, and C10 is read as all three:

- **Non-amplification.** Do not manufacture guarantees the evidence does not support.
- **Non-substitution.** Do not replace one established claim with a different, unjustified claim.
- **Conservation of material limitations.** Do not silently erase limitations necessary to interpret the claims you retain.

The third is why acquisition, interpretation, validation and representation stay separate dimensions. Reading a record's bytes is not understanding its schema. A reader may establish that it examined a whole listing and, in the same answer, report records it did not validate; and where an unsupported record prevents the answer to the question asked, that limitation stays in the answer and is not lost because the bytes loaded ([contracts](0001-contracts.md#how-a-set-is-kept-extensible), Table 1d and `validation`).

The rule is universal, including writers, readers, doctors, projectors, caches and optional capabilities. It generalizes §4.5's distinction between recognized partial checks and full contract validation.

| Dimension | Target question |
| --- | --- |
| Completion | Was the protocol's terminal event reached? |
| Reported outcome | What did the producer report? |
| Assessment of the outcome | What does the reader's stated rule establish from the records it holds? **[B2]** |
| Validation | What structural/semantic contract was checked, with what scope? |
| Support | What does the admitted evidence justify about a named claim? |
| Freshness | Is the evidence current enough under the applicable policy? |
| Reuse eligibility | May this result be reused under the specified contract and context? |

These dimensions are independent, not a single ordinal trust score. Name the claim, check procedure/version where relevant, scope, evidence references, and material unmet obligations for each assessment. Support vocabulary may include supported, refuted, underdetermined, unverifiable and authority-blocked where those meanings are precisely defined. Staleness is a modifier or independent assessment, not a substitute for evidential status. Do not mechanically rename `partial` or `unvalidated`; preserve their exact §4.5 meanings and document the relationship to Observer Geometry terms.

**Fields.** Rename `lens.runs[].outcome` to distinguish `reported_succeeded` and `reported_failed` from the case in which a reported outcome cannot be established (`not_established`, with a typed reason where permitted). **[B2]** Both reviewers object to the names, for one reason: the value is the reader's reading of several records, not one thing the producer said. Today a run is failed on an `error`, a `startup.failed` or a non-zero `end`, and that wins over an `end` of `0`. Ruled: the first sentence of this paragraph, and D8's rename, are superseded. The producer's testimony and the reader's assessment are two members and are never merged into one value:

- `runs[].reported` is what the run's terminal record says, transcribed: its `status`, and its `source`, the `(run, seq)` of the record it was read from (the protocol's `end`, or a `startup.failed`). The reader adds nothing to it and takes nothing from it.
- `runs[].assessment` is what the reader's interpretation rule establishes from the run's records in the window: a `status`, and a `reason` where the status is `not_established`. The rule is part of the lens contract at the version `_schema` names.

The rule is Table 3b of the [contracts file](0001-contracts.md#parley-vouslens). It does not assume that an error record contradicts a later success; it applies what the specification defines. Spec §3.4 gives status `2` to a command that "failed and reported a structured error", and says that "a condition the program recovered from, so that the command still succeeded, is a warning (§6), not a terminal error". So a protocol `error` record beside an `end` of `0` is a pair the specification's own definitions make incompatible, and the assessment is `not_established` with `records_conflict`; a `warning` beside an `end` of `0` is no conflict at all. The reported outcome in the first case still says `succeeded`, because that is what the producer's `end` says. A missing terminal record, a terminal record whose status cannot be read, and copies that disagree are each their own row. **[U3]** Ruled (round 3, A+): a run with a protocol `error` record and no terminal record in the window has the reported terminal `none_in_window` and the assessment `failed`, and the two do not contradict each other. The error record is the positive evidence for the assessment, and its reference is kept with the assessment (`support`), where the policy permits disclosing it, and otherwise the assessment is `not_established` with `support_withheld`; the absence of an `end` is not evidence of failure. What is established is that the producer emitted a protocol error and that the protocol's failure rule applies. What is not established is that the producer emitted a terminal record, that the process terminated, or that the intended effects did not occur. Spec §3.3 is corrected to say so, by the replacement text the owner approved (contracts file), in the gated revision. A record carrying a terminal or error id that the reader could not interpret is its own row, and is never read as an absent record (**[R1]**). Validate the mapping against all existing terminal outcomes; do not collapse missing, conflicting and unsupported testimony into reported failure. The record that a producer reported success does not establish that the intended effect occurred. If outcome and evidence support disagree, preserve both. Keep source testimony and reader assessments separate. **[round 3.5]** The owner approved `not_interpreted`, `not_assessed` and `support`, and required the table's precedence to be reconciled: an unsupported record must not erase an established conflict or a recognized invalid status. The rule is now two tables, the reported terminal decided first from the terminal records alone and the assessment second. A terminal record the reader could not read stays beside whatever else is reported (`unread`), and changes the assessment only where reading it could change the row: a run that reported status `2` is still failed when the reader lacks a schema for its error. `support` holds sufficient witnesses for the assessment named, not every related record. **[V2]** Ruled (closure rulings): where the policy forbids disclosing a reference the reported outcome requires, the run's entry is withheld, by the policy and the permitted query context and independently of whether the evidence exists. A run with no entry is not a run that did not occur, and nothing derived from the runs counts or ranks what was withheld or presents the rest as all there is.

The doctor's output MUST expose the dimensions and scope it actually assessed. **[Δ28]** Today `passed` means no violation was recorded, and it alone selects `CONFORMS`; a tool-owned or unvalidated line raises `partial` without a violation, and a check of a receipt alone skips every rule that needs stdout (`scripts/doctor.ts`). The doctor is repository tooling and stays so; what changes is that its verdict names the claim, the inputs it was given, and the obligations it checked and skipped. A human `CONFORMS` label is allowed for an explicitly identified fully established conformance claim, not for a partial check of recognized lines when cross-record or unrecognized obligations remain. Material limitations must accompany the label. Existing caches and adapters inherit the same rule; structural parsing alone cannot license reuse.

**Refusals.** Missing, conflicting, unsupported, unauthorized or stale evidence has a typed limitation or refusal appropriate to the named obligation. The reader must not invent a complete ordering of independent failures merely to produce one reason. Where a deterministic primary reason is useful, specify its selection and preserve other material limitations within disclosure constraints.

### C11. A projection is a derived artifact, not original history

**Rule.** A projection, digest or rendering never impersonates the original evidence. A transform is a claim about a relation between distinct representations, not evidence that all original distinctions survived.

**Fields.** `history.transform` MUST carry versioned transformation identity, an admitted source reference or explicit unbound/withheld posture, and `losses` (required, including the explicit empty or unknown form). **[Δ29]** Three facts about the existing message bound this. It is the *opening* line of a projected copy on the shared stream, written by the run's own writer before the lines it projects (SDL, `HistoryTransform`). So the source receipt cannot be committed to (its identity covers an `end` that does not exist yet): the source posture of a stream projection is always unbound, and the source is named by `run`. The copy's lines interleave with other runs' in a daily segment, so the copy is not one byte sequence and `artifact-bytes/1` cannot name it; it is identified by `(run, transform.sha256)`. And the transform is an arbitrary function, so the writer cannot know what it will remove from lines not yet written: `losses` is the transform author's declaration, `unknown` when there is none, and `withheld` where the transform's contract forbids describing them. A copy that is a file, such as a capsule's narrowed export (ADR 0005, option B), is where a source commitment and an artifact identity apply. Preserve existing `name` and `sha256` semantics after reviewing their actual contracts. Loss entries identify members or distinctions removed or narrowed, their cause, and scope; JSON Pointer templates may express removed members where disclosure allows. An empty loss list asserts no loss within the specified transformation contract and requires support. A missing or unknown loss must not be represented as an empty list.

**Invariants.**

- Retain original event coordinates for attribution, but identify the transformed copy separately. The transformed bytes are not an original receipt with the same seal. A transform that names an original source cannot establish the source's content or transform correctness without evidence.
- Never rewrite producer testimony (`end.status`, `end.redacted`, `inv`, `because`, event coordinates) as if the producer changed its mind. A projection may lawfully omit fields and references under a defined derived-artifact contract, with permitted loss markers; it must not replace an omitted original value with a new purported original value.
- Keep producer redaction and projection loss distinct. Composition of projections preserves known limitations and does not reintroduce discarded distinctions without separately admitted evidence. An original and a legitimate transformed copy sharing event coordinates are not, solely for that reason, conflicting originals. Conflicting purported original records remain a conflict.
- A projected copy is not eligible to serve as the original receipt for result reuse. An authorized reuse mechanism may separately acquire and verify the necessary original evidence under its contract.
- Reader inference is reader testimony, never a retroactive producer rationale. Derived records may themselves be admitted as evidence only with their provenance and limitations intact.
- `--human` is a renderer post-composed on authoritative records, not a second execution path. Close §10 question 4 on that basis. Prose is not a reversible authoritative encoding of the wire record.

**Refusals.** A reader with only a projection may answer within its supported scope and MUST state the source posture and material losses. A missing source reference or source identity cannot be silently resolved from matching bytes or an event coordinate. Refuse any operation that requires the unheld original.

### C12. Defer alternatives without foreclosing Kairos

**Rule.** Basic conformance never requires private reasoning, unchosen options or exhaustive deliberation. Record the minimum necessary decision evidence. Do not add `alternatives` now.

Replace the related-work note's categorical exclusion of Kairos with a scoped deferral. Reserve the following conceptual distinctions, not a claim that they are currently implemented:

| Record | Meaning |
| --- | --- |
| Decision | What was selected |
| Declared rationale | Why its author says it selected it (`because`) |
| Considered alternative | An option the author reports having considered |
| Admissible alternative | An option established as lawful under a stated contract |
| Counterfactual | A separately evaluated continuation |

A later alternatives design would need stable decision coordinates, completeness and support posture, privacy treatment, and explicit relationships to invocation identity. Do not assume a list of considered options is exhaustive or proves admissibility.

## 5. Optional evidence capabilities

The capability model is not a ladder of universal trust. Each capability declares its scope, supported version and obligations. Advertising is voluntary; truthful semantics are not. No capability may be advertised simply because a component parses the fields.

| Capability | Additional obligations |
| --- | --- |
| Causal provenance | Produce and resolve typed invocation/data references within a declared scope; distinguish candidate, asserted and supported relations, report unresolved and contradictory evidence; claim exact closure only when its separate completeness obligations are established |
| Reproducible observation | Retain or retrieve the exact admitted evidence and relevant dependencies, pin the query and effective policy/observer rules and budget semantics, and reproduce the specified reading or report a typed obstruction; a stable basis alone is insufficient |
| Witnessed retention | Provide the stated durability, observed outcomes, interruption/recovery behavior and scoped reference resolution under the retention policy |
| Evidence attestation | Emit separate checks naming the evidence, check procedure/version, scope, obligations and outcomes, subject to ADR 0008 and C10 |
| Verified footprints | Supply evidence from an appropriate verifier that actually establishes the named footprint obligation; another witness's testimony alone is insufficient |
| Deterministic replay | Meet a specified runtime/replay contract with its own inputs, authority, witnesses and refusal conditions; out of scope for Parley-vous core |

The first release MUST define extension and capability negotiation behavior even if it advertises none of the advanced capabilities. Capability discovery can be deferred if no such capability is advertised. Before any capability is advertised, publish a typed declaration with version, component role/scope, and a matching independent conformance suite. Unknown capabilities never imply support, and unsupported required semantics must fail closed. Do not treat unknown optional data as permission to assert an affected guarantee.

## 6. Freeze gate: amended F1–F16

The owner decision proposed by ADR 0010 is option A as amended. Preserve F1–F11's intent and strengthen F11; add F12–F16. The gate applies to every affected public contract, not only JSON schemas. The definitions, fields and behavior needed for claims shipped in the first release must land and be verified before #224 or the freezing/release portion of PR #363 proceeds. Release preparation may continue in draft; no affected snapshot may be frozen prematurely.

| ID | Freeze-critical change | Acceptance boundary |
| --- | --- | --- |
| F1 | Retire `lens.loss.bound: none`; define `none_in_scope`, `count_only`, `unknown` | Whole-scope and no-loss assertions cannot be made from incomplete or lossy evidence (C2–C3) |
| F2 | Require `lens.evidence`, `lens.coverage` and versioned observation coordinates | Inventory, acquisition, snapshot posture, examination and scope remain distinct; manifest contract and unsupported/withheld variants defined (C2, C9) |
| F3 | Rename `lens.runs[].outcome` to reported outcomes with not-established posture. **[B2]** As ruled in round 2: replace `lens.runs[].outcome` with the producer's reported outcome and, apart from it, the reader's assessment with a not-established posture | Separate completion, reported outcome and assessment; no false success or failure (C10) |
| F4 | Require authority and `window.axis` on lens/query; define requested/effective context | Policy enforced before observation; disclosure-safe markers; writer-time semantics pinned (C4, C7) |
| F5 | Require `cache.hit.receipt_id`; define exact-byte identity, sidecar obligations and safe reuse lookup | Whole receipt including `end`; separate commitments/locators; verification before serving (C6, C9) |
| F6 | Require `history.transform.losses` and source/transform identity posture | Derived copies distinct from originals; no implicit source trust; no substitution for reuse (C11) |
| F7 | Amend §1.3 | Record sequence, writer-clock order and causal assertions kept separate (C7) |
| F8 | Add Law of Non-Overstatement to §1.2a | Normative for every component and public claim (C10) |
| F9 | Rename cached replay to reuse; restrict `inv` | Sound declared dependencies, separate eligibility and migration obligations (C6) |
| F10 | Align §9, §1.2a, §10 and related-work text | Asker/principal, view, budget, authority, evidence and scope distinguished; close questions 3 and 4 only after verifying they are answered; Kairos deferred (C2, C4, C11–C12) |
| F11 | Replace prose-only reservation with actual optional `from`, `origin`, `cause` fields and extension rules (**[A1]** the last is `triggered_by`) | Define typed occurrence coordinates, missing/unknown semantics, relation constraints and basic validation; no full distributed graph required (C1, C7) |
| F12 | Require `loss.by`; define unknown quantities and safe aggregates | Typed material limitations, nonadditive counts, and authority-safe disclosure (C3–C4) |
| F13 | Add `inv_derivation`, required when `inv` exists; put `complete` at footprint-record level | Versioned comparability and truthful completeness; no self-asserted verification (C5–C6) |
| F14 | Define and ship minimal `receipt.outputs` schema and occurrence slots; specify absence and failure behavior | Basic emission/validation for released components that report actual effects; no unsupported completeness claim (C1, C5) |
| F15 | Define typed `receipt.retention` intent/observed record; align existing managed retention or disable it | No unsupported removal claim, an intent written through before managed deletion (**[U1]**: process-crash consistency, not power-loss durability), interruption-safe posture (C8). **[A2]** Conforming in the Rust core; a writer that neither delegates to it nor shows equivalent conformance performs no destructive managed retention |
| F16 | Normative support/refusal semantics, copy identity/conflict handling and independent conformance/extension gate | Scope and claim targets, typed material limitations, no silent conflict repair; freeze only after exact-head verification (C1–C12) |

**[Δ31]** Each row's tasks, cases and required evidence are in the [traceability matrix](0001-task-plan.md#traceability). A row is met when its evidence exists for the exact candidate, not when its task is closed.

F2, F5 and F6 include the receipt, artifact and manifest identity specifications. No interoperability-critical encoding may be left to an unspecified implementation reference at freeze. F16 includes public doctor labels, reader output, caches, adapters and unknown-extension behavior where those components are shipped. A schema with a field is not evidence that a shipped component satisfies its semantic obligation.

### What may follow the first release

Full causal traversal/slicing, replication frontiers and transport, evidence capsules beyond the required identity semantics, signature/key management, independent attestation mechanisms, verified footprint capabilities, advanced reproducibility and recovery facilities not claimed at release, distributed retention, mathematical loss measures, extra time axes and Kairos alternatives may follow. An optional field's omission MUST have an honest defined meaning now. A deferred operation that would violate the mandatory core if enabled MUST be disabled or narrowed now, not shipped with an intention to fix it later.

Do not promise that additive changes are automatically minor. Apply §4.5 to the actual released schema, prose guarantees, validator behavior, and clients. Before freezing, prove how unknown optional members, new message IDs, and unknown closed values behave across supported implementations. **[Δ30]** Widening a closed set, an `enum` or a `const`, is a major version (spec §4.5); so is weakening a guarantee. An optional member is a minor only if a reader that ignores it claims no more than the line supports. Each new set is therefore classed before the freeze as closed or as reserved-open with a stated fallback, and the [contracts file](0001-contracts.md#how-a-set-is-kept-extensible) does that for every proposed member, with a table of how a reader treats a line it cannot fully read. Preserve existing public contracts and record migration decisions explicitly.

## 7. Privacy and authority considerations

- A ledger, manifest or digest can expose hidden information even when payloads are redacted. Policy MUST govern both computation and disclosure (C4); this includes observable omissions and errors. A digest of guessable bytes may be enumerable; do not commit secrets merely to gain an `inv` or receipt reference.
- `from`, `cause` (**[A1]** `triggered_by`), run IDs, principals and store locators may expose associations more sensitive than the linked records. Projecting or omitting a reference requires the applicable loss posture without revealing forbidden information through the explanation.
- Query records are evidence of what someone wanted to know. Keep reader receipts off the shared stream by default unless the effective policy and explicit configuration authorize publication. Give them distinct retention policy (#435). No inferred principal or capture of private deliberation.
- `.gitignore`, local storage and content addressing do not establish confidentiality, non-publication, or global deletion. The protocol cannot retract previously disclosed bytes. Tombstones and manifests have retention and disclosure policies of their own.
- Explicitly distinguish semantic noninterference checks from physical side-channel claims. Do not market the former as proof of the latter.

## 8. Conformance cases and release evidence

The following are required behavioral or schema/identity tests as indicated. They are proposed, not executed by this document. Preserve OG-01–OG-16 from the original RFC and strengthen them; add adversarial cases for the amended gate. Capability-only cases must be satisfied before that capability is advertised. If its schema is frozen earlier, core field semantics and honest unsupported behavior still require tests now. Mark which cases are freeze-critical and which are capability-specific in the implementation plan; no release claim may rely on an untested obligation.

| ID | Case | Required behavior | Rules |
| --- | --- | --- | --- |
| OG-01 | Identical bytes, different origins; one matching producer visible | A consumer linked to A never acquires B; an unnamed producer is not invented | C1 |
| OG-02 | Missing producer or declared external root | Unresolved versus external distinguished; no fabricated edge or hidden-target oracle | C1, C4, C7 |
| OG-03 | Conflicting original event identity | Preserve conflict; no silent deduplication; transformed copy not falsely treated as conflicting original | C7, C11 |
| OG-04 | An input the writer is told is unbound, or a secret that cannot be committed **[Δ32]** | The writer's interface refuses to emit `inv`; no reuse based on one. (A test cannot see that a footprint is incomplete; it can see what the writer does when told so) | C5, C6 |
| OG-05 | Failure after mutation; abrupt crash | Known effects preserved where recorded; unknown effects not read as no effects | C5 |
| OG-06 | One fixture for each row of Table 3 of the contracts file, the quarantined-bundle row and the no-entry row included **[Δ32]** | The lens for each is the one that row and Table 3a give, stated per fixture: for a row with an entry, that entry and no whole-scope or no-loss claim; for the no-entry row, no loss entry, the record counted in `validation.unvalidated`, and `whole` where nothing else prevents it. The unreadable-receipt fixture fails today (section 2) | C2, C3 |
| OG-07 | Unauthorized evidence inserted or removed | Authorized semantic result, counts, identifiers, bounds and errors unchanged under same policy; no hidden enumeration | C4 |
| OG-08 | History changes during acquisition | No unsupported stable-snapshot claim; materialized evidence distinct from a stable source snapshot **[Δ32]** | C2 |
| OG-09 | Clock skew | No causal statement from timestamps; window axis named | C7 |
| OG-10 | Forgotten or missing receipt | Scoped custody, unavailable or unknown; not historical nonexistence | C8 |
| OG-11 | Interrupted managed retention | No removal is claimed without an observed outcome (an interrupted pass may leave a removal unsettled, which is then recovered or reported `unknown`); no deletion without an intent written through first (**[U1]**: process-crash consistency); or managed retention disabled | C8 |
| OG-12 | Projected receipt | Different copy identity; source claims not strengthened; required losses; no reuse as original | C11 |
| OG-13 | Different invocation derivations; missing or inconsistent derivation | No unsupported equality; invalid/missing carrier handled fail closed | C6 |
| OG-14 | Tampered receipt, terminal record, or required sidecar | Expected commitment mismatch or sidecar failure; reuse refused | C9 |
| OG-15 | Producer reports success but verification fails | Preserve testimony and failed assessment under distinct targets. The lens holds no verification verdict (C2, B4), so before the freeze the case reduces to: the lens's `reported` is unchanged by any other record. The verification half is an attester's (ADR 0008) **(c)** | C10 |
| OG-16 | Cached-result reuse | No claim of fresh execution or repeated effects; reused receipt bound by identity | C6, C9 |
| OG-17 | Producer emits output before `end`; consumer streams it | Valid asserted occurrence reference does not require producer termination; later reporting does not change effect order | C1, C7 |
| OG-18 | Multiple output slots; mismatch and ambiguous reference | Reject/mark inconsistent reference; no digest-based repair | C1, C5 |
| OG-19 | No loaded receipts versus established empty authorized scope | Different coverage/support postures; no false negative result | C2, C3 |
| OG-20 | Stable but incomplete acquisition; changing live source after fixed materialization | Identity, snapshot stability, and coverage are not conflated | C2 |
| OG-21 | Unknown counts, overlapping causes, different units, folded result | No fabricated zero, unjustified sum or `none_in_scope` | C3 |
| OG-22 | Same policy, hidden records change only outside authority; forbidden identity/locator | No information oracle in policy fields, IDs, loss reasons, own receipts or reuse behavior | C4, C9 |
| OG-23 | Spoofed `on_behalf_of` / requested policy | Host refuses or applies authenticated policy; field grants no authority | C4 |
| OG-24 | Original receipt identity, incomplete artifacts, copies, and cross-domain identities | Exact bytes and domains distinguished; no trailing bytes accepted; incomplete artifacts not collapsed | C2, C9 |
| OG-25 | Manifest order across languages; astral Unicode; missing versus unknown; duplicate/conflicting entry | Independent vectors match canonical encoding; different acquired bytes, recorded defects, sources or unit names differ; equal bytes in two sources are two entries; receipts swapped between sources differ **[Δ32]** | C2, C9 |
| OG-26 | Mutable locator switched after verification | Reuse consumes verified bytes/pinned handle or refuses | C9 |
| OG-27 | Loss explanation or source reference withheld by policy | No false certainty or leakage; weaker permitted claim or refusal | C3, C4, C10, C11 |
| OG-28 | Unsupported extension or unknown closed value | Apply §4.5; no unsupported full validation, provenance or reuse claim | C10, F11, F16 |
| OG-29 | Intent written, deletion partially fails, then restart | No claim of total deletion or no effect without evidence; reconciliation recorded or operation disabled | C8 |
| OG-30 | Causal cycle at event level versus a streaming run-level cycle | Do not admit contradictory causal order; do not reject valid occurrence relations merely for a run-level cycle or later emission of a report | C7 |
| OG-31 | Same evidence basis but changed projection, budget or policy | No claim of same reproducible observation without equivalent pinned plan/context | C2, C4 |
| OG-32 | Partial doctor validation with human renderer | No unqualified `CONFORMS`; structured and rendered claims/limitations agree | C10, C11 |
| OG-33 | Producer asserts complete footprint, no verifier | Claimed completeness not verified; reuse obligations evaluated separately | C5, C6 |
| OG-34 | Reference to incomplete, removed or projected evidence that cannot be disclosed | Preserve appropriate unsupported posture without forbidden linkage; do not make an identity up | C4, C8, C9, C11 |
| OG-35 | A unit appears in a source after the listing | Under basis `listing` the lens claims nothing about it; `stable` is `unknown` | C2 |
| OG-36 | An `error` with an `end` of `0`; a `warning` with an `end` of `0`; copies of `end` that differ; an `end` with a tool-owned status; a tool's own record named `error` **[B2]** | First: reported `end`, `0`, assessment `not_established`, `records_conflict`. Second: `end`, `0`, assessed `succeeded`. Third: `conflicting` with every status, no copy preferred, assessment `not_established`. Fourth: `end`, the code, assessment `not_established`, `tool_defined_status`. Fifth: counts for nothing. No record is dropped, and `reported` is never rewritten to match the assessment | C10 |
| OG-37 | Equal `inv` strings under different derivations | No fold and no lookup hit | C6 |
| OG-38 | Two stores with the same authorized evidence and different evidence outside it, over a source that records every list and open | Every channel identical but for the read's own `run` and `t`, a refusal included; nothing outside the authorized surface is opened | C4 |
| OG-39 | The same, under a policy that blocks part of the requested scope | `authority.narrowing` is `possible` in both, and no loss entry speaks for the blocked part (round 2 review) | C3, C4 |
| OG-40 | A time budget under a policy that can exclude evidence | Refused, or its expiry reported identically in both stores | C4 |
| OG-41 | A reuse lookup whose only candidate is unauthorized | Indistinguishable from no candidate | C4, C6 |
| OG-42 | A lens that names runs, read by a principal not authorized for those runs | Projected first, or not served | C4, C11 |
| OG-43 | `on_behalf_of` stated | Never copied into `authority`; recorded as asserted; under `local-user` it widens neither the admitted sources nor the disclosure; where a policy requires an authenticated principal, a mismatch is refused before observation (Δ16: not "under any other policy", which round 2 withdrew) **[B7]** | C4 |
| OG-44 | A read with default configuration | Nothing of the read reaches the shared stream | C4 |
| OG-45 | Receipt files: a byte-order mark, a tool's own `end` last, no head, two runs, a second `end`, a blank line | Identity eligibility, digest, structural validity and reuse eligibility each stated, per the framing test | C9 |
| OG-46 | An empty `loss.by` beside an unknown inventory; exact counts beside an unknown inventory | Rejected by the reader's own check: neither `none_in_scope` nor `count_only` | C3 |
| OG-47 | `from` naming an output with no digest; an output stated `withheld` | The first resolves `matched_unchecked`; the second resolves `withheld`, and is not read as unknown (round 2 review withdrew the rejection) | C1, C5 |
| OG-48 | A retention record whose subjects the reader is not authorized for; a reference to an unauthorized removed target | Subjects not disclosed, and no count that includes them; the reference resolves as never existed; two stores differing only in unauthorized subjects give identical output; and on the writer's side, no retention record, by names or by counts, reaches a channel on which one of its subjects could not be disclosed | C4, C8 |
| OG-49 | Every shipped README, package description and `--help` | None claims more about Observer Geometry than Table 0 | C10 |
| OG-50 | One slot bound twice in a run; the same bytes produced twice; a reference whose `seq` disagrees with the record that binds its slot; a reference to a slot no held record binds **[A3]** | The writer's interface refuses the second binding, and a reader that finds one marks the conflict and keeps both; two productions are two slots; the disagreeing reference is invalid; the last is unresolved and is not resolved from a digest or a path | C1 |
| OG-51 | Through each released entry point that lists, opens or probes an evidence source (the command, the query, the drill-down, the exported loaders and source discovery): a read that names no policy; a read naming a policy, or a version of one, the reader does not implement; a read naming `local-user` where the host does not establish the authority context (a path supplied by a caller the host does not trust), and one whose only source selection is an inherited environment variable with no enabling configuration **[V1]**; and two stores that differ in what they hold, under each refusal **[U2]** | Each is refused with its typed refusal, in the order required, unsupported, not applicable; the recorded filesystem calls show no list, open or probe of any source before the refusal; the refusal is identical over the two stores; none falls back to `local-user` or to operating-system permissions; no lens is written | C4 |
| OG-52 | A retention record shown to an observer as a count; a reference to one particular removed receipt **[B9]** | The reference resolves `unresolved` for that observer (Table 1b has no `unknown`); nothing about the particular receipt is concluded from the count | C4, C8, C11 |
| OG-53 | A retention pass stopped before its intended record left the process; a custody state found with no intended record **[A2]** | No change precedes the record; the state without a record is `unknown` custody, never a witnessed removal | C8 |
| OG-54 | A generated encoder and the hand-built oracle, over every identity vector **[A5]** | A generated encoder that differs on any vector is not adopted, and the vector is not changed to match it | C9 |
| OG-55 | `triggered_by` on a bootstrap line and a head that disagree; a run started by a supervisor that did not ask for it **[A1]** | A writer never emits the first, and a reader that finds it marks the conflict and keeps both; the member is omitted in the second | C7 |
| OG-56 | The eleven invariants of the retention contract, by interruption: a pass stopped before and after every durable write and every change (the anchor incomplete; the anchor whole and no intent; the intent torn; the intent whole; each step of the transition; the settlement torn; the settlement whole with the append reported failed; the settlement whole and the anchor not removed), for receipts and for history segments; a recovery stopped after each of its own writes and after each anchor it retires; recovery run twice; two abandoned anchors where one pass recovered the other's intent, taken in both orders; an anchor that does not decode; an anchor whose receipt is missing, unreadable or malformed; a receipt named by an anchor in another custody offered to an ordinary pass; a counts-only intent interrupted; a legacy lock **[U5]** | Each invariant holds at every stop point: no change before a whole anchor and a whole intent; a held anchor stops every pass whatever its age; an obstruction keeps the anchor and the evidence, stops destructive retention in the directory and in any other custody whose receipts it could name, and is reported, and nothing treats "could not look" as "no intent"; at most one settlement per intent in every order; no anchor is retired while something still present is located through it; a receipt an anchor names is never deleted; recovery changes no subject and opens only receipts that anchors name; a counts-only intent is settled with every subject unknown; a failed append gives status `4` | C8 |
| OG-57 | A `cache.hit` emitted by a component that computed its `receipt_id`; the release surface of each package | The consumer's reading does not treat it as verified; the inventory finds no index, no reuse server and no path that emits `cache.hit` | C9 |
| OG-58 | The decision-table corpus for contracts Tables 3a-i to 3a-v, built by hand from the tables: every combination of inventory, entry groups and quantities; each row of Table 3a-iv, with two stores that differ only in whether a unit the policy forbids exists; each drill-down outcome under scope `records`; each consumer fallback (unknown kind, quantity, unit, scope, basis, axis); an entry with a count of `0`; a `not_permitted` entry with a count **[R1]** | A producer writes the three stated values for every fixture, and a consumer reads the values stated for a consumer; an entry of unknown kind with an exact count gives `examined: unknown` and `count_only`; an id asked for and not found never leaves `whole`; the two stores give identical lenses; the zero count and the counted `not_permitted` are rejected; no fixture with a kind the consumer does not know reads to it as `whole`, and none with a quantity it does not know reads to it as `none_in_scope` or `count_only`; an unknown quantity on an entry of a known examined kind leaves `examined` as the tables give it and makes `loss.bound` `unknown` | C2, C3, C10 |
| OG-59 | The mixed outcome cases of contracts Table 3b-iii: an unsupported terminal alone; a recognized terminal with an invalid status; two recognized terminals in conflict; that conflict beside an unsupported terminal; a usable `end` of `0` beside an unsupported error; a usable `end` of `2` beside an unsupported error; a usable error beside an unsupported error with no terminal; an `end` invalid in a member other than `status`; two `startup.failed` records; an error whose copies disagree. And, for Table 1d: an ordinary record at a version the reader has no schema for; a member absent, and the same member carrying a value outside the reader's vocabulary, each carried through a consumer; a slot whose only binding record is at such a version **[R1]** | Each mixed case gives the `reported` and `assessment` values the table states, and no unsupported record erases a conflict, an invalid status or a usable `end`; the ordinary record is counted once in `validation.unvalidated`, however many copies are held, and has no loss entry; the reader's output tells "not stated" from "stated and not interpreted", writes neither as the producer's `unknown`, and carries the unknown value through unchanged; the slot resolves `binding_not_interpreted`, never `unresolved` | C10 |
| OG-60 | Under a policy that discloses identity: a reader that builds a manifest, and one that does not. Under a policy that withholds it: the same two readers **[R1]** | Disclosing: `identified` and `unidentified`. Withholding: `withheld` from both, and the two lenses are byte-identical but for the read's own `run` and `t`, so nothing shows whether an identity exists | C2, C4 |
| OG-61 | A clean first-release read with `validation.unvalidated` of `0`, and one with it above `0`; the human rendering of each; every shipped component that carries `examined` or `loss.bound` onward (a summary, a projection, an API result) **[U4]** | The lens states `whole` with `listing` and `stable: unknown`; the rendering says that all enumerated records were examined and that a stable snapshot was not established, states the unvalidated count when it is not `0`, and never says the complete history was examined; each carrying component carries the scope, the basis, the snapshot limitation, the window or the ids asked for, the authority and a non-zero unvalidated count, or drops the claim. The inventory of carrying components is part of the evidence | C2, C3, C10 |
| OG-62 | A retained bundle whose receipt file is gone and whose sidecar directory remains, under its own name and under a quarantine name; a history segment left under its quarantine name; a receipt found at its name with bytes that differ from the recorded commitment **[U5]** | The bundle is `observed_present`, its receipt part `observed_absent` (`unknown` where its commitment cannot be checked or the look failed) and its sidecars part `observed_present`, and it is never reported wholly absent; the segment is `observed_present`; the changed receipt's part is `unknown`, never absent | C8 |
| OG-63 | A run with a protocol `error` and no terminal record in the window **[U3]** | `reported.terminal` is `none_in_window`; the assessment is `failed` and `support` names the error record (under a policy that forbids disclosing that reference, `not_established` with `support_withheld`); nothing in the lens or its rendering says the process terminated or that an effect did not occur | C10 |
| OG-64 | A retention intent whose append fails, is partial, or is uncertain; an anchor that cannot be written whole; an intended record carrying a `persisted` value no reader knows; every shipped description of retention **[U1]** | No change follows the failed append or the failed anchor; the unknown `persisted` value is read as `unknown` and the line stays valid; no description says power-loss-safe, or durable without the process-crash qualification | C8 |

**[Δ33]** OG-35 to OG-49 were added in reconciliation, from the two independent reviews. Which cases gate the freeze and which wait for a capability is decided per case in the [traceability matrix](0001-task-plan.md#traceability). OG-38 to OG-43 and OG-48 need a policy that can exclude evidence; under `local-user`, the only policy the first release ships, they reduce to one test: a read opens nothing outside its configured sources. The Rust core's filesystem port and in-memory filesystem make that test possible. **[Δ39]** OG-50 to OG-55 were added in round 2, one for each ruling that changed what a component must do, and OG-36 and OG-43 were reworded for B2 and B7. OG-56 and OG-57 came from the second review round, and OG-58 to OG-64 from the round 3 rulings.

The fixtures are language-agnostic, hand-authored or independently derived, and maintained under the conformance corpus tracked by #226. Generated Rust, TypeScript and Python agreement eliminates drift but is not independent evidence of semantic correctness. Write a failing regression where a defect is alleged, or document the already-passing invariant if the defect is not reproducible. Validate field constraints and identity vectors separately from behavioral obligations. Run cases against all supported relevant implementations; a component not offering a capability must still correctly represent unsupported/unknown states.

The release evidence MUST name the exact tested source head, schema/fixture revisions, toolchain and implementations, results, material limitations, and unresolved review findings. The acceptance gate is a verified set of obligations, not an aggregate PR count or a generated schema diff. A passed test is evidence for its stated case, not a proof of all Observer Geometry theorems.

## 9. Reconciliation and execution plan

The following mappings are inherited from the original RFC's audit, not independently fetched live. Reconcile against current issue bodies, actual PR heads and ADRs before filing changes. Do not create parallel competing tasks. Preserve existing work and superseded decisions with explicit links and dated amendments.

| Existing work | Proposed reconciliation |
| --- | --- |
| #437, §8/§9 normative; prior #378 ruling | Supersede the timing ruling for release-critical semantics. Remaining noncritical work may follow. Parent/coordinate F1–F4, F6, F10, F12, F16. |
| #513, related-work observer geometry | Reconcile terminology, references, law and Kairos deferral; distinguish conceptual alignment from proof. |
| #382 / ADR 0006 / #440, causal invocation links | Amend timing: minimal `cause` (**[A1]** `triggered_by`), `from`, `origin`, output slots, constraints now; full graph capability later. |
| #380 / ADR 0005 / #438, capsules | Narrowly supersede prior no-protocol-change decision for shared evidence identity; retain later capsule scope. |
| #385 / ADR 0008 / #442, attestation | Narrowly amend no-protocol-change premise for receipt identities; separate checker evidence and full attestation remain later. |
| #436 / PR #448, Rust doctor | Align claim targets, partial validation and human labels; preserve unrelated work. |
| #435 / PR #447, reader-receipt retention | Align managed deletion with C8 or disable it in release; keep query evidence private by default. |
| #369 / PR #444, stream limits | Preserve independent work; reconcile defects, limits and axes with C2/C3/C7. |
| #224 / PR #363, coordinated release | Hold freeze/release until F1–F16 verified on the exact candidate. Release prep may remain draft. |
| #225, former packages | Preserve legacy version/deprecation obligations; no retroactive contract rewrite. |
| #226, independent conformance | Home of adversarial vectors/fixtures, scope-to-case traceability, and evidence. |
| #243 / #218, adapters over core | Implement shared semantics once in core where appropriate; verify adapter behavior independently. |

**[Δ34]** The mappings above were checked against the live issues and pull requests on 2026-12-07; every one is open, and PRs #363, #444, #447 and #448 are drafts. The workstream diagram of the Editor's edition is replaced by the reconciled [task plan](0001-task-plan.md), which shows each task's dependencies, acceptance criteria and required evidence. Nothing in it is filed. The amendment records for ADR 0005, 0006 and 0008 are in [ADR 0010](../adr/0010-observer-geometry-compatibility.md#amendments-to-earlier-decisions): each of those records lives on its own research branch in an open pull request, so the amendment is a dated note proposed for that record, not an edit made here.

## 10. Deferred and non-goals

- Implementing or proving the full Observer Geometry calculus, calculating entropy, apertures, degeneracy or distortion, or claiming mathematical conformance.
- Mandating Keep, git-cas, Echo, Ambyte, a specific runtime, signature provider or storage backend.
- Capturing private chain-of-thought, exhaustive alternatives, or a universal ordinal assurance score.
- Full causal graph/slicing, distributed custody and advanced verifier capabilities beyond the claims shipped at release.
- Additional stream axes and a single mandatory derivation for every `inv`; named derivations and safe comparability are required now.
- Freezing a schema while its behavioral obligations are unresolved; treating a prose reservation as evidence of compatible evolution.

## 11. Owner decisions and review process

See [ADR 0010](../adr/0010-observer-geometry-compatibility.md) for the accepting decision text and D1–D14 dispositions. This edition changes the previous recommendation on D4 (minimal causal fields now) and D12 (draft RFC PR initially), expands the freeze list rather than striking items, and resolves the other questions as specified there.

**[Δ35]** Both reviews have been run on the Editor's edition: an independent Codex review of protocol and implementation (17 findings) and a separate adversarial review of Observer Geometry fidelity, epistemic semantics, authorization and privacy (32 findings). Every finding and its disposition is in the [reconciliation report](0001-reconciliation.md#review-findings-and-dispositions). Eleven choices were returned to the owner, and two more were raised by the owner (A5, A6). The owner ruled on all thirteen in round 2, and on four process questions; the rulings and what each changed are in the [decisions file](0001-decisions.md#round-2-rulings). Three questions that applying the rulings raised were returned (U1 to U3), and two more came from the second review round (U4, U5). The second round of both reviews read the round 2 revision at commit `3c154ff5` (Codex: 21 findings; adversarial: 17). Their findings and dispositions are in the [reconciliation report](0001-reconciliation.md#round-2-reviews), and the changes they led to are listed in section 13 under "After the second review round". The third round of both reviews read the round 3 revision at commit `22732d5b` (Codex: 16 findings; adversarial: 15), and both found it not ready for ratification; their findings, the owner's round 3.5 rulings on the shapes round 3 added, and what was done with each are in the [reconciliation report](0001-reconciliation.md#third-review-round) and in section 13 under "Round 3.5 and the third review round". A focused re-review of the contracts that changed in response is the step before ratification.

Review the document-only draft PR independently before owner ratification. At minimum, obtain an adversarial protocol/implementation review and a separate Observer Geometry/authority/privacy review. Resolve every material objection or return the exact unresolved choice to the owner. A reviewer agreement is not owner approval. No code merges, schema freezes, task creation, ADR ratification or release are authorized by this RFC alone.

## 12. Sources and limits

- Original RFC 0001, draft dated 2026-12-07 (the source for the C1–C12 structure, release audit, existing issues, and OG-01–OG-16).
- Owner decision questionnaire D1–D14, 2026-12-07 (the source of alternatives and proposed timing).
- The commissioning review and two supplied Observer Geometry assessments, 2026-11-22 and 2026-12-07.
- Original RFC's cited Observer Geometry I–III, Contextual Claims 2: Causality Edition, History Over State, AIΩN Foundations I–VII, and repository at `e0551efa` (`spec/parley-vous-v0.3.md`, SDL, reader/reference and related-work docs). These citations are inherited; this editor did not independently inspect the entire research corpus, ADR 0005/0006/0008 texts, repository state, registries, or current PR heads. **[Δ36]** In reconciliation the following were inspected first-hand: the spec and SDL at `e0551efa`; the reader, writer and doctor sources named in this document; the texts of ADR 0005, 0006 and 0008 on their research branches; the registries and the live issues and pull requests; and the definitions (not the proofs) of Observer Geometry I to III.

The domain-separated identity construction, expanded gate, specific epistemic refinements, additional fixtures and process rulings are editorial proposals. Their exact integration must be independently reviewed against the live contracts. This RFC claims operational compatibility obligations, not a proof that Parley-vous or any component satisfies the research mathematics.

## 13. Changes made to the Editor's edition

Every change is additive: no sentence of the Editor's edition was removed except the workstream diagram of section 9 (Δ34) and three table cells whose earlier wording is quoted here. Where a change narrows a claim, the reason is that the wider claim could not be supported.

| Mark | Where | Change | Source |
| --- | --- | --- | --- |
| Δ1 | §2 | Release status re-verified; the unreadable-receipt defect confirmed by running it | Own check; Codex 1 |
| Δ2 | §3 | Table 0: what "compatible" means, rule by rule | Adversarial 8, 4, 5, 7, 9 |
| Δ3 | C1 | `from` and `origin` exclusive; `from` with `error`; only a digested output | Codex 9 |
| Δ4 | C1 | Unauthorized target not opened, resolves as absent; writer-side rule for links; run ids carry time | Adversarial 17, 28 |
| Δ5 | C2 | The reader folds; it does not accumulate | Adversarial 9a |
| Δ6 | C2 | `coverage.basis`; a listing is not a witness of absence | Adversarial 1 |
| Δ7 | C2 | `identified` names the manifest; `stable` needs a mechanism, so `unknown` in the first release | Adversarial 13, 14 |
| Δ8 | C2 | Replaces "unless the component establishes the defect is immaterial to that scope" with exclusion by readable coordinates only | Adversarial 13; Codex 8 |
| Δ9 | C2 | Manifest encoding proposed with vectors; not a frontier; body not kept by default | Codex 3; Adversarial 7, 27 |
| Δ10 | C3 | Decision table. `none_in_scope` was "Whole examination and no in-scope omission or loss of distinctions at the stated resolution"; `count_only` was "Relevant omission counts are established in named units" | Adversarial 10; Codex 8 |
| Δ11 | C3 | `not_permitted` is a function of query and policy alone | Adversarial 16 |
| Δ12 | C4 | The noninterference rule restated over two stores and every channel | Adversarial 17; Codex 7 |
| Δ13 | C4 | The variant written is fixed by policy | Adversarial 12d, 24 |
| Δ14 | C4 | A derived record inherits the authority of what it was computed from | Adversarial 20 |
| Δ15 | C4 | A time budget under an excluding policy | Adversarial 18 |
| Δ16 | C4 | `on_behalf_of` recorded as asserted; other policies authenticate | Adversarial 21 |
| Δ17 | C5 | Completeness does not cover anchors; `withheld` outputs | Adversarial 5, 29 |
| Δ18 | C6 | `inv` is a claim of coverage, not evidence of it | Adversarial 6 |
| Δ19 | C6 | Five carriers; fold and lookup key on the pair; three derivations today | Codex 5; own check |
| Δ20 | C6 | Nothing serves today; what the rename covers | Codex 4, 6; own check |
| Δ21 | C6 | A reuse lookup is an observation under C4 | Adversarial 19 |
| Δ22 | C7 | Writers must not emit contradictory copies; readers keep both | Adversarial 9e |
| Δ23 | C7 | `from` and `to` required only on the `writer_t` axis | Adversarial 7 |
| Δ24 | C8 | "Durable" means spec §5.4's contract | Codex 11 |
| Δ25 | C8 | Unauthorized resolution; outcomes say what was observed; what a retention record itself retains | Adversarial 9d, 23, 26 |
| Δ26 | C9 | What the spec already settles on framing; the framing test | Codex 2; own check |
| Δ27 | C9 | A commitment names bytes, not a copy; it confirms a guess | Codex 3; Adversarial 25 |
| Δ28 | C10 | What the doctor does today and what changes | Codex 14; own check |
| Δ29 | C11 | The three facts about `history.transform` | Own check; Codex 12 |
| Δ30 | §6 | "may require a major version" becomes "is a major version"; each set classed | Codex 15; own check |
| Δ31 | §6 | A row is met by evidence, not by a closed task | Codex 17 |
| Δ32 | §8 | OG-04, OG-06, OG-08 and OG-25 reworded so a test can decide them | Adversarial 6, 7, 14, 31; Codex 8 |
| Δ33 | §8 | OG-35 to OG-49 added | Adversarial 31, 32; Codex 17 |
| Δ34 | §9 | Mappings checked live; diagram replaced by the task plan; where ADR amendments are recorded | Own check |
| Δ35 | §11 | The reviews that were run | D11 |
| Δ36 | §12 | What was inspected first-hand | Own check |
| Δ37 | C1, C2, C4, C5, C8 | The six JSON examples are fenced `json illustrative`, the repository's label for an example that is not a whole protocol line, so that `bun run check` passes. Their spellings are the Editor's edition's; where the contracts file proposes another (the slot's scope, the retention outcomes, `policy` on a retention record), the contracts file says so | Repository convention |

_Table 13. The changes._

### Round 2

The owner ruled on 2026-12-07 on the thirteen returned choices. Each ruling is applied at its mark. Where a ruling supersedes a sentence of the Editor's edition, the sentence is left in place and the text beside the mark says it is superseded.

| Mark | Where | What the ruling changed | Supersedes |
| --- | --- | --- | --- |
| A1 | C7, F11, §7, §9 | The member is `triggered_by`; four relations stay apart; it names the initiating request, not the launcher; bootstrap and head agree | "`cause`" in C7's table and first paragraph, F11, §7 and §9 |
| A2 | C8, F15 | Retention conforms in the Rust core, in six ordered steps; other writers delegate, show equivalence, or do not delete | "alternatively, disable" as an open choice |
| A3 | C1 | `(run, slot)` is the occurrence; four invariants; allocation apart from evidence | "A slot MUST uniquely identify one output within its event"; `(run, seq, slot)` in C1's table |
| A4 | C9 | The canonical JSON subset, subject to review of its rules and vectors | "A length-framed encoding or … is acceptable" as an open choice |
| A5 | C9 | The manifest is a non-message type in the SDL; the order of authority; a reference encoder in the core meanwhile | Nothing |
| A6 | None | Wesley CLI stays outside the gate; recorded in the decisions file and the task plan | Nothing |
| B2 | C10, F3, OG-36 | `runs[].reported` and `runs[].assessment` replace one outcome value | D8; "Rename `lens.runs[].outcome` …" in C10 and F3 |
| B3 | C10 | The substitution sentence; no universal order; Table 0a rebuilt and Table 0b added | The round 1 addition and its table |
| B4 | C2 | The lens's own assertions carry support obligations; only the generic member is deferred | The round 1 note that the lens "assesses no claim" |
| B5 | C4 | `authority.narrowing` added | Nothing |
| B6 | C9 | Identification apart from verification; a future server must hold an independent commitment | Nothing |
| B7 | C4, OG-43, OG-51 | A label is not equal authority; `on_behalf_of` asserted; `local-user` by default only in a trusted local context | Nothing |
| B9 | C8, OG-52 | Exact subjects; custody record apart from its disclosed projection; a count resolves nothing | Nothing |
| Δ38 | §3 | Semantic conservation recorded as a principle under exploration | Nothing |
| Δ39 | §8 | OG-50 to OG-55 added; OG-36 and OG-43 reworded | The round 1 wording of those two cases |

_Table 14. Round 2._

Five questions are returned, each marked where it bites: **U1** what "durably" requires of a retention intent, given that spec §5.4 promises no `fsync` (C8); **U2** the definition of a trusted local context (C4); **U3** the assessment of a run with an `error` record and no terminal record in the window (C10); **U4** whether `whole` is reachable while the snapshot is unestablished (C2); **U5** how the next retention pass finds an unsettled intent (C8). They are set out in the [decisions file](0001-decisions.md#open-after-round-2). All five were ruled in round 3, below.

### After the second review round

Both reviews read commit `3c154ff5`. What changed in response, here and in the [contracts file](0001-contracts.md), finding by finding, is in the [reconciliation report](0001-reconciliation.md#round-2-reviews). The changes to this document:

| Mark | Where | Change | Source |
| --- | --- | --- | --- |
| Δ40 | C3 | `not_permitted` is no longer an entry in every answer under a narrowing policy; `authority.narrowing` carries the narrowing | Adversarial 2; Codex 14 |
| Table 0a | C10 | Rebuilt again: the last column is "written only when its rule yields it", never a free weakening; `losses.known: withheld` and the reference results corrected | Codex 15; adversarial 7 |
| Table 0 | §3 | The C10 row no longer speaks of declared orders | Adversarial 16 |
| A3 | C1 | Names the sentence it supersedes | Codex 21 |
| Δ7 | C2 | Two unreadable files give one manifest only with one name in one source | Adversarial 16; Codex 9 |
| Δ16 | C4 | Authentication is required where the policy requires it, not of every policy but `local-user` | Codex 12 |
| C4 example | C4 | Carries `narrowing`; the query carries the requested context separately | Codex 12; adversarial 10 |
| U2 | C4 | Round 2's proposal replaced; options returned | Adversarial 11 |
| B6 | C9 | `cache.hit.receipt_id` asserts identification only; the release ships no index, store, server or emitting path | Adversarial 12; Codex 13 |
| U4, U5 | C2, C8 | New questions | Codex 14, 1 |
| OG-15, 25, 36, 39, 47, 48 | §8 | Reworded for the contract changes | Both reviews |
| OG-56, OG-57 | §8 | Added: retention restart; `cache.hit` read as identification, and the release-surface inventory | Codex 1, 13; adversarial 12 |

_Table 15. After the second review round._

### Round 3

The owner ruled on U1 to U5 and reviewed Table 0a row by row on 2026-12-08: approve with targeted amendments. The rulings as given are in the [decisions file](0001-decisions.md#round-3-rulings). Two of them change an earlier ruling, and one changes the Editor's own text; each is named here so that it is not read as a silent change.

| Mark | Where | Change | What it supersedes |
| --- | --- | --- | --- |
| U1 | C8 | Process-crash consistency for the first release; operating-system crash, power loss and storage failure explicitly not established; `persisted: written` defined; `synced` deferred | Narrows A2's "durable intent" (round 2) |
| U2 | C4 | Every read selects its policy explicitly; no default in the command or the library; a typed refusal before acquisition; selection is not authority | The default-policy part of B7(iii) (round 2) |
| U3 | C10 | An `error` with no terminal record: `none_in_window` and `failed` together; the error record kept as the assessment's support; what is and is not established; a sentence for spec §3.3 | Nothing |
| U4 | C2 | Listing-relative `whole` while the snapshot is unestablished; the claim inseparable from scope and basis; the human rendering | The last clause of the Editor's C2 invariant, amended by the owner |
| U5 | C8 | The lock as a recovery anchor kept until settlement; recovery as a state machine; outcomes observed part by part; absence observed is not removal attributed | The abandoned-lock procedure of 2026-12-04, which deleted the lock |
| R1 | C10 | Table 0a amended row by row; "unknown is a claim, too"; the three obligations | The round 2 table |
| R1 | C2, C3 | Table 3a made total; `not_permitted` moved to the kinds that leave a unit unexamined | The round 2 table, and round 2's "counts as `redacted` does" |
| R1 | C10 | `validation.unvalidated`; `not_interpreted`; a fallback is a reading and never a rewriting | Round 2's rule that an unvalidated record leaves no trace on the lens |
| R1 | C10 | `not_assessed` is a status and never a reason | Round 2's reason list |
| R1 | C2, C4 | `evidence.identity`: disclosure permission and manifest construction are separate decisions | Round 2's "fixed by the policy, never by what was found" |
| OG-51, OG-56 | §8 | Reworded for U2 and U5 | The round 2 wording |
| OG-58 to OG-64 | §8 | Added, one for each round 3 obligation a component must meet | Nothing |

_Table 16. Round 3._

What the rulings fix is what each contract must achieve. Several shapes were written to achieve it and were not themselves ruled: the member `validation.unvalidated`, the terminal `not_interpreted`, the member `support`, the refusal codes, the content of the anchor, the name of the abandoned anchor, and the placement of `not_permitted`. They are proposals, and the third review round reads them first.

The spec is not edited by this RFC. The owner approved the text for §3.3, including the replacement of its "did not finalise" sentence (closure rulings), and it is applied with the gated specification revision.

### Round 3.5 and the third review round

Both reviews read commit `22732d5b`, and the owner reviewed the eight shapes of round 3 at the same commit ([round 3.5](0001-decisions.md#round-35-rulings)). Findings and dispositions are in the [reconciliation report](0001-reconciliation.md#third-review-round). The changes to this document:

| Where | Change | Source |
| --- | --- | --- |
| Header | Status and date | Adversarial 15 |
| C1, Δ3 | The withdrawn rule that `from` names only a digested output, which had survived here | Adversarial 15 |
| C2, U4 | The carry rule names the coordinates, not three labels (in the contracts file); OG-61 | Codex 4; adversarial 10 |
| C3, Δ10, Δ11 | Two rules, not one table; an empty ledger is a no-loss claim only with an established inventory; `not_permitted` in four cases | Codex 2; adversarial 4; round 3.5, 7 |
| C4 | Disclosure posture is on the lens alone; Δ13 decides disclosure and not which fact is written; the refusals' order, boundary and carrier; the applicability point returned | Codex 1, 13; adversarial 3, 11; round 3.5, 5 |
| C8 | "Durable" marked wherever it stands; the examples use the record as it is now; the recovery contract as invariants | Codex 1, 8 to 12; adversarial 1, 2, 9, 12, 13; round 3.5, 6 |
| C9, Δ26 | The framing test reads every line | Adversarial 15 |
| C10 | The outcome rule as two tables with `unread` | Codex 5, 6; adversarial 6, 7; round 3.5, 2, 4 |
| F15, OG-11, OG-43, OG-48, OG-52 | Reworded: process-crash consistency; authentication where the policy requires it; the writer's channels; `unresolved` | Codex 1; adversarial 8, 9, 15 |
| OG-06, OG-51, OG-56, OG-58 to OG-62 | Rewritten so that a test decides each, with the mixed and interrupted cases named | Codex 3, 15; round 3.5 |

_Table 17. Round 3.5 and the third review round._

Nothing in this round adds a gate row or reopens a ruling. F1 to F16 stand as they were.
