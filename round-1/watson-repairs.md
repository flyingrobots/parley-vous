# Watson recall — bs-pr678-r1

plain: true  
Phase: recall. This paper proposes repairs and probe dispositions. It does not issue READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED.

The live TypeScript reader still expands every deep custom path for a caller-supplied validator before the depth refusal. Issue 462 asks that inspection allocation be bounded before that refusal, so the first repairs are the code bound and a witness that observes the callback input. The changelog and RD-128b currently describe a bound the live custom scan does not keep. The living TypeScript reader page still tells a consumer that a beyond-limit line is never `line.quarantined`, while executed reads of a deep repeated name returned that code.

Date: 2026-12-19T03:58:00-08:00. Sealed worktree `$TMPDIR/…` HEAD was `c11c50fa7410cdcd807ee6572d44bf907262fedd` before investigation and again before this paper was written. `git status --porcelain` was empty. Base: `8cb135f478d43d732103760c77714a400ac5fa15`. Frozen first deposition `$TMPDIR/…` SHA-256 `9514e97603096a6ccd9df3bc2b8f331aecaaccaad15325ba7fb36ba874d05be8` was left unchanged. `$TMPDIR/…` matched that digest.

## Prior exposure and what this recall read

I wrote the first deposition. I have now read Holmes, Moriarty, and the provisional note. I cannot claim to be a fresh first reader.

Read for recall:

- Packet `$TMPDIR/…`
- Frozen `$TMPDIR/…`, `HOLMES.md` (SHA-256 `50ed9f8427fc9ac3bb36f8dfe93d9b583f884ea91441d63f93109df8913ad506`), `MORIARTY.md` (SHA-256 `333f9b5ffc62ec637b3151d86304ab63f337cac524366185d92cf4b6c20f1645`)
- Provisional `$TMPDIR/…` (SHA-256 `03d8c25685f81d7ffe04732f335b308f66b959598caa572b726daa167e3bdea0`)
- Probe artifacts under `$TMPDIR/…`, `$TMPDIR/…`, and `$TMPDIR/…`
- Sealed sources and living pages named below, at `c11c50fa7410cdcd807ee6572d44bf907262fedd`
- Issue 462 body and pull request 678 body under `$TMPDIR/…`

This recall ran no new product probes. Measurements below are REPORTED from those artifacts, or SOURCE from the sealed tree. Scratch under `$TMPDIR/…` was not needed. The subject worktree was not edited. Nothing was committed, pushed, merged, or posted.

Local IDs stay W-R-n and W-P-n. Provisional mapping: F-1 = H-F-1 and M-F-1; F-2 = H-F-2 and M-F-2; F-3 = W-F-1; F-4 = W-F-2; F-5 = W-F-3.

## Audiences and whether they have nothing to do

| Audience | Nothing to do on this head? | Why |
| --- | --- | --- |
| Repository maintainers deciding whether pull request 678 may merge | No | The live custom inspection bound issue 462 asks for is not in place. The changelog sentence that the custom walk copies a path only within the limit is false for the callback input. RD-128b can pass while that input still holds 2,001 paths and 2,005,001 segments at 2,000 wraps. |
| Reader-library consumers who rely on strict inspection, depth refusal, quarantine, and resource bounds | No for `validate` reads of deep fraction nests, and no for classifying a deep repeated name from the living TypeScript page | A validate read of a 2,000-level fraction nest took about 10 to 16 seconds and about 1.6 to 2.1 GB RSS; a 4,000-level validate read took about 202 seconds and about 6.90 GB RSS; a 5,000-level validate read took 361 seconds. Default reads of the same lines stayed under 100 ms. A deep repeated name returned `line.quarantined`. The living page still says a beyond-limit line is never `line.quarantined`. |
| Reader-library consumers of default `readReceiptFile` on the exercised fixtures | Yes for those fixtures | At-limit valid lines remained one record. Past-limit otherwise valid lines were held back. A deep repeated name and a deep `status` of `1.0` were quarantined. TypeScript `inspect` is not a public `parley-vous/read` export, so there is no inspect API to migrate. |
| Package consumers who load the pinned Wasm core | Yes for identity of this head's pin, after they load the bytes the pin names | The pin, the Linux CI artifact from run 50480282634, and the worktree bundled module all hashed to `80074c7a41795b4afdd03a18c418b43475e3ee64a2e5679c1679e2af7f7504d5`. The loader refuses a byte mismatch. Existing packing pages already say the pin is the Linux CI module. A later core repair will move the module bytes again. |

