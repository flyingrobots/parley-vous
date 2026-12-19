# Decision check

Reviewer basis: SEQUENTIAL_SELF_CHECK. Prior exposure: this checker is the same sequential agent that gathered evidence and wrote the front-office papers. Author overlap: none. Fresh checker unavailable.

Checked IDs: F-1, F-2, F-3, F-4, RULING-1, RULING-2, P-1 through P-6, material reassurances H-C-1 through H-C-4 and H-C-10 through H-C-14, draft decision CHANGES_REQUIRED.

## Per-ID results

**F-1 HOLDS.** Reopened `conformance/og/OG-01/records.jsonl` line 7: `schema_valid` is true and the because-text says “the contract check refuses it.” Reopened `scripts/provenance-members.test.ts` lines 67–77 and 182–186: the helper only inspects fixture keys. Reopened lines 99–123: the exclusive assertion expects `sha256` and `error`. Reopened head schema `not`: required names are `sha256` and `error`. Reopened `evidence/moriarty/ajv-probe.json`: from-beside-origin ok true; sha256-beside-error ok false. Reopened `evidence/moriarty/reader-validate-probe.json`: from-beside-origin state validated. Issue 572 test plan: “from beside origin is invalid.” Adverse consequence meets records rule (a) and (c). HIGH is supported by integrity of the validation contract for this schema task, not by present writer emission. REQUIRED_REPAIR holds. Shipping a reader is not required; an executable contract oracle and honest labels are.

**F-2 HOLDS.** Reopened `docs/topics/parley-emit/README.md` line 307: “from and origin are mutually exclusive” and “the schema and hand-written OG-01, OG-02 and OG-17 fixtures pin the vocabulary.” The sentence does not say the schema admits the pair. Named audience: writer or reader implementer. Wrong action: omit a later check. REQUIRED_REPAIR holds.

**F-3 HOLDS as FOLLOW_UP.** Contracts Table 5 already names the inv_derivation presence rule a reader check. Safe intermediate state says no reader resolves the members. The fixture records the case. Not required for this scoped decision if F-1’s oracle repair includes the recorded contract negatives.

**F-4 HOLDS as FOLLOW_UP.** Issue 572 scope does not list a spec §2.2 rewrite. LOW.

**RULING-1 HOLDS.** Generator refusal independently executed. OG-47 suite evaluates `table5a_valid`. Schema admission alone is not the defect.

**RULING-2 HOLDS.** Safe intermediate state and OG-47 binding of later writer/reader tasks.

**P-1 through P-6 HOLDS.** Destinations match the attempts. Proposed graduations are not claimed validated.

**Material reassurances HOLDS** for member presence, generate:check, package pins, writer non-emission, changelog entry, and staged bun test. CI green remains REPORTED. Independent cargo test was not run.

**Draft decision HOLDS.** CHANGES_REQUIRED. Not BLOCKED: existing receipts without the new members remain valid; drafts can change in place. Not INVESTIGATION_REQUIRED: the missing refusal is established. Not READY: open HIGH F-1 and required repairs F-1 and F-2.

Path to READY: repair F-1 and F-2.

Coverage limit: fresh blind code pass not performed. cargo test not independently run.

New repair claims: none implemented.

Recommendation: issue as drafted.

> The papers match the evidence. The decision stands.
