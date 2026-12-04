# ADR 0002: Should a writer validate every record a tool emits, and refuse a redacted record it cannot check?

Status: **accepted** by the owner on 2026-12-04, option E, with the recommended answers (flyingrobots/parley-vous#144). Nothing here is implemented beyond what [Context and evidence](#context-and-evidence) says is already merged; the implementation is its own task, which also makes the one spec edit [The decision](#the-decision) states.

This record answers flyingrobots/parley-vous#144. It separates the half of the question that merged code already answers from the half that is still open, sets out the options with their consequences and the evidence for each, and records the one the owner accepted. It is written for someone who has not seen the issue.

## Contents

- [Summary and decision](#summary-and-decision)
- [Context and evidence](#context-and-evidence)
- [What is decided already, and what is open](#what-is-decided-already-and-what-is-open)
- [The options](#the-options)
- [The decision](#the-decision)
- [Consequences of the decision](#consequences-of-the-decision)
- [The owner's answers](#the-owners-answers)
- [Appendix: sources](#appendix-sources)

## Summary and decision

The question has two halves, and one is answered. A record that redaction changed is already held to its declared schema, and one whose document the writer holds and cannot evaluate is withheld, as spec §5.3 requires (flyingrobots/parley-vous#278, merged as PR #298). What is open is everything else: a tool's record that redaction did not change, and a redacted record whose type has no document at all. The owner accepted option E: keep the merged rule, validate every tool record of a type that has a document, and report a failure as a warning, not a refusal; a type with no document stays exempt, as the spec says. Refusing (option B) would give a stronger guarantee about what is published, and E gives it up on purpose, to keep compatibility and the producer's output while the defect is exposed. An invalid record remains a violation of the producer's contract.

| Question | Decided | Rejected | Main reason |
| --- | --- | --- | --- |
| Redaction changed the record, and a document exists | Already decided and merged: check it, withhold on a conflict or on "cannot evaluate", status 4 | Nothing: this is spec §5.3's MUST | Privacy and the contract both hold; the answer is lost on purpose |
| The record is unchanged and a document exists | E: validate it, write it, and warn naming the pointers | B: refuse it | Nothing private is at stake, so refusing loses the answer for a guarantee the owner chose not to buy at the price of breaking tools that run today; the cost is small |
| A redacted record's type has no document | Keep it exempt, as now | C: refuse at emission | The spec exempts it and the writer cannot judge what it does not hold |
| The document cannot be evaluated and the record is unchanged | An unchecked warning, once per exact (id, version) pair per run | Withhold | "Cannot evaluate" blocks only where redaction could have broken the record |

_Table 1. The decision by case. The first row is settled by merged code; the other three are the owner's, accepted on 2026-12-04._

The decision turns no run that passes today into a failing one. It adds one warning line to a run whose tool emits an invalid record, and it costs about two microseconds of evaluation for a small record and about a millisecond for a 30 KB one (Table 4).

## Context and evidence

The writers check some records today and not others, and the core is partly built. This section states what exists, so each option rests on a file and not on an intention.

| Fact | Evidence |
| --- | --- |
| Spec §5.3 requires a writer not to publish a record that redaction made invalid under its declared schema, and to withhold it in place: no `seq`, a structured error naming pointers and no value, status 4 | [`spec/parley-vous-v0.3.md`](../../spec/parley-vous-v0.3.md), "Redaction and the declared schema" |
| The same rule exempts a record whose pair the writer holds no schema document for, and does not exempt one whose document the writer holds and cannot evaluate: that is withheld too | The same paragraph |
| The core implements exactly that: a tool's record the scrub changed is checked, both copies, against the document the caller supplies; a conflict is `redaction.schema_conflict`, "cannot evaluate" is `redaction.schema_unchecked`, both withheld with status 4; a record the scrub did not change, a pair with no document and a writer-built record are written as before | [`crates/parley-vous-core/src/write/withhold.rs`](../../crates/parley-vous-core/src/write/withhold.rs), merged as flyingrobots/parley-vous#278 (PR #298) |
| The schema evaluator is the reader's, behind a subset check decided before any value is walked: a schema using a construct outside the subset is `Undecided`, never a pass; there is no regular expression, so a `pattern` is always `Undecided` | [`crates/parley-vous-core/src/schema/declared.rs`](../../crates/parley-vous-core/src/schema/declared.rs) |
| The TypeScript and Python writers have the same scope, pinned by their tests: a record already invalid before redaction, and a type with no document, are written as before | Test-plan rows PE-29i and PY-23g ([writer](../topics/parley-emit/test-plan.md), [Python writer](../topics/parley-emit-py/test-plan.md)) |
| The core already validates a writer's own lines, in one place: discovery holds each `command`, `schema` and `warning` line it builds to the shipped schema for its own pair before returning it, and a violation is a `startup.declaration_invalid` refusal naming fields | `check_own_schema` in [`crates/parley-vous-core/src/write/discovery.rs`](../../crates/parley-vous-core/src/write/discovery.rs), flyingrobots/parley-vous#286 (PR #297) |
| Every line, whoever builds it, is held to spec §1.5 (integer bounds, repeated names, forbidden `null`, shapes of the repository's messages) by `check_line`; a tool's own pair gets only the §1.5 rules, since the check has no document for it | [`crates/parley-vous-core/src/write/check.rs`](../../crates/parley-vous-core/src/write/check.rs) |
| Separate, open and not adopted here: refusing a described command's tool-owned pair that has no document anywhere, at discovery (PR #321). This decision does not depend on it and does not adopt it | flyingrobots/parley-vous#305, PR #321 |
| The core reader validates a recognised protocol pair against its exact schema and leaves an ordinary tool-owned pair **Unvalidated**: it checks only that `t` and `seq` are in bounds. So the reader does not, in general, catch a tool record that breaks the schema the tool declared | [core reader validation](../topics/parley-read/core-validate.md) |
| Spec §4.4 asks that schemas be validated against real output "in the program's own tests, line by line"; it asks nothing of the writer at run time beyond §5.3 | [`spec/parley-vous-v0.3.md`](../../spec/parley-vous-v0.3.md), §4.4 |
| The bridge contract (ADR 0001, flyingrobots/parley-vous#307, PR #319) keeps schema lookup the core's: a package hands the core a record, and the core decides, so whichever option is chosen is implemented once, in the core, and not per language | ADR 0001, the bridge's calling rules and who defines a payload |

_Table 2. What exists today. The first rule is the spec's; the merged code implements it for records redaction changed; nothing validates a tool's other records at run time, and the reader does not validate them either._

Spec §1.2a says what validation establishes: that "the line has the declared shape", and nothing about what it describes. That is the reason to validate at all, and the limit on what validation can promise.

## What is decided already, and what is open

The issue's question joins two things. Table 3 pulls them apart, so that nothing already settled is put to the owner again.

| Part of the question | Answered by | Answer | Still open? |
| --- | --- | --- | --- |
| Refuse a redacted record the writer holds a document for and cannot evaluate | Spec §5.3 and `withhold.rs` | Yes: withheld as `redaction.schema_unchecked`, status 4 | No |
| Refuse a record redaction made invalid | Spec §5.3 and `withhold.rs` | Yes: `redaction.schema_conflict`, status 4 | No |
| Refuse a redacted record whose type has no document | Spec §5.3: exempt. `Check::NONE`: exempt | No | Yes: option C would reverse it |
| Warn about a record that is invalid, when redaction did not change it or did not cause the violation | Nothing | Not warned, per case. `line_checked` does not call `judge` for a record that is not a tool's, has no declared document, or had nothing replaced: there is no declared-schema check, and `check_line` still runs on the rendered line for the §1.5 rules. Otherwise `judge` takes each output copy in turn: when the tool named receipt-only members, first the stream copy (those members removed), then the receipt copy (all members); with none, the one copy. For each copy the scrubbed record is evaluated first. Valid: that copy passes. Cannot be decided: the record is withheld as `redaction.schema_unchecked`. Invalid: the same copy's original is evaluated only now, to tell which failures were already there, and a failure the original lacks is withheld as `redaction.schema_conflict`; a copy whose failures all existed before redaction passes the schema check with no warning, and a record whose every copy passes lets the record continue to rendering and the §1.5 line check, which can still refuse it (an unrepresentable number, for one) | Yes |
| What to do when such a record is invalid | Nothing | Not defined | Yes |
| What to do when such a record's document cannot be evaluated | Nothing | Not defined | Yes |
| Whether validating costs too much | Nothing measured until this record | Table 4 | Yes, as a judgement |

_Table 3. The question, split. The first two rows are not options: they are the spec's and the merged code's, and this record leaves them alone._

## The options

The issue offers four options, A to D. Table 4's measurements bear on B; the options follow it, with a fifth, E, that the evidence suggests.

| Record | Size | Evaluation (median) | Rate |
| --- | --- | --- | --- |
| A small `result` with a bounded integer | 135 bytes | about 2.0 µs | about 69 MB/s |
| 100 rows, each with a string and an integer | 3.3 KB | about 0.10 ms | about 33 MB/s |
| 1,000 rows | 35 KB | about 1.0 ms | about 34 MB/s |
| 10,000 rows | 368 KB | about 10.5 ms | about 35 MB/s |

_Table 4. What evaluating a record costs, measured once for this record: `evaluate_declared` (the subset check and the evaluation) over a record built in memory, in an optimised build on an Apple M5, median of seven timings, on a machine that was also running other work (load average about 3). The figures are one-off, not a benchmark in the repository, and show only an order of magnitude and that the cost is linear in the record's size._

The cost is small beside the work a writer already does for each line (scrubbing every string and rendering the JSON), and a record of 64 KiB (65,536 bytes) costs about 2 ms to check. That size is only a reference point for the timing: a record may be stored in a sidecar only when it is larger than 65,536 bytes, and storing is optional (§5).

| Option | What it does | For | Against |
| --- | --- | --- | --- |
| A: leave it | Check only what redaction changed | No change; no cost; the spec asks nothing more | A tool's invalid unredacted record is published, unseen at the writer, as before. Spec §4's promise rests on each tool's own tests |
| B: validate every record that has a document, and refuse an invalid one | Withhold every invalid record, status 4 | Every published record has the declared shape | It turns a tool that emits a slightly invalid record, which passes today, into a failing run, and loses the answer. §5.3 withholds because privacy and the contract both hold and cannot both be met; here nothing private is at stake, so the loss buys nothing. A consumer sees a breaking change in the writers (Table 2: the TypeScript and Python writers' scope is pinned by PE-29i and PY-23g). It is the stronger guarantee about what is published, and the owner declined it |
| C: B, and refuse a redacted record the writer cannot check | Also withhold when the type has no document | No redacted record is ever unchecked | It reverses a spec exemption, and fails every tool that declares a type without a schema and redacts a value in it (`packages/parley-emit-py/tests/fixtures/secret_tool.py` is one, as the issue says). The gap is in the declaration, not in the record, and refusing per record loses answers |
| D: A, plus a warning when a redacted record could not be checked | Nothing fails; the gap is in the receipt | Visible, reversible | Covers only the redacted, no-document case, and leaves the invalid unredacted record unseen |
| E: validate every record that has a document, and warn | Check each record before writing; an invalid one, or one whose document cannot be evaluated, is written as before with one `warning` line naming the pairs and pointers (never a value) | Spec §4's promise becomes visible at the writer for every record; nothing that passes today fails; cost as Table 4; one implementation in the core | One more line in the receipt for a tool whose records are invalid; a warning is not a refusal, so an invalid record is still published |

_Table 5. The options. A to D are the issue's; E is added because Table 4 shows the cost is small and the `redaction.*` rules show what a refusal costs. For the redacted records the merged rule already decides, every option keeps it._

Option E, in more detail, as accepted:

- It applies to a tool's record whose type has a document, whether or not redaction changed it. A changed record still goes through the merged rule first: a conflict redaction caused, or "cannot evaluate" there, is a refusal, not a warning. A changed record that fails only in ways it already failed before redaction is not withheld by that rule, is written, and is reported by the warning like an unchanged one.
- A failing record the merged rule lets through goes through the writer's existing path (the §1.5 checks, the sinks) and is written exactly as before, and a `warning` line reports that it does not validate, naming the schema by `id` and `version` and each affected field by JSON Pointer.
- The warning reuses the writer's existing secret-safe diagnostic handling, including the scrubbing of the decoded token of every JSON Pointer, so a field named by a secret is not named. It carries no value, no raw validator message and no fragment of the schema (the limits §5.3 puts on the refusal's error: a validator's message can quote the value).
- An unchanged record whose document the writer cannot evaluate (a `pattern`, an unsupported keyword) is not a failure of the record: one `unchecked` warning per exact `(id, version)` pair per run says the pair is not checked, so the line is not repeated for every record.
- A type with no document is not checked, as now: the §5.3 exemption stays. The decision says nothing about when a tool declares a type with no document.

## The decision

The owner accepted option E on 2026-12-04, with the recommended answer to each question in [The owner's answers](#the-owners-answers). Its behaviour is these seven statements, and an implementation that differs from one is not this decision.

1. **Diagnostic only, for any record the writer publishes.** Validating a tool record whose type has a document is diagnostic. A record the merged redaction rule lets through goes through the existing writer path, and a warning reports that it does not validate. That covers a record redaction did not change, and also one redaction changed whose violation already existed before redaction: the merged rule does not withhold it, since redaction did not cause the failure, so it continues to rendering and the §1.5 line check, and when it is written it gets the same warning. The run's status does not change solely because of that warning.
2. **Unchecked, once.** A document the writer cannot evaluate gives one `unchecked` warning per exact `(id, version)` pair per run.
3. **What stays.** The no-document exemption and the merged redaction withholding (`redaction.schema_conflict`, `redaction.schema_unchecked`, status 4) stay exactly as they are.
4. **No recursion.** The warnings the writer generates never trigger tool-record validation warnings themselves.
5. **Sink failures.** Ordinary sink-failure behaviour is retained: a warning that cannot be written is handled as any other line that cannot be written.
6. **Names.** The warnings' codes and fields follow the existing diagnostic conventions.
7. **The spec.** The specification gains one **SHOULD** under `Unreleased`: a program that holds a schema document for a record's pair **SHOULD** report a record that does not validate against it, without the value, a validator's message or any part of the schema. The implementation task makes that edit; this record states it.

_Listing 1. What is decided. Statements 1 to 6 are the owner's behaviour statement; statement 7 is its spec consequence._

The reporting **SHOULD** does not relax anything. An invalid record is still a violation of the producer's contract: a line validates against the schema it declares, and a program that publishes one has broken that, whether or not the warning is there. Option B would have prevented the publication; E reports it, and the owner chose compatibility and the producer's own output over the stronger guarantee.

## Consequences of the decision

Option E, with the merged rule kept, costs two pieces of work and removes no behaviour.

| Work | Where | Depends on |
| --- | --- | --- |
| Check every tool record of a type that has a document, as `LineWriter::line_checked` checks a changed one, and write a warning line when it fails | The core's writer, beside `withhold.rs`, so each package gets it through the bridge | flyingrobots/parley-vous#279 (the sinks), which writes the lines |
| A `warning` code for an invalid record, and one for a document that cannot be evaluated, each carrying pointers and never values, named by the existing conventions | The core and the spec's list of diagnostics | The existing diagnostic conventions |

_Table 6. The work the decision creates. None of it changes a message that exists today._

The TypeScript and Python writers keep their current scope until they run on the core (flyingrobots/parley-vous#243, flyingrobots/parley-vous#218): the decision is implemented once, in the core, and a package gets it by delegating. Until then a warning is a behaviour of the core's writer only. The spec edit and the implementation are the task that follows this record.

## The owner's answers

The owner accepted the recommended answer to each question on 2026-12-04.

| Question | Answer | If the answer had differed |
| --- | --- | --- |
| Is an invalid, unredacted tool record a refusal or a warning? | A warning: nothing private is at stake, so the loss of the answer that §5.3 accepts for a redacted record buys nothing here | Refusal (option B) fails tools that pass today and is a breaking change for consumers; it would need the spec's wording and a release note |
| Should a redacted record whose type has no document be refused? | No: the spec exempts it | Option C reverses the exemption in §5.3 and needs a spec change |
| Is "cannot evaluate" on an unchanged record a warning once per pair? | Yes, once per exact `(id, version)` pair per run: it describes the document, not the record | Withholding it would stop every record of a tool whose schema uses a `pattern` |
| Is the cost acceptable? | Yes: about 2 µs for a small record, about 2 ms at 64 KiB | A measured benchmark in the repository, and an opt-out for a hot path |
| Should the spec say so? | One `SHOULD` under `Unreleased`, made by the implementation task | Nothing in the spec, and the behaviour is the core's alone |

_Table 7. The questions the recommendation left to the owner, with the answer accepted and what would have changed otherwise._

## Appendix: sources

| Source | What it supports |
| --- | --- |
| [`spec/parley-vous-v0.3.md`](../../spec/parley-vous-v0.3.md) §1.2a, §4.4, §5.3 | What validation establishes; the test requirement; the redaction rule and its exemption |
| [`crates/parley-vous-core/src/write/withhold.rs`](../../crates/parley-vous-core/src/write/withhold.rs) | The merged rule for redacted records |
| [`crates/parley-vous-core/src/schema/declared.rs`](../../crates/parley-vous-core/src/schema/declared.rs) | The subset check and the evaluator the writer uses |
| [`crates/parley-vous-core/src/write/discovery.rs`](../../crates/parley-vous-core/src/write/discovery.rs) | Discovery's own-schema check |
| [`crates/parley-vous-core/src/write/check.rs`](../../crates/parley-vous-core/src/write/check.rs) | The §1.5 check every line gets |
| [writer test plan](../topics/parley-emit/test-plan.md), [Python writer test plan](../topics/parley-emit-py/test-plan.md) | PE-29i and PY-23g, the scope the packages pin |
| flyingrobots/parley-vous#131, #278 (PR #298), #286 (PR #297), #307 (PR #319) | The history this record rests on; #305 (PR #321) is a separate, undecided matter named in Table 2 |
| A one-off timing, 2026-12-04 | Table 4 |
