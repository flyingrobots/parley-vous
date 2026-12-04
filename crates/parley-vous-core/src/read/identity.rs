//! Which records are the protocol's (spec §4.6): one predicate, used everywhere the reader takes a
//! record for evidence.
//!
//! A record is the protocol's `<event>` when its event is `<event>` and its `_schema.id` is exactly
//! `parley-vous.<event>`. An id that names another pair, the protocol's (`parley-vous.page`) or a
//! tool's (`t.end`), makes it that pair's record under a name that happens to be the event's: an
//! ordinary record, which supplies no key, no termination, no proof and no reference. A line with no
//! string `_schema.id` (none at all, or one that is not a string) names no pair, and is identified
//! by its event token alone, as the reader has always read a line it cannot attribute.
//!
//! Evidence that clears something (an `inv`, an `end`, `redacted: false`, a sidecar that checks out)
//! comes only from a protocol record. Evidence that blocks something (a `redacted` on a head, a
//! `redaction` event) is read by event token, so a record that claims redaction can only make the
//! reader more careful, never less.

use alloc::string::String;

use serde_json::{Map, Value};

/// The schema id the repository ships for the protocol's `event` (a stub: `parley-vous.<event>`).
pub(crate) fn shipped_id(event: &str) -> String {
    alloc::format!("parley-vous.{event}")
}

/// Whether `record` is the protocol's `event` record.
pub(super) fn is_protocol_record(record: &Map<String, Value>, event: &str) -> bool {
    record.get("event").and_then(Value::as_str) == Some(event)
        && match record.get("_schema").and_then(|s| s.get("id")) {
            Some(Value::String(id)) => id.strip_prefix("parley-vous.") == Some(event),
            _ => true,
        }
}

#[cfg(test)]
mod tests {
    use super::{is_protocol_record, shipped_id};
    use crate::read::shipped::SHIPPED;
    use alloc::string::{String, ToString};
    use alloc::vec::Vec;
    use serde_json::{Value, json};

    /// The table is taken from the shipped schemas, not from a rule about their names: for every
    /// shipped message, the event it pins and the id it pins are the pair `shipped_id` gives, and
    /// a record of that event under that id is the protocol's. A message added with an id that is
    /// not `parley-vous.<event>` fails here until the table names it.
    #[test]
    fn every_shipped_message_is_recognised_by_the_id_it_ships_with() {
        let mut seen: Vec<(String, String)> = Vec::new();
        for (_, text) in SHIPPED {
            let document: Value = serde_json::from_str(text).unwrap();
            let properties = &document["properties"];
            let id = properties["_schema"]["properties"]["id"]["const"]
                .as_str()
                .unwrap()
                .to_string();
            let version = properties["_schema"]["properties"]["version"]["const"]
                .as_str()
                .unwrap()
                .to_string();
            let event = properties["event"]["const"].as_str().unwrap().to_string();
            assert_eq!(
                shipped_id(&event),
                id,
                "{event}: the table names the shipped id"
            );
            let record = json!({"event": event, "_schema": {"id": id, "version": version}});
            assert!(
                is_protocol_record(object(&record), &event),
                "{event} under {id}"
            );
            seen.push((event, id));
        }
        assert!(seen.len() >= 17, "{} messages shipped", seen.len());
        // The bootstrap line is the one whose id is not its event's: spec §3.1.
        assert!(seen.contains(&("run".to_string(), "parley-vous.run.bootstrap".to_string())));
        // An id the repository does not ship for the event is not the protocol's.
        for (event, other) in [
            ("run", "parley-vous.run"),
            ("end", "parley-vous.run.bootstrap"),
        ] {
            let record = json!({"event": event, "_schema": {"id": other, "version": "1.0.0"}});
            assert!(
                !is_protocol_record(object(&record), event),
                "{event} under {other}"
            );
        }
    }

    fn object(v: &Value) -> &serde_json::Map<alloc::string::String, Value> {
        v.as_object().unwrap()
    }

    #[test]
    fn a_record_is_the_protocols_by_its_exact_id_or_by_naming_none() {
        let id = |id: Value| json!({"event": "end", "_schema": {"id": id, "version": "1.0.0"}});
        // The exact id.
        assert!(is_protocol_record(
            object(&id(json!("parley-vous.end"))),
            "end"
        ));
        // Another pair, however close.
        for other in [
            "parley-vous.page",
            "parley-vous.end.v2",
            "parley-vous.",
            "t.end",
            "end",
            "",
        ] {
            assert!(
                !is_protocol_record(object(&id(json!(other))), "end"),
                "{other}"
            );
        }
        // The id is the event's own: a record named `end` under `parley-vous.lens` is not an end.
        assert!(!is_protocol_record(
            object(&id(json!("parley-vous.lens"))),
            "end"
        ));
        // A line that names no pair: no `_schema`, or an id that is not a string.
        assert!(is_protocol_record(object(&json!({"event": "end"})), "end"));
        assert!(is_protocol_record(object(&id(json!(5))), "end"));
        assert!(is_protocol_record(object(&id(json!(null))), "end"));
        assert!(is_protocol_record(
            object(&json!({"event": "end", "_schema": 3})),
            "end"
        ));
        // The event has to be the one asked about.
        assert!(!is_protocol_record(
            object(&json!({"event": "page"})),
            "end"
        ));
        assert!(!is_protocol_record(object(&json!({})), "end"));
    }
}