_Table 1. Each named audience and whether this head leaves them with nothing to change. Default-read reassurance does not cover a caller-supplied validator._

## Finding basis used for repairs

F-1 is CONFIRMED, HIGH, REQUIRED_REPAIR. `scan_for` calls `ins.deep.hits()`, rebuilds every deep custom path, and passes those paths to `integer_places` before `is_beyond_limit` (`repo:crates/parley-vous-core/src/read/file.rs#L543-L560@c11c50fa7410cdcd807ee6572d44bf907262fedd`). Front-office `validated-places.stdout` SHA-256 `288b48a701b85989d65740db526d73f375b3eabf79daf7fdad46aa79ca301545` records 2,001 places, 2,005,001 segments, max path 2,001, 14,520 ms, then `line.beyond_reader_limit`. Moriarty native counts on head and base match at 2,000 wraps. Holmes isolate: a validator that only counted places still received 2,001 places and cost 1,603 ms / +447 MB RSS; the shipped validator cost 15,475 ms / +1.65 GB. Spec §1.5 says a reader MUST NOT crash on any line, however deeply nested. Issue 462 asks to bound inspection allocation before depth limits. Acceptance also requires a witness that observes the reported behavior.

F-2 is CONFIRMED, MODERATE, REQUIRED_REPAIR. The Unreleased changelog says the custom walk “now copies a path only within the limit” (`repo:packages/parley-vous/CHANGELOG.md#L86@c11c50fa7410cdcd807ee6572d44bf907262fedd`). RD-128b bounds retained hit path entries and tree segments, not `integer_places` inputs (`repo:docs/topics/parley-read/test-plan.md#L272@c11c50fa7410cdcd807ee6572d44bf907262fedd`). Issue 462 requires verified behavior changes to be recorded, and a witness that distinguishes the expected outcome. Repository acceptance: living documentation describes behavior that exists; the changelog records verified behavior changes.

F-3 is CONFIRMED, MODERATE, REQUIRED_REPAIR. `docs/topics/parley-read/README.md` L238 says a line beyond the limit is never `line.quarantined`. `core-lines.md` Table 2 still says the TypeScript reader holds a deep invalid line back as `line.beyond_reader_limit`. Executed `readReceiptFile` of the RD-128a deep-repeat fixture returned `line.quarantined` (Holmes `reader-behavior-probe.stderr` SHA-256 `abdfde3190cc3ade2551ff0295525dea99aea4c9ff4fae0f589e62835d948bc4`; Moriarty `reader-outcomes.stdout.json` SHA-256 `6e637aa41428064c96ed2fe3699172905de93442614779b62e0bc4f125028219`). Spec §1.5 judges invalid text as invalid for every reader; depth is a reader limit, not a rule that makes invalid text hold-back. Repository acceptance: living documentation describes behavior that exists. The first deposition left execution open; later probes closed that check.

F-4 is CONFIRMED, LOW, FOLLOW_UP. Cargo run 50480282634 ran the four RD-128b tests and they passed (`front/probes/out/cargo-job.log` SHA-256 `02135afe936be87c3812b86c3a02ca8f039eb736942f3026d9c5f5e73b5c9755`). `bun test` still does not run them. The remaining custom expansion is F-1 and F-2, not a missing cargo run. The pull-request Evidence list still names only the TypeScript tests and the `bun test` count.

F-5 is CONFIRMED, LOW, FOLLOW_UP. The pin changed. The #462 changelog entry does not mention it. Packing pages already state the Linux CI pin rule. The loader refuses a mismatch.

## Proposed repairs

Ordered by impact and decision necessity, then yield per effort. Every validation is PROPOSED. None of these edits has been applied.

### W-R-1 — Bound live custom inspection before the depth refusal

