# Decision check

**Reviewer basis.** SEQUENTIAL_SELF_CHECK.  
**Prior exposure.** This checker is the same sequential reviewer who sealed the case, wrote the investigator papers, and ran the probes. No fresh checker was available.  
**Author overlap.** The reviewer did not author the pull-request commits.

## Mandatory checks

**F-1.** HOLDS as REQUIRED_REPAIR. Evidence reopened: README lines 15-28; README build exit 0; run failure `Cannot find module 'parley-vous/write'`; npm 404 for `parley-vous@0.1.0`. The named consumer would take a wrong action. Adverse-consequence rule (b) is met. Severity MODERATE is proportionate: CI and the maintained test pass; the example page still fails its own reader.

**F-2.** HOLDS as FOLLOW_UP. The minLength 99 mutant left the first test passing. Independent SDL/schema checklist passed on the current files. LOW follow-up does not withhold READY by itself.

**C-1.** HOLDS. Local `bun test scripts/hello-typescript.test.ts` passed. Worktree full `bun test` with staged Wasm and native addon: 2103 pass, 0 fail, hello tests included. GitHub `checks` job succeeded at the current head.

**C-2.** HOLDS as REFUTED. Same evidence as F-1.

**R-1 proposed wording.** HOLDS as a proposed repair, not as an implemented change. It asks the README to name packing, tarball install, unpublished 0.1.0, capture of the three artifacts, and the repository-root doctor command. It does not claim the repair is already on the branch.

**P-1 through P-7.** HOLDS. Faulty probes are archived. The packed greet path is already maintained by the hello test.

**Decision CHANGES_REQUIRED.** HOLDS. F-1 is an open required repair. No CRITICAL or HIGH finding. CI is green. Path to READY is F-1 / R-1.

**Coverage.** Fresh blind code pass not performed. Sequential exposure is disclosed. Wesley lowering of `hello.graphql` was not run; the independent checklist is the schema-agreement evidence.

## Recommendation

Issue CHANGES_REQUIRED as drafted. Do not issue READY while F-1 remains open.
