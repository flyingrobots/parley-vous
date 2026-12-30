//! Loading every bundle of a working directory.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use super::bundle::{Bundle, Source, build_bundle};
use super::defect::{Defect, DefectCode};
use super::file::ReadError;
use super::locate::{Loaded, LocateError, LocateOptions, Located, Where};
use super::validate::{Validation, Validator};
use crate::port::{Environment, Filesystem};

/// What to load.
#[derive(Debug, Clone)]
pub struct LoadOptions {
    /// What to locate.
    pub locate: LocateOptions,
    /// Resolve and check sidecars; on by default. Off reports the `sidecar` events and restores
    /// no record.
    pub sidecars: bool,
    /// Validate each record against the schema for its exact pair (§4.5); on by default.
    pub validate: bool,
}

impl Default for LoadOptions {
    fn default() -> Self {
        Self {
            locate: LocateOptions::default(),
            sidecars: true,
            validate: true,
        }
    }
}

/// One file read.
#[derive(Debug, Clone, PartialEq)]
pub struct FileSummary {
    /// The normalised path.
    pub file: String,
    /// Where it was found.
    pub kind: Where,
    /// The run its name names.
    pub run: Option<String>,
    /// Its complete lines.
    pub lines: usize,
    /// The runs its records belong to.
    pub runs: Vec<String>,
}

/// What a load found.
///
/// [`super::provenance::resolve_provenance`] relies on the crate-internal competing-copy table
/// populated by [`super::authority::load_receipts_authorized`] /
/// [`super::authority::load_runs_authorized`]. Construct `Load` through those entry points rather
/// than manually assembling or filtering [`Load::bundles`], or competing-copy provenance resolution
/// will fall back to coarse defect heuristics.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Load {
    /// What was located.
    pub located: Located,
    /// The files read.
    pub files: Vec<FileSummary>,
    /// Every run found, ascending by run id.
    pub bundles: Vec<Bundle>,
    /// Every line kept that is not a record, across every file, attributed.
    pub quarantined: Vec<Defect>,
    /// Load-level defects: every unreadable receipt and every location that could not be worked
    /// out.
    ///
    /// This list is not disjoint from [`Bundle::defects`]: when an unreadable receipt names a run
    /// and another readable source provides records for that run, the same defect observation is
    /// retained in both `Load::defects` and that run's bundle (one failure, not two). When no
    /// readable source names the run, no bundle is built and the defect appears only here. A
    /// location failure with no run also stays here only.
    pub defects: Vec<Defect>,
    /// How many of each there are.
    pub counts: Counts,
    /// Per-file raw byte identities keyed by normalised file path, for building the evidence
    /// manifest (`read::evidence`).
    pub(crate) file_identities: BTreeMap<String, super::file::FileIdentity>,
    /// Per-framed-receipt sidecar resolutions, independent of cross-file `(run, seq)` fold
    /// deduplication, for building the evidence manifest (`read::evidence`, spec §2.5).
    pub(crate) receipt_sidecars: Vec<super::bundle::SidecarResolution>,
    /// Files listed by the locator that failed to open/read during acquisition.
    pub(crate) unreadable: Vec<(Where, String)>,
    /// Competing copies for `(run, seq)` occurrences where copies disagreed
    /// (`copies.disagree` or `copies.projected_disagree`), retained for provenance resolution.
    pub(crate) competing_copies: BTreeMap<(String, u64), Vec<super::bundle::CompetingCopy>>,
}

/// What a load found, counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counts {
    /// Bundles.
    pub bundles: usize,
    /// Records, folded.
    pub records: usize,
    /// Records validated against their exact pair.
    pub validated: usize,
    /// Records the schema (or the bound on `t` and `seq`) refused.
    pub invalid: usize,
    /// Records only partly checked.
    pub partial: usize,
    /// Records not validated: a tool's own, or no pair.
    pub unvalidated: usize,
    /// Lines kept that are not records.
    pub quarantined: usize,
    /// Extra copies folded.
    pub duplicates: usize,
}

