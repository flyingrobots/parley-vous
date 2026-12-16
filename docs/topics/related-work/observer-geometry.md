# Observer geometry and spec §9

What [§9 of the specification](../../../spec/parley-vous-v0.3.md) takes from the observer-geometry treatment it cites, and where it departs from it. This page is a reference: it does not change the spec, and the revised §9 wording below is a **proposal**, because a spec change carries its own version.

§9 was written from a one-line description of the treatment. This page is the result of reading the treatment ([flyingrobots/parley#45](https://github.com/flyingrobots/parley/issues/45)) so that the representation decision ([flyingrobots/parley#46](https://github.com/flyingrobots/parley/issues/46)) and the reader tasks under [flyingrobots/parley#2](https://github.com/flyingrobots/parley/issues/2) can cite a source rather than a sketch.

## The source, and how it is cited

**WARP Graphs: Rulial Distance & Observer Geometry.** James Ross, AIΩN Foundations Series Paper IV, December 2025. DOI [10.5281/zenodo.18038297](https://doi.org/10.5281/zenodo.18038297). Licensed CC BY 4.0.

Citations below are to the manuscript's own section numbers and to its numbered environments (`Definition 3.1`, `Remark 6.10`, and so on), read from the LaTeX manuscript. Quoted phrases are verbatim from it; everything unquoted is this page's reading, not the treatment's words. Nothing here certifies the treatment's results — it is used as a source of design constraints, not as a proof obligation parley inherits. The passages behind the five corrections of [flyingrobots/parley-vous#513](https://github.com/flyingrobots/parley-vous/issues/513) (`Definition 3.2`, `Remark 3.3`, `Definition 4.3`, `Definition 4.10`, `Example 5.13`, `Proposition 5.14`, `Proposition 6.9` and `Remark 6.10`) were read again, in the compiled manuscript, before the wording that relies on them changed.

Paper IV builds on three earlier papers in the same series. Those were not read for this page, so every claim traced to Papers I–III is left where the treatment puts it and is not relied on.

## What compatibility this page claims

None of its own. What parley-vous claims about Observer Geometry is stated once, in Table 0 of [RFC 0001](../../rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md#3-the-principle-and-layers), under [ADR 0010](../../adr/0010-observer-geometry-compatibility.md): a component is Observer Geometry compatible, in the RFC's sense, when it contradicts no row marked *adopts* or *narrows*, and no shipped text may say more than that table does. The table is reproduced here exactly, so that this page cannot be read as a wider claim; where the two differ, the RFC governs and this copy is wrong.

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

_Table 0, from RFC 0001. What each rule takes from the research. "Adopts": the rule states the definition's distinction. "Narrows": the rule holds a weaker statement that the definition implies. "Analogy only" and "Not represented": no conformance is claimed._

Table 0 traces the RFC's rules to Observer Geometry I to III, which are not the paper this page reads. This page reads Paper IV of the AIΩN series, and it is a source of design constraints for §9, not a second compatibility claim: where it says §9 should take something from Paper IV, that is a reading offered to the specification's authors, and it makes no rule of the RFC adopt or narrow anything Table 0 does not already say. Where this page and Table 0 touch the same idea, Table 0's relation stands. Its *Budgets* row is the clearest case: Paper IV's budget is time and memory, and the RFC calls parley's `budget` an analogy only.

## What the treatment actually says

Six results carry the whole comparison.

**An observer is a view, not a viewer.** §3.2, `Definition 3.1`: an observer is a functor from a history category into a trace space — operationally, "an algorithm that maps any derivation path `h` to a trace value `O(h)`". It is the *shape of the answer*, not the identity of whoever wants it. §3.3 gives a small taxonomy of such views induced by holography: *boundary* observers (the compact artefact only), *bulk* observers (interior states, matches, receipts, causal cones) and *semantic* observers, "that collapse syntactic evolution into invariant properties". §3.4 adds four worked projections of a single artefact: coarse stages, semantic effects, adversarial or counterfactual branches, and every microstep.

**A view without a budget is not a view.** §3.2, `Definition 3.2`, defines a `(τ, m)`-bounded observer, and `Remark 3.3` says why the bound is constitutive rather than a refinement: without explicit budgets "all observers collapse into an uninformative equivalence: ``compute the full worldline and output it''".

**Distance between views is translation cost, and it is directed.** §4 and §5.1 define the cost of going from one view to another as translator description length plus residual distortion (`Definition 5.1`), with the symmetrised distance as the sum of both directions (`Definition 5.2`). §5.5 keeps the directed form as the primary object: `Definition 5.10` takes `+∞` when no admissible translator exists, and `Example 5.13` is the asymmetry in one line — the forgetful projection from a bulk view down to a boundary view is `O(1)` and lossless, while the reverse direction "can be `+∞` under strict budgets". §5.6, titled "Budget effects: replay is short but not fast", proves it: `Proposition 5.14` has the replay translator at `O(1)` description length and `+∞` directed cost once the payload outruns the time budget. Appendix A works the same pair numerically on a three-tick worldline.

**Costs compose, additively.** §5.5, `Proposition 5.11`: directed cost satisfies the triangle inequality up to a fixed prefix-coding constant, and §5.4 `Remark 5.8` records that this makes the symmetrised distance a quasi-pseudometric rather than a metric. §5.3, `Proposition 5.6`: relaxing a budget can only lower the distance.

**Whether a summary can answer a question is a distortion question, not a count.** §6.4, `Proposition 6.9`, is the sharpest result for parley: if every predicate under test is `δ`-robust in trace space and the translation's residual distortion is at most `δ`, then temporal truth transports exactly between views. `Remark 6.10` states the converse case directly: "if an observer suppresses events relevant to a predicate (for example by strong summarisation), then either the predicate is not `δ`-robust under the chosen trace metric or the translation distortion exceeds `δ`". The same remark notes that `δ`-robustness is strict for "hashes, exact logs, serialisations", where "a tiny change in representation can flip an atomic predicate", and that practice recovers it by canonicalising or coarse-graining before evaluating a predicate.

**There is no privileged view, and the distance is not a truth claim.** §6.5: "rulial distance is not a semantic truth predicate; it is a geometry induced by translation constraints", likened to choosing a coordinate chart, where an ill-conditioned chart makes simple structure look complex. `Remark 6.11` introduces balls of views reachable within a fixed cost, as a way of talking about nearby frames "without privileging a single canonical observer". §6.6 draws the engineering consequence: if a compliance view is far from a diagnostic view under deployment budgets, then emitting only compliance traces "is not a neutral optimisation --- it is a choice that can make subsequent diagnosis prohibitively expensive or impossible".

Two scope limits the treatment sets on itself, which this page honours. §6.6, under *Computability*, says the distance is "a useful specification but not something we claim to compute exactly in a deployed system"; the recommended practice is to build an explicit translator and use its measured description length and distortion as a computable **upper bound**. And §1, under *Scope management*, declines to axiomatise a canonical trace metric at all. So nothing below asks parley to compute a distance. What parley inherits is the shape of the question and the list of things a result has to say about itself.

## §9 bullet by bullet

§9's bullets are labelled here §9.1–§9.5 for the five intended rules in source order, and §9.F1 and §9.F2 for the two failure modes. Nothing is dropped; five of the seven change.

| Bullet | Verdict | Why |
| --- | --- | --- |
| §9.1 "A query declares its **observer** (who is asking) and its **purpose** (why)" | **changed** | The treatment's observer is the view, not the asker (§3.2, `Definition 3.1`), and it is incomplete without a budget (`Definition 3.2`, `Remark 3.3`). §9 uses the treatment's central term for a different thing, which will mislead anyone who reads both. The treatment's budget is a time and memory bound on computation (`Definition 3.2`), not a size of answer, so the budget §9 needs has two parts that must not be merged: the effort the read may spend, and the size of answer the caller will accept. And the purpose does not disappear: the part of it that names *what* to look at, the surface (a program, a path, a task), is a selection of its own, beside the view's family. So four things, not two: the asker, the view, the surface it is taken over, and the budget. |
| §9.2 "The purpose **shapes the result** … Without a declared purpose, relevance is a guess" | **changed** | The claim survives; the mechanism does not. In the treatment a purpose names a *target view* and the answer is a translation into it at a stated cost and distortion (§5.1), not a relevance ordering over one fixed view. The last clause is also right for a different reason: §6.5 and `Remark 6.11` say there is no privileged view to fall back on, which is stronger than relevance being hard to guess. |
| §9.3 "A query is recorded as an event. The store then learns which questions are actually asked" | **kept** | Unchanged — but the treatment neither supports nor grounds it. Its observers are pure functors; observing leaves no mark on a history. This bullet follows from parley's own §3 and §5: a query is a run, and a run writes a receipt. The treatment's nearest statement, that replay "becomes an ethically significant act, not a neutral debugging primitive", is in §8 as a forward reference to Paper V, not a result of Paper IV. §9's own title therefore rests on a paper it does not cite. |
| §9.4 "A result carries its own lens — the observer, the purpose and the window" | **changed** | Right instinct, short list. The budget is constitutive (`Remark 3.3`), so a lens without it does not identify the view that produced the result; a result says nothing about what another budget would have produced (`Proposition 5.6` says only that relaxing a budget can lower a translation's cost, never raise it). The lens also needs a stated bound on what the view loses, by `Proposition 6.9`, and that proposition has two hypotheses, not one: every predicate under test is `δ`-robust in trace space, and the translation's residual distortion is at most `δ`. A distortion bound therefore tells a later reader which questions the result can still answer only for questions whose predicates are robust at that `δ`, and transports nothing for a predicate that is not. An exact match on a hash or a serialisation may fail to be robust at the chosen scale (`Remark 6.10`: "a tiny change in representation can flip an atomic predicate"); whether it is depends on the trace metric and the bound, and under a discrete metric a bound below the distance between distinct values does preserve equality. |
| §9.5 "A result reports what it excluded, at least as a count" | **changed** | The count stays, demoted to a proxy, with its weakness stated. The treatment's instrument is distortion, and `Definition 4.10` lifts it as a **supremum** over histories — worst case, not average. A cardinality cannot bound a worst case even in principle: one dropped record can matter more than fifty. `Proposition 6.9` ties the transport of a predicate's truth to two conditions together, the predicate's `δ`-robustness and residual distortion at most `δ`, and §6.6 gives the practical form of the second, a measured upper bound from a concrete translator. |
| §9.F1 "**Ceremony.** … It should be mostly inferable from context" | **kept** | The risk is real and the treatment adds a cheaper remedy than inference: §3.3 and §3.4 show that useful views come in a handful of recognisable families, so declaring one costs a single token from a closed set. Worth noting that §9.F1 and [#2](https://github.com/flyingrobots/parley/issues/2)'s "refused, not silently defaulted" pull against each other; the closed vocabulary is how both hold. |
| §9.F2 "**Over-filtering.** … This is why the excluded count is required" | **changed** | The failure mode is confirmed, almost in these terms, by `Remark 6.10`. The stated remedy is wrong: by that same remark, when an observer suppresses events relevant to a predicate, "either the predicate is not `δ`-robust under the chosen trace metric or the translation distortion exceeds `δ`". Neither alternative shows up as a count. The remedy moves to §9.5's loss bound, which has to state both conditions of `Proposition 6.9`: a distortion bound, and the predicates it is valid for. |

Kept: 2. Changed: 5. Dropped: 0.

## What the treatment has that §9 omits

Four things, each with a direct consequence for the reader.

**Direction.** `Example 5.13` and `Proposition 5.14`: the cheap direction is down, from the richer view to the poorer one. The forgetful projection from a bulk view to the boundary view it contains is admissible at `O(1)` description length and zero residual distortion; the reverse, replay from boundary to bulk, is `O(1)` in description length but `+∞` in directed cost once the payload outruns the time budget. For parley the richer view is the records and the poorer one is a digest: building a digest from records is the cheap direction, and getting the records back from a digest is at best the expensive one. The treatment's boundary still generates its bulk, so its way back exists at unbounded cost; a digest that cut records does not generate them, and whenever distinct histories share a digest there is no exact way back from the digest alone at any cost. So a digest that does not carry the way back to the records it was built from is a one-way loss. A stored `(run, seq)` for each record is what turns the way back from a reconstruction into a lookup: it is not a convenience feature, and it has to be *stored* rather than recomputed.

**`+∞` as a legitimate answer.** `Definition 5.10` takes the value `+∞` when no admissible translator exists within the budget, and the budget there is the time and memory a translator may use (`Definition 4.3`), not the size of what it returns. §9 has no notion of declining to answer because a limit cannot be met. A reader should be able to say "not within your limits, and here is what would do it", naming which limit failed, the effort the read may spend or the size of answer the caller will accept, instead of silently returning a worse view.

**Composition cost.** `Proposition 5.11`: cost and distortion add along a chain. Digesting a digest is not free; it takes the second step's loss on top of the first's. A result should be built from records, never from another result.

**Origin is not quotiented.** §6.2, `Remark 6.3`, keeps histories distinct when they arise from different causal origins even if they are identical as data, in deliberate contrast to a merging view that "thereby erases origin information". parley already does the right thing — §1.3 deduplicates by `(run, seq)`, which is origin-preserving — and the treatment supplies the reason not to add content-digest deduplication across runs later.

## What parley defers, and what it should not take

The treatment's three-layer time model (§6.3) distinguishes *Chronos*, the committed linear order on one worldline (`Definition 6.4`); *Kairos*, the points at which alternative continuations exist (`Definition 6.5`); and *Aion*, the possibility space of all derivations (`Definition 6.6`). The branch machinery built on it, the `A`/`E` path quantifiers of §6.4 and `Example 6.8`'s claim that every continuation eventually reconciles, ranges over alternatives that were never taken.

parley's receipts record what did happen: one committed sequence per run. A query over them today is a Chronos query, and the first release has nothing to quantify over at the Kairos or Aion layer. That is a deferral, not an exclusion. RFC 0001's [C12](../../rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md#c12-defer-alternatives-without-foreclosing-kairos) rules it: basic conformance never requires private reasoning, unchosen options or exhaustive deliberation; a producer records the minimum necessary decision evidence; and no `alternatives` field is added now. What C12 reserves are conceptual distinctions, so that a later design is not foreclosed. They are not a claim that any of them is implemented:

| Record | Meaning |
| --- | --- |
| Decision | What was selected |
| Declared rationale | Why its author says it selected it (`because`) |
| Considered alternative | An option the author reports having considered |
| Admissible alternative | An option established as lawful under a stated contract |
| Counterfactual | A separately evaluated continuation |

_The distinctions C12 reserves, from RFC 0001._

Only the first two have a shape in the specification today, the `decision` and `because` of a reasoning line in a receipt (§5), and the second is testimony: a declared rationale is what its author says, not a finding. A later alternatives design would need stable decision coordinates, a completeness and support posture, a privacy treatment, and explicit relationships to invocation identity. A list of considered options is not to be assumed exhaustive, and it does not prove any of them admissible; and none of the five is the treatment's Kairos, which is structure in a multiway graph rather than a report about one.

What parley should not take is the rest of the apparatus: the treatment's `λ` weighting, the choice of trace metric (§1 declines to fix one), and the Lawvere enrichment of §5.5 are mathematical structure that a reader over receipt files has no use for. What transfers is the asymmetry those tools describe, not the tools.

## Proposed revision of §9

**This is a proposal, not the specification.** The spec on `main` is unchanged; adopting any of this is a versioned spec change, and the normative §9 is written under RFC 0001, not here. It replaces §9's bullet list and its two failure modes, keeps the section informative, and keeps the preamble's two sentences.

> A read against the stream is not a passive lookup. It is itself an event, and it is task-oriented. The intended rules:
>
> - A query declares the **view** it wants, the shape of the answer drawn from a short closed set, and the **surface** it is taken over: the program, path or task the question is about. The view is the family; the surface is what it is applied to. "I am about to change this program's audit path" names a view over that surface.
> - A query declares a **budget** with two parts that are not the same limit: the **effort** the read may spend, in time and memory, and the **answer size** the caller will accept, in records or bytes. A view without an effort bound is not a view: with no bound, every view collapses into "compute everything and return it". An answer-size bound alone does not prevent that, because a small answer can still cost unbounded work to produce. Whether the two parts travel in one field or two is the representation's choice.
> - A query declares its **asker**: the identity the query is recorded under, and the context the view, surface and budget can be inferred from. The asker is not the view. Two askers requesting the same view over the same surface, under the same budget and window, with the same fold and query options, under the same authorized scope and disclosure policy, against the same observed records, each read completing within its effort bound, get the same substantive result: the view's answer is the same, while the lens around it still names each asker and the query is recorded under each. This equality is the rule this page proposes for parley, not a result of the treatment, whose transport results hold per history and per translator.
> - The view and surface **shape the result**. The result is that view of that surface, not the last fifty records in chronological order. There is no privileged view to fall back on when none is declared.
> - A query is recorded as an event. The store then learns which questions are actually asked, which is the signal for what to index and roll up.
> - A result carries its own lens: the view, the surface, the asker, the budget actually applied and the window that produced it, and what the view lost against the records it was built from. In the first release that is a ledger of loss entries and a loss posture, never a distortion bound: under RFC 0001's C3 and the contracts' Table 3a-iii, the posture is `unknown` when the inventory is unknown or any entry's count is not exact, `count_only` when the inventory was established and every entry's count is exact, and `none_in_scope` only when the inventory was established and there is no entry at all. `count_only` says the counts are exact and that no distortion bound is established. A distortion bound, with the questions it is valid for, is a later capability RFC 0001 defers; if one is ever stated, it tells a later reader that a question's answer survives only where the question's predicate is robust at the bound's scale, and an exact match on a hash or a serialisation may fail to be robust at that scale. No posture implies a bound, so a later reader cannot mistake a digest for the whole.
> - A result names the records it was built from, by `(run, seq)`, and is built from records rather than from another result. Summarising is the cheap direction in description length (a fixed-size program, though it may still read every record); recovering a record from a summary is not, may exceed the caller's effort bound, and after a cut cannot be done exactly from the digest alone whenever distinct histories share a digest. That is why the names are stored. Each further summarising step adds its own loss to the loss already taken.
> - A result that cannot be produced within the declared budget says so, says which part failed, effort or answer size, and says what would suffice. "Not within your budget" is an answer, not a failure.
>
> Two failure modes to design against:
>
> - **Ceremony.** If declaring a view, a surface and a budget is expensive, callers will skip them or write noise. The view should be one token from a closed set, and the surface and the budget defaulted from the asker's context (tool, working directory, current task id), visibly, so the lens shows what was assumed, with free text optional. A missing view is refused rather than guessed, because a guess is a view the caller cannot see in the lens.
> - **Over-filtering.** A view-shaped result can hide the very thing the caller needed because they did not know to ask for it. The loss ledger is the first guard: what a view's rule leaves out is a `filtered` entry (contracts Table 3a-i, *examined, answer coarser*), counted like any other, so the omission is visible even when its effect is not. A distortion bound would be the stronger guard, and only for questions whose predicates are robust at its scale: an over-filtered result either breaks a question's robustness or exceeds the bound. An excluded count is the cheapest proxy and a weak one, because one withheld record can matter more than fifty, and a count alone is not a bound.

A sketch of the lens this implies, for the representation decision rather than as a schema — no schema id is assigned until [flyingrobots/parley#46](https://github.com/flyingrobots/parley/issues/46) decides one. Its budget holds both parts in one object, as the shipped reader's does (`records` for answer size, `ms` for the effort deadline); whether they stay together is open. Its loss is `count_only` on three premises, which the contracts' Table 3a-iii requires in this order: the inventory was established (otherwise the first row gives `unknown`), the 184 records the budget cut left out are the only loss entry (one entry of kind `budget`, unit `record`, which the `excluded` summary stands for), and their count is exact (otherwise the second row gives `unknown`). Under RFC 0001's C3 `count_only` means the count is exact and no distortion bound is established: even an exact count is not a bound. The shipped draft schema spells the value `count-only`; task T4a reconciles the spelling with the contracts' `count_only`.

```json illustrative
{
  "asker": "claude-code",
  "view": "what-failed",
  "surface": "src/audit/",
  "budget": {"records": 20, "ms": 5000},
  "window": {"from": 1795240012399, "to": 1795326412399},
  "loss": {"excluded": 184, "bound": "count_only"},
  "records": [{"run": "01JD3KQ8Z6V9X2M4N7P1R3T5W8", "seq": 14}]
}
```

_Listing 1. A lens with an established inventory and one exactly counted budget cut._

The second example changes one premise. The inventory was not established. The reader knows the budget cut excluded 184 records but cannot tell whether other records are missing. Table 3a-iii therefore gives this loss entry for the same cut.

```json illustrative
{"loss": {"excluded": 184, "bound": "unknown"}}
```

_Listing 2. The loss summary when only the count for the budget cut is known._

## Consequences for the reader tasks

| Task | What changes |
| --- | --- |
| [#46](https://github.com/flyingrobots/parley/issues/46) representation | Decide the asker, the view, the surface and the budget apart, and within the budget its two parts, effort and answer size. Reserve "observer" for the view or drop the word; §9's current use of it for the asker collides with the source it cites. The view's vocabulary should be a closed set, after §3.3 and §3.4. |
| [#47](https://github.com/flyingrobots/parley/issues/47) loader | No change required; `(run, seq)` deduplication is already origin-preserving, and `Remark 6.3` is the reason not to add content-digest deduplication across runs. |
| [#48](https://github.com/flyingrobots/parley/issues/48) query and refusal | Refusing rather than defaulting is confirmed by `Remark 6.11`. Add a second refusal case: a view that cannot be produced within the declared budget, answered with the budget that would suffice. That case landed in [#71](https://github.com/flyingrobots/parley/issues/71) as a **decline** rather than a refusal: a verdict about a budget is about real history, which a pure, pre-load refusal cannot see, so a declined read is a recorded run that ends with a `query.over_budget` error naming the budget given, what was measured and the budget that would suffice ([parley-read](../parley-read/README.md#when-a-read-declines)). |
| [#49](https://github.com/flyingrobots/parley/issues/49) ranking | Ranking survives as an approximation of filling a declared view, not as the mechanism itself. Rank over records, never over an already-digested result (`Proposition 5.11`). |
| [#50](https://github.com/flyingrobots/parley/issues/50) digest | The lens needs the budget and the surface as well as observer, purpose and window. The excluded count ships, labelled as a proxy, because `Definition 4.10`'s worst-case lifting means a count cannot bound what a digest loses; with an established inventory and only exactly counted entries, a lens says `count_only` (C3, contracts Table 3a-iii): exact counts, no distortion bound; otherwise it says `unknown`. |
| [#51](https://github.com/flyingrobots/parley/issues/51) drill-down | Reclassify from convenience to requirement. `Example 5.13` and `Proposition 5.14` make the projection down, records to digest, the cheap direction: the forgetful projection has constant translator description length, `O(1)`, though a fixed-size program may still scan every record. The way back, digest to records, can be `+∞` in directed cost under a finite budget, and after a cut the digest alone cannot reconstruct the records exactly whenever distinct histories share a digest. The path back to the records therefore cannot be recomputed from the digest and has to be stored in the digest, as `(run, seq)`. |