| Field | Record |
| --- | --- |
| Finding IDs | F-1 (H-F-1, M-F-1) |
| Type | CODE |
| Disposition | REQUIRED_REPAIR |
| Scope | THIS_CHANGE |
| Audience | Reader-library consumers who pass `validate` to `readReceiptFile`, `loadReceipts`, `queryReceipts`, or `openRecords`; maintainers judging issue 462 |
| Effort | 4 to 12 hours, assuming the existing `integer_places` callback stays, a custom integer fraction nested past 127 must still quarantine, and a core edit requires a new Linux CI Wasm build and pin |

Concrete edit: in `scan_for`, stop calling `ins.deep.hits()` and stop appending every reconstructed deep path to the candidate list handed to `validator.integer_places` (`file.rs` L543-L560). Keep the in-limit `ins.hits` candidates, whose paths `number_value` already copies only while `path.len() <= READER_DEPTH_LIMIT`. Decide custom integer places for deeper spellings without collecting every full path: walk `DeepPaths` with one reusable stack, or let the validator decide integer places from the line text and the caller schema. Do not drop deep custom checks: spec §1.5 judges invalid text before this reader's depth limit, and RD-128b requires a custom integer fraction nested past the limit to be `line.quarantined`. In `packages/parley-vous/src/read/validate.ts`, `integerPlaces` currently copies the parsed record along each place (`withFraction`); after the candidate list is bounded, that per-place copy must not be reintroduced by sending the same 2,001 deep paths another way. Restage the package pin from the Linux CI Wasm artifact of the repaired head. A macOS rebuild is not the pin.

Rationale: the prefix tree already keeps deep spellings without storing every full hit path. `DeepPaths::hits` then clones every reconstructed path, and the bridge serializes those paths into `integer_places_v1`. That is the allocation the live validate read still performs before hold-back. Dropping deep candidates without another way to see a deep custom integer fraction would trade F-1 for a spec §1.5 miss.

Dependencies: none before the code edit. Pin restage depends on a Linux CI build of the repaired core. W-R-2 must land with this change or immediately after it. W-R-3 and W-R-4 must describe the repaired behavior, not the current callback counts.

Acceptance check: on the repaired head, a live `readReceiptFile` of the 2,000-wrap shipped-schema fraction nest with `validate: validator()` does not present 2,001 places and 2,005,001 segments to `integerPlaces`. The same line without `validate` remains `line.beyond_reader_limit` and finishes in the same order of time as the current default reads of that fixture. A valid line at 127 levels remains one record, with and without `validate`. A caller schema that names a nested integer past 127, written as a fraction, still returns `line.quarantined`. A custom integer fraction 8 levels past the limit still quarantines. The pin SHA-256 equals the Linux CI artifact of that repaired head.

Validation: PROPOSED. No repair patch was applied or executed in this recall. Current measurements are of the sealed head, not of a repaired tree.

Limits: this proposal does not prescribe the only legal implementation. It requires the live callback input and the live validate allocation to be bounded on the named fixture, and it requires the quarantine outcomes above to hold. Finite depths do not establish a universal growth law. Query and open recorded-read paths were not timed in this case; they share the core scan and must be included in the later check if they take a validator. Base-head validate timing was not executed; native callback counts on base matched head, which supports origin PRE_EXISTING for the callback inputs, and does not retire the issue 462 bound.

### W-R-2 — Add a witness of the live custom callback input

| Field | Record |
| --- | --- |
| Finding IDs | F-1, F-2 (H-F-1, H-F-2, M-F-1, M-F-2) |
| Type | TEST |
| Disposition | REQUIRED_REPAIR |
| Scope | THIS_CHANGE |
| Audience | Maintainers who accept RD-128b or issue 462 from a passing fixture; consumers who rely on a bounded validate read |
| Effort | 2 to 4 hours, assuming a wrapped `integerPlaces` or a core counter of candidate paths and segments, and a fixture of the same 2,000-wrap fraction nest already used by RD-128b |

Concrete edit: add a maintained test that reads a 2,000-level fraction nest through the live reader with a caller validator and asserts the paths handed to `integer_places`, or an equivalent allocation oracle of that handoff, stay within a stated bound that the current head fails. Keep the existing RD-128b assertions on `hits` and tree segments; they remain useful and they do not observe this handoff. Add or keep a live TypeScript read in which a caller schema names a nested integer past 127 and the line is `line.quarantined`. Record the new test name in RD-128b or a successor row.

