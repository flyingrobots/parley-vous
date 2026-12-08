# RFC 0001: decisions for the owner

Status: **awaiting answers**, 2026-12-07. Write an answer on each `Answer:` line. A blank answer means "take the recommendation". Background for every item is in [RFC 0001](0001-observer-geometry-compatibility-and-evidence-semantics.md) and [ADR 0010](../adr/0010-observer-geometry-compatibility.md).

## 1. The main decision

**D1. Which option of ADR 0010?**

- A. Adopt the core rules, and land the eleven freeze-critical changes before the first release.
- B. Adopt the rules as spec text only. Schemas freeze as drafted; `lens` and `cache.hit` take a 2.0.0 later.
- C. Adopt the rules, and release the writer without the reader so `lens`, `query` and `history.transform` stay drafts.
- D. Decline.

Recommended: A.

Answer:

## 2. The release gate (only if D1 is A)

**D2. Does the freeze list gate #224 and hold PR #363?** This revises the ruling on #378 recorded in #437, that the §8 and §9 work may follow the first release.

Recommended: yes.

Answer:

**D3. Strike anything from the freeze list?** Write the numbers to drop, or "none".

| # | Change |
| --- | --- |
| F1 | `lens.loss.bound`: retire `none`; add `none_in_scope` and `unknown` |
| F2 | `lens.evidence` and `lens.coverage`, required |
| F3 | `lens.runs[].outcome` names the reported outcome |
| F4 | `authority` and `window.axis` on `lens` and `query`, required |
| F5 | `cache.hit.receipt_id`, required, with the receipt identity contract |
| F6 | `history.transform.losses`, required |
| F7 | §1.3: `t` orders across runs for display only; causal claims need a reference |
| F8 | §1.2a: the Law of Non-Overstatement |
| F9 | "Replay" becomes "reuse"; `inv` omitted without a sound read footprint |
| F10 | §9, §1.2a, §10 text: asker, view, budget, authority; questions 3 and 4 closed |
| F11 | Reserve `from`, `origin`, `complete`, `inv_derivation` on the input descriptor |

Recommended: none.

Answer:

## 3. Design questions

**D4. Causal links (`cause`, `from`): fields in the first release, or later?** ADR 0006 says later. The review says MUST.

Recommended: later for the fields; F7 and F11 now, so "later" is a minor version.

Answer:

**D5. Receipt identity: a required member of `cache.hit` now?** This revises "no protocol change" in ADR 0005 and ADR 0008.

Recommended: yes.

Answer:

**D6. Also carry an in-band seal on the receipt copy of `end`?** It lets a lone receipt check itself, but leaves `end` uncovered and makes the two copies of `end` differ.

Recommended: no; identity is carried by whatever refers to the receipt.

Answer:

**D7. Rename "replay" to "reuse"** in §2.3, §5.3, §5.4 and the reader's public names?

Recommended: yes, now, while nothing is published.

Answer:

**D8. Lens outcomes: rename to `reported_succeeded` and `reported_failed`,** or keep `succeeded` and `failed` and define them in prose as the reported outcome?

Recommended: rename.

Answer:

**D9. `asker.on_behalf_of`: required for an agent, optional, or left to a shared reader's policy?**

Recommended: optional in the schema; a shared reader's policy may require it.

Answer:

**D10. Step alternatives: defer, and narrow the related-work note from "should not take Kairos" to "not yet"?**

Recommended: yes.

Answer:

## 4. Process

**D11. Who reviews the RFC before ADR 0010 is accepted?** For example: you alone, a Baker Street review, Codex.

Answer:

**D12. Push `og-compat-rfc` and open a pull request now?** It is local only.

Recommended: yes, as a normal (non-draft) pull request for the documents.

Answer:

**D13. File the gated tasks (T1 to T9 of the task plan) once ADR 0010 is accepted,** or show you each draft first?

Recommended: show the drafts first.

Answer:

**D14. File an issue for the release-check fixtures failing under a global `tag.gpgsign true`?** Five tests fail on this machine for that reason; the fix is one `-c tag.gpgsign=false` in `scripts/release-fixtures.ts`.

Recommended: yes; I draft it and you approve.

Answer:
