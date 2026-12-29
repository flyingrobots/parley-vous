//! The origin of identity fields carried from the writer to a history transform.

use crate::write::{Record, Scrub};

/// Which writer identity fields the original builder supplied. A transform invoked
/// outside a writer has an empty context. Passing this context through a composed
/// transform keeps the same provenance without inferring trust from JSON values.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ProjectionContext(u32);

const ROOTS: [&str; 15] = [
    "tool",
    "v",
    "inv",
    "inv_derivation",
    "receipt_id",
    "sha256",
    "name",
    "id",
    "version",
    "code",
    "inputs",
    "effects",
    "emits",
    "complete",
    "inputs_complete",
];

const _: () = assert!(ROOTS.len() <= 32);

impl ProjectionContext {
    pub(crate) fn for_line(record: &Record, how: &Scrub<'_>, receipt_only: &[&str]) -> Self {
        if !matches!(how, Scrub::Writer { .. }) {
            return Self::default();
        }
        // Only roots that actually declare identity positions in this exact (id, version).
        // A caller's extension with the same name on another message or older schema version
        // is free data, and unknown future major versions fail closed to an empty context.
        let declared: &[&str] = match (record.schema_id(), record.schema_version()) {
            ("parley-vous.run.bootstrap", "1.0.0") => &["tool", "v", "inv", "inv_derivation"],
            ("parley-vous.receipt.head", "1.0.0") => &[
                "tool",
                "v",
                "inv",
                "inv_derivation",
                "inputs",
                "effects",
                "inputs_complete",
            ],
            ("parley-vous.receipt.inputs", "1.0.0") => {
                &["inputs", "inv", "inv_derivation", "complete"]
            }
            ("parley-vous.receipt.outputs", "1.0.0") => &["complete"],
            ("parley-vous.command", "1.0.0") => &["name", "effects", "emits"],
            ("parley-vous.schema", "1.0.0") => &["id", "version"],
            ("parley-vous.sidecar", "1.0.0") => &["sha256"],
            ("parley-vous.cache.hit", "1.0.0") => &["inv"],
            ("parley-vous.cache.hit", "2.0.0") => &["inv", "inv_derivation", "receipt_id"],
            ("parley-vous.warning" | "parley-vous.error", "1.0.0") => &["code"],
            ("parley-vous.startup.failed", "1.0.0") => &["tool", "v", "code"],
            ("parley-vous.history.transform", "1.0.0" | "2.0.0") => &["name", "sha256"],
            _ => return Self::default(),
        };
        let mut bits = 0_u32;
        for (index, &name) in ROOTS.iter().enumerate() {
            if declared.contains(&name)
                && !receipt_only.contains(&name)
                && record.body().contains_key(name)
            {
                bits |= 1_u32 << index;
            }
        }
        Self(bits)
    }

