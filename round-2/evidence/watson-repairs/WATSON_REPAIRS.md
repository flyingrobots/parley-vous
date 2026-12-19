# Watson recall

Phase: recall.
Prior exposure: first deposition, Holmes and Moriarty testimony, provisional findings, and the sealed evidence.
Manner: plain.

## Repair menu

No REQUIRED_REPAIR. The identity contract is supported at this head. Merge from older main and remaining behind current main do not change an identity claim.

Batched follow-ups, not required for READY:

R-1. Change CHANGELOG and the pull request body from 39 to 40 receipt vectors. Audience: maintainer. Scope FOLLOW_UP.

R-2. Remove `cat` from the pull request body's Bash command list. Audience: maintainer. Scope FOLLOW_UP.

R-3. Qualify `conformance/README.md` so identity vectors are an exception to the string-or-boolean sentence. Audience: corpus contributor. Scope FOLLOW_UP.

R-4. Qualify OG READMEs so the cross-check is against corpus rows, not a direct oracle invocation. Audience: corpus maintainer. Scope FOLLOW_UP.

R-5. Make the Bash command test invoke Bash 3.2 or an allow-list. Audience: corpus maintainer. Scope FOLLOW_UP.

R-6. Compare nested OG `differs_from` and `with_catalog_9_9_9`, and refuse a missing expected object. Audience: corpus maintainer. Scope FOLLOW_UP.

R-7. Either derive the OG-14 sidecar defect code from sidecar assessment, or document that manifest vectors supply defect codes. Audience: T15c implementer. Scope FOLLOW_UP.

R-8. Name oracle authors and record three-way GREEN output in the pull request body, or point to the identity README. Audience: maintainer. Scope FOLLOW_UP.

## Probe triage

P-1 corpus comparison: ARCHIVE. Maintained identity suite already compares oracles to the corpus.
P-2 lone-surrogate default and flag runs: ARCHIVE.
P-3 OG-14 code mutation: MINIMIZE_THEN_PROMOTE as a proposed regression if manifest mode is later required to derive defect codes. Not validated here. Does not block READY.
P-4 autocrlf checkout: ARCHIVE.
P-5 Python locale: ARCHIVE.
P-6 slashless Bash path: ARCHIVE.

## Audiences

A maintainer using the spec, corpus and identity README has nothing required to do before accepting the identity contract. A maintainer who trusts only the pull request body or CHANGELOG vector count would take a wrong inventory, which remains FOLLOW_UP because the corpus and README are the task's evidence.
