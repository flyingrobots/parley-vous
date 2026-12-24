//! Projects the merged core load into the public reader's metadata fields. Record bodies move
//! unchanged, including arbitrary-precision numbers and explicit nulls.
use crate::read::object;
use crate::read::{Bundle, Defect, Load, Presence, SidecarResolution, Where, javascript::record};
use alloc::borrow::ToOwned;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::{Map, Value, json};

fn place(kind: Where, named_other: bool) -> &'static str {
    match kind {
        Where::Repo if named_other => "other",
        Where::Repo => "repo",
        Where::State => "state",
        Where::History => "history",
    }
}

fn sidecar(s: SidecarResolution) -> Value {
    let mut v = object(json!({
        "source": s.source.map_or(-1, super::open::integer), "seq": s.seq,
        "path": s.path, "resolved": s.resolved, "state": s.state.reason().trim_start_matches("sidecar."),
        "declared": { "bytes": s.declared_bytes, "sha256": s.declared_sha256 }
    }));
    if let Some((bytes, sha256)) = s.actual {
        v.insert(
            String::from("actual"),
            json!({"bytes":bytes,"sha256":sha256}),
        );
    }
    if s.state == crate::read::SidecarState::Intact && !s.matches_record {
        // Private bridge metadata. The host keeps it separately from a public SidecarResolution.
        v.insert(String::from("matchesRecord"), Value::Bool(false));
        if s.disagrees {
            v.insert(String::from("disagrees"), Value::Bool(true));
        }
    }
    Value::Object(v)
}

fn defect(d: &Defect) -> Value {
    let code = d.code.as_str();
    let mut v = object(
        json!({"code":code,"section":d.section,"file":d.file,"line":d.line,"problem":d.problem,"run":d.run}),
    );
    if d.code.is_quarantine() || d.code.is_held_back() {
        v.insert(String::from("raw"), json!(String::from_utf8_lossy(&d.raw)));
    }
    if let Some(seq) = d.seq {
        if code.starts_with("sidecar.") {
            v.insert(String::from("source"), json!(seq));
        } else if d.code.is_held_back() {
            v.insert(String::from("seq"), json!(seq));
        }
    }
    Value::Object(v)
}

fn bundle(b: Bundle, named_other: bool) -> Value {
    let sources: Vec<_> = b
        .sources
        .iter()
        .map(|source| json!({ "where": place(source.kind,named_other), "receipt": source.receipt }))
        .collect();
    let projections: Vec<_> = b
        .projections
        .iter()
        .map(|p| {
            json!({
                "where": place(p.kind,named_other), "file": p.file, "seq": p.seq,
                "name": p.name, "sha256": p.sha256, "sole": p.sole,
                "superseded": p.superseded, "withheld": p.withheld
            })
        })
        .collect();
    let quarantined: Vec<_> = b
        .defects
        .iter()
        .filter(|d| d.code.is_quarantine() || d.code.is_held_back())
        .map(defect)
        .collect();
    let mut v = object(json!({
        "run": b.run, "duplicates": b.duplicates, "terminated": b.terminated, "status": b.status,
        "redacted": b.redacted, "sources": sources, "projections": projections, "quarantined": quarantined,
        "reuse": {
            "unavailable": b.reuse.unavailable,
            "reasons": b.reuse.reasons.iter().map(|r| r.as_str()).collect::<Vec<_>>()
        },
        "defects": b.defects.iter().map(defect).collect::<Vec<_>>()
    }));
    v.insert(
        String::from("sidecars"),
        Value::Array(b.sidecars.into_iter().map(sidecar).collect()),
    );
    v.insert(
        String::from("records"),
        Value::Array(b.records.into_iter().map(record).collect()),
    );
    Value::Object(v)
}

pub(in crate::bridge::read) fn encode(l: Load) -> Map<String, Value> {
    encode_origin(l, false)
}

pub(in crate::bridge::read) fn encode_origin(l: Load, named_other: bool) -> Map<String, Value> {
    let c = l.counts;
    let mut per_file = BTreeMap::<&str, Vec<Value>>::new();
    for d in &l.quarantined {
        per_file.entry(&d.file).or_default().push(defect(d));
    }
    let mut files: Vec<_> = l
        .files
        .iter()
        .map(|f| {
            json!({
                "where": place(f.kind,named_other), "file": f.file, "lines": f.lines, "run": f.run, "runs": f.runs,
                "quarantined": per_file.get(f.file.as_str()).map_or_default(Vec::as_slice)
            })
        })
        .collect();
    if l.defects.iter().any(|d| {
        matches!(
            d.code,
            crate::read::DefectCode::ReceiptUnreadable | crate::read::DefectCode::HistoryUnreadable
        )
    }) {
        // The package reports a zero-line summary for each explicit file it could not open.
        let positions: BTreeMap<_, _> = l
            .located
            .files
            .iter()
            .enumerate()
            .map(|(i, f)| (f.path.as_str(), i))
            .collect();
        for d in &l.defects {
            let kind = match d.code {
                crate::read::DefectCode::ReceiptUnreadable
                | crate::read::DefectCode::HistoryUnreadable => positions
                    .get(d.file.as_str())
                    .and_then(|i| l.located.files.get(*i))
                    .map(|f| f.kind),
                _ => None,
            };
            if let Some(kind) = kind {
                files.push(json!({"where": place(kind,false),"file":d.file,"lines":0,"run":d.run,"runs":[],"quarantined":[]}));
            }
        }
        files.sort_by_key(|f| {
            f.get("file")
                .and_then(Value::as_str)
                .and_then(|p| positions.get(p))
                .copied()
        });
    }
    Map::from_iter([
        (
            "locations".to_owned(),
            Value::Array(
                l.located
                    .locations
                    .iter()
                    .map(|l| {
                        json!({ "where": place(l.kind,false), "dir": l.dir, "present": matches!(l.presence, Presence::Present) })
                    })
                    .collect(),
            ),
        ),
        ("files".to_owned(), Value::Array(files)),
        (
            "quarantined".to_owned(),
            Value::Array(l.quarantined.iter().map(defect).collect()),
        ),
        (
            "defects".to_owned(),
            Value::Array(l.defects.iter().map(defect).collect()),
        ),
        (
            "bundles".to_owned(),
            Value::Array(l.bundles.into_iter().map(|b| bundle(b, named_other)).collect()),
        ),
        (
            "counts".to_owned(),
            json!({
                "bundles": c.bundles, "records": c.records, "validated": c.validated, "invalid": c.invalid,
                "partial": c.partial, "unvalidated": c.unvalidated, "quarantined": c.quarantined, "duplicates": c.duplicates
            }),
        ),
    ])
}
