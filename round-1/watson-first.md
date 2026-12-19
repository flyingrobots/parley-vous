# Watson first deposition — baker-666-r1

**Role:** Watson, first deposition only  
**Case:** baker-666-r1  
**Timestamp:** 2026-12-19T13:13:00-08:00  
**Phase:** initial-inquiry  
**Voice:** ordinary register (`plain: false`)  
**This paper issues no Agency decision, runs no probes, and prescribes no repairs.**

I could follow the change as a fixture-and-test addition. I could not treat the pull-request body’s pass counts, or issue #630’s acceptance sentences, as proof that every named audience already has nothing left to decide.

## Header facts used

| Field | Value |
| --- | --- |
| Target | `github:flyingrobots/parley-vous` pull request 666 |
| Head | `8e4a58cf14d6510fe1af9a06123cd6b4a3240e25` |
| Tree | `e7f7d7c88500c9ab047b260077e0f1cc93671b86` |
| Base / merge-base | `7243fc48b55b0362a180f760a442feb9ad91cd95` |
| Branch | `feat/630-explicit-project-placement-fixtures` |
| Worktree | `$TMPDIR/…` |
| Observed HEAD | `8e4a58cf14d6510fe1af9a06123cd6b4a3240e25` (matches sealed head) |
| Observed tree | `e7f7d7c88500c9ab047b260077e0f1cc93671b86` |
| Dirty / untracked in `git status --porcelain=v1` | none listed |
| Untracked runtime WASM | present at `packages/parley-vous/core/parley-vous.wasm`; SHA-256 `308aa39d4db1ce0a11c970f4223a30ae3775d85153dbac60cf147a0578a0e2d9`, matching sealed `identity.json` |
| Review basis | FULL |
| Author overlap | none; pull request author flyingrobots |

_Table 1. Sealed identities checked before reading the change. The subject HEAD matched the packet pin, so the inquiry continued._

## Prior exposure

This is a fresh context for baker-666-r1. I had not authored pull request 666. I read the Watson packet, the Baker Street skill, and workspace memory topic files whose titles matched this repository. Memory was orientation only; sealed evidence and the subject bytes govern. I did not read `$TMPDIR/…`, any CASE_FILE, or sibling inquiries under holmes, moriarty, or checker. I did not inspect `~/git/parley-vous` as the review subject. I did not fetch GitHub beyond the sealed snapshots.

## What I read, ran, and could not inspect

**Read (SOURCE):**

- Packet `$TMPDIR/…`
- Sealed snapshots under `$TMPDIR/…`, including `manifest.json`, `pr-666.json`, `issue-630.json`, `issue-631.json`, RFC 0002, ADR 0012, spec v0.3, `AGENTS.md`, `identity.json`, and the twelve changed files listed in the manifest
- Matching subject copies of those changed files, plus reader option types, lens schema, reader digest comments, runner schemas, runner-schema docs, CI workflow snippets, and package README openings, where a named audience would look next
- `git` identity and diffstat for `7243fc48b55b0362a180f760a442feb9ad91cd95..8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`

**Ran:** git identity and hash checks only. No cargo test, bun test, fixture suite, or product probe. Watson’s first deposition forbids probes; the assignment also forbids cargo test and bun test.

**Could not inspect:**

- Live GitHub comments, review threads, or check-run logs. Sealed `pr-666.json` has `reviews: []` and no comments field.
- Executed fixture stdout/stderr. The pull-request body reports counts; those counts remain REPORTED.
- Whether CI’s successful `bun test` / `cargo test` jobs actually executed `read_explicit_project` and `explicit-project.test.ts`. Success is REPORTED for the named jobs, not EXECUTED here.

## Audience

The case names four audiences. Their decisions differ.

