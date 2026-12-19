# Watson recall

Case: bs-2026-12-19-parley-vous-pr663-r2
Head: e4a8d05f0db17a4d8232dd8b7e128dc398366fd5
Voice: plain
Basis: frozen first deposition, Holmes and Moriarty testimony, source and executed evidence. New-context recall: this is the same sequential reviewer, not the original blind reader.

## Prior findings

Round 1 F-1 and F-2 required repairs are repaired on this head. Production Established and HC04 channel presentation were executed. F-3 through F-7 are repaired. The three review threads match those repairs on the current head. Thread resolution state is not evidence.

## Remaining follow-ups

W-R-1 / F-8. DOC. Align the fixture README and because-lines with what the isolated corpus actually runs, and point to the production demonstration. Audience: T8b2 implementer who would otherwise treat HC01–HC21 as the command check. Scope FOLLOW_UP. Validation PROPOSED.

W-R-2 / F-9. CI. Run `scripts/check-host-context-production.sh` in a Linux job, or record why CI cannot host it. Audience: maintainer relying on default `cargo test`. Scope FOLLOW_UP. Validation PROPOSED.

W-R-3 / F-10. DOC/TEST. Make `record.md` say the Darwin default tests skip or weaken when passwd-home `host.json` exists. Scope FOLLOW_UP. Validation PROPOSED.

W-R-4 / F-11. DOC. Add unique-key rejection to living `host-context.md`. Audience: later operator following only that page. Scope FOLLOW_UP. Validation PROPOSED.

W-R-5 / F-12. DOC. Align `record.md` RED baseline identity with a named commit that a rerun can fetch, or record that 5fb06102 is historical. Scope FOLLOW_UP. Validation PROPOSED.

W-R-6 / F-13. TEST. Drop or relabel the unread request-path env assertion, or keep it as a setup witness. INFORMATIONAL FOLLOW_UP. Validation PROPOSED.

W-R-7 / F-14. TEST. Either make isolated HC04 present the named channels or stop describing that harness as the HC04 production negative. Scope FOLLOW_UP. Validation PROPOSED.

No REQUIRED_REPAIR remains for this scoped #580 decision. The command still does not consult the check; that is T8b2.

## Probe triage

W-P-1. Linux production demonstration: RETAIN_IN_SPECIALIZED_SUITE. Oracle is Established versus ConfigAbsent from the zero-argument function under an ephemeral passwd user. Validation PROPOSED as a maintained CI job.
W-P-2. Darwin launch-only and HC04: PROMOTE. Already maintained; they ran on this host because `host.json` was absent.
W-P-3. Isolated 21-case evaluator: PROMOTE as unit coverage of trust and format checks, not as the production demonstration.
W-P-4. Duplicate-key and private-Number lib tests: PROMOTE. Already maintained and executed.
W-P-5. Scratch CONS-3 failure: ARCHIVE. Faulty setup, not a product regression.
W-P-6. Public API inspection: ARCHIVE.

## Nothing-to-do check

The code owner still has follow-ups, not a missing T8b1 demonstration. Operators should not install `host.json` from memory of unique keys until the living page states that rule. T8b2 still has to wire the command.
