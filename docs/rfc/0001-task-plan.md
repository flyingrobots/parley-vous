# RFC 0001: proposed task plan

Status: **proposal**, 2026-12-07. No issue below is filed. Each row is a draft of an issue to file once [ADR 0010](../adr/0010-observer-geometry-compatibility.md) is accepted, from the repository's issue templates and with `issue-dag/2` frontmatter. The design is [RFC 0001](0001-observer-geometry-compatibility-and-evidence-semantics.md).

The plan assumes option A of the ADR. Under option B or C the gate moves and tasks T4 to T8 change; under D nothing here is filed.

## Shape

The plan has one gate. Tasks left of it must finish before flyingrobots/parley-vous#363 freezes a schema. Tasks right of it are additive and follow the release.

```mermaid
flowchart LR
  T0["T0 Accept ADR 0010"]
  T1["T1 Reconcile open issues and PRs"]
  T2["T2 Negative fixtures OG-01 to OG-16"]
  T3["T3 Spec text: law, ordering, reuse, section 9"]
  T4["T4 Lens and query: evidence, coverage, loss, authority, axis"]
  T5["T5 Receipt identity and cache.hit"]
  T6["T6 history.transform declares losses"]
  T7["T7 Input descriptor reservations"]
  T8["T8 Core reader and writer meet the fixtures"]
  T9["T9 Doctor reports one field per dimension"]
  G{"Gate: schemas may freeze (PR 363)"}
  T10["T10 receipt.outputs"]
  T11["T11 receipt.retention"]
  T12["T12 from and cause, with resolution outcomes"]
  T13["T13 Capability declaration"]
  T14["T14 Cross-implementation run of the corpus"]
  T0 --> T1 --> T2
  T1 --> T3
  T2 --> T4 & T5 & T6 & T7
  T3 --> T4
  T4 & T5 & T6 & T7 --> T8 --> G
  T3 --> T9 --> G
  G --> T10 & T11 & T12
  T10 --> T12
  T12 --> T13
  T10 & T11 & T12 --> T14
```

_Figure 1. The proposed order. Every edge is a prerequisite._

## Tasks

Sizes are estimates in hours for a first pass and exclude review rounds.

| Id | Task | Kind | Blocked by | Size | Existing issue to extend, if any | RFC rule |
| --- | --- | --- | --- | --- | --- | --- |
| T0 | Owner decides ADR 0010 and the seven questions | Decision | None | 2 | New | All |
| T1 | Re-scope #437 and #513; note the revisions on ADR 0005, 0006 and 0008; hold PR #363 | Task | T0 | 3 | #437, #513, #363 | Reconciliation |
| T2 | Write the sixteen negative fixtures as files under `conformance/`, each failing | Task | T1 | 8 | #226 | Conformance cases |
| T3 | Spec text: the Law of Non-Overstatement in §1.2a; §1.3 ordering; "reuse"; `inv` omission; §9 and §10 | Task | T1 | 6 | #437 | F7 to F10 |
| T4 | SDL: lens `evidence`, `coverage`, `loss.bound`, `loss.by`, outcome names; query and lens `authority`, `window.axis`; regenerate and re-sync | Task | T2, T3 | 8 | #513 | F1 to F4 |
| T5 | Receipt identity contract and vectors; `cache.hit.receipt_id` | Task | T2 | 6 | New | F5 |
| T6 | `history.transform.losses`; projection rules in §8 | Task | T2 | 4 | #437 | F6 |
| T7 | Reserve `from`, `origin`, `complete`, `inv_derivation` on the input descriptor's prose | Task | T2 | 2 | #440 | F11 |
| T8 | Core reader and writer changes until T2's fixtures for C2, C3, C4, C6, C9, C10 and C11 pass | Task | T4, T5, T6, T7 | 16, to be split | #223, #222 | Core |
| T9 | Doctor summary: one field per dimension | Task | T3 | 4 | #436, PR #448 | C10 |
| T10 | `parley-vous.receipt.outputs`, with partial effects on failure | Task | Gate | 8 | New | C5 |
| T11 | `parley-vous.receipt.retention`, both phases; reference resolution | Task | Gate | 8 | #435, PR #447 | C8 |
| T12 | `from` and `cause`; unresolved, conflict and cycle outcomes | Task | Gate, T10 | 8 | #440 | C1, C7 |
| T13 | How a component declares a capability | Decision | T12 | 2 | New | Capabilities |
| T14 | Run the corpus against the Rust, TypeScript and Python packages | Task | T10, T11, T12 | 6 | #226, #313 | Conformance cases |

_Table 1. The proposed tasks._

## Notes

- **T8 is too large for one issue.** It splits by rule once T4 to T7 fix the shapes: one issue each for coverage and loss, authority, receipt identity, and projection.
- **T2 comes before T4 to T7 on purpose.** The fixtures are the specification of the behaviour, written and failing first.
- **Nothing here blocks unrelated work.** The gate holds PR #363 only. Bug fixes, the adapters over the core and the CLI continue.
- **The gated set is about 57 hours** (T1 to T9) before review. The additive set is about 32.
- **Fixture independence.** T2's files are written by hand from the RFC, not generated from the SDL, so agreement between the generated types and the fixtures is evidence and not a tautology.