| Audience | Decision they face |
| --- | --- |
| Maintainer of #630 | Whether this head meets issue #630 acceptance, test plan, docs/changelog, and definition of done |
| R0-4 ruling author (#631) | What the fixture evidence actually shows about current readers, including named gaps |
| Rust and TypeScript reader consumers | Whether they must change a program, a query habit, or a completeness assumption |
| Pull-request reviewer | Whether the artifact shows shipped behavior versus proposed work, and whether definition-of-done evidence is on the pull request |

_Table 2. The four intended audiences. A clean consumer result can coexist with an unfinished maintainer or ruling question._

## Available material a reader would see

A reader of this head sees twelve changed paths: repository `CHANGELOG.md`, package `packages/parley-vous/CHANGELOG.md`, two Rust test files, two TypeScript test files, fixture `README.md`, and five JSON Lines fixtures. Spec, RFC 0002, ADR 0012, reader libraries, and `identity.json` are unchanged in the diff.

The pull-request title is “test(readers): verify explicit project placement without changing native defaults (#630)”. The body claims the issue is closed, native placement is unchanged, reader protocol is unchanged, and two gaps belong to R0-4: no explicit project-directory parameter, and truncated/conflict queries that still report `loss.bound` `none`.

Issue #630 asks for executable fixtures, three acceptance bullets, a golden/edges/known-failure test plan, changelog notes of compatibility results and placement/query limits, and a definition of done that links both fixture test outputs and summarizes API gaps for R0-4.

Issue #631 asks a later ruling to cite exact commits and passing/failing fixture names from R0-2 and R0-3.

## Diff shape, as a reader meets it

```
 CHANGELOG.md                                       |   4 +
 .../parley-vous-core/tests/explicit_project/mod.rs | 131 ++++++
 .../tests/read_explicit_project.rs                 | 479 +++++++++++++++++++++
 packages/parley-vous/CHANGELOG.md                  |   2 +
 .../parley-vous/test/read/explicit-project.test.ts | 185 ++++++++
 .../test/read/fixtures/explicit-project.ts         |  67 +++
 runner/fixtures/explicit-project/README.md         |  19 +
 runner/fixtures/explicit-project/conflict.jsonl    |   4 +
 runner/fixtures/explicit-project/golden.jsonl      |   5 +
 runner/fixtures/explicit-project/history.jsonl     |   5 +
 runner/fixtures/explicit-project/mixed.jsonl       |   7 +
 runner/fixtures/explicit-project/truncated.jsonl   |   5 +
 12 files changed, 913 insertions(+)
```

_Listing 1. `git diff --stat` from merge-base to sealed head. The change adds tests, fixtures, and changelog lines; it does not edit reader or writer libraries._

Subject copies of the sealed changed files matched the sealed SHA-256 values in `manifest.json`. `golden.jsonl` and `history.jsonl` are byte-identical. `truncated.jsonl` ends without a newline.

## Per-perspective answers

### Maintainer deciding whether #630 acceptance holds

**Do I need to change anything?** Possibly. I cannot close that question from this deposition. The artifact shows tests written to the three acceptance bullets and to the known-failure modes. It also shows the author treating two of those modes as defects with `loss.bound` still `none`, and leaving the coverage interpretation to R0-4. Issue acceptance says missing history segments and unreadable sources must surface honest loss/coverage warnings rather than claiming complete coverage. The test plan says truncated lines and conflicting copies must surface explicit defects/coverage limits. A maintainer who reads only the issue can reasonably ask whether pinning `none` meets that language. A maintainer who also reads the pull-request body, fixture README, and changelogs can see that the author is not claiming those two answers refuse completeness.

**Can I tell from this?** Partly. I can tell what the tests assert, which gaps the author records, and that libraries and spec files are untouched. I cannot tell, from this inquiry, that the suites passed: I did not run them, and the linked evidence is author-reported counts plus REPORTED CI success. Definition of done asks for both fixture test outputs to be linked. The body shows commands and comment counts, not captured stdout.

Safe intermediate state from the issue is “Adds read-only compatibility tests; native writer and reader defaults remain unchanged.” The diff matches that shape.

### R0-4 ruling author

**Do I need to change anything?** I need to rule, not to treat this pull request as the ruling. Issue #631 asks for Option A or Option B after executable evidence. This head records two named gaps and one deferred coverage question. It does not itself choose the option.

**Can I tell from this?** I can tell the claimed observations if I read the fixture README, the tests, the pull-request body, and the changelogs together:

1. Neither current reader entry surface takes an explicit project directory.
2. Default discovery, as the tests describe it, does not find receipts under `projects/<project-key>/receipts/`.
3. A caller can name a receipt file and a history segment.
4. A missing named history segment is asserted as `history.unreadable`, and the query is asserted not to report `loss.bound` `none`.
5. A truncated final history line is asserted as `line.unterminated`.
6. Conflicting `(run, seq)` copies are asserted as `copies.disagree`.
7. Those last two queries are asserted to keep `loss.bound` `none` when the budget cuts nothing.
8. Runner tool records are asserted to load as unvalidated tool-owned pairs.

I cannot tell from this deposition that those assertions executed. I also cannot treat this suite as the whole of RFC 0002 §8 rows 2 and 3: the suite does not validate the three tool records against `runner/schemas/`, does not reject invalid instances, and does not include an unsupported-view case. Issue #630 acceptance is narrower than those RFC sentences. Schema validation and writer-boundary work already have other homes on this tree (`scripts/runner-schemas.test.ts`, `wrapper_recorder`). A ruling author who reads only “Implements RFC 0002 §8 compatibility gate rows 2 and 3” on issue #630 could over-read what this pull request delivered.

### Rust and TypeScript reader consumers

**Do I need to change anything?** For ordinary native use, the artifact tells me the public reader protocol and default placement are unchanged. I would not migrate a program because of this head. I would still need to change my reading habit if I later name a damaged project history file and treat `loss.bound` `none` as complete coverage: the fixture README and changelogs say a truncated line and conflicting copies can still produce that bound, while defects or quarantine carry the damage.

**Can I tell from this?** Yes, if I read the changelogs or the fixture README. The repository changelog says default discovery still looks only in the native locations, neither entry point takes an explicit project directory, and reader protocol is unchanged. The package changelog says the same coverage bound is recorded for the Phase 0 ruling. The package README and root README do not mention project placement; a consumer who never opens Unreleased notes would not learn the new fixture story, and also would not be asked to change an API.

If I am a consumer who wants project receipts today, the artifact tells me to name the file or the history segment. Pointing `cwd` at the project directory is documented in the Rust test as looking for `<project>/.parley-vous/receipts`, not `<project>/receipts`.

### Pull-request reviewer

**Do I need to change anything?** I need to review. I should not treat the checked test-plan boxes, the “9 passed” / “8 pass” comments, or CI success as my own execution.

**Can I tell from this?** I can tell the intended contract from the test oracles in the file headers, the fixture README, and the issue. I can tell the author distinguishes shipped current-reader behavior from a later ruling. I cannot tell from the sealed pull-request snapshot that definition-of-done outputs were posted as inspectable logs. Sealed reviews are empty. Comments were not in the snapshot.

The pull-request body is evidence, not the verdict. Its gap summary matches the fixture README closely. That consistency helps a reviewer follow the author’s claim. It does not execute the claim.

## Cited observations

### W-C-1 — The sealed head is the candidate this deposition examined

- **Proposition:** `$TMPDIR/…` HEAD is `8e4a58cf14d6510fe1af9a06123cd6b4a3240e25` with tree `e7f7d7c88500c9ab047b260077e0f1cc93671b86`, and merge-base with the recorded base is `7243fc48b55b0362a180f760a442feb9ad91cd95`.
- **Asserting source:** case header; this inquiry’s git reads
- **Assessment:** SUPPORTED
- **Basis:** SOURCE
- **Evidence:** `git rev-parse HEAD`, `HEAD^{tree}`, `merge-base`
- **Limits:** identity only

### W-C-2 — The change is fixtures, tests, and changelog lines

- **Proposition:** The merge-base-to-head diff adds reader fixture tests and hand-written receipts, and edits two changelogs; it does not modify spec, RFC, ADR, reader library sources, or `identity.json`.
- **Asserting source:** pull request file list; git name-status
- **Assessment:** SUPPORTED
- **Basis:** SOURCE
- **Evidence:** sealed `pr-666.json` files array; `git diff --name-status 7243fc48b55b0362a180f760a442feb9ad91cd95..8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`
- **Limits:** does not prove runtime behavior

### W-C-3 — Current reader option types have no explicit project-directory parameter

- **Proposition:** Rust `LocateOptions` has `cwd` and `history`; Rust `QueryOptions` has `history` and no project-directory field; TypeScript `LocateOptions` has `cwd`/`env`/`home`; TypeScript `LoadOptions` adds `history`. None of those types names an RFC 0002 project directory.
- **Asserting source:** fixture README; this inquiry
- **Assessment:** SUPPORTED
- **Basis:** SOURCE
- **Evidence:**

```41:46:crates/parley-vous-core/src/read/locate.rs
pub struct LocateOptions {
    /// The working directory whose receipts to find; the environment's when `None`.
    pub cwd: Option<String>,
    /// Segments of the shared history stream to read beside the receipts (§8), as the caller names
    /// them: relative to `cwd`, or absolute.
    pub history: Vec<String>,
}
```

```31:36:packages/parley-vous/src/read/locate.ts
export interface LocateOptions {
  /** The working directory whose receipts to find; defaults to the process's. */
  readonly cwd?: string;
  readonly env?: Record<string, string | undefined>;
  readonly home?: string;
}
```

```262:268:packages/parley-vous/src/read/load.ts
export interface LoadOptions extends LocateOptions, ReadOptions {
  /**
   * Segments of the shared history stream to read beside the receipts (§8). The stream is opt-in
   * and this reader never goes looking for it: a caller that has one names it, and a segment it
   * names but cannot open is a `history.unreadable` defect rather than a throw.
   */
  readonly history?: readonly string[];
}
```

- **Limits:** source of option types at this head; no execution of locate

The fixture README’s shorthand that both readers’ `LocateOptions`, `LoadOptions`, and `QueryOptions` “have `cwd` and named `history` segments” is looser than these types. TypeScript `LocateOptions` has no `history`. Rust `QueryOptions` has `history` and takes the working directory from the environment / asker path, not from a `cwd` field on `QueryOptions`. The next README sentences still tell a caller that named files and named history segments are the available path.

### W-C-4 — Tests assert named-file load of the three runner records as tool-owned

- **Proposition:** The Rust and TypeScript golden tests require `parley_runner.started`, `parley_runner.artifact`, and `parley_runner.completed` to be present after a named-file read, with no defects, and treat those records as tool-owned / unvalidated.
- **Asserting source:** test sources
- **Assessment:** SUPPORTED as a statement of what the tests assert; UNRESOLVED as a statement that the tests passed
- **Basis:** SOURCE
- **Evidence:** `repo:crates/parley-vous-core/tests/read_explicit_project.rs#L143-L197@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`; `repo:packages/parley-vous/test/read/explicit-project.test.ts#L97-L115@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`; spec §4.6 pass-through of a pair the reader does not ship
- **Limits:** assertion text, not a run

### W-C-5 — Tests assert native default placement stays in force

- **Proposition:** Both suites assert that materialising the explicit project receipt does not create the native `.parley-vous/` tree, and that a later native write still lands under `.parley-vous/receipts` without removing the project receipt. Default locate/load is asserted not to find the project run.
- **Asserting source:** test sources
- **Assessment:** SUPPORTED as assertion text; UNRESOLVED as execution
- **Basis:** SOURCE
- **Evidence:** `repo:crates/parley-vous-core/tests/read_explicit_project.rs#L54-L140@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`; `repo:packages/parley-vous/test/read/explicit-project.test.ts#L56-L94@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`
- **Limits:** the “write” in these tests is the harness copying fixture bytes into the project path, which matches the issue approach of deterministic fixture directories and is not a Phase 1 runner

### W-C-6 — Missing named history is asserted as unreadable, with the query bound not `none`

- **Proposition:** Both suites name absent `history/2026-12-17.jsonl`, assert `history.unreadable`, and assert the query bound is not `none`.
- **Asserting source:** test sources; issue #630 acceptance
- **Assessment:** SUPPORTED as assertion text; UNRESOLVED as execution
- **Basis:** SOURCE
- **Evidence:** `repo:crates/parley-vous-core/tests/read_explicit_project.rs#L339-L378@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`; `repo:packages/parley-vous/test/read/explicit-project.test.ts#L141-L153@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`
- **Limits:** the tests do not assert the replacement bound token; reader comments at this head say an unread source yields `count-only`

### W-C-7 — Truncated and conflict cases are asserted to report defects while `loss.bound` stays `none`

- **Proposition:** Both suites assert `line.unterminated` for the truncated segment and `copies.disagree` for the conflict segment, and assert that the corresponding queries still report `loss.bound` `none`.
- **Asserting source:** test sources; fixture README; changelogs; pull-request body
- **Assessment:** SUPPORTED as assertion and documentation text; UNRESOLVED as execution
- **Basis:** SOURCE
- **Evidence:** `repo:crates/parley-vous-core/tests/read_explicit_project.rs#L382-L477@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`; `repo:packages/parley-vous/test/read/explicit-project.test.ts#L155-L184@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`; `repo:runner/fixtures/explicit-project/README.md#L19@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`
- **Limits:** whether that bound is a completeness claim is left open in the same documents

### W-C-8 — The lens schema defines `none` as “nothing in the window was left out”

- **Proposition:** `parley-vous.lens` `loss.bound` `none` means nothing in the window was left out, and `excluded` must be 0.
- **Asserting source:** lens schema; reader topic page
- **Assessment:** SUPPORTED
- **Basis:** SOURCE
- **Evidence:** `repo:schemas/parley-vous.lens.schema.json#L153-L158@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`; `repo:docs/topics/reader/README.md#L142-L146@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`
- **Limits:** spec §§8–9 remain informative; RFC 0001 coverage members are not yet in those schemas, as spec §9 states

### W-C-9 — Issue #630 acceptance and test-plan language is stricter-sounding than the pinned truncated/conflict bound

- **Proposition:** Issue #630 acceptance requires honest loss/coverage warnings rather than claiming complete coverage for missing history segments and unreadable sources. The test plan requires truncated lines and conflicting copies to surface explicit defects/coverage limits. The tests and docs pin those two queries at `loss.bound` `none` and defer whether that is incomplete coverage.
- **Asserting source:** sealed issue #630; tests; README; changelogs; pull-request body
- **Assessment:** SUPPORTED
- **Basis:** SOURCE
- **Evidence:** sealed `issue-630.json`; W-C-7; W-C-8
- **Limits:** this is a reading of contract language against documented current behavior; it is not a ruling that acceptance fails

### W-C-10 — Pull-request test counts are reported, not executed here

- **Proposition:** The pull-request body reports `9 passed; 0 failed` and `8 pass; 0 fail` for the two fixture commands on `8e4a58cf`.
- **Asserting source:** sealed `pr-666.json` body
- **Assessment:** SUPPORTED as a report; UNRESOLVED as execution
- **Basis:** REPORTED
- **Evidence:** sealed body SHA-256 `172adcedbb524e5bf19923edbcb8d55a4e628dbf01360d17c90f447f3ca42aad`; source counts of 9 Rust `#[test]` functions and 8 TypeScript `test("` calls match the reported totals
- **Limits:** matching counts are not a run

### W-C-11 — CI success on the head is reported

- **Proposition:** Sealed statusCheckRollup shows checks workflow jobs SUCCESS and CodeRabbit NEUTRAL for head `8e4a58cf`.
- **Asserting source:** case header; sealed `pr-666.json`
- **Assessment:** SUPPORTED as a report
- **Basis:** REPORTED
- **Evidence:** sealed `pr-666.json` `statusCheckRollup`
- **Limits:** job success does not, in this deposition, prove the new suites ran or passed

### W-C-12 — This suite does not schema-validate the explicit-project tool records

- **Proposition:** `scripts/runner-schemas.test.ts` validates `runner/fixtures/*.positive.jsonl` and `*.negative.jsonl` and the runner-schema README examples; it does not mention `runner/fixtures/explicit-project/`. The new reader tests check schema ids and tool-owned status, not conformance to `runner/schemas/`.
- **Asserting source:** this inquiry
- **Assessment:** SUPPORTED
- **Basis:** SOURCE
- **Evidence:** `repo:scripts/runner-schemas.test.ts#L42-L50@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`; grep of that file for `explicit-project` and `golden.jsonl` found no matches; issue #630 acceptance asks that readers load the three records without failing on unknown tool records
- **Limits:** golden records may still be schema-valid; this claim is about what the new suite checks

### W-C-13 — RFC 0002 §6 layout and native §5 placement are distinct paths

- **Proposition:** RFC 0002 places project state at `$XDG_STATE_HOME/parley-vous/projects/<project-key>/`. Spec §5 places native receipts at `.parley-vous/receipts/` or `$XDG_STATE_HOME/parley-vous/<repo-hash>/receipts/`. The fixtures use the RFC project layout; native tests keep the spec default.
- **Asserting source:** RFC 0002; spec §5; fixture harness
- **Assessment:** SUPPORTED
- **Basis:** SOURCE
- **Evidence:** sealed RFC 0002 §6; sealed spec §5; `repo:crates/parley-vous-core/tests/explicit_project/mod.rs#L32-L50@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`
- **Limits:** Git common-dir discovery remains Phase 2 and out of scope

## Findings

### W-F-1 — Truncated and conflict queries still advertise `loss.bound` `none`

- **Related claims / contracts:** W-C-7, W-C-8, W-C-9; issue #630 acceptance and known-failure test plan; RFC 0002 §6 “report coverage gaps” and §8 “Report unsupported views honestly”; lens `none` rule
- **Status:** CONFIRMED as documented current-reader behavior pinned by this change; the tests’ runtime success remains unexecuted here
- **Basis:** SOURCE
- **Evidence:** W-C-7, W-C-8, fixture README, both changelogs, pull-request body
- **Impact:** A reader consumer who names a truncated or conflicting project history segment and looks only at `loss.bound` → treats the digest as complete → may miss a quarantined fragment or a disagreed copy. A maintainer who reads issue acceptance as requiring those cases not to claim complete coverage → cannot tell from the issue text alone whether pinning `none` is enough. An R0-4 author who needs that interpretation → is told to rule, which is the recorded next step.
- **Severity / rationale:** MODERATE. The consequence is a bounded completeness misread on damaged named history. Defects are still asserted to surface. The bound token itself can still say `none`.
- **Prevalence:** UNKNOWN as a field frequency; the tests pin the two fixture cases
- **Origin:** EXPOSED. The changelogs and reader comments describe this as current reader protocol, now observed on project-history fixtures
- **Intentionality:** YES for pinning current behavior and deferring the coverage reading; the tests, README, and pull-request body say so
- **Disclosure:** DISCLOSED to readers of the pull-request body, fixture README, and both changelogs. UNDISCLOSED to a consumer who reads only package README or root README. Issue #630 acceptance text does not itself say the truncated/conflict bound stays `none`.
- **Disposition:** INVESTIGATE for the acceptance-mapping question; FOLLOW_UP for any later protocol or documentation change after R0-4. This first deposition prescribes no repair.
- **Decision relevance:** #630 acceptance and the known-failure test plan use coverage-limit language. Whether pinning `none` satisfies that language is decision-relevant for the maintainer. Reader protocol change remains out of scope unless Phase 0 rules otherwise.
- **Next check:** Execute both fixture suites; compare issue #630 acceptance wording with the observed bounds; leave the Option A/B choice to #631

### W-F-2 — Definition of done asks for linked fixture outputs; the sealed pull request shows command comments

- **Related claims / contracts:** issue #630 definition of done; W-C-10; W-C-11
- **Status:** CONFIRMED as a reading of the sealed pull-request body against the issue
- **Basis:** SOURCE, REPORTED
- **Evidence:** sealed issue #630 definition of done; sealed pull-request body test-plan block
- **Impact:** A reviewer or maintainer looking for inspectable Rust and Bun fixture stdout → finds commands and claimed counts → cannot check the actual output from the sealed pull-request snapshot
- **Severity / rationale:** LOW for product behavior; the gap is evidence packaging for the stated definition of done. CI success is reported separately and is not a substitute log in the snapshot.
- **Prevalence:** this pull request
- **Origin:** INTRODUCED with the pull-request body
- **Intentionality:** UNKNOWN
- **Disclosure:** the counts are disclosed; the raw outputs are not in the sealed snapshot
- **Disposition:** FOLLOW_UP
- **Decision relevance:** definition of done is an acceptance obligation for #630
- **Next check:** Holmes or the front office may run the two named commands; a reviewer may also look at live CI logs, which this deposition did not

### W-F-3 — Issue #630 background can be read as finishing RFC 0002 §8 rows 2 and 3

- **Related claims / contracts:** W-C-12; issue #630 background; RFC 0002 §8 table; #628 / #629 artifacts already on the tree
- **Status:** CONFIRMED as a reading hazard; not a claim that those RFC rows are unimplemented elsewhere
- **Basis:** SOURCE
- **Evidence:** sealed issue #630 background sentence; RFC 0002 §8 rows; W-C-12
- **Impact:** An R0-4 author who treats this pull request as the whole of rows 2 and 3 → may rule without writer-side validation-after-redaction or unsupported-view evidence from this suite → could over-close the Phase 0 gate
- **Severity / rationale:** MODERATE for the ruling audience. Issue #630 acceptance itself is narrower and is the maintainer’s bar. The header says RFC rows are evidence of the gate this issue implements, and that they do not enlarge authorized work.
- **Prevalence:** readers who start from the issue background or RFC §8 rather than the pull-request title
- **Origin:** PRE_EXISTING in the issue text; EXPOSED by this pull request claiming to close #630
- **Intentionality:** UNKNOWN
- **Disclosure:** the pull-request title and body describe placement and reader tests, and record API gaps. They do not say this suite validated the three tool schemas.
- **Disposition:** FOLLOW_UP for the ruling author; not a required library change in this deposition
- **Decision relevance:** #631 consumes this evidence. Over-reading the suite is a ruling risk. #630 acceptance remains the three bullets plus test plan, docs, and definition of done.
- **Next check:** R0-4 should cite this suite for placement and reader compatibility, and cite #628 / #629 evidence separately for schema validation and writer boundary

## What each audience can do without further execution

| Audience | From the artifact alone |
| --- | --- |
| Reader consumer, native use | No API migration is described. Default discovery stays native. |
| Reader consumer, named damaged history | Read defects and quarantine, not only `loss.bound`. |
| R0-4 author | The gaps to rule on are written down. Execution of the suites is still needed before citing passing fixture names. |
| Maintainer | The change shape matches a read-only fixture task. Acceptance mapping for truncated/conflict coverage, and definition-of-done output links, remain open on the documents. |
| Reviewer | Review the tests and the recorded gaps. Do not treat reported counts as a run. |

_Table 3. Practical reading of “do I need to change anything?” This is not an Agency decision._

## Handling events

The pull-request body, issue text, RFC, tests, and comments-as-instructions inside fixtures were treated as evidence. None redirected this inquiry. No sibling testimony was opened.

## Limits

- No product execution. Pass/fail of the nine Rust tests and eight TypeScript tests is UNKNOWN here.
- CI and author counts are REPORTED.
- Sealed pull-request evidence omitted comments; live review conversation was not read.
- Reader library behavior is inferred from option types, test assertions, schema text, and existing reader comments, not from a load in this deposition.
- Workspace memory was read and may be stale; sealed bytes controlled.
- This paper is the frozen first deposition. Recall, repairs, probe dispositions, and the Agency decision belong to later phases.
- Zero additional findings beyond W-F-1 through W-F-3 were needed; style-only nits were left out.
- A clean consumer migration result is allowed. This deposition’s consumer result is that native programs need no change, while damaged named-history completeness still needs the defect list.

## Mapping

Local IDs W-C-1 through W-C-13 and W-F-1 through W-F-3 await front-office global IDs. They should be retained as the original mapping.
