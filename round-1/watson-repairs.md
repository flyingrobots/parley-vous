# Watson — recall

The first deposition is unchanged. This recall received Holmes and Moriarty testimony and the provisional findings.

## Audience check
A maintainer reading `core-bundles.md` and the changelog can tell both outcomes. A caller who reads only `Load::defects` rustdoc cannot. That rustdoc inaccuracy is older than this pull request.

## Repairs

### W-R-1 Update `Load::defects` rustdoc
Finding W-F-1 / F-1. Type DOC. Scope FOLLOW_UP. Audience: Rust callers of `Load`. Rationale: the comment still says the defects belong to no bundle, which contradicts the overlap the topic page now documents. Effort: small. Acceptance: the comment states that every unreadable receipt is in `Load::defects` and may also be in its bundle. Validation: PROPOSED.

### W-R-2 Mention `receipt.unreadable` in Table 1
Finding F-2. Type DOC. FOLLOW_UP. INFORMATIONAL. Table 1 still lists bundle defects without receipt unreadability.

## Probe dispositions
- Maintained fixtures: PROMOTE, already in `read_bundles.rs`. Oracle follows the issue outcomes. Mutant calibration KILLED the first fixture on the old attribution.
- Extra probes: ARCHIVE. They corroborate neighboring cases; they are not required to keep the acceptance decision.
- `run_mutant.py` attempts: ARCHIVE as faulty setup (path, then archive symlink). The scratch mutant is the executed calibration.

Nothing required for THIS_CHANGE remains after the executed acceptance checks.