Rationale: issue 462 says a check that does not observe the reported behavior is insufficient. The current core fixture `custom_inspection_keeps_a_bounded_set_of_paths_once_a_line_nests_past_the_reader_limit` passed on this head and in cargo run 50480282634 while `scan_for` still rebuilt 1,994,872 path entries from the prefix tree (front-office `deep-hits-rebuild.stderr` SHA-256 `421b8e46cf2112520948d8e57b5b681dfa1e7ec422b98d0882c78261142dece7`: `hits=127 hit_entries=8128 deep_hits=1874 rebuilt_entries=1994872`). A passing RD-128b run is therefore not the witness of the live custom bound.

Dependencies: the oracle must fail on the current sealed head and pass only after W-R-1. Do not graduate a timing threshold until a specialized performance check has repetitions and variance; the maintained regression can assert path counts and segments, which already distinguish the current head.

Acceptance check: the new test fails on `c11c50fa7410cdcd807ee6572d44bf907262fedd` with the measured 2,001 places / 2,005,001 segments, or with rebuilt path entries of that order. After W-R-1 it passes. Ordinary at-limit records still pass. Deep custom integer quarantine still passes. The test oracle follows from issue 462 and the changelog claim about copied paths, not from a private field name.

Validation: PROPOSED. The investigative probes that counted callback inputs are not a maintained test. A proposed destination is not a validated test. Mutation calibration was not run.

Limits: retained-path counts are a proxy for allocation. They already distinguish this head. Peak RSS and wall time remain specialized measurements, not this unit oracle. The test must use the live reader, not only TypeScript `inspect`.

### W-R-3 — Rewrite the #462 changelog sentence so it matches the measured custom walk

| Field | Record |
| --- | --- |
| Finding IDs | F-2 (H-F-2, M-F-2) |
| Type | CHANGELOG |
| Disposition | REQUIRED_REPAIR |
| Scope | THIS_CHANGE |
| Audience | Package consumers and maintainers who read `packages/parley-vous/CHANGELOG.md` under Unreleased / Fixed |
| Effort | under 1 hour after W-R-1 and W-R-2, because the replacement sentence must quote a measured callback input |

Concrete edit: replace the clause “When a caller supplies a validator, that walk kept every non-integer spelling and copied the path to it, with the same square growth. It now copies a path only within the limit.” After W-R-1, state what the live custom scan copies, what it keeps in the prefix tree, and what `integer_places` actually receives, using counts from the W-R-2 witness. Do not write that the custom walk is bounded until that witness exists. Keep the true sentences: the live reader walks the line in the core; a line at the limit is still one record; a repeated name nested past the limit is still quarantined; a custom integer fraction nested past the limit is still quarantined.

Reader and wrong action: a package consumer or maintainer reads the Unreleased #462 entry, treats the custom walk as copying a path only within the 127-level limit, and accepts or ships a validate read whose callback still receives every deep non-integer path. Violated contracts: issue 462 “Docs and changelog: Record verified behavior changes as the repository requires”; repository acceptance that the changelog records verified behavior changes. The current sentence is contradicted by Moriarty `integer-places-count.stdout.json` SHA-256 `faebb98857b446783141a93d285695a78559fd81d2264ae09c5f1cb854279061` and by head native counts SHA-256 `7a5b1573b2ae156771eefcadd9210a1ba06586972117c5b20fc6cff3dce93083`.

Dependencies: W-R-1 and W-R-2. If the changelog were rewritten first to admit the remaining expansion, issue 462 would still be unmet, and a second changelog edit would be required after the code bound.

Acceptance check: every resource claim in the #462 entry is true of a measured live read on the repaired head. The entry does not say the custom walk copies a path only within the limit while `integerPlaces` still receives max path 2,001 on the 2,000-wrap fixture.

Validation: PROPOSED. Replacement text cannot be validated until the repaired measurement exists.

Limits: this is the package changelog, not the living reader page. F-3 is a separate living-page repair.

### W-R-4 — Make RD-128b name the live custom-read observation

| Field | Record |
| --- | --- |
| Finding IDs | F-2 (H-F-2, M-F-2) |
| Type | DOC |
| Disposition | REQUIRED_REPAIR |
| Scope | THIS_CHANGE |
| Audience | Maintainers who take `docs/topics/parley-read/test-plan.md` as the contract ledger |
| Effort | under 1 hour after W-R-2 names the new test |

