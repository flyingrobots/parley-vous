//! Standalone operations over a caller's filesystem, without creating a writer run.

use alloc::string::String;
use alloc::vec::Vec;

use super::generated::{
    DigestTreeOutcome, DigestTreeRequest, RetainHistoryOutcome, RetainHistoryRequest,
};
use super::{Bridge, Host, outcome, payload};
use crate::port::{Filesystem, Randomness, UnixMillis};
use crate::write::{HistoryRetention, SecretSet, Window, digest_tree, retain_directory};

impl Bridge {
    /// Returns the core's digest of the specified tree, or a refusal without a digest.
    pub fn digest_tree<F: Filesystem, E, C, R, S>(
        host: &mut Host<'_, F, E, C, R, S>,
        request: &[u8],
    ) -> Vec<u8> {
        let reply = match payload::read::<DigestTreeRequest>(request, &payload::DIGEST_TREE_REQUEST)
        {
            Ok(request) => {
                match digest_tree(host.fs, &request.root, &request.exclude, &SecretSet::none()) {
                    Ok(digest) => DigestTreeOutcome {
                        outcome: outcome::code("tree.digested"),
                        digest: Some(digest),
                    },
                    Err(_) => DigestTreeOutcome {
                        outcome: outcome::code("input.unreadable"),
                        digest: None,
                    },
                }
            }
            Err(outcome) => DigestTreeOutcome {
                outcome,
                digest: None,
            },
        };
        payload::write(&reply, &[])
    }

    /// Runs the core's segment retention policy for an explicitly named directory.
    pub fn retain_history<F: Filesystem, E, C, R: Randomness, S>(
        host: &mut Host<'_, F, E, C, R, S>,
        request: &[u8],
    ) -> Vec<u8> {
        let reply = match payload::read::<RetainHistoryRequest>(
            request,
            &payload::RETAIN_HISTORY_REQUEST,
        ) {
            Ok(request) => retain(host.fs, host.randomness, &request),
            Err(outcome) => RetainHistoryOutcome {
                outcome,
                names: None,
            },
        };
        payload::write(&reply, &[])
    }
}

fn retain(
    fs: &mut impl Filesystem,
    randomness: &mut impl Randomness,
    request: &RetainHistoryRequest,
) -> RetainHistoryOutcome {
    let (days, now) = (
        request.days.parse::<u32>().ok(),
        request.now.parse::<i64>().ok(),
    );
    let (Some(days), Some(now)) = (days, now) else {
        let mut pointers = Vec::new();
        if days.is_none() {
            pointers.push(String::from("/days"));
        }
        if now.is_none() {
            pointers.push(String::from("/now"));
        }
        return RetainHistoryOutcome {
            outcome: outcome::pointing(outcome::PAYLOAD_INVALID, pointers),
            names: None,
        };
    };
    let result = retain_directory(
        fs,
        randomness,
        &request.dir,
        Window {
            days: days.max(1),
            now: UnixMillis::new(now),
            keep: request.keep.as_deref(),
            dry_run: request.dry_run,
        },
    );
    let (code, names) = match result {
        HistoryRetention::Deleted { deleted, .. } => ("history.retained", deleted),
        HistoryRetention::WouldDelete { segments, .. } => ("history.planned", segments),
        HistoryRetention::NotPerformed(_) => ("history.not_performed", Vec::new()),
    };
    RetainHistoryOutcome {
        outcome: outcome::code(code),
        names: Some(names),
    }
}
