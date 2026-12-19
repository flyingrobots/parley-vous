# Decision check

Reviewer basis: SEQUENTIAL_SELF_CHECK
Prior exposure: this checker wrote the sequential inquiries and read Round 1, the concurrent Round 2 posting, and the repair. Author overlap: NONE.
Draft decision: READY
Head: e4a8d05f0db17a4d8232dd8b7e128dc398366fd5

## Obligations

- #580 independent host demonstration: HOLDS. Linux production script observed Established without a supplied path.
- Launch-only and untrusted-path negatives: HOLDS. Darwin and Linux production tests returned ConfigAbsent when passwd-home host.json was absent.
- Non-demonstrable entry reports not established: HOLDS as SOURCE for non-Unix UnsupportedPlatform. Runtime not executed.
- Immediate not-established result: HOLDS. The function returns NotEstablished with a typed reason.
- Format and trust checks decided here, not protocol: HOLDS. host-config/1 and filesystem checks are documented as host-local.
- Evidence fixtures: HOLDS as corpus plus production demonstration. Isolated corpus still injects a home (F-8, F-14 FOLLOW_UP).
- Intermediate state, command does not consult: HOLDS. SOURCE bin tree.
- Round 1 F-1: HOLDS as WITHDRAWN after recheck.
- Round 1 F-2: HOLDS as WITHDRAWN after recheck of the production HC04 test.
- Three review threads: HOLDS. Each claim rechecked on current head.

## Material reassurances

- Public API cannot mint LocalUserContext: HOLDS. SOURCE lib.rs.
- Duplicate keys and private Number uid rejected: HOLDS. EXECUTED lib tests.
- bun test 2445 pass / 3 skip / 0 fail on sealed head after scratch node_modules repair: HOLDS. EXECUTED.
- GitHub checks, cargo, generate SUCCESS at this head: REPORTED from gh.

## Required repairs

None. No CONFIRMED REQUIRED_REPAIR remains. Follow-ups F-8 to F-14 do not meet a READY-blocking obligation.

## Probe dispositions

P-1 through P-6: HOLDS as proposed destinations. P-5 archival of the CONS-3 setup failure is correct.

## Coverage limits

Fresh blind pass not performed: visible. Darwin production positive not executed. Live setuid not executed. Non-Unix runtime not executed. Local wasm-tools WIT comparison skipped. GitHub checks used the merge commit.

## Recommendation

Issue READY as drafted. Follow-ups remain. Merge stays with the code owner.