Concrete edit: change the RD-128b expected result so it no longer stops at “retains at most `127 * 127` hit path entries, and keeps at most `2,000 * 4` deep path segments.” Add the live custom-read oracle from W-R-2: the paths or segments handed to `integer_places` on the 2,000-level custom fraction nest, and the quarantine of a custom integer fraction past the limit. Update Table 4 in `docs/topics/parley-read/core-lines.md` to name the new test.

Reader and wrong action: a maintainer reads RD-128b, runs the four named core tests, sees them pass, and records issue 462 as witnessed for the custom walk. Those tests passed on this head while the live callback still received 2,005,001 segments. Violated contracts: issue 462 Risks, “Require a witness that distinguishes the expected outcome”; issue 462 acceptance that a bounded defensive fixture verifies the intended resource limit is applied early.

Dependencies: W-R-2 for the test name and the measured bound. W-R-1 for the behavior the row will claim.

Acceptance check: a reader of RD-128b can tell which test observes `integer_places` inputs or live validate allocation. The row does not treat hit-path retention as the live custom bound.

Validation: PROPOSED.

Limits: RD-128a already covers TypeScript `inspect` and the deep-repeat quarantine on `readReceiptFile`. This repair is the core/custom row.

### W-R-5 — Correct the living TypeScript depth paragraph and core-lines Table 2

| Field | Record |
| --- | --- |
| Finding IDs | F-3 (W-F-1) |
| Type | DOC |
| Disposition | REQUIRED_REPAIR |
| Scope | THIS_CHANGE |
| Audience | Reader-library consumers who classify defects from `docs/topics/parley-read/README.md`; maintainers who use `docs/topics/parley-read/core-lines.md` Table 2 as the TypeScript/core difference list |
| Effort | 1 to 2 hours |

Concrete edit: in README L238, keep the true limit: this reader reads at most 127 levels, and a line that is otherwise valid and nests past that limit is `line.beyond_reader_limit`, not invalid. Remove the claim that a beyond-limit line is never `line.quarantined`. State the order spec §1.5 and core Table 1 already use: invalid text, including a repeated name or an integer field written as a fraction, is quarantined even when the line also nests past 127. In `core-lines.md` Table 2, replace the row that says the TypeScript reader holds a deep invalid line back as `line.beyond_reader_limit`. The packaged TypeScript reader loads the Wasm core; executed deep-repeat reads returned `line.quarantined`. If a remaining TypeScript-only difference exists, name that path. Do not leave Table 2 saying the live package reader holds such a line back.

Reader and wrong action: a reader-library consumer classifies a deep repeated-name line from the living TypeScript page, treats it as this reader's limit (`line.beyond_reader_limit`), and records the wrong defect code. Held back means unreadable by this reader; quarantined means invalid text. Violated contracts: repository acceptance that living documentation describes behavior that exists; spec §1.5, a line is invalid only for the stated text rules, and limits of a reader are not rules of the line. RD-128a and `strict-bound.test.ts` already expect `line.quarantined` for the deep-repeat fixture, and the executed reads matched that expectation.

Dependencies: none on W-R-1. The executed outcome already exists on this head. This repair can proceed in parallel with the custom-bound work.

Acceptance check: README L238 and Table 2 agree with one `readReceiptFile` of the RD-128a deep-repeat fixture (`line.quarantined`) and with one otherwise valid 128-level line (`line.beyond_reader_limit`). Neither page says a beyond-limit invalid line is never quarantined.

Validation: PROPOSED. The executed reads are evidence of current behavior. The replacement sentences have not been written or re-read by a consumer.

Limits: RD-128 still correctly says an otherwise valid deeper line is held back and is not `line.quarantined`. This repair does not change that row. `inspect` dropping a deep duplicate pointer is a different helper; the live reader does not call `inspect`.

### W-R-6 — Name the live custom witness in the pull-request Evidence list

| Field | Record |
| --- | --- |
| Finding IDs | F-1, F-2 |
| Type | PR_BODY |
| Disposition | REQUIRED_REPAIR |
| Scope | THIS_CHANGE |
| Audience | Repository maintainers deciding whether pull request 678 may merge, using `$TMPDIR/…` |
| Effort | under 1 hour after W-R-2 |