pub(crate) fn load_for_admitted(
    fs: &impl Filesystem,
    env: &impl Environment,
    opts: &LoadOptions,
    numbers: super::NumberProfile<'_>,
    admitted: Option<&super::AdmittedSources>,
) -> Result<Load, LocateError> {
    let loaded =
        super::locate::read_located_for_admitted(fs, env, &opts.locate, numbers, admitted)?;
    Ok(assemble(fs, &loaded, opts, None, numbers))
}

pub(crate) fn load_one_for(
    fs: &impl Filesystem,
    env: &impl Environment,
    path: &str,
    kind: Where,
    opts: &LoadOptions,
    numbers: super::NumberProfile<'_>,
) -> Result<Load, ReadError> {
    let read = super::file::read_file_for(
        fs,
        env,
        path,
        &super::file::ReadOptions {
            cwd: opts.locate.cwd.clone(),
            source: if kind == Where::History {
                super::file::Source::History
            } else {
                super::file::Source::Receipt
            },
        },
        numbers,
    )?;
    let loaded = super::locate::Loaded {
        reads: alloc::vec![(kind, read)],
        ..Default::default()
    };
    Ok(assemble(fs, &loaded, opts, None, numbers))
}

pub(super) fn assemble(
    fs: &impl Filesystem,
    loaded: &Loaded,
    opts: &LoadOptions,
    only: Option<&BTreeSet<String>>,
    numbers: super::NumberProfile<'_>,
) -> Load {
    let mut load = Load {
        located: loaded.located.clone(),
        ..Load::default()
    };
    load.defects.extend(loaded.located.problems.iter().cloned());
    let mut defects_by_run: BTreeMap<String, Vec<Defect>> = BTreeMap::new();
    attribute_located_receipts(&loaded.located.problems, &mut defects_by_run);
    for (kind, error) in &loaded.unreadable {
        if let ReadError::Unreadable { defect, .. } = error {
            load.defects.push((**defect).clone());
            load.unreadable.push((*kind, defect.file.clone()));
            if let Some(run) = &defect.run {
                defects_by_run
                    .entry(run.clone())
                    .or_default()
                    .push((**defect).clone());
            }
        }
    }

    let mut sources_by_run: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (index, (kind, read)) in loaded.reads.iter().enumerate() {
        if let Some(identity) = &read.identity {
            load.file_identities
                .insert(read.path.clone(), identity.clone());
        }
        load.files.push(FileSummary {
            file: read.path.clone(),
            kind: *kind,
            run: read.run.clone(),
            lines: read.lines,
            runs: read.runs.clone(),
        });
        for run in &read.runs {
            sources_by_run.entry(run.clone()).or_default().push(index);
        }
        for d in &read.defects {
            load.quarantined.push(d.clone());
            match &d.run {
                Some(run) if !d.run_is_escaped => defects_by_run
                    .entry(run.clone())
                    .or_default()
                    .push(d.clone()),
                None if d.code.is_held_back()
                    || (d.code.is_quarantine() && d.code != DefectCode::Blank) =>
                {
                    for run in &read.runs {
                        defects_by_run
                            .entry(run.clone())
                            .or_default()
                            .push(d.clone());
                    }
                }
                // Escaped lone-surrogate run spellings (`d.run_is_escaped`) stay at file/load
                // scope (`load.quarantined`) and never broadcast into unrelated decoded bundles,
                // matching `FileRead::defects_for_run`. Unattributed blanks also stay out of
                // bundles.
                Some(_) | None => {}
            }
        }
    }
    let by_run = index_reads_by_run(&loaded.reads);
    let validator = (opts.validate && numbers.validator().is_none()).then(Validator::shipped);
    for (run, indexes) in sources_by_run {
        if numbers
            .validator()
            .is_some_and(super::ReadValidator::failed)
        {
            break;
        }
        if only.is_some_and(|runs| !runs.contains(&run)) {
            continue;
        }
        let sources: Vec<Source<'_>> = indexes
            .iter()
            .filter_map(|i| Some((loaded.reads.get(*i)?, by_run.get(*i)?)))
            .map(|((kind, read), by_run)| Source {
                kind: *kind,
                read,
                by_run,
            })
            .collect();
        let attributed = defects_by_run.remove(&run).unwrap_or_default();
        let (bundle, copies) = build_bundle(
            fs,
            &run,
            &sources,
            attributed,
            (opts.sidecars, numbers),
            validator.as_ref(),
        );
        load.competing_copies
            .extend(copies.into_iter().map(|(seq, c)| ((run.clone(), seq), c)));
        load.bundles.push(bundle);
    }
    load.receipt_sidecars = collect_receipt_sidecars(fs, loaded, opts, numbers, &load.bundles);
    load.counts = count(&load);
    load
}

