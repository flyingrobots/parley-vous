# Watson — recall

**Role.** Watson, recall.  
**Prior exposure.** I wrote the first deposition. I then received Holmes and Moriarty testimony and the packed-run evidence. This is the same sequential context, not a fresh recall.  
**First deposition.** Frozen in `WATSON_FIRST.md`. Unchanged.

The first reading stands. The later evidence makes the README failure executable rather than merely plausible, and it shows the maintained test does the packed install the issue asks for.

## Repair menu

**W-R-1.** Finding W-F-1 / H-F-1 / M-F-1. Type: DOC. Scope: THIS_CHANGE. Disposition: REQUIRED_REPAIR.  
Audience: a consumer of `examples/hello/typescript`.  
Wrong action: run the printed `bun run build` / `bun run dist/hello.js` commands, or `npm install` the declared `parley-vous@0.1.0`.  
Edit: replace the Build and run section with commands that pack `parley-vous` and `@flyingrobots/secret-shapes` from the repository, copy or remain in a consumer directory outside the workspace, install those tarballs, then build and run. State that `parley-vous@0.1.0` is not on npm yet.  
Acceptance: a reader can follow the page from a clean consumer directory and obtain a greeting run; the printed commands include the packed install.  
Validation: PROPOSED.

**W-R-2.** Finding W-F-2 / H-F-2. Type: DOC. Scope: THIS_CHANGE. Disposition: REQUIRED_REPAIR, because the same page tells the consumer to doctor the run and does not say how to capture the three artifacts. Combined with W-R-1 if one README edit covers both.  
Audience: the same consumer, and a maintainer checking the issue's doctor requirement by hand.  
Wrong action: run `bun run scripts/doctor.ts` from the example directory against files that were never captured.  
Edit: say to run from the repository root, redirect stdout and stderr, and take the receipt path from the bootstrap line's `paths.receipt`.  
Acceptance: the page names cwd, capture, and receipt discovery.  
Validation: PROPOSED.

**W-R-3.** Finding H-F-3 / M-F-2. Type: TEST. Scope: FOLLOW_UP.  
The first test does not lock SDL/schema agreement. Current files agree. A later drift that still accepts the emitted greeting would pass. Not required for this decision.

## Probe triage

**W-P-1.** README build/run failure. Destination: ARCHIVE as review evidence. A maintained test of README commands would be useful after the page is repaired; not graduated here.  
**W-P-2.** Registry `npm install` 404. Destination: ARCHIVE. The unpublished package is already documented on the library README.  
**W-P-3.** Packed greet, default name, `--schema`, doctor. Destination: PROMOTE only in the sense that `scripts/hello-typescript.test.ts` already covers the named `--name world` and `--schema` paths. Default greet is ARCHIVE; the maintained test uses `--name world`.  
**W-P-4.** Empty name and unknown flag. Destination: ARCHIVE. Conforming error runs; not required by issue 217.  
**W-P-5.** Schema minLength 99 mutant. Destination: ARCHIVE. It calibrates that the second test notices an invalid emitted record via empty stderr.  
**W-P-6.** First packed probe with relative entry path. Destination: ARCHIVE as a faulty probe.  
**W-P-7.** Full `bun test` on a git-less export. Destination: ARCHIVE as a faulty setup. Failures from missing `.git` and missing native addon are not product findings.

## Nothing-to-do check

Maintainers still need the README repair before a consumer can follow the example. CI completion remains a merge obligation under the issue Definition of Done. I do not say there is nothing to do.
