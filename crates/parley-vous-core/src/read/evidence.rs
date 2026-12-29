//! Evidence manifest construction over a read's admitted sources (RFC 0001 C2, C9; contracts
//! Table 2, Table 8, Table 9; flyingrobots/parley-vous#583).
//!
//! Calls the single production reference encoder in [`crate::identity`] (`build_manifest`).
//! Never builds a manifest over part of its inventory, never emits an absolute path or host name
//! into a source or entry, and reports `evidence.identity` in Table 2's exact two modes:
//!
//! - [`IdentityMode::Disclose`]: `identified` with `id` when a valid manifest was built,
//!   `unidentified` with no `id` when it was not.
//! - [`IdentityMode::Withhold`]: `withheld` with no `id` always, whether or not a manifest was
//!   built or could be.

use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::Map;

use super::authority::AdmittedSources;
use super::bundle::{SidecarPathState, SidecarState};
use super::defect::DefectCode;
use super::file::FileIdentity;
use super::load::Load;
use super::locate::Where;
use crate::identity::{
    BuiltManifest, DOMAIN_ARTIFACT_BYTES_1, DOMAIN_RECEIPT_BYTES_1, ManifestDefectCode,
    ManifestEntry, ManifestId, ManifestInput, ManifestInventory, ManifestInventoryUnit,
    ManifestRefusal, ManifestSource, ManifestStable, ManifestUnit, build_manifest,
};
use crate::messages::{
    Commitment, LensEvidence, LensEvidenceIdentity, LensEvidenceSource, LensEvidenceStable,
};

/// The policy's identity disclosure mode (contracts Table 2; Table 3d row 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentityMode {
    /// Policy discloses identity: `identified` when a valid manifest identity was established,
    /// `unidentified` when it was not.
    Disclose,
    /// Policy withholds identity: `withheld` always, with `id: None`.
    Withhold,
}

/// The result of attempting to build the evidence manifest and project it onto [`LensEvidence`].
#[derive(Debug, Clone, PartialEq)]
pub struct EvidenceOutcome {
    /// The wire `evidence` member to carry on `parley-vous.lens`.
    pub evidence: LensEvidence,
    /// The manifest build result from the reference encoder (`Err` when no manifest was built).
    pub manifest: Result<BuiltManifest, ManifestRefusal>,
}

/// Builds the canonical manifest via [`build_manifest`] and maps the result onto [`LensEvidence`]
/// according to `mode` (contracts Table 2).
pub fn build_evidence(input: &ManifestInput, mode: IdentityMode) -> EvidenceOutcome {
    let manifest = build_manifest(input);
    let mut sources: Vec<LensEvidenceSource> = input
        .sources
        .iter()
        .map(|s| LensEvidenceSource {
            key: s.key.clone(),
            kind: s.kind.clone(),
            location: s.location.clone(),
            extra: Map::new(),
        })
        .collect();
    sources.sort_by(|a, b| a.key.as_bytes().cmp(b.key.as_bytes()));

    let (identity, id) = match (mode, &manifest) {
        (IdentityMode::Withhold, _) => (LensEvidenceIdentity::Withheld, None),
        (IdentityMode::Disclose, Ok(built)) => (
            LensEvidenceIdentity::Identified,
            Some(Commitment {
                over: String::from("evidence-set/1"),
                alg: String::from("sha256"),
                hex: built.evidence_set_1_hex.clone(),
                extra: Map::new(),
            }),
        ),
        (IdentityMode::Disclose, Err(_)) => (LensEvidenceIdentity::Unidentified, None),
    };

    let stable = match input.stable {
        ManifestStable::Stable => LensEvidenceStable::Stable,
        ManifestStable::Unstable => LensEvidenceStable::Unstable,
        ManifestStable::Unknown => LensEvidenceStable::Unknown,
    };

    EvidenceOutcome {
        evidence: LensEvidence {
            identity,
            id,
            stable,
            sources,
            extra: Map::new(),
        },
        manifest,
    }
}