fn index_reads_by_run(
    reads: &[(Where, super::file::FileRead)],
) -> Vec<BTreeMap<String, Vec<usize>>> {
    reads
        .iter()
        .map(|(_, read)| {
            let mut index: BTreeMap<String, Vec<usize>> = BTreeMap::new();
            for (i, r) in read.records.iter().enumerate() {
                index.entry(r.run.clone()).or_default().push(i);
            }
            index
        })
        .collect()
}

fn collect_receipt_sidecars(
    fs: &impl Filesystem,
    loaded: &Loaded,
    opts: &LoadOptions,
    numbers: super::NumberProfile<'_>,
    bundles: &[Bundle],
) -> Vec<super::bundle::SidecarResolution> {
    let mut cached: BTreeMap<(&str, &str, u64), &super::bundle::SidecarResolution> =
        BTreeMap::new();
    for bundle in bundles {
        for sidecar in &bundle.sidecars {
            if let Some(file) = sidecar.receipt_file.as_deref() {
                cached.insert((file, bundle.run.as_str(), sidecar.seq), sidecar);
            }
        }
    }

    let mut resolved = Vec::new();
    for (kind, read) in &loaded.reads {
        if *kind == Where::History
            || !matches!(
                read.identity,
                Some(super::file::FileIdentity::Receipt { .. })
            )
        {
            continue;
        }
        let mut counts: BTreeMap<(&str, u64), usize> = BTreeMap::new();
        for r in &read.records {
            if r.value
                .as_object()
                .is_some_and(|obj| super::identity::is_protocol_record(obj, "sidecar"))
            {
                *counts.entry((r.run.as_str(), r.seq)).or_insert(0) += 1;
            }
        }
        for r in &read.records {
            let Some(obj) = r.value.as_object() else {
                continue;
            };
            if !super::identity::is_protocol_record(obj, "sidecar") {
                continue;
            }
            let unique_in_file = counts.get(&(r.run.as_str(), r.seq)).copied() == Some(1);
            if unique_in_file
                && let Some(existing) = cached.get(&(read.path.as_str(), r.run.as_str(), r.seq))
            {
                resolved.push((*existing).clone());
                continue;
            }
            resolved.push(super::bundle::resolve_receipt_sidecar(
                fs,
                &r.run,
                *kind,
                &read.path,
                r.line,
                r.seq,
                obj,
                (opts.sidecars, numbers),
                read.quarantine_token.as_deref(),
            ));
        }
    }
    resolved
}

/// A receipt the locator listed but could not inspect is not read. When that failure names a
/// run, the run's missing lines refuse the fold, as a read-stage failure does. A location
/// failure with no run stays a defect of the load alone.
fn attribute_located_receipts(
    problems: &[Defect],
    defects_by_run: &mut BTreeMap<String, Vec<Defect>>,
) {
    for defect in problems {
        if defect.code == DefectCode::ReceiptUnreadable
            && let Some(run) = &defect.run
        {
            defects_by_run
                .entry(run.clone())
                .or_default()
                .push(defect.clone());
        }
    }
}

fn count(load: &Load) -> Counts {
    let mut counts = Counts {
        bundles: load.bundles.len(),
        quarantined: load.quarantined.len(),
        ..Counts::default()
    };
    for bundle in &load.bundles {
        counts.records += bundle.records.len();
        counts.duplicates += bundle.duplicates;
        for r in &bundle.records {
            match r.validation {
                Validation::Validated { .. } => counts.validated += 1,
                Validation::Invalid { .. } => counts.invalid += 1,
                Validation::Partial { .. } => counts.partial += 1,
                Validation::Unvalidated { .. } => counts.unvalidated += 1,
            }
        }
    }
    counts
}
