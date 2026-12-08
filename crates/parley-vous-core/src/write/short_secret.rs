//! This module owns the `secret.short` warning (spec §5.3; flyingrobots/parley-vous#387, owner's
//! ruling of 2026-12-05): a run that was handed a declared secret shorter than
//! [`SHORT_SECRET_CHARS`] characters says so once, after the head.
//!
//! A short secret can coincide with text the protocol owns (a secret `true` and the effects'
//! `network` flag), and the writer keeps the protocol's text: the warning tells the operator so,
//! and nothing more. It is secret-safe by construction:
//!
//! - its text is fixed: it never names the secret, its value or which value matched, and of length
//!   says only the threshold. With one secret supplied that bounds that secret's length, which is
//!   the cost of warning at all (spec §5.3);
//! - it is written only when no supplied secret occurs in any text the warning adds (its code,
//!   problem and remedy, its event name and its schema id) and the writer's scrub would leave it
//!   exactly as it is. The code, the event and the schema id are exempt from the scrub, so a
//!   secret there would be written verbatim; one in the problem or remedy would be replaced, and
//!   the known text around the marker would spell it. In either case no warning is written at
//!   all, and no `redaction` event can follow it;
//! - it refuses nothing and changes no status: a credential is never refused for coinciding with
//!   the protocol's words.

use crate::write::record::{Record, warning};
use crate::write::refusal::Refusal;
use crate::write::scrub::{Scrub, scrub_body};
use crate::write::secrets::SecretSet;

/// A supplied secret with fewer characters (Unicode scalar values) than this is short: it covers
/// every JSON literal the protocol spells (`true`, `false`, `null`) and a PIN of up to five
/// digits, and leaves the common six-digit one-time code alone, which is a legitimate credential
/// and would otherwise warn on every run.
pub(crate) const SHORT_SECRET_CHARS: usize = 6;

const CODE: &str = "secret.short";
const PROBLEM: &str = "a declared secret supplied to this run is shorter than 6 characters, so it can coincide with protocol text";
const REMEDY: &str = "supply a longer secret";
/// The text the warning adds beside its body's words: its event name and its schema id.
const ENVELOPE: [&str; 2] = ["warning", "parley-vous.warning"];

/// The warning's record.
///
/// # Errors
///
/// As [`warning`]: a record the writer builds from fixed text, which it does not refuse.
pub(crate) fn short_secret_record() -> Result<Record, Refusal> {
    warning(CODE, PROBLEM, REMEDY)
}

/// Whether a run handed `secrets` writes the warning: one of them is short, none occurs in any
/// text the warning adds, and the warning would be written exactly as built.
pub(crate) fn warns_of_short_secret(secrets: &SecretSet) -> bool {
    if !secrets.has_shorter_than(SHORT_SECRET_CHARS) {
        return false;
    }
    if [CODE, PROBLEM, REMEDY]
        .iter()
        .chain(ENVELOPE.iter())
        .any(|text| secrets.occurs_in(text))
    {
        return false;
    }
    let Ok(record) = short_secret_record() else {
        return false;
    };
    matches!(
        scrub_body(record.body(), secrets, &Scrub::Writer { verbatim: &[] }),
        Ok((_, changed)) if changed.is_empty()
    )
}

#[cfg(test)]
mod tests {
    use super::{PROBLEM, SHORT_SECRET_CHARS, warns_of_short_secret};
    use crate::write::secrets::SecretSet;

    #[test]
    fn the_problem_states_the_threshold_it_is_built_with() {
        assert!(
            PROBLEM.contains(&alloc::format!(
                "shorter than {SHORT_SECRET_CHARS} characters"
            )),
            "{PROBLEM}"
        );
    }

    #[test]
    fn the_threshold_counts_characters_not_bytes() {
        // Five characters, ten bytes: short.
        assert!(warns_of_short_secret(&SecretSet::new(["ééééé"])));
        // Six characters: not short.
        assert!(!warns_of_short_secret(&SecretSet::new(["éééééé"])));
    }

    #[test]
    fn no_secret_is_no_warning() {
        assert!(!warns_of_short_secret(&SecretSet::none()));
    }
}