/// A logical source descriptor paired with its normalized directory path (kept internal, never
/// serialized into the manifest or lens).
struct MappedSource {
    dir: String,
    source: ManifestSource,
}

fn assign_sources(load: &Load, admitted: &AdmittedSources) -> Vec<MappedSource> {
    let mut mapped: Vec<MappedSource> = Vec::new();
    let mut seen_dirs: BTreeSet<String> = BTreeSet::new();
    let mut configured_idx: usize = 0;

    let repo_dir = if load.located.cwd.is_empty() {
        None
    } else {
        Some(format!(
            "{}/.parley-vous/receipts",
            load.located.cwd.trim_end_matches('/')
        ))
    };

    for loc in &load.located.locations {
        let dir = loc.dir.trim_end_matches('/').to_owned();
        if !seen_dirs.insert(dir.clone()) {
            continue;
        }
        let source = match loc.kind {
            Where::Repo if repo_dir.as_deref() == Some(dir.as_str()) => ManifestSource {
                key: String::from("repository"),
                kind: String::from("receipts"),
                location: String::from("repository"),
            },
            Where::State => ManifestSource {
                key: String::from("state"),
                kind: String::from("receipts"),
                location: String::from("state"),
            },
            Where::Repo | Where::History => {
                configured_idx = configured_idx.saturating_add(1);
                ManifestSource {
                    key: format!("configured-{configured_idx}"),
                    kind: String::from("receipts"),
                    location: String::from("configured"),
                }
            }
        };
        mapped.push(MappedSource { dir, source });
    }

    // Include any admitted source directory not already present in `load.located.locations`.
    for raw in admitted.sources() {
        let dir = raw.trim_end_matches('/').to_owned();
        if dir.is_empty() || !seen_dirs.insert(dir.clone()) {
            continue;
        }
        configured_idx = configured_idx.saturating_add(1);
        mapped.push(MappedSource {
            dir,
            source: ManifestSource {
                key: format!("configured-{configured_idx}"),
                kind: String::from("receipts"),
                location: String::from("configured"),
            },
        });
    }

    // Add a history source if any history segment was located.
    if load.located.files.iter().any(|f| f.kind == Where::History) {
        configured_idx = configured_idx.saturating_add(1);
        mapped.push(MappedSource {
            dir: load.located.cwd.trim_end_matches('/').to_owned(),
            source: ManifestSource {
                key: format!("configured-{configured_idx}"),
                kind: String::from("history"),
                location: String::from("configured"),
            },
        });
    }

    mapped
}

fn relative_unit(path: &str, dir: &str) -> String {
    let root = dir.trim_end_matches('/');
    if !root.is_empty()
        && let Some(rest) = path.strip_prefix(root)
        && let Some(rel) = rest.strip_prefix('/')
        && !rel.is_empty()
    {
        return String::from(rel);
    }
    path.rsplit('/').next().unwrap_or(path).to_owned()
}

fn find_source<'a>(
    sources: &'a [MappedSource],
    kind: Where,
    path: &str,
) -> Option<(&'a str, String)> {
    if kind == Where::History {
        let hist = sources.iter().find(|s| s.source.kind == "history")?;
        return Some((&hist.source.key, relative_unit(path, &hist.dir)));
    }
    let best = sources
        .iter()
        .filter(|s| {
            s.source.kind == "receipts"
                && !s.dir.is_empty()
                && path
                    .strip_prefix(s.dir.as_str())
                    .is_some_and(|rest| rest.starts_with('/'))
        })
        .max_by_key(|s| s.dir.len());
    let src = best?;
    Some((&src.source.key, relative_unit(path, &src.dir)))
}

fn sidecar_defect_code(state: SidecarState) -> Option<ManifestDefectCode> {
    match state {
        SidecarState::Intact | SidecarState::Unchecked => None,
        SidecarState::Missing | SidecarState::Unreadable => Some(ManifestDefectCode::Unavailable),
        SidecarState::DigestMismatch
        | SidecarState::BytesMismatch
        | SidecarState::EscapesBundle
        | SidecarState::Unparseable
        | SidecarState::NumberUnrepresentable
        | SidecarState::WrongRecord => Some(ManifestDefectCode::Invalid),
    }
}