    pub(crate) fn owns_root(self, path: &[alloc::string::String]) -> bool {
        self.0 != 0
            && path
                .first()
                .and_then(|root| ROOTS.iter().position(|&s| s == root))
                .is_some_and(|i| self.0 & (1_u32 << i) != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::{String, ToString as _};
    use alloc::vec;
    use serde_json::json;

    fn parse_record(value: &serde_json::Value) -> Record {
        Record::parse(&value.to_string()).expect("valid test record")
    }

    fn path(segments: &[&str]) -> alloc::vec::Vec<String> {
        segments.iter().map(|s| String::from(*s)).collect()
    }

    #[test]
    fn for_line_protects_cache_hit_1_0_0_and_2_0_0_identity_roots() {
        let writer = Scrub::Writer { verbatim: &[] };

        // 1.0.0 declares `inv` only; `inv_derivation` and `receipt_id` are not 1.0.0 fields.
        let v1 = parse_record(&json!({
            "event": "cache.hit",
            "inv": "sha256:aaa",
            "inv_derivation": "core/1",
            "served_run": "01ARZ3NDEKTSV4RRFFQ69G5FAV",
            "receipt_id": {"over": "receipt-bytes/1", "alg": "sha256", "hex": "00".repeat(32)},
            "receipt": "/work/.parley-vous/receipts/01ARZ3NDEKTSV4RRFFQ69G5FAV.jsonl",
            "_schema": {"id": "parley-vous.cache.hit", "version": "1.0.0"}
        }));
        let ctx_v1 = ProjectionContext::for_line(&v1, &writer, &[]);
        assert!(ctx_v1.owns_root(&path(&["inv"])));
        assert!(!ctx_v1.owns_root(&path(&["inv_derivation"])));
        assert!(!ctx_v1.owns_root(&path(&["receipt_id"])));
        assert!(!ctx_v1.owns_root(&path(&["receipt"])));
        assert!(!ctx_v1.owns_root(&path(&["served_run"])));

        // 2.0.0 declares `inv`, `inv_derivation`, and `receipt_id`.
        let v2 = parse_record(&json!({
            "event": "cache.hit",
            "inv": "sha256:bbb",
            "inv_derivation": "core/1",
            "served_run": "01ARZ3NDEKTSV4RRFFQ69G5FAV",
            "receipt_id": {"over": "receipt-bytes/1", "alg": "sha256", "hex": "ab".repeat(32)},
            "receipt": "/work/.parley-vous/receipts/01ARZ3NDEKTSV4RRFFQ69G5FAV.jsonl",
            "_schema": {"id": "parley-vous.cache.hit", "version": "2.0.0"}
        }));
        let ctx_v2 = ProjectionContext::for_line(&v2, &writer, &[]);
        assert_ne!(ctx_v2, ProjectionContext::default());
        assert!(ctx_v2.owns_root(&path(&["inv"])));
        assert!(ctx_v2.owns_root(&path(&["inv_derivation"])));
        assert!(ctx_v2.owns_root(&path(&["receipt_id"])));
        assert!(ctx_v2.owns_root(&path(&["receipt_id", "over"])));
        assert!(ctx_v2.owns_root(&path(&["receipt_id", "alg"])));
        assert!(ctx_v2.owns_root(&path(&["receipt_id", "hex"])));
        assert!(!ctx_v2.owns_root(&path(&["receipt"])));
        assert!(!ctx_v2.owns_root(&path(&["served_run"])));

        // `receipt_only` excludes fields even on 2.0.0 writer records.
        let ctx_excluded = ProjectionContext::for_line(&v2, &writer, &["inv", "receipt_id"]);
        assert!(!ctx_excluded.owns_root(&path(&["inv"])));
        assert!(!ctx_excluded.owns_root(&path(&["receipt_id"])));
        assert!(ctx_excluded.owns_root(&path(&["inv_derivation"])));

        // `Scrub::Tool` never grants writer identity roots.
        assert_eq!(
            ProjectionContext::for_line(&v2, &Scrub::Tool, &[]),
            ProjectionContext::default()
        );
    }

    #[test]
    fn for_line_protects_history_transform_1_0_0_and_2_0_0_identity_roots() {
        let writer = Scrub::Writer { verbatim: &[] };
        for version in ["1.0.0", "2.0.0"] {
            let rec = parse_record(&json!({
                "event": "history.transform",
                "name": "declaredProjection",
                "sha256": "cd".repeat(32),
                "losses": {"known": "unknown"},
                "_schema": {"id": "parley-vous.history.transform", "version": version}
            }));
            let ctx = ProjectionContext::for_line(&rec, &writer, &[]);
            assert_ne!(ctx, ProjectionContext::default(), "version {version}");
            assert!(ctx.owns_root(&path(&["name"])), "version {version}");
            assert!(ctx.owns_root(&path(&["sha256"])), "version {version}");
            assert!(!ctx.owns_root(&path(&["losses"])), "version {version}");
            assert_eq!(
                ProjectionContext::for_line(&rec, &Scrub::Tool, &[]),
                ProjectionContext::default(),
                "version {version}"
            );
        }
    }

    fn record_with_fields(
        id: &str,
        version: &str,
        event: &str,
        body: &serde_json::Value,
    ) -> Record {
        let mut obj = body.as_object().expect("object body").clone();
        obj.insert(String::from("event"), json!(event));
        obj.insert(
            String::from("_schema"),
            json!({"id": id, "version": version}),
        );
        parse_record(&serde_json::Value::Object(obj))
    }

    #[test]
    fn for_line_protects_1_0_0_writer_identity_roots_including_derivation_and_completeness() {
        let writer = Scrub::Writer { verbatim: &[] };
        let hex = "ee".repeat(32);
        let cases: &[(&str, &str, serde_json::Value, &[&str])] = &[
            (
                "parley-vous.run.bootstrap",
                "run",
                json!({"tool": "t", "v": "1", "inv": "i", "inv_derivation": "core/1"}),
                &["tool", "v", "inv", "inv_derivation"],
            ),
            (
                "parley-vous.receipt.head",
                "receipt.head",
                json!({"tool": "t", "v": "1", "inv": "i", "inv_derivation": "core/1", "inputs": [], "effects": {}, "inputs_complete": "claimed_complete"}),
                &[
                    "tool",
                    "v",
                    "inv",
                    "inv_derivation",
                    "inputs",
                    "effects",
                    "inputs_complete",
                ],
            ),
            (
                "parley-vous.receipt.inputs",
                "receipt.inputs",
                json!({"inputs": [], "inv": "i", "inv_derivation": "core/1", "complete": "known_partial"}),
                &["inputs", "inv", "inv_derivation", "complete"],
            ),
            (
                "parley-vous.receipt.outputs",
                "receipt.outputs",
                json!({"outputs": [], "complete": "unknown"}),
                &["complete"],
            ),
            (
                "parley-vous.command",
                "command",
                json!({"name": "run", "effects": {}, "emits": []}),
                &["name", "effects", "emits"],
            ),
            (
                "parley-vous.schema",
                "schema",
                json!({"id": "x.result", "version": "1.0.0"}),
                &["id", "version"],
            ),
            (
                "parley-vous.sidecar",
                "sidecar",
                json!({"sha256": hex}),
                &["sha256"],
            ),
            (
                "parley-vous.warning",
                "warning",
                json!({"code": "a.b"}),
                &["code"],
            ),
            (
                "parley-vous.error",
                "error",
                json!({"code": "a.b"}),
                &["code"],
            ),
            (
                "parley-vous.startup.failed",
                "startup.failed",
                json!({"tool": "t", "v": "1", "code": "startup.failed"}),
                &["tool", "v", "code"],
            ),
        ];

        for (id, event, body, expected_roots) in cases {
            let rec = record_with_fields(id, "1.0.0", event, body);
            let ctx = ProjectionContext::for_line(&rec, &writer, &[]);
            for &root in *expected_roots {
                assert!(
                    ctx.owns_root(&path(&[root])),
                    "{id} should own root `{root}`"
                );
            }
            for &root in &ROOTS {
                if !expected_roots.contains(&root) {
                    assert!(
                        !ctx.owns_root(&path(&[root])),
                        "{id} must not own root `{root}`"
                    );
                }
            }
        }
    }

    #[test]
    fn for_line_falls_back_closed_for_other_2_0_0_schemas_and_future_majors() {
        let writer = Scrub::Writer { verbatim: &[] };
        let non_identity_200 = vec![
            json!({
                "event": "end",
                "status": 0,
                "receipt": "/tmp/r.jsonl",
                "redacted": false,
                "inv": "ext",
                "_schema": {"id": "parley-vous.end", "version": "2.0.0"}
            }),
            json!({
                "event": "redaction",
                "in": 1,
                "at": "/resolved/token",
                "sha256": "ext",
                "_schema": {"id": "parley-vous.redaction", "version": "2.0.0"}
            }),
            json!({
                "event": "doctor.summary",
                "passed": true,
                "verdict": "CONFORMS",
                "claim": "core",
                "inputs": {"stdout": true, "stderr": true, "receipt": "present"},
                "obligations": {"checked": [], "skipped": []},
                "limitations": [],
                "violations": 0,
                "lines": {"stdout": 1, "stderr": 0, "receipt": 1},
                "partial": 0,
                "_schema": {"id": "parley-vous.doctor.summary", "version": "2.0.0"}
            }),
            json!({
                "event": "query",
                "asker": {"tool": "t"},
                "authority": {"source": "none"},
                "view": "what-ran",
                "budget": {"records": 10},
                "window": {"axis": "writer_t", "from": 0, "to": 1},
                "name": "ext",
                "_schema": {"id": "parley-vous.query", "version": "2.0.0"}
            }),
            json!({
                "event": "lens",
                "query": {"run": "01ARZ3NDEKTSV4RRFFQ69G5FAV", "seq": 1},
                "asker": {"tool": "t"},
                "authority": {
                    "policy": {"id": "p", "version": "1"},
                    "disclosure": "authorized_scope",
                    "narrowing": "none"
                },
                "evidence": {"identity": "unidentified", "stable": "unknown", "sources": []},
                "coverage": {
                    "scope": "window",
                    "basis": "listing",
                    "inventory": "established",
                    "examined": "whole"
                },
                "validation": {"unvalidated": 0},
                "view": "what-ran",
                "budget": {"records": 10},
                "window": {"axis": "writer_t", "from": 0, "to": 1},
                "loss": {"bound": "none_in_scope", "by": [], "excluded": 0},
                "records": [],
                "tool": "ext",
                "_schema": {"id": "parley-vous.lens", "version": "2.0.0"}
            }),
            // Unknown future major versions (3.0.0) fail closed to default.
            json!({
                "event": "cache.hit",
                "inv": "sha256:ccc",
                "inv_derivation": "core/1",
                "served_run": "01ARZ3NDEKTSV4RRFFQ69G5FAV",
                "receipt_id": {"over": "receipt-bytes/1", "alg": "sha256", "hex": "ef".repeat(32)},
                "_schema": {"id": "parley-vous.cache.hit", "version": "3.0.0"}
            }),
            json!({
                "event": "history.transform",
                "name": "declaredProjection",
                "sha256": "fe".repeat(32),
                "losses": {"known": "unknown"},
                "_schema": {"id": "parley-vous.history.transform", "version": "3.0.0"}
            }),
        ];

        for value in &non_identity_200 {
            let rec = parse_record(value);
            assert_eq!(
                ProjectionContext::for_line(&rec, &writer, &[]),
                ProjectionContext::default(),
                "expected empty ProjectionContext for {}@{}",
                rec.schema_id(),
                rec.schema_version()
            );
        }
    }
}