Concrete edit: after W-R-2 exists and passes, add that test to the Evidence list, with the callback-path or segment count it observed. Until then, do not present the five TypeScript inspect and default-read tests as the witness of the live custom bound. Keep the true pin sentence.

Reader and wrong action: a maintainer reads the current Evidence list, sees the inspect-bound tests and `bun test` 2136 pass, and treats issue 462 as independently verified for every supported live read, including `validate`. Those named tests do not observe `integer_places` inputs. Violated contracts: issue 462 acceptance that the change is independently verifiable; issue 462 Risks requiring a witness that distinguishes the expected outcome.

Dependencies: W-R-2. This is not a substitute for W-R-1.

Acceptance check: the Evidence list names the live custom witness and does not imply that RD-128a’s TypeScript tests observed validate-path allocation.

Validation: PROPOSED. This recall does not edit the pull request.

Limits: CI counts on the sealed head are a separate claim. Holmes independently repeated `bun test` as 2136 pass / 11 skip / 0 fail. That count does not witness F-1.

### W-R-7 — Name the cargo RD-128b witnesses in the pull-request Evidence list

| Field | Record |
| --- | --- |
| Finding IDs | F-4 (W-F-2) |
| Type | PR_BODY |
| Disposition | FOLLOW_UP |
| Scope | FOLLOW_UP |
| Audience | Maintainers who treat the pull-request Evidence list as the whole verification record |
| Effort | under 1 hour |

Concrete edit: add the four RD-128b core tests and the cargo job of run 50480282634 to the Evidence list. State that `bun test` does not run the Rust workspace.

Reader and wrong action: a maintainer who treats the checks-job `bun test` evidence as the whole witness for #462 concludes the core custom-inspection fixture was observed by that `bun test` run. `AGENTS.md` already says `bun test` does not run the Rust workspace. After the cargo logs were read, those four tests did pass. The remaining false witness is F-2, not a missing cargo execution.

Dependencies: none. Can be batched with W-R-6.

Acceptance check: the Evidence list names the cargo tests that RD-128b cites, and does not claim `bun test` ran them.

Validation: PROPOSED.

Limits: FOLLOW_UP because the cargo job on this head already ran the witnesses. Severity precedence still keeps an open HIGH finding from READY; that finding is F-1, not F-4. This paper does not issue the decision.

### W-R-8 — Mention the pin restage in the #462 changelog entry

| Field | Record |
| --- | --- |
| Finding IDs | F-5 (W-F-3) |
| Type | CHANGELOG |
| Disposition | FOLLOW_UP |
| Scope | FOLLOW_UP |
| Audience | Operators who pack or load the TypeScript package from this checkout |
| Effort | under 1 hour |

Concrete edit: add one sentence to the #462 Unreleased entry: `packages/parley-vous/core/identity.json` now pins SHA-256 `80074c7a41795b4afdd03a18c418b43475e3ee64a2e5679c1679e2af7f7504d5`, the Linux CI module from cargo run 50480282634; restage that artifact; a local macOS build can differ. If W-R-1 lands, name the repaired head's digest instead.

Reader and wrong action: an operator who updates this checkout, reads only the #462 changelog entry, and reuses a previously staged module whose digest is the old pin `8451bc5b0fcd281d66dc569f01786f4398664193aad4261ec8f6f9492a6c85aa` can attempt to pack or load mismatched bytes. Existing packing pages already state the Linux CI rule, and the loader refuses a mismatch as `bridge.core_digest_mismatch`. That loud refusal is why this stays FOLLOW_UP. No violated silent-pack contract was established.

Dependencies: if W-R-1 changes core bytes, this sentence must use the new digest, not the sealed-head digest.

Acceptance check: an operator who reads the #462 entry can tell that the pin moved and which artifact to stage. Packing pages remain the living instruction.

Validation: PROPOSED.

Limits: identity of the sealed-head pin is already supported. This repair is guidance placement, not a pin correction.

## Probe dispositions

Every material probe from Holmes, Moriarty, and the front office is assigned below. Faulty probes are archived with their corrections. A proposed test destination is not a maintained or validated test.