struct CollectedInventory {
    inventory_units: Vec<ManifestInventoryUnit>,
    entries: Vec<ManifestEntry>,
    file_coord: BTreeMap<String, (String, String)>,
    has_undecided_framing: bool,
}

fn collect_inventory(
    load: &Load,
    mapped: &[MappedSource],
    exclude_path: Option<&str>,
) -> CollectedInventory {
    let unreadable_paths: BTreeSet<&str> = load
        .unreadable
        .iter()
        .map(|(_, path)| path.as_str())
        .collect();
    let mut inventory_units = Vec::new();
    let mut entries = Vec::new();
    let mut seen_inventory = BTreeSet::new();
    let mut file_coord = BTreeMap::new();
    let mut has_undecided_framing = false;

    for file in &load.located.files {
        if exclude_path == Some(file.path.as_str()) {
            continue;
        }
        let Some((src_key, unit)) = find_source(mapped, file.kind, &file.path) else {
            continue;
        };
        let src_key = String::from(src_key);
        if seen_inventory.insert((src_key.clone(), unit.clone())) {
            inventory_units.push(ManifestInventoryUnit {
                source: src_key.clone(),
                unit: ManifestUnit::Utf8(unit.clone()),
            });
        }
        if unreadable_paths.contains(file.path.as_str()) {
            entries.push(ManifestEntry::Defect {
                source: src_key,
                origin_is_sidecar: false,
                receipt_unit: None,
                unit: ManifestUnit::Utf8(unit),
                code: ManifestDefectCode::Unavailable,
            });
            continue;
        }
        match load.file_identities.get(&file.path) {
            Some(FileIdentity::Receipt { receipt_bytes_1 }) => {
                file_coord.insert(file.path.clone(), (src_key.clone(), unit.clone()));
                entries.push(ManifestEntry::Receipt {
                    source: src_key,
                    receipt_unit: None,
                    unit: ManifestUnit::Utf8(unit),
                    id: ManifestId {
                        over: String::from(DOMAIN_RECEIPT_BYTES_1),
                        alg: String::from("sha256"),
                        hex: receipt_bytes_1.clone(),
                    },
                });
            }
            Some(FileIdentity::Artifact {
                copy,
                artifact_bytes_1,
            }) => {
                entries.push(ManifestEntry::Artifact {
                    source: src_key,
                    receipt_unit: None,
                    unit: ManifestUnit::Utf8(unit),
                    copy: *copy,
                    id: ManifestId {
                        over: String::from(DOMAIN_ARTIFACT_BYTES_1),
                        alg: String::from("sha256"),
                        hex: artifact_bytes_1.clone(),
                    },
                });
            }
            Some(FileIdentity::Undecided) => has_undecided_framing = true,
            None => {}
        }
    }

    for defect in &load.located.problems {
        if defect.code != DefectCode::ReceiptUnreadable
            || exclude_path == Some(defect.file.as_str())
        {
            continue;
        }
        let Some((src_key, unit)) = find_source(mapped, Where::Repo, &defect.file)
            .or_else(|| find_source(mapped, Where::State, &defect.file))
        else {
            continue;
        };
        let src_key = String::from(src_key);
        if seen_inventory.insert((src_key.clone(), unit.clone())) {
            inventory_units.push(ManifestInventoryUnit {
                source: src_key.clone(),
                unit: ManifestUnit::Utf8(unit.clone()),
            });
            entries.push(ManifestEntry::Defect {
                source: src_key,
                origin_is_sidecar: false,
                receipt_unit: None,
                unit: ManifestUnit::Utf8(unit),
                code: ManifestDefectCode::Unavailable,
            });
        }
    }

    CollectedInventory {
        inventory_units,
        entries,
        file_coord,
        has_undecided_framing,
    }
}

