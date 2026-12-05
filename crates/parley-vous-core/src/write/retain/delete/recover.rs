//! This module owns recovery (the parent module's "Recovery"): giving back what an interrupted
//! pass left under quarantine names, without replacing anything and deleting none of it.

use alloc::collections::BTreeMap;
use alloc::format;

use super::super::candidates::head_identity;
use super::super::{Recovery, Stop, StopAt, StrandCause};
use super::names::owner_of;
use super::{Part, give_name_back, parse, stop};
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
/// receipt, then its sidecars, which go back only behind the receipt of their own run. A host
/// error is returned, with the part it left stranded.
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
    // The receipt the sidecars would follow: the one just given back from `.held`, or, with
    // none aside, the one at its name. The receipt goes back first, whatever it is: its name is
    // its own.
    let owner = match &bundle.held {
        Some(part) => move_back(fs, part)?.then(|| part.original()),
        None => bundle
            .sidecars
            .as_ref()
            .map(|part| format!("{}.jsonl", part.stem)),
    };
    let Some(part) = &bundle.sidecars else {
        return Ok(());
    };
    // One rule for every branch: sidecars go back only behind the receipt of their own run: its
    // head's `run` is the stem and its `tool` has the digest the sidecars' name records (the
    // tool that moved them aside, not the one recovering). A run id is unique only with high
    // probability, so the run alone does not identify it; a receipt replaced before it was
    // moved aside is given its name back, alone.
    let theirs = match owner {
        None => Ok(false),
        Some(at) => head_identity(fs, dir, &at).map(|identity| {
            identity.is_some_and(|(owner_tool, run)| {
                run == part.stem && part.owner == Some(owner_of(&owner_tool).as_str())
            })
        }),
    };
    match theirs {
        Ok(true) => {
            move_back(fs, part)?;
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
