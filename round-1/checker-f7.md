# Decision check amendment E-1 / F-7

Reviewer basis: SEQUENTIAL_SELF_CHECK. Prior exposure: this checker is the same sequential reviewer who wrote the round 1 case and then executed the late UID probe. Author overlap: none.

## Checks

**F-7 HOLDS as FOLLOW_UP.** Reopened `crates/parley-vous/src/host_context/config.rs` lines 37-51 and `Cargo.toml` line 19 at `338debe6`. The parser builds `serde_json::Value` then `from_value`. The crate enables `arbitrary_precision`. Probe output: matching object-number uid established; mismatched object-number uid returned `claimed_identity_mismatch`; a plain object and a string uid returned `config_malformed`.

Adverse-consequence rule: the impact is a strict-decoding gap inside a host-owned file. No trust-path bypass was shown. LOW FOLLOW_UP is held. It is not REQUIRED_REPAIR.

**Decision CHANGES_REQUIRED HOLDS.** Path to READY remains F-1 and F-2. F-7 does not withhold READY. Open HIGH F-1 still does.

**Earlier F-1 and F-2 checks** were not reopened in this amendment except to confirm the host-context test file is unchanged at this head. Those earlier HOLDS stand.

## Recommendation

Issue CHANGES_REQUIRED with F-7 recorded under E-1.
