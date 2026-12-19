# Watson recall

Role: Watson recall. Case `bs-2026-12-19-parley-vous-pr657-r3-9c1ff385`. Plain voice.
The first deposition is unchanged. Holmes and Moriarty testimony, the fallback probe, and the identity suite were then read.

## Repair menu

**W-R-1.** F-10. CODE and TEST. THIS_CHANGE. REQUIRED_REPAIR. In TypeScript and Python, omit a sidecar defect only when that exact `(source, receipt_unit)` resolved. Do not treat an unobserved coordinate as resolved because another sidecar resolved. Refuse an unusable path even when another sidecar resolved. Add a regression that names one stored-hex receipt with a sidecar defect beside a file-backed resolved sidecar, and expect the defect on all three oracles. Acceptance: M-A-2 and M-A-3 no longer disagree, and the three oracles agree with Bash and spec §2.5. Validation: PROPOSED.

**W-R-2.** F-1. CHANGELOG and PR_BODY. FOLLOW_UP. Say 40 receipt vectors.

**W-R-3.** F-2. PR_BODY. FOLLOW_UP. Remove `cat` from the Bash command list.

**W-R-4.** F-3. DOC. FOLLOW_UP. Stop saying every case-file value is a string or a boolean.

**W-R-5.** F-4. DOC. FOLLOW_UP. Stop saying the identity OG cross-check invokes the three oracles.

**W-R-6.** F-8. PR_BODY. FOLLOW_UP. Name each oracle author.

**W-R-7.** F-11. TEST. FOLLOW_UP. Require `receipt_vectors` and `manifest_vectors` to be present arrays in the OG cross-check.

## Probe triage

**W-P-1.** M-A-1. ARCHIVE. The two-file-backed control is already covered in substance by the intact-sidecar and two-file digest tests, though not this exact mix.

**W-P-2.** M-A-2. MINIMIZE_THEN_PROMOTE. A maintained regression should keep an unobserved sidecar defect visible beside a resolved sidecar.

**W-P-3.** M-A-3. MINIMIZE_THEN_PROMOTE. A maintained regression should refuse an unobserved missing path beside a resolved sidecar on all three oracles.

**W-P-4.** M-A-4. ARCHIVE. The undecided-then-later-failure contract is already in the maintained suite; this probe is investigative evidence.

**W-P-5.** M-A-5. ARCHIVE. Empty event is supporting evidence for §1.3; the maintained suite already covers omitted event.

**W-P-6.** M-A-6. ARCHIVE. The maintained identity suite is the surrounding check.

A follow-up documentation repair is not enough for merge. F-10 must be repaired.