fn collect_sidecar_defects(
    load: &Load,
    file_coord: &BTreeMap<String, (String, String)>,
    exclude_path: Option<&str>,
    entries: &mut Vec<ManifestEntry>,
) -> bool {
    let mut has_escaping_sidecar = false;
    for sidecar in &load.receipt_sidecars {
        let Some(code) = sidecar_defect_code(sidecar.state) else {
            continue;
        };
        let Some(receipt_file) = sidecar.receipt_file.as_deref() else {
            continue;
        };
        if exclude_path == Some(receipt_file) {
            continue;
        }
        let Some((src_key, receipt_unit)) = file_coord.get(receipt_file) else {
            continue;
        };
        if sidecar.state == SidecarState::EscapesBundle {
            has_escaping_sidecar = true;
        }
        let unit = match sidecar.path_state {
            SidecarPathState::Present => ManifestUnit::Utf8(sidecar.path.clone()),
            SidecarPathState::Missing => ManifestUnit::Missing,
            SidecarPathState::Empty => ManifestUnit::Utf8(String::new()),
            SidecarPathState::NotString => ManifestUnit::NotString,
        };
        entries.push(ManifestEntry::Defect {
            source: src_key.clone(),
            origin_is_sidecar: true,
            receipt_unit: Some(ManifestUnit::Utf8(receipt_unit.clone())),
            unit,
            code,
        });
    }
    has_escaping_sidecar
}

/// Builds the evidence manifest and [`LensEvidence`] over the admitted sources of a completed
/// [`Load`], excluding `exclude_path` (the read's own receipt, which is still being written and
/// never enters its own manifest).
pub fn build_load_evidence(
    load: &Load,
    admitted: &AdmittedSources,
    mode: IdentityMode,
    exclude_path: Option<&str>,
) -> EvidenceOutcome {
    let mapped = assign_sources(load, admitted);
    let sources: Vec<ManifestSource> = mapped.iter().map(|m| m.source.clone()).collect();
    let inventory_unknown = load.located.problems.iter().any(|d| {
        matches!(
            d.code,
            DefectCode::LocationUnreadable
                | DefectCode::StateBaseUnavailable
                | DefectCode::HistoryUnreadable
        )
    });
    let inventory = if inventory_unknown {
        ManifestInventory::Unknown
    } else {
        ManifestInventory::Established
    };
    let CollectedInventory {
        inventory_units,
        mut entries,
        file_coord,
        has_undecided_framing,
    } = collect_inventory(load, &mapped, exclude_path);
    let has_escaping_sidecar =
        collect_sidecar_defects(load, &file_coord, exclude_path, &mut entries);

    if has_undecided_framing {
        let mut lens_sources: Vec<LensEvidenceSource> = sources
            .iter()
            .map(|s| LensEvidenceSource {
                key: s.key.clone(),
                kind: s.kind.clone(),
                location: s.location.clone(),
                extra: Map::new(),
            })
            .collect();
        lens_sources.sort_by(|a, b| a.key.as_bytes().cmp(b.key.as_bytes()));
        return EvidenceOutcome {
            evidence: LensEvidence {
                identity: match mode {
                    IdentityMode::Disclose => LensEvidenceIdentity::Unidentified,
                    IdentityMode::Withhold => LensEvidenceIdentity::Withheld,
                },
                id: None,
                stable: LensEvidenceStable::Unknown,
                sources: lens_sources,
                extra: Map::new(),
            },
            manifest: Err(ManifestRefusal::InventoryUnitUnopened),
        };
    }

    let input = ManifestInput {
        sources,
        inventory,
        stable: ManifestStable::Unknown,
        inventory_units,
        entries,
    };
    let mut outcome = build_evidence(&input, mode);
    if has_escaping_sidecar && outcome.manifest.is_ok() {
        outcome.manifest = Err(ManifestRefusal::SidecarPathEscapes);
        if mode == IdentityMode::Disclose {
            outcome.evidence.identity = LensEvidenceIdentity::Unidentified;
            outcome.evidence.id = None;
        }
    }
    outcome
}
