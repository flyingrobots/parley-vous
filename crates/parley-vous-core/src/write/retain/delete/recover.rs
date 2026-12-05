//! This module owns recovery (the parent module's "Recovery"): giving back what an interrupted
//! pass left under quarantine names, without replacing anything and deleting none of it.

use alloc::collections::BTreeMap;

use super::super::candidates::head_digest;
use super::super::{Recovery, Stop, StopAt, StrandCause};
use super::{Part, give_name_back, give_name_back_or, parse, stop};
use crate::port::{DirHandle, Filesystem, FsErrorKind};

/// Gives back, without replacing anything, what earlier passes left under quarantine names
/// beneath the held directory, and deletes none of it. See the module's "Recovery". Entries are
/// grouped by token and stem, so each bundle has its own decision. A host error, the listing's
/// included, ends recovery with the recovery so far and the stop, and the pass stops before its
/// scan.
pub(in crate::write::retain) fn recover<F: Filesystem>(
    fs: &mut F,
    dir: DirHandle,
) -> Result<Recovery, (Recovery, Stop)> {
    let mut recovery = Recovery::default();
    let mut names = match fs.list_dir_in(dir, "") {
        Ok(names) => names,
        Err(e) => return Err((recovery, stop(StopAt::Recovery, e.kind()))),
    };
    names.sort_unstable_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    // One pass over the entries, grouped by (token, stem): each bundle its own decision.
    let mut bundles: BTreeMap<(&str, &str), Aside<'_>> = BTreeMap::new();
    for part in names.iter().filter_map(|name| parse(name)) {
        let bundle = bundles.entry((part.token, part.stem)).or_default();
        if part.held {
            bundle.held = Some(part);
        } else {
            bundle.sidecars = Some(part);
        }
    }
    let mut stopped = None;
    for bundle in bundles.values() {
        if let Err(kind) = recover_bundle(fs, dir, bundle, &mut recovery) {
            stopped = Some(stop(StopAt::Recovery, kind));
            break;
        }
    }
    recovery
        .restored
        .sort_unstable_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    match stopped {
        None => Ok(recovery),
        Some(at) => Err((recovery, at)),
    }
}

/// The parts of one bundle left aside under one token and stem.
#[derive(Default)]
struct Aside<'a> {
    held: Option<Part<'a>>,
    sidecars: Option<Part<'a>>,
}

/// Recovers the parts of one bundle, in the reverse of the order they were moved aside: the
/// receipt, then its sidecars, which go back only alongside their own `.held` receipt, given
/// back first, whose first line has the digest their quarantine name records; sidecars with no
/// `.held` receipt are stranded (`ReceiptNotQuarantined`). A host error is returned, with the
/// part it left stranded.
fn recover_bundle<F: Filesystem>(
    fs: &mut F,
    dir: DirHandle,
    bundle: &Aside<'_>,
    recovery: &mut Recovery,
) -> Result<(), FsErrorKind> {
    let mut move_back = |fs: &mut F, part: &Part<'_>| -> Result<bool, FsErrorKind> {
        let original = part.original();
        let back = give_name_back(fs, dir, part.name, &original, &mut recovery.stranded)?;
        if back {
            recovery.restored.push(original);
        }
        Ok(back)
    };
    let Some(part) = &bundle.sidecars else {
        // A receipt alone: it goes back, whatever it is, since its name is its own.
        if let Some(held) = &bundle.held {
            move_back(fs, held)?;
        }
        return Ok(());
    };
    // Sidecars go back only alongside their own receipt, quarantined with them under the same
    // token: given back first, and then confirmed by its first line's digest. Sidecars whose
    // receipt is not quarantined with them (a stop between the two moves, or after the receipt
    // was deleted) are never restored: two invocations can write byte-identical heads with the
    // same run id, so a receipt at the name cannot prove they are its own, and an operator
    // decides. (flyingrobots/parley-vous#362, refusing run-id reuse, would let this case be
    // resolved automatically.)
    let Some(held) = &bundle.held else {
        recovery
            .stranded
            .push(part.stranded(StrandCause::ReceiptNotQuarantined));
        return Ok(());
    };
    let given = match move_back(fs, held) {
        Ok(given) => given,
        Err(kind) => {
            // The receipt is stranded by the error; its sidecars, which go back only behind
            // it, stay aside too, and are reported.
            recovery
                .stranded
                .push(part.stranded(StrandCause::HostError));
            return Err(kind);
        }
    };
    let theirs = if given {
        head_digest(fs, dir, &held.original())
            .map(|digest| digest.is_some() && digest.as_deref() == part.owner)
    } else {
        Ok(false)
    };
    match theirs {
        Ok(true) => {
            // Their receipt is back; a stem taken now is its resumed writer's new sidecars.
            let original = part.original();
            if give_name_back_or(
                fs,
                dir,
                part.name,
                &original,
                &mut recovery.stranded,
                StrandCause::WriterResumed,
            )? {
                recovery.restored.push(original);
            }
        }
        Ok(false) => recovery
            .stranded
            .push(part.stranded(StrandCause::OwnershipUnconfirmed)),
        Err(kind) => {
            recovery
                .stranded
                .push(part.stranded(StrandCause::InspectionFailed));
            return Err(kind);
        }
    }
    Ok(())
}