| ID | Originating attempt / artifacts | Intended contract | Disposition | Rationale | Proposed suite / budget | Linked repairs | Validation and remaining work |
| --- | --- | --- | --- | --- | --- | --- | --- |
| W-P-1 | M-A-5; `integer-places-count.stdout.json`; `head-places.counts.txt`; `base-places.counts.txt`; front `validated-places-probe.ts` and `validated-places.stdout` | Live custom scan must not hand every deep path to `integer_places` before depth refusal | MINIMIZE_THEN_PROMOTE | The count oracle distinguishes this head: 2,001 places and 2,005,001 segments at 2,000 wraps, head and base alike. The scripts also time the read and wrap a full validator. Extract the count, the 2,000-wrap fixture, and the bound. | New maintained test beside RD-128b; seconds, not a 5,000-level timing | W-R-2, W-R-1 | PROPOSED. Not extracted, not run as a repository test, not mutation-calibrated. |
| W-P-2 | Front-office injected core test; `deep-hits-rebuild.stderr` | Prefix-tree storage is not the later rebuild `scan_for` performs | MINIMIZE_THEN_PROMOTE | Diagnostic failure printed `rebuilt_entries=1994872` while `hit_entries=8128`. That is the missing observation in RD-128b. Minimize to a unit assertion on rebuilt candidate segments or on `integer_places` inputs. | Core lib test, cargo job | W-R-2 | PROPOSED. The injected test is not in the sealed tree. The panic is investigative evidence, not a shipped-suite failure. |
| W-P-3 | H-A-3; M-A-6; Holmes `reader-behavior-probe.stderr` and `validate-cost-isolate.json`; Moriarty `validated-cost.stdout.json` and `validated-5000.stdout.json`; front `validated-rss.stdout` | A validate read of a deep fraction nest must not spend seconds to minutes and gigabytes before hold-back | RETAIN_IN_SPECIALIZED_SUITE | Absolute times and RSS deltas show the availability cost. One host, one or two trials, no variance, no justified threshold. Keep as performance evidence after W-P-1 is the regression oracle. | Specialized performance check; 2,000 and 4,000 wraps; several repetitions | W-R-1 | PROPOSED. Not a validated benchmark. Do not promote a wall-time assertion into the unit suite from these trials. |
| W-P-4 | H-A-4; `custom-deep-integer.ts` and `.json`; Moriarty recursive schema rows in `validated-cost.stdout.json`; core tests `a_custom_integer_fraction_*` | A custom integer fraction nested past 127 is `line.quarantined`, not held back | MINIMIZE_THEN_PROMOTE | Spec §1.5 and RD-128b require this. The Rust tests use a native validator that selects paths longer than 6. The package validator needs a caller schema that names the nested field. Minimize Holmes' generated schema fixture to one live TypeScript read. | `packages/parley-vous/test/read` plus the existing core tests | W-R-1 acceptance | PROPOSED. Existing core tests stay. The TypeScript live witness is not yet maintained. |
| W-P-5 | H-A-1; M-A-2; M-A-3; Holmes `inspect-bound-probe.json`; Moriarty `inspect-bound.stdout.json`; front `inspect-bound-probe.stdout`; `strict-bound.test.ts` | TypeScript `inspect` keeps paths and duplicate pointers bounded past 127, and still reports a number and a repeat at 127 | PROMOTE | Maintained tests already express this contract and failed on base `strict.ts` with 2,003,000 retained entries. The case probes corroborate that suite. | Existing `strict-bound.test.ts`; already in `bun test` | none required for F-1 | The maintained tests passed on this head. This recall did not re-run them. Inspect is not the live reader, so this destination does not cover W-P-1. |
| W-P-6 | H-A-2; M-A-4; Holmes reader-behavior default and validate outcome rows; Moriarty `reader-outcomes.stdout.json`; `strict-bound.test.ts`; `depth.test.ts` | At-limit valid line is one record; past-limit otherwise valid line is `line.beyond_reader_limit`; deep repeat is `line.quarantined` | PROMOTE | Maintained tests already express these outcomes. Executed probes matched them, including deep-repeat `line.quarantined`, which F-3 uses. | Existing reader tests | W-R-5 uses the deep-repeat outcome | Passed in focused and full Holmes `bun test`. Not re-run here. |
| W-P-7 | H-A-5; M-A-1; `identity-check.txt`; independent download records | Package pin names the Linux CI Wasm artifact of this head | ARCHIVE | Case identity check. Useful evidence for the sealed head. A later core repair will need a new identity check. Not a substitute for the repository pack/load tests. | Re-run identity hash after any pin change | W-R-1 pin restage | Hashes matched on this head. No Linux rebuild was performed. |
| W-P-8 | H-A-6; M-A-8; Holmes `bun-*.txt` and `cargo-*.txt`; front `checks-job.log` and `cargo-job.log`; Moriarty core lib log | Repository gates and the named new tests pass on this head | ARCHIVE | Gate executions and CI log reads. They show RD-128a/b tests pass. They do not observe F-1. | Keep the repository gate; no new suite | W-R-7 | Holmes full `bun test` 2136 pass. Local Wasm-boundary suites skipped without `PARLEY_VOUS_WASM_MODULE`. |
| W-P-9 | Front `default-read-probe.ts` and `default-read.stdout` | Default live reads of deep fraction nests stay cheap and hold back past the limit | ARCHIVE | Corroborates default-path hold-back. The script's `levels` value is wrap count: 126 wraps plus the line object is the 127-level at-limit case and returned one record; 127 wraps returned hold-back. Do not read the `levels: 127` row as an at-limit record failure. | None | none | Naming correction recorded here. Maintained RD-128 already covers the at-limit record. |
| W-P-10 | Moriarty `custom-n-1.0-deep` in `reader-outcomes.stdout.json` | Deep custom integer fraction quarantines | ARCHIVE | Faulty oracle: the first schema did not name the nested `n`. Hold-back from that attempt is not a missed quarantine. Later recursive schema and Holmes W-P-4 quarantined. | None | W-P-4 | Correction retained. Faulty probe cannot establish a product regression. |
| W-P-11 | Holmes `custom-schema-deep-value-frac` in `reader-behavior-probe.ts` L77-L85 | Custom integer past the limit quarantines | ARCHIVE | Faulty oracle for that row: the schema marked `/value` as integer, while the line nested `k` objects under `value` and wrote `0.5` at the leaf. Hold-back is the expected result for that schema. The separate `custom-deep-integer` probe named the nested path and quarantined. | None | W-P-4 | Correction retained. |
| W-P-12 | M-A-2 first run; `inspect-bound-setup-fail.txt` | TypeScript inspect bound | ARCHIVE | Failed setup: import path `../../repo/...` did not exist. Exit 1. Not a product result. Corrected rerun exited 0. | None | none | Archived with correction. |
| W-P-13 | M-A-5 first native count; `head-places-setup-fail.txt` | Native `integer_places` path counts | ARCHIVE | Failed setup: `std::` in a `no_std` crate, exit 101. Not a product result. Corrected run with `extern crate std` recorded the counts used for F-1. | None | W-P-1 | Archived with correction. |
| W-P-14 | H-A-3 incomplete 8,000-level validate read | Validate-path cost at extreme depth | ARCHIVE | Killed after 335 s without a completed log. Not used as a measurement. 2,000-, 4,000-, and 5,000-level completed reads are the cost evidence. | None | W-P-3 | Incomplete probe archived. |

_Table 2. Material probes and their destinations. PROMOTE here means a maintained test already expresses the contract; it does not mean a case script has been copied into the suite._

Checks against the four destinations: maintained inspect and default-read tests already exist (W-P-5, W-P-6). The live custom callback count needs minimization before promotion (W-P-1, W-P-2, W-P-4). Timing and RSS belong in a specialized suite (W-P-3). Identity, gates, corroborating default-read scripts, and every faulty or incomplete probe are archived (W-P-7 through W-P-14).

## What this recall does not decide

This paper does not issue READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED. It does not claim the proposed repairs have been implemented, integrated, or executed. Unexamined contracts remain: Python reader, native CLI, recorded `queryReceipts` timing, 50,000-level validate reads, and a Linux rebuild of the module.

Proposed repair IDs, in order: W-R-1, W-R-2, W-R-3, W-R-4, W-R-5, W-R-6, W-R-7, W-R-8.
