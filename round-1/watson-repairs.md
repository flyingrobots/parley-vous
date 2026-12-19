# Watson recall

Role: Watson, recall.
Case: `bs-2026-12-19-parley-vous-pr657-r1`.
Head examined: `259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276`.
Manner: plain voice.
First deposition preserved: `WATSON_FIRST.md` sha256 `91481e460bd4bae4cce9ddb10e0163d6753e40f68ef7ae4f11eda25ff16cff5a`.

## Basis

New-context recall is not claimed as a fresh first read. This is the same sequential context, after Holmes and Moriarty testimony. First deposition unchanged.

## Audience answers after evidence

Maintainer: the delivered corpus is 40 receipt vectors and 26 manifest vectors. Three oracles matched that corpus. The PR body and changelog still say 39. That is a documentation repair, not an identity repair.

Spec reader: §2.4 makes `\ud800` grammatical JSON and keeps framing separate from validation. The corpus default for the unpaired-surrogate receipt is framed, structural_validity undecided, reuse_eligible false. That ruling holds in the oracles.

T15c implementer: consume the current corpus and identity README, not the PR body's 39-vector inventory.

Corpus maintainer: identity README is usable. `conformance/README.md` still says every value is a string or a boolean, which identity vectors are not.

## Repair records

All repairs below are PROPOSED. Scope FOLLOW_UP. None is REQUIRED_REPAIR: each finding is CONFIRMED and LOW; the adverse-consequence rule is not met as a merge bar because the shipped identities, corpus and oracles are the contract sources, and a reader who uses those sources is not forced into a wrong digest.

### W-R-1 / F-1
Type: CHANGELOG, PR_BODY. Finding: F-1.
Edit: say 40 receipt/artifact vectors, matching the README and corpus.
Audience: maintainer, T15c implementer.
Acceptance: changelog and PR body counts equal `wc -l` of the vector files.

### W-R-2 / F-2
Type: PR_BODY. Finding: F-2.
Edit: remove `cat` from the Bash oracle command list; name `printf`, `shasum` and Bash builtins.
Audience: maintainer checking issue 561.
Acceptance: PR body command list matches identity README.

### W-R-3 / F-3
Type: DOC. Finding: F-3.
Edit: qualify the one-shape sentence so identity vectors may carry integers, nulls, booleans and nested objects.
Audience: corpus maintainer.
Acceptance: overview no longer says every case-file value is a string or a boolean without exception.

### W-R-4 / F-4
Type: DOC. Finding: F-4.
Edit: OG READMEs should say the identity test compares OG expected objects to corpus rows; three-oracle agreement is a separate identity-suite test.
Audience: OG reader.
Acceptance: README claim matches the test.

### W-R-5 / F-5
Type: TEST. Finding: F-5.
Edit: replace the blacklist with an allow-list of `printf`, `shasum` and Bash builtins, and run the oracle under `/bin/bash` 3.2 where that shell exists.
Audience: corpus maintainer.
Acceptance: a forbidden command outside the current blacklist fails the test; Bash 3.2 is actually invoked.

### W-R-6 / F-6
Type: TEST. Finding: F-6.
Edit: require OG `expected` objects; compare nested `differs_from` and `with_catalog_9_9_9`.
Audience: corpus maintainer.
Acceptance: deleting `expected` or changing those nested fields fails the OG test.

### W-R-7 / F-7
Type: TEST. Finding: F-7.
Edit: add a check that OG-14's tampered sidecar assessment is reuse_eligible false and that the manifest defect code matches that assessment, with a matching-sidecar control that uses a valid stored sidecar record.
Audience: corpus maintainer.
Acceptance: supplying the wrong defect code fails.

### W-R-8 / F-8
Type: PR_BODY. Finding: F-8.
Edit: name each oracle author from the identity README and record the current three-oracle GREEN run at this head.
Audience: reviewer checking issue 561 Definition of Done.
Acceptance: PR body names authors and a current three-way run.

## Probe triage

| ID | Attempt | Disposition | Rationale |
| --- | --- | --- | --- |
| W-P-1 | M-A-1 corpus agreement | ARCHIVE | Investigative replay of the maintained identity suite, which already compares the three oracles to the corpus |
| W-P-2 | M-A-2 independent hashes | ARCHIVE | Spot check of the spec formula |
| W-P-3 | M-A-3 lone surrogate | ARCHIVE | Maintained corpus and suite already pin the ruling |
| W-P-4 | M-A-4 tampered sidecar | ARCHIVE | Covered by corpus and identity tests |
| W-P-5 | M-A-5 matching-sidecar control | ARCHIVE | Faulty probe; restored sidecar records must be valid protocol records |
| W-P-6 | M-A-6 OG-14 code mutation | MINIMIZE_THEN_PROMOTE | Candidate for W-R-7; not validated as a maintained test in this case |
| W-P-7 | M-A-7 V3 rename | ARCHIVE | Shows Bash now depends on input; maintained tests already cover custom manifests |
| W-P-8 | M-A-8 command scan | MINIMIZE_THEN_PROMOTE | Candidate for W-R-5 |
| W-P-9 | M-A-9 OG nested keys | MINIMIZE_THEN_PROMOTE | Candidate for W-R-6 |
| W-P-10 | M-A-10 gates | ARCHIVE | Gate transcripts |
| W-P-11 | M-A-11 merge-tree | ARCHIVE | Merge observation |

Nothing to do before merge for identity correctness. The FOLLOW_UP list is what a reader still cannot take from the PR body, changelog, conformance overview and two test guards.
