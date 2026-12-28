//! Which records are the protocol's (spec §4.6): one predicate, used everywhere the reader takes a
//! record for evidence.
//!
//! A record is the protocol's `<event>` when its event is `<event>` and its `_schema.id` is exactly
//! the id the repository ships for it: `parley-vous.<event>`, except for the events in the table
//! below (the bootstrap line, `run`, is `parley-vous.run.bootstrap`). An id that names another pair, the protocol's (`parley-vous.page`) or a
//! tool's (`t.end`), makes it that pair's record under a name that happens to be the event's: an
//! ordinary record, which supplies no key, no termination, no proof and no reference. A line with no
//! string `_schema.id` (none at all, or one that is not a string) names no protocol pair and is not
//! a protocol record (contracts Table 3b-i).
//!
//! Evidence that clears something (an `inv`, an `end`, `redacted: false`, a sidecar that checks out)
//! comes only from a protocol record. Evidence that blocks something (a `redacted` on a head, a
//! `redaction` event) is read by event token, so a record that claims redaction can only make the
//! reader more careful, never less.

use alloc::string::String;

use serde_json::{Map, Value};

/// The protocol events whose shipped schema id is not `parley-vous.<event>`, with the id they ship
/// under. One row today: the bootstrap line is `event: "run"` under `parley-vous.run.bootstrap`
/// (spec §3.1). This table is checked against the shipped schemas by a test, so a message added
/// with an id its event does not give cannot be missed.
const IRREGULAR: &[(&str, &str)] = &[("run", "parley-vous.run.bootstrap")];

/// The schema id the repository ships for the protocol's `event`: its row of the table above, or
/// `parley-vous.<event>`.
#[cfg(test)]
pub(crate) fn shipped_id(event: &str) -> String {
    match IRREGULAR.iter().find(|(e, _)| *e == event) {
        Some((_, id)) => String::from(*id),
        None => alloc::format!("parley-vous.{event}"),
    }
}

/// Whether `id` is exactly the id the repository ships for `event`.
fn is_shipped_id(event: &str, id: &str) -> bool {
    match IRREGULAR.iter().find(|(e, _)| *e == event) {
        Some((_, shipped)) => id == *shipped,
        None => id.strip_prefix("parley-vous.") == Some(event),
    }
}

/// Whether `record` is the protocol's `event` record. The writer's retention identifies a
/// receipt's head and its `end` by the same rule.
pub(crate) fn is_protocol_record(record: &Map<String, Value>, event: &str) -> bool {
    record.get("event").and_then(Value::as_str) == Some(event)
        && match record.get("_schema").and_then(|s| s.get("id")) {
            Some(Value::String(id)) => is_shipped_id(event, id),
            _ => false,
        }
}

#[cfg(test)]
mod tests {
    use super::{is_protocol_record, shipped_id};
    use crate::read::shipped::SHIPPED;
    use alloc::borrow::ToOwned;
    use alloc::string::String;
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
                .to_owned();
            let version = properties["_schema"]["properties"]["version"]["const"]
                .as_str()
                .unwrap()
                .to_owned();
            let event = properties["event"]["const"].as_str().unwrap().to_owned();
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
        // No row is stale: each names an event and an id some shipped message pins.
        for (event, id) in super::IRREGULAR {
            assert!(
                seen.contains(&((*event).to_owned(), (*id).to_owned())),
                "{event} under {id} is not shipped"
            );
        }
        // And nothing regular is in the table.
        for (event, id) in &seen {
            let regular = *id == alloc::format!("parley-vous.{event}");
            let listed = super::IRREGULAR.iter().any(|(e, _)| e == event);
            assert_eq!(regular, !listed, "{event}");
        }
        // The bootstrap line is the one whose id is not its event's: spec §3.1.
        assert!(seen.contains(&("run".to_owned(), "parley-vous.run.bootstrap".to_owned())));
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
    fn a_record_is_the_protocols_only_by_its_exact_shipped_id() {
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
        // A line that names no pair (no `_schema`, or an id that is not a string) is never a
        // protocol record: contracts Table 3b-i (flyingrobots/parley-vous#584).
        assert!(!is_protocol_record(object(&json!({"event": "end"})), "end"));
        assert!(!is_protocol_record(object(&id(json!(5))), "end"));
        assert!(!is_protocol_record(object(&id(json!(null))), "end"));
        assert!(!is_protocol_record(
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
