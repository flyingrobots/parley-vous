# Watson — recall, repairs, and probe triage, round 2

The first deposition is unchanged in `WATSON_FIRST.md`. I have now seen Holmes, Moriarty, and the executed listing and usage-error probes.

## Affected audiences

A consumer can now follow the example page through pack, install, run, and doctor. A receipt reader of `greet --nope` is still told the run resolved to greet world. A maintainer still cannot tell from the example page where usage errors are decided.

Nothing-to-do is not available.

## Verified repair

**F-1 / R-1.** The round-1 README repair is verified on this head. Listings 1-4 produced a doctor-passing greet. That finding is withdrawn for the current head.

## Remaining repairs

**W-R-2 / F-3.** CODE. THIS_CHANGE. In `src/index.ts`, do not return a successful `resolved` object when `parseTarget` fails. Throw or otherwise refuse before the bootstrap line, as `packages/parley-vous/examples/count.ts` does, or record a resolved value that does not invent `target: world`.  
Audience: receipt reader and any reuse keyed by `inv`. Wrong action: treat a rejected `--nope` call as the same invocation as a successful default greet.  
Acceptance: `greet --nope` does not write `resolved.target = world`, and its `inv` is not the successful default-greet `inv`. PROPOSED.

**W-R-3 / F-4.** DOC. THIS_CHANGE. State on the example page where argument errors are checked: before the bootstrap line, exit 3, or after it, exit 2. Spec §3.2 requires that documentation. The executed `--nope` run exited 2 after the bootstrap line.  
Audience: consumer and maintainer. Wrong action: treat a usage error as the other class of failure.  
Acceptance: the page names the check location and the observed exit status. PROPOSED.

**W-R-4 / F-2.** TEST. FOLLOW_UP. Lock SDL/schema field agreement in `scripts/hello-typescript.test.ts`. Not required for this decision.

## Probe dispositions

**W-P-1.** Maintained hello test: PROMOTE. Already maintained. Oracle matches issue 217 packed-run acceptance.

**W-P-2.** README listing probe: ARCHIVE as investigative evidence. A maintained test of the printed listings would be useful, PROPOSED, not validated here.

**W-P-3.** Usage-error receipt probe: MINIMIZE_THEN_PROMOTE after R-2. Not validated as a maintained test in this case.

No required repair here is cosmetic. Each remaining required repair names a reader and a wrong action or a spec MUST.
